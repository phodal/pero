import test from 'node:test';
import assert from 'node:assert/strict';
import { computerTreePreview } from './computer-tree.ts';
import type { ComputerElement, ComputerObservationResponse } from '../../../../protocol/generated/computer-response';

function element(patch: Partial<ComputerElement> & Pick<ComputerElement, 'id' | 'role' | 'depth'>): ComputerElement {
  return { label: '', actions: [], ...patch };
}

function observation(elements: ComputerElement[], extra: Partial<ComputerObservationResponse> = {}): ComputerObservationResponse {
  return {
    kind: 'observation',
    observation: {
      id: 'observation-1',
      target: { runtime_id: 'runtime-1', target_id: 'window-1' },
      elements,
      truncated: false,
    },
    ...extra,
  };
}

test('accessibility annotation keeps tree order, implied press, and settable values', () => {
  const text = computerTreePreview(observation([
    element({ id: 'window', role: 'AXWindow', depth: 0, label: 'Notes', semantic_actions: ['press'] }),
    element({
      id: 'element-19',
      role: 'AXTextField',
      depth: 1,
      label: 'ArchGuard',
      value: 'ArchGuard',
      semantic_actions: ['show-menu', 'confirm'],
      state: { enabled: true, secure: false, focused: true, value_settable: true, selected: true },
    }),
    element({
      id: 'element-4',
      role: 'AXButton',
      depth: 1,
      label: 'New Note',
      semantic_actions: ['press', 'show-menu'],
      state: { enabled: false, secure: false, focused: false, value_settable: false },
    }),
  ], { capture_status: 'captured', ocr_status: 'ready' }));
  const lines = text.split('\n');
  assert.match(lines[0], /accessibility tree capture=captured OCR=ready/);
  assert.equal(lines[1], '[window] AXWindow name="Notes" actions=press');
  assert.equal(lines[2], ' [element-19] AXTextField name="ArchGuard" selected focused settable actions=show-menu,confirm');
  assert.equal(lines[3], ' [element-4] AXButton name="New Note" disabled actions=show-menu');
  assert.equal(lines.at(-1), 'snapshot_id=observation-1');
});

test('long values end in an ellipsis and secure values stay off the line', () => {
  const text = computerTreePreview(observation([
    element({ id: 'secret', role: 'AXSecureTextField', depth: 0, label: 'password', value: 'hunter2', state: { enabled: true, secure: true, focused: false, value_settable: false } }),
    element({ id: 'essay', role: 'AXTextArea', depth: 0, value: '字'.repeat(90), state: { enabled: true, secure: false, focused: false, value_settable: true } }),
  ]));
  assert.match(text, /\[secret\] AXSecureTextField secure/);
  assert.equal(text.includes('hunter2'), false);
  assert.equal(text.includes('password'), false);
  const value = text.match(/value=(".*")/)?.[1];
  assert.ok(value);
  assert.equal(JSON.parse(value).length, 80);
  assert.equal(JSON.parse(value).endsWith('…'), true);
});

test('a cut subtree names how many descendants were omitted', () => {
  const children = Array.from({ length: 6 }, (_, index) => element({
    id: `row-${index}`,
    role: 'AXRow',
    depth: 1,
    label: `folder ${index} `.repeat(8),
  }));
  const text = computerTreePreview(observation([
    element({ id: 'outline', role: 'AXOutline', depth: 0, label: 'Folders' }),
    ...children,
  ]), 520);
  assert.match(text, /\[outline\] AXOutline name="Folders" \(\+\d+ descendants omitted\)/);
  assert.match(text, /\[outline\] from child_offset \d+ on did not fit/);
  assert.match(text, /\[row-0\]/);
  assert.equal(text.includes('[row-5]'), false);
  assert.equal(text.trim().split('\n').at(-1), 'snapshot_id=observation-1');
  assert.ok(Buffer.byteLength(text) <= 520);
});

test('a node that cannot record its omission is left for the parent marker', () => {
  const text = computerTreePreview(observation([
    element({ id: 'p', role: 'AXGroup', depth: 0 }),
    element({ id: 'c', role: 'AXButton', depth: 1, label: 'Child' }),
  ]), 80);
  assert.match(text, /descendants omitted/);
  assert.equal(text.includes('[p] AXGroup\n'), false);
});

test('a large child keeps its line when a later sibling does not fit', () => {
  const rows = Array.from({ length: 180 }, (_, index) => element({
    id: `r${index}`,
    role: 'AXRow',
    depth: 2,
    label: 'x'.repeat(80),
  }));
  const text = computerTreePreview(observation([
    element({ id: 'window', role: 'AXWindow', depth: 0, label: 'Notes' }),
    element({ id: 'group', role: 'AXGroup', depth: 1, label: 'Folders' }),
    ...rows,
    element({ id: 'sibling', role: 'AXGroup', depth: 1, label: 'Other' }),
  ]), 900);
  assert.match(text, /\[group\]/);
  assert.match(text, /\[sibling\]|child_offset 1/);
  assert.equal(text.includes('from child_offset 0'), false);
  assert.ok(Buffer.byteLength(text) <= 900);
});
