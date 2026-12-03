import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';
import { test } from 'node:test';
import { dirname, resolve } from 'node:path';
import { fileURLToPath } from 'node:url';
import { chatProse, colorRoles, metrics, radii, space, typePx } from './tokens.generated.ts';

const dir = dirname(fileURLToPath(import.meta.url));
const generated = readFileSync(resolve(dir, 'tokens.generated.css'), 'utf8');
const css = readFileSync(resolve(dir, 'tokens.css'), 'utf8');
const components = readFileSync(resolve(dir, 'components.css'), 'utf8');

test('generated geometry matches the TypeSpec contract', () => {
  for (const value of [...Object.values(space), ...Object.values(typePx), ...Object.values(radii), ...Object.values(metrics)]) {
    assert.match(generated, new RegExp(`${value}px`));
  }
  assert.match(generated, /--pero-icon-gap:\s*6px/);
  assert.match(generated, /--pero-row-nav:\s*32px/);
  assert.match(generated, /--pero-row-menu:\s*32px/);
  assert.equal(metrics.menuRow, 32);
  assert.match(generated, /--pero-reading-width:\s*720px/);
  assert.match(generated, /--pero-role-page:\s*var\(--pero-bg\)/);
  assert.match(generated, /--pero-role-sidebar:\s*var\(--pero-surface-muted\)/);
  assert.match(generated, /--pero-role-reading:\s*var\(--pero-surface\)/);
  assert.match(generated, /--pero-role-accent-soft:\s*var\(--pero-accent-soft\)/);
  assert.match(generated, new RegExp(`--pero-role-list:\\s*${colorRoles.list.light}`));
  assert.match(generated, new RegExp(`--pero-role-list:\\s*${colorRoles.list.dark}`));
  assert.equal(colorRoles.action.light, '#007F86');
  assert.equal(colorRoles.action.dark, '#55D5DD');
  assert.equal(metrics.sidebarNavRow, 32);
  assert.equal(chatProse.h1Scale, '9/7');
  assert.equal(chatProse.h2Scale, '8/7');
  assert.equal(chatProse.h3Scale, '1/1');
  assert.equal(chatProse.paragraphGap, '5/7');
  assert.match(generated, /--pero-prose-h2-scale:\s*calc\(8 \/ 7\)/);
  assert.match(generated, /--pero-prose-paragraph-gap:\s*calc\(5 \/ 7\)/);
  assert.match(generated, /--pero-prose-quote-border:\s*2px/);
  assert.match(components, /\.pero-chat :where\(h1\)/);
  assert.match(components, /var\(--pero-prose-h1-scale\)/);
  assert.match(components, /var\(--pero-prose-h3-scale\)/);
  assert.ok(css.includes(generated));
});

test('materials reference Pero roles and do not copy Wake colors', () => {
  const source = css + components;
  assert.match(css, /--pero-material-sidebar:\s*var\(--pero-role-sidebar\)/);
  assert.match(css, /--pero-material-chrome:\s*var\(--pero-role-page\)/);
  assert.match(css, /--pero-material-reading:\s*var\(--pero-role-reading\)/);
  assert.match(css, /--pero-fill-selected:\s*var\(--pero-role-accent-soft\)/);
  assert.doesNotMatch(source, /#(?:0A84FF|4C8DFF|EDEDEA|F7F7F5|1D1D1F|FDFDFC)/i);
  const allowed = new Set([colorRoles.list.light, colorRoles.list.dark]);
  for (const hex of source.match(/#[0-9a-fA-F]{3,8}/g) ?? []) assert.ok(allowed.has(hex), hex);
});

test('surface, emphasis and interaction pairs remain readable in both palettes', () => {
  const palettes = JSON.parse(readFileSync(resolve(dir, '../../..', 'clients/web/src/theme.generated.json'), 'utf8'));
  const luminance = hex => {
    const channels = hex.slice(1).match(/../g).map(part => parseInt(part, 16) / 255)
      .map(value => value <= .04045 ? value / 12.92 : ((value + .055) / 1.055) ** 2.4);
    return channels[0] * .2126 + channels[1] * .7152 + channels[2] * .0722;
  };
  for (const [mode, colors] of Object.entries(palettes)) {
    const pairs = [
      ['text', 'surface-hover', 4.5], ['text', 'surface-pressed', 4.5],
      ['on-action', 'action', 4.5], ['on-action', 'action-hover', 4.5], ['on-action', 'action-pressed', 4.5],
      ['accent-text', 'accent-soft', 4.5], ['focus', 'surface', 3], ['input-border', 'surface', 3],
      ...['blue', 'apricot'].flatMap(tone => [
        [`tint-${tone}-text`, `tint-${tone}-surface`, 4.5], [`tint-${tone}-text`, `tint-${tone}-soft`, 4.5],
        [`tint-${tone}-strong`, `tint-${tone}-surface`, 3],
      ]),
      ...['info', 'success', 'warning', 'error'].map(kind => [kind, `${kind}-bg`, 4.5]),
    ];
    for (const [foreground, background, minimum] of pairs) {
      const a = luminance(colors[foreground]), b = luminance(colors[background]);
      const ratio = (Math.max(a, b) + .05) / (Math.min(a, b) + .05);
      assert.ok(ratio >= minimum, `${mode}: ${foreground} on ${background} is ${ratio.toFixed(2)}:1, needs ${minimum}:1`);
    }
  }
});
