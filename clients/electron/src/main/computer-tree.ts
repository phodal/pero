import type { ComputerObservationResponse, ComputerElement } from '../../../../protocol/generated/computer-response';

const TEXT_LIMIT = 80;
const DEFAULT_BUDGET = 8_000;

type Node = { element: ComputerElement; children: Node[] };
type Rendered = { lines: string[]; bytes: number; size: number };

/** Model-facing accessibility annotation: one indented control per line. */
export function computerTreePreview(result: ComputerObservationResponse, budget = DEFAULT_BUDGET): string {
  const { observation, delta } = result;
  const headline = [
    delta ? `changes from ${delta.base_observation_id}` : 'accessibility tree',
    observation.truncated ? 'truncated' : '',
    result.capture_status ? `capture=${result.capture_status}` : '',
    result.ocr_status ? `OCR=${result.ocr_status}` : '',
    observation.screenshot ? `screenshot_id=${observation.screenshot.id} coordinate_token=${observation.screenshot.id} canvas=${observation.screenshot.width}x${observation.screenshot.height}` : '',
  ].filter(Boolean).join(' ');
  const footer = `snapshot_id=${observation.id}`;
  const reserved = Buffer.byteLength(headline) + Buffer.byteLength(footer) + 2;
  const tree = renderForest(forest(observation.elements), Math.max(0, budget - reserved));
  const body = tree.length ? tree : ['(no accessible elements)'];
  return [headline, ...body, footer].join('\n');
}

function forest(elements: ComputerElement[]): Node[] {
  const roots: Node[] = [];
  const stack: Node[] = [];
  for (const element of elements) {
    const node: Node = { element, children: [] };
    while (stack.length && stack[stack.length - 1].element.depth >= element.depth) stack.pop();
    const parent = stack[stack.length - 1];
    if (parent) parent.children.push(node);
    else roots.push(node);
    stack.push(node);
  }
  return roots;
}

function descendantCount(node: Node): number {
  return node.children.reduce((count, child) => count + 1 + descendantCount(child), 0);
}

function renderForest(nodes: Node[], budget: number): string[] {
  const rendered: Rendered[] = [];
  let used = 0;
  let index = 0;
  for (; index < nodes.length; index++) {
    const child = renderNode(nodes[index], budget - used);
    if (!child) break;
    rendered.push(child);
    used += child.bytes;
  }
  const lines = rendered.flatMap(child => child.lines);
  if (index >= nodes.length) return lines;
  let omitted = nodes.slice(index).reduce((count, node) => count + 1 + descendantCount(node), 0);
  while (rendered.length) {
    const marker = `(+${omitted} descendants omitted)`;
    if (used + Buffer.byteLength(marker) + 1 <= budget) {
      lines.push(marker);
      return lines;
    }
    const last = rendered.pop()!;
    used -= last.bytes;
    omitted += last.size;
    lines.length = rendered.reduce((count, child) => count + child.lines.length, 0);
  }
  const marker = `(+${omitted} descendants omitted)`;
  return Buffer.byteLength(marker) + 1 <= budget ? [marker] : [];
}

function renderNode(node: Node, budget: number): Rendered | null {
  const base = annotate(node.element);
  const baseBytes = Buffer.byteLength(base) + 1;
  if (baseBytes > budget) return null;
  const children: Rendered[] = [];
  let used = baseBytes;
  let index = 0;
  for (; index < node.children.length; index++) {
    const child = renderNode(node.children[index], budget - used);
    if (!child) break;
    children.push(child);
    used += child.bytes;
  }
  let text = base;
  if (index < node.children.length) {
    let omitted = node.children.slice(index).reduce((count, child) => count + 1 + descendantCount(child), 0);
    const suffixBytes = () => Buffer.byteLength(` (+${omitted} descendants omitted)`);
    while (children.length && used + suffixBytes() > budget) {
      const last = children.pop()!;
      used -= last.bytes;
      omitted += last.size;
    }
    const suffix = ` (+${omitted} descendants omitted)`;
    if (used + Buffer.byteLength(suffix) <= budget) {
      text += suffix;
      used += Buffer.byteLength(suffix);
    }
  }
  return {
    lines: [text, ...children.flatMap(child => child.lines)],
    bytes: used,
    size: 1 + descendantCount(node),
  };
}

function annotate(element: ComputerElement): string {
  const indent = ' '.repeat(Math.min(element.depth, 64));
  const parts = [`${indent}[${element.id}] ${element.role}`];
  const state = element.state;
  if (!state?.secure && element.label) parts.push(`name=${quoted(element.label)}`);
  if (!state?.secure && element.value && element.value !== element.label) parts.push(`value=${quoted(element.value)}`);
  const flags = [
    state?.selected && 'selected',
    state?.enabled === false && 'disabled',
    state?.focused && 'focused',
    state?.expanded === true && 'expanded',
    state?.expanded === false && 'collapsed',
    state?.secure && 'secure',
    state?.value_settable && 'settable',
  ].filter(Boolean);
  if (flags.length) parts.push(flags.join(' '));
  const actions = (element.semantic_actions ?? [])
    .filter(action => action !== 'press' || !impliesPress(element.role));
  if (actions.length) parts.push(`actions=${actions.join(',')}`);
  return parts.join(' ');
}

function impliesPress(role: string): boolean {
  const name = role.toLowerCase().replace(/[\s_-]/g, '');
  return name === 'button' || name === 'link' || name === 'menuitem' || name === 'checkbox'
    || name === 'radiobutton' || name === 'radio' || name === 'tab'
    || name === 'axbutton' || name === 'axlink' || name === 'axmenuitem' || name === 'axcheckbox'
    || name === 'axradiobutton' || name === 'axtab'
    || (name.startsWith('ax') && name.endsWith('button'));
}

function quoted(text: string): string {
  const flat = text.replace(/\s+/gu, ' ').trim();
  const chars = Array.from(flat);
  const clipped = chars.length > TEXT_LIMIT ? `${chars.slice(0, TEXT_LIMIT - 1).join('')}…` : chars.join('');
  return JSON.stringify(clipped);
}
