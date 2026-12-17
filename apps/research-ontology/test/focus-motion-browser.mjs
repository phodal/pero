/** The focus lens, identity motion and the graph-to-page transition, in the real App over the fake Host. */
import assert from 'node:assert/strict';
import { test } from 'node:test';
import { expect } from '@playwright/test';
import { ontologyApp } from './fixtures/ontology-app.mjs';
import { MEASUREMENTS, QM9, ontologyHost } from './fixtures/ontology-host.mjs';

const { open: openApp } = ontologyApp();
async function open(t, options) {
  const app = await openApp(t, options);
  await app.page.getByRole('tab', {name: '关系图'}).click();
  await app.page.getByRole('button', {name: '完整图谱'}).click();
  return app;
}

/** `as-03` restated: Graph Transformer → MAE carries two evidence items, so a node's evidence reading differs from its relation count. */
const restated = () => ontologyHost({ repeat: ['as-03'] });
const noWebGL2 = `{ const getContext = HTMLCanvasElement.prototype.getContext;
  HTMLCanvasElement.prototype.getContext = function (type, ...rest) { return type === 'webgl2' ? null : getContext.call(this, type, ...rest); }; }`;

const focusedTags = page => page.locator('[data-graph]').evaluate(container => container._cyreg.cy.nodes('.focused').map(node => node.data('label')));
/** How far the loupe's ring centre sits from the focused tag's rendered centre, in screen pixels; null while either is missing. */
const loupeGap = page => page.locator('[data-graph]').evaluate(container => {
  const node = container._cyreg.cy.nodes('.focused'), ring = document.querySelector('.ontology-loupe[data-shown] .ontology-loupe-ring');
  if (!node.length || !ring) return null;
  const stage = container.getBoundingClientRect(), box = ring.getBoundingClientRect(), at = node.renderedPosition();
  return Math.hypot(box.left + box.width / 2 - stage.left - at.x, box.top + box.height / 2 - stage.top - at.y);
});
/** The tags the readings cover, other than the focused one and the dimmed ones. */
const covered = page => page.locator('[data-graph]').evaluate(container => {
  const cy = container._cyreg.cy, stage = container.getBoundingClientRect(), ruler = document.querySelector('.ontology-loupe-ruler').getBoundingClientRect();
  return cy.nodes().not('.dimmed').not('.focused').filter(node => {
    const box = node.renderedBoundingBox({ includeLabels: false, includeOverlays: false });
    return box.x1 + stage.left < ruler.right && box.x2 + stage.left > ruler.left && box.y1 + stage.top < ruler.bottom && box.y2 + stage.top > ruler.top;
  }).map(node => node.data('label'));
});
const readings = page => page.locator('.ontology-loupe-ruler').evaluate(ruler => ({
  relations: ruler.querySelector('[data-reading=relations] .ontology-reading').textContent,
  evidence: ruler.querySelector('[data-reading=evidence] .ontology-reading').textContent,
}));
/** Moves the keyboard focus through the tags until `label` holds it. */
async function focusTag(page, label) {
  const graph = page.locator('section.ontology-graph');
  await graph.focus();
  for (let step = 0; step < 20 && (await focusedTags(page))[0] !== label; step += 1) await graph.press('ArrowRight');
  assert.deepEqual(await focusedTags(page), [label]);
}

test('the focus loupe follows keyboard and pointer focus over the one focused tag, reading its relations and evidence', async t => {
  const { page, shot } = await open(t, { host: restated() });
  await page.getByRole('tab', { name: '关系图' }).click();
  const graph = page.locator('section.ontology-graph');
  await expect(graph).toHaveAttribute('tabindex', '0');
  await graph.focus();
  await graph.press('Home');
  assert.equal((await focusedTags(page)).length, 1);
  await expect(page.locator('.ontology-loupe')).toHaveAttribute('data-shown', '');

  await focusTag(page, 'Graph Transformer');
  const status = graph.getByRole('status');
  await expect(status).toHaveText('Graph Transformer：6 条关系，7 条证据');
  assert.deepEqual(await readings(page), { relations: '6', evidence: '7' });
  await expect.poll(() => loupeGap(page)).toBeLessThan(1);
  const reading = await page.locator('[data-reading=evidence] .ontology-reading').evaluate(node => {
    const style = getComputedStyle(node);
    return { numerals: style.fontVariantNumeric, halo: style.webkitTextStrokeWidth, size: parseFloat(style.fontSize), mono: /mono|menlo|courier/i.test(style.fontFamily) };
  });
  assert.deepEqual({ ...reading, numerals: reading.numerals.includes('tabular-nums') }, { numerals: true, halo: '3px', size: 12, mono: true });
  assert.deepEqual(await covered(page), [], 'the readings hang clear of the neighbouring tags');
  await shot('focus-lens-zh.png');

  /* The loupe rides a pan and a zoom exactly, its readings still clear of the tags; the announcement does not repeat. */
  await page.locator('[data-graph]').evaluate(container => container._cyreg.cy.panBy({ x: 60, y: -20 }));
  await expect.poll(() => loupeGap(page)).toBeLessThan(1);
  await expect.poll(() => covered(page)).toEqual([]);
  /*
   * Every painted frame of the zoom spring keeps the ring on the tag as the stage shows it: sampled once the frame's
   * callbacks have all run, against the viewport cytoscape last drew (it steps the zoom on frames it does not draw).
   */
  const start = await page.locator('[data-graph]').evaluate(container => {
    const cy = container._cyreg.cy, channel = new MessageChannel();
    let drawn = { zoom: cy.zoom(), pan: { ...cy.pan() } };
    cy.on('render', () => { drawn = { zoom: cy.zoom(), pan: { ...cy.pan() } }; });
    window.__zoomed = [];
    channel.port1.onmessage = () => {
      const node = cy.nodes('.focused'), ring = document.querySelector('.ontology-loupe-ring').getBoundingClientRect();
      const stage = container.getBoundingClientRect(), { x, y } = node.position();
      const at = { x: x * drawn.zoom + drawn.pan.x, y: y * drawn.zoom + drawn.pan.y };
      window.__zoomed.push({ zoom: drawn.zoom, gap: Math.hypot(ring.left + ring.width / 2 - stage.left - at.x, ring.top + ring.height / 2 - stage.top - at.y) });
      if (window.__zoomed.length < 90) requestAnimationFrame(() => channel.port2.postMessage(0));
    };
    requestAnimationFrame(() => channel.port2.postMessage(0));
    return cy.zoom();
  });
  await page.getByRole('button', { name: '放大' }).click();
  await expect.poll(() => page.evaluate(() => window.__zoomed.length), { timeout: 10_000 }).toBe(90);
  const zoomed = await page.evaluate(() => window.__zoomed), end = zoomed.at(-1).zoom;
  const between = zoomed.filter(frame => Math.abs(frame.zoom - start) > 1e-3 && Math.abs(frame.zoom - end) > 1e-3);
  assert.ok(Math.abs(end - start * 1.2) < 1e-3 && between.length >= 5, `frames sampled mid-zoom: ${JSON.stringify(zoomed.map(frame => frame.zoom))}`);
  assert.deepEqual(zoomed.filter(frame => frame.gap >= 1), [], 'the ring stays centred on the tag through the zoom');
  await expect.poll(() => covered(page)).toEqual([]);
  await expect(status).toHaveText('Graph Transformer：6 条关系，7 条证据');

  /* A search narrows the tag's relations with the focus kept: the ruler reads the new counts, the status is not spoken again. */
  const search = page.getByRole('searchbox', { name: '搜索关系' });
  await search.fill('MAE');
  await expect.poll(() => readings(page)).toEqual({ relations: '2', evidence: '3' });
  assert.deepEqual(await focusedTags(page), ['Graph Transformer']);
  await expect(status).toHaveText('Graph Transformer：6 条关系，7 条证据');
  await search.fill('');
  await expect.poll(() => readings(page)).toEqual({ relations: '6', evidence: '7' });
  await expect(status).toHaveText('Graph Transformer：6 条关系，7 条证据');

  /* A tap lands on the graph through the loupe; the accent and the readings move to the tapped tag alone. */
  const mae = await page.locator('[data-graph]').evaluate(container => {
    const cy = container._cyreg.cy, stage = container.getBoundingClientRect(), at = cy.nodes().filter(node => node.data('label') === 'MAE').renderedPosition();
    return { x: stage.left + at.x, y: stage.top + at.y };
  });
  await page.mouse.click(mae.x, mae.y);
  assert.deepEqual(await focusedTags(page), ['MAE']);
  await expect(status).toHaveText('MAE：3 条关系，4 条证据');
  await expect.poll(() => loupeGap(page)).toBeLessThan(1);
  assert.equal(await page.evaluate(({ x, y }) => Boolean(document.elementFromPoint(x, y)?.closest('.ontology-canvas')), mae), true,
    'the loupe takes no pointer events');
  await expect(page.locator('.ontology-loupe')).toHaveCount(1);

  await graph.focus();
  await graph.press('Escape');
  assert.deepEqual(await focusedTags(page), []);
  await expect(status).toHaveText('');
  await expect(page.locator('.ontology-loupe')).not.toHaveAttribute('data-shown');
});

test('under reduced motion the loupe lands on each newly focused tag at once, and leaves with the focus', async t => {
  const { page } = await open(t, { host: restated() });
  await page.emulateMedia({ reducedMotion: 'reduce' });
  await page.getByRole('tab', { name: '关系图' }).click();
  for (const label of ['Graph Transformer', 'MAE']) {
    await focusTag(page, label);
    await expect(page.locator('.ontology-loupe')).toHaveAttribute('data-shown', '');
    await expect.poll(() => loupeGap(page), { message: label }).toBeLessThan(1);
  }
  await page.locator('section.ontology-graph').press('Escape');
  await expect(page.locator('.ontology-loupe')).not.toHaveAttribute('data-shown');
});

test('the readings stay inside the top and bottom of the graph when the focused tag nears either edge', async t => {
  const { page } = await open(t, { host: restated() });
  await page.getByRole('tab', { name: '关系图' }).click();
  await focusTag(page, 'Graph Transformer');
  for (const edge of ['top', 'bottom']) {
    await page.locator('[data-graph]').evaluate((container, edge) => {
      const cy = container._cyreg.cy, at = cy.nodes('.focused').renderedPosition();
      cy.panBy({ x: container.clientWidth / 2 - at.x, y: (edge === 'top' ? 8 : container.clientHeight - 8) - at.y });
    }, edge);
    await expect.poll(() => loupeGap(page)).toBeLessThan(1);
    const place = () => page.locator('[data-graph]').evaluate(container => {
      const stage = container.getBoundingClientRect(), ruler = document.querySelector('.ontology-loupe-ruler').getBoundingClientRect();
      return ruler.top >= stage.top && ruler.bottom <= stage.bottom;
    });
    await expect.poll(place, { message: `${edge}: every reading shows` }).toBe(true);
  }
});

/*
 * A name wraps at whitespace within the tag's 150 px text measure, so a long name makes a tall tag; a name with no
 * whitespace (a hyphenated term, CJK) does not wrap, so its tag runs wider than the measure.
 */
for (const row of [
  { name: 'a long name wrapped into four lines', label: 'Equivariant Graph Transformers Rotary Positional Attention Virtual Global Nodes', least: { width: 160, height: 70 }, shot: 'loupe-zoom-3-wrapped.png' },
  { name: 'a name with no break, wider than the text measure', label: 'Equivariant-Graph-Transformer-with-Rotary-Attention', least: { width: 192, height: 30 }, shot: 'loupe-zoom-3-unbroken.png' },
]) test(`at the largest zoom the loupe rings ${row.name} clear of its outline, under its own glass, its readings inside the graph`, async t => {
  const { page, shot } = await open(t, { host: ontologyHost({ names: { 'Graph Transformer': row.label } }) });
  await page.getByRole('tab', { name: '关系图' }).click();
  await focusTag(page, row.label);
  const size = await page.locator('[data-graph]').evaluate(container => {
    const cy = container._cyreg.cy, node = cy.nodes('.focused');
    cy.zoom(cy.maxZoom());
    cy.center(node);
    return { zoom: cy.zoom(), width: node.outerWidth(), height: node.outerHeight() };
  });
  assert.ok(size.zoom === 3 && size.width >= row.least.width && size.height >= row.least.height, JSON.stringify(size));
  await expect.poll(() => loupeGap(page)).toBeLessThan(1);
  /* The tag's focus outline, sampled round its corners, lies inside the ring's inner edge everywhere. */
  const fit = () => page.locator('[data-graph]').evaluate(container => {
    const cy = container._cyreg.cy, node = cy.nodes('.focused'), zoom = cy.zoom(), stage = container.getBoundingClientRect();
    const ringElement = document.querySelector('.ontology-loupe-ring'), ring = ringElement.getBoundingClientRect();
    const inner = { x: ring.left + ring.width / 2, y: ring.top + ring.height / 2, hw: ring.width / 2 - 1.5, hh: ring.height / 2 - 1.5,
      r: parseFloat(getComputedStyle(ringElement).borderTopLeftRadius) - 1.5 };
    const reach = parseFloat(node.style('outline-width')) + parseFloat(node.style('outline-offset'));
    const at = node.renderedPosition(), r = (parseFloat(node.style('corner-radius')) + reach) * zoom;
    const hw = (node.outerWidth() / 2 + reach) * zoom, hh = (node.outerHeight() / 2 + reach) * zoom;
    const outside = [];
    for (const [sx, sy] of [[1, 1], [-1, 1], [-1, -1], [1, -1]]) for (let step = 0; step <= 16; step += 1) {
      const angle = Math.PI / 2 * step / 16;
      const x = stage.left + at.x + sx * (hw - r + r * Math.cos(angle)) - inner.x, y = stage.top + at.y + sy * (hh - r + r * Math.sin(angle)) - inner.y;
      const qx = Math.abs(x) - inner.hw + inner.r, qy = Math.abs(y) - inner.hh + inner.r;
      const d = Math.hypot(Math.max(qx, 0), Math.max(qy, 0)) + Math.min(Math.max(qx, qy), 0) - inner.r;
      if (d > 0) outside.push({ x: Math.round(x), y: Math.round(y), by: d.toFixed(1) });
    }
    const glass = document.querySelector('.ontology-loupe-glass canvas');
    const pane = glass && !glass.hidden ? glass.getBoundingClientRect() : null;
    return { outside, ring: { width: Math.round(ring.width), height: Math.round(ring.height) },
      glassHoldsRing: Boolean(pane) && pane.left <= ring.left && pane.right >= ring.right && pane.top <= ring.top && pane.bottom >= ring.bottom };
  });
  /* The ring grows to the tag on a spring; it is measured once its box has held still for ten frames. */
  await page.evaluate(() => new Promise(done => {
    let last = '', same = 0;
    const step = () => {
      const box = JSON.stringify(document.querySelector('.ontology-loupe-ring').getBoundingClientRect());
      same = box === last ? same + 1 : 0;
      last = box;
      if (same >= 10) done(); else requestAnimationFrame(step);
    };
    step();
  }));
  const result = await fit();
  assert.deepEqual(result.outside, [], `the ring crosses the tag: ${JSON.stringify(result)}`);
  assert.ok(result.glassHoldsRing, `the loupe's glass covers its whole ring: ${JSON.stringify(result)}`);
  const place = await page.locator('[data-graph]').evaluate(container => {
    const stage = container.getBoundingClientRect(), ruler = document.querySelector('.ontology-loupe-ruler').getBoundingClientRect();
    return { stage: [stage.left, stage.right], ruler: [ruler.left, ruler.right],
      inside: ruler.left >= stage.left && ruler.right <= stage.right && ruler.top >= stage.top && ruler.bottom <= stage.bottom };
  });
  assert.ok(place.inside, `every reading shows: ${JSON.stringify(place)}`);
  await shot(row.shot);
  await expect(page.locator('.ontology-view-controls')).toHaveAttribute('data-optics', 'glass');
});

test('without WebGL2, and after a lost context, the loupe still rings the focused tag and shows its readings, unrefracted', async t => {
  const { page } = await open(t, { host: restated(), init: noWebGL2 });
  await page.getByRole('tab', { name: '关系图' }).click();
  await focusTag(page, 'Graph Transformer');
  await expect(page.locator('.ontology-loupe-glass canvas')).toHaveCount(0);
  await expect(page.locator('.ontology-loupe-ring')).toBeVisible();
  assert.deepEqual(await readings(page), { relations: '6', evidence: '7' });
  await expect.poll(() => loupeGap(page)).toBeLessThan(1);
  await expect(page.locator('section.ontology-graph').getByRole('status')).toHaveText('Graph Transformer：6 条关系，7 条证据');
});

test('a lost WebGL2 context drops the loupe glass but keeps the ring and the readings on the focused tag', async t => {
  const { page } = await open(t, { host: restated() });
  await page.getByRole('tab', { name: '关系图' }).click();
  await focusTag(page, 'MAE');
  await expect(page.locator('.ontology-loupe-glass canvas')).toHaveCount(1);
  await page.locator('.ontology-loupe-glass canvas').evaluate(canvas => canvas.getContext('webgl2').getExtension('WEBGL_lose_context').loseContext());
  await expect(page.locator('.ontology-loupe-glass canvas')).toHaveCount(0);
  await expect(page.locator('.ontology-view-controls')).not.toHaveAttribute('data-optics');
  await expect(page.locator('.ontology-loupe-ring')).toBeVisible();
  assert.deepEqual(await readings(page), { relations: '3', evidence: '4' });
  await focusTag(page, 'Graph Transformer');
  await expect.poll(() => loupeGap(page)).toBeLessThan(1);
});

/** The window gaining or losing focus, as the browser reports it to `document.hasFocus()` and the window's events. */
const windowFocus = (page, focused) => page.evaluate(focused => {
  Object.defineProperty(document, 'hasFocus', { configurable: true, value: () => focused });
  window.dispatchEvent(new Event(focused ? 'focus' : 'blur'));
}, focused);
/** Every graph ring's dash offset, by identity. */
const rings = page => page.locator('[data-graph]').evaluate(container => {
  const cy = container._cyreg.cy, read = identity => cy.nodes(`[identity='${identity}']`).map(node => node.style('border-dash-offset'));
  return { candidate: read('candidate'), unaligned: read('unaligned') };
});

test('same-name candidate rings flow slowly while the loop may run, wait in an unfocused window, and hold still under reduced motion', async t => {
  const { page } = await open(t, { clock: true });
  await page.getByRole('tab', { name: '关系图' }).click();
  await page.clock.runFor(400);
  const first = await rings(page);
  assert.ok(first.candidate.length >= 1 && first.unaligned.length >= 1, JSON.stringify(first));
  await page.clock.runFor(800);
  const later = await rings(page);
  assert.notDeepEqual(later.candidate, first.candidate, 'candidate dashes flow');
  assert.ok(later.unaligned.every(offset => Number(offset) === 0), 'unaligned dots stay still: ' + JSON.stringify(later));

  await windowFocus(page, false);
  await page.clock.runFor(100);
  const held = await rings(page);
  await page.clock.runFor(3000);
  assert.deepEqual(await rings(page), held, 'no flow in an unfocused window');
  await windowFocus(page, true);
  await page.clock.runFor(800);
  assert.notDeepEqual((await rings(page)).candidate, held.candidate, 'the flow resumes on focus');

  await page.emulateMedia({ reducedMotion: 'reduce' });
  await page.clock.runFor(100);
  const still = await rings(page);
  assert.ok(still.candidate.every(offset => Number(offset) === 0), JSON.stringify(still));
  await page.clock.runFor(3000);
  assert.deepEqual(await rings(page), still);
});

test('a candidate ring flowing beneath the zoom glass flows in its refraction too', async t => {
  const { page } = await open(t, { clock: true });
  await page.getByRole('tab', { name: '关系图' }).click();
  await page.clock.runFor(400);
  await expect(page.locator('.ontology-view-controls')).toHaveAttribute('data-optics', 'glass');
  await page.locator('[data-graph]').evaluate(container => {
    const cy = container._cyreg.cy, stage = container.getBoundingClientRect(), glass = document.querySelector('.ontology-lens').getBoundingClientRect();
    const at = cy.nodes("[identity='candidate']").first().renderedPosition();
    cy.panBy({ x: glass.left + glass.width / 2 - stage.left - at.x, y: glass.top + glass.height / 2 - stage.top - at.y });
  });
  await page.clock.runFor(400);
  /* A band inside the glass, clear of its rounded ends and its edge, where every pixel is the refracted capture. */
  const box = await page.locator('.ontology-lens').boundingBox();
  const clip = { x: box.x + 5, y: box.y + box.height / 2 - 20, width: box.width - 10, height: 40 };
  const first = await page.screenshot({ clip });
  await page.clock.runFor(800);
  assert.ok(!first.equals(await page.screenshot({ clip })), 'the glass shows the dashes where they are now');
});

/** Counts the glass's scene uploads and its draws. */
const countGlass = `{ window.__glass = { uploads: 0, draws: 0 };
  const gl = WebGL2RenderingContext.prototype, upload = gl.texImage2D, draw = gl.drawArrays;
  gl.texImage2D = function (...args) { window.__glass.uploads += 1; return upload.apply(this, args); };
  gl.drawArrays = function (...args) { window.__glass.draws += 1; return draw.apply(this, args); }; }`;

/* The idle loop only moves the light, a uniform: it redraws the glass on every frame and re-captures nothing beneath it. */
for (const row of [
  { name: 'Schema, under the zoom glass alone', sheets: 1, show: async page => page.getByRole('tab', { name: '本体结构' }).click() },
  { name: 'the Graph, with the loupe on a focused tag and no ring flowing', sheets: 2, show: async page => {
    await page.getByRole('tab', { name: '关系图' }).click();
    await page.getByRole('searchbox', { name: '搜索关系' }).fill('MAE');
    await focusTag(page, 'Graph Transformer');
    await expect(page.locator('.ontology-loupe')).toHaveAttribute('data-shown', '');
  } },
]) test(`in ${row.name}, the idle loop redraws the glass without uploading the graph again`, async t => {
  const { page } = await open(t, { clock: true, init: countGlass });
  await row.show(page);
  await page.clock.runFor(7000);
  await expect(page.locator('.ontology-view-controls')).toHaveAttribute('data-motion', 'loop');
  const before = await page.evaluate(() => ({ ...window.__glass }));
  await page.clock.runFor(2000);
  const after = await page.evaluate(() => ({ ...window.__glass }));
  assert.ok(after.draws - before.draws >= row.sheets * 100, `the glass is drawn each frame: ${JSON.stringify({ before, after })}`);
  assert.equal(after.uploads - before.uploads, 0, 'and nothing is uploaded');
});

async function openFromGraph(page, relation, name) {
  await page.getByRole('tab', { name: '关系图' }).click();
  await page.getByRole('complementary', { name: '关系' }).getByRole('button', { name: relation }).click();
  await page.getByRole('complementary', { name: '原文证据' }).getByRole('button', { name: '聚焦 ' + name }).click();
  await page.getByRole('complementary', { name: '相邻实体' }).getByRole('button', { name: '打开对象页' }).click();
}
const outline = page => page.locator('.ontology-compare-source .ontology-identity-outline rect').evaluate(rect => {
  const style = getComputedStyle(rect);
  return { animation: style.animationName, state: style.animationPlayState, offset: style.strokeDashoffset, dashes: style.strokeDasharray, cap: style.strokeLinecap };
});

test('the compare card flows like its graph node, pauses with the loop, and an unaligned name keeps still dots', async t => {
  const { page } = await open(t);
  await openFromGraph(page, /Message Passing Neural Network\s*使用 Measurements/, 'Measurements');
  const source = page.getByRole('article', { name: 'Measurements' });
  await expect(source).toHaveAttribute('data-identity', 'candidate');
  const flowing = await outline(page);
  assert.deepEqual({ animation: flowing.animation, state: flowing.state, dashes: flowing.dashes }, { animation: 'ontology-identity-flow', state: 'running', dashes: '6px, 3.5px' });
  await expect.poll(async () => (await outline(page)).offset).not.toBe(flowing.offset);
  await windowFocus(page, false);
  await expect.poll(async () => (await outline(page)).state).toBe('paused');
  await windowFocus(page, true);
  await expect.poll(async () => (await outline(page)).state).toBe('running');
  await page.getByRole('button', { name: '另建对象' }).click();
  await expect(page.getByRole('dialog', { name: '对齐身份' })).toBeVisible();
  assert.equal((await outline(page)).state, 'paused', 'an open dialog holds the flow');
  await page.getByRole('dialog', { name: '对齐身份' }).press('Escape');
  await page.emulateMedia({ reducedMotion: 'reduce' });
  assert.equal((await outline(page)).animation, 'none');

  await page.emulateMedia({ reducedMotion: 'no-preference' });
  await page.getByRole('tab', { name: '关系图' }).click();
  await focusTag(page, 'MAE');
  await page.locator('section.ontology-graph').press('Enter');
  await expect(page.getByRole('article', { name: 'MAE' })).toHaveAttribute('data-identity', 'unaligned');
  const dots = await outline(page);
  assert.deepEqual({ animation: dots.animation, cap: dots.cap, dashes: dots.dashes }, { animation: 'none', cap: 'round', dashes: '0.01px, 4.5px' });
});

/** Records every step the compare card's ring takes, and how many candidate cards stand beside it, from the moment it starts settling. */
const watchSettle = page => page.locator('.ontology-compare-source .ontology-identity-outline rect').evaluate(rect => {
  window.__settle = [];
  new MutationObserver(() => window.__settle.push({
    dashes: rect.style.strokeDasharray, solid: rect.style.getPropertyValue('--identity-solid'),
    candidates: document.querySelectorAll('.ontology-candidate').length, settling: rect.closest('[data-settling]') !== null,
  })).observe(rect, { attributes: true, attributeFilter: ['style'] });
});
/** Records `node`'s ring on every frame once a graph is mounted, for `frames` frames. */
const watchNode = (page, id, frames) => page.evaluate(({ id, frames }) => {
  window.__node = [];
  const step = () => {
    const node = document.querySelector('[data-graph]')?._cyreg?.cy.getElementById(id);
    if (node?.length) window.__node.push({ style: node.style('border-style'), pattern: String(node.style('border-dash-pattern')), color: node.style('border-color') });
    if (window.__node.length < frames) requestAnimationFrame(step);
  };
  requestAnimationFrame(step);
}, { id, frames });
async function merge(page) {
  const review = page.getByRole('region', { name: '身份对齐' });
  await review.getByRole('radiogroup', { name: /同类型的已有对象/ }).getByRole('radio').first().click();
  await review.getByRole('button', { name: '合并到所选对象' }).click();
  const dialog = page.getByRole('dialog', { name: '对齐身份' });
  await dialog.getByRole('textbox', { name: '理由' }).fill('三处引用都指向同一数据集');
  await dialog.getByRole('button', { name: '确认' }).click();
  await expect(dialog).toHaveCount(0);
}
const gapOf = pattern => Number(String(pattern).split(/[ ,]+/).filter(Boolean)[1]?.replace('px', '') ?? NaN);

test('a verified merge closes the compare ring and then the graph node into solid on one spring, the two objects kept apart', async t => {
  const { page } = await open(t);
  await openFromGraph(page, /Message Passing Neural Network\s*使用 Measurements/, 'Measurements');
  await watchSettle(page);
  await merge(page);
  const pane = page.getByRole('region', { name: '对象页' });
  await expect(pane.locator('.pero-inspector-status')).toHaveText(/已核实身份/);
  const steps = await page.evaluate(() => window.__settle);
  assert.ok(steps.length > 5, `the ring settles over frames: ${steps.length}`);
  assert.ok(steps.every(step => step.settling && step.candidates === 2), 'the source card and both candidate cards stay distinct while it settles');
  const gaps = steps.filter(step => step.dashes).map(step => gapOf(step.dashes));
  assert.ok(gaps[0] > 1 && gaps.at(-1) < 0.01, JSON.stringify(gaps));
  assert.ok(gaps.every((gap, index) => index === 0 || gap <= gaps[index - 1] + 0.05), 'the gaps close once, without reopening');
  assert.equal(steps.at(-1).solid, '100%');

  await watchNode(page, 'object:' + MEASUREMENTS, 150);
  await page.getByRole('tab', { name: '关系图' }).click();
  await expect.poll(() => page.evaluate(() => window.__node.length), { timeout: 10_000 }).toBe(150);
  const frames = await page.evaluate(() => window.__node);
  const dashed = frames.filter(frame => frame.style === 'dashed');
  assert.ok(dashed.length > 5, JSON.stringify(frames.slice(0, 8)));
  assert.ok(gapOf(dashed[0].pattern) > 1, dashed[0].pattern);
  assert.notEqual(dashed[0].color, frames.at(-1).color, 'the ring turns from amber to the verified ink');
  assert.equal(frames.at(-1).style, 'solid');
  await page.getByRole('tab', { name: '对象' }).click();
  await page.getByRole('tab', { name: '关系图' }).click();
  await expect.poll(() => page.locator('[data-graph]').evaluate((container, id) => container._cyreg.cy.getElementById(id).style('border-style'), 'object:' + MEASUREMENTS))
    .toBe('solid');
});

test('under reduced motion a verified merge lands solid at once, on the card and on the graph', async t => {
  const { page } = await open(t);
  await page.emulateMedia({ reducedMotion: 'reduce' });
  await openFromGraph(page, /Message Passing Neural Network\s*使用 Measurements/, 'Measurements');
  await watchSettle(page);
  await merge(page);
  await expect(page.getByRole('region', { name: '对象页' }).locator('.pero-inspector-status')).toHaveText(/已核实身份/);
  const steps = await page.evaluate(() => window.__settle);
  assert.ok(steps.length <= 2 && steps.every(step => gapOf(step.dashes) === 0), JSON.stringify(steps));
  await watchNode(page, 'object:' + MEASUREMENTS, 30);
  await page.getByRole('tab', { name: '关系图' }).click();
  await expect.poll(() => page.evaluate(() => window.__node.length)).toBe(30);
  assert.ok((await page.evaluate(() => window.__node)).every(frame => frame.style === 'solid'));
});

/** Records the label of every object page whose JSON the App has read, as the App reads it. */
const recordPageLoads = `{ const fetch = window.fetch; window.__pages = [];
  window.fetch = async (input, init) => {
    const response = await fetch(input, init), json = response.json.bind(response);
    if (JSON.parse(init?.body ?? '{}').operation === 'object') response.json = async () => { const page = await json(); window.__pages.push(page.label); return page; };
    return response;
  }; }`;

test('a compare card kept for the next unresolved page drops the settle\'s ring and draws that page\'s own', async t => {
  const { page } = await open(t, { clock: true, init: recordPageLoads });
  await openFromGraph(page, /Message Passing Neural Network\s*使用 Measurements/, 'Measurements');
  await pauseClock(page);
  await merge(page);
  const card = page.locator('.ontology-compare-source');
  await expect(card).toHaveAttribute('data-settling', '');
  await card.evaluate(node => { window.__card = node; });
  /* The neighbour's page loads while the merged page is still held settling, so the same card shows it next. */
  await page.getByRole('complementary', { name: '项目对象' }).getByRole('button', { name: /Message Passing Neural Network/ }).click();
  await expect.poll(() => page.evaluate(() => window.__pages.includes('Message Passing Neural Network'))).toBe(true);
  await expect(card).toHaveAttribute('data-settling', '');
  await page.clock.runFor(3000);
  const next = page.getByRole('article', { name: 'Message Passing Neural Network' });
  await expect(next).toHaveAttribute('data-identity', 'unaligned');
  assert.equal(await next.evaluate(node => node === window.__card), true, 'the card was kept, not mounted afresh');
  await expect(next).not.toHaveAttribute('data-settling');
  const ring = await outline(page);
  assert.deepEqual({ dashes: ring.dashes, cap: ring.cap }, { dashes: '0.01px, 4.5px', cap: 'round' });
  assert.equal(await next.locator('rect').evaluate(rect => rect.style.cssText), '', 'no settle style is left on the ring');
});

test('turning reduced motion on mid-settle closes the compare ring at its next frame and moves on', async t => {
  const { page } = await open(t, { clock: true });
  await openFromGraph(page, /Message Passing Neural Network\s*使用 Measurements/, 'Measurements');
  await pauseClock(page);
  await watchSettle(page);
  await merge(page);
  await expect(page.locator('.ontology-compare-source')).toHaveAttribute('data-settling', '');
  await page.clock.runFor(48);
  const mid = (await page.evaluate(() => window.__settle)).at(-1);
  assert.ok(gapOf(mid.dashes) > 0.5, `the ring is still closing: ${JSON.stringify(mid)}`);
  await page.emulateMedia({ reducedMotion: 'reduce' });
  await page.clock.runFor(20);
  const landed = (await page.evaluate(() => window.__settle)).at(-1);
  assert.deepEqual({ gap: gapOf(landed.dashes), solid: landed.solid }, { gap: 0, solid: '100%' });
  await expect(page.getByRole('region', { name: '对象页' }).locator('.pero-inspector-status')).toHaveText(/已核实身份/);
});

/** The focused tag's drawn box in viewport pixels, without its focus outline, once its style transitions have run out. */
const focusedBox = page => page.locator('[data-graph]').evaluate(container => new Promise(done => {
  const cy = container._cyreg.cy, measure = () => {
    const stage = container.getBoundingClientRect();
    const box = cy.nodes('.focused').renderedBoundingBox({ includeLabels: false, includeOverlays: false, includeOutlines: false });
    return JSON.stringify({ x: stage.left + box.x1, y: stage.top + box.y1, width: box.w, height: box.h });
  };
  let last = '', same = 0;
  const step = () => {
    const now = measure();
    same = now === last ? same + 1 : 0;
    last = now;
    if (same >= 10) done(JSON.parse(now)); else requestAnimationFrame(step);
  };
  step();
}));
const textBox = heading => heading.evaluate(title => {
  const range = document.createRange();
  range.selectNodeContents(title);
  const box = range.getBoundingClientRect();
  return { x: box.left, y: box.top, width: box.width, height: box.height, font: parseFloat(getComputedStyle(title).fontSize) };
});
/** Records the ghost on every frame until it has been gone for five frames (or never came within 90). */
const watchGhost = page => page.evaluate(() => {
  window.__ghost = [];
  window.__ghostDone = false;
  let frames = 0, quiet = 0;
  const step = () => {
    frames += 1;
    const ghost = document.querySelector('.ontology-shared'), title = document.querySelector('#ontology-object .pero-inspector-title');
    if (ghost) {
      quiet = 0;
      const box = ghost.getBoundingClientRect();
      window.__ghost.push({ x: box.left, y: box.top, width: box.width, height: box.height, font: parseFloat(ghost.style.fontSize),
        opacity: Number(ghost.style.opacity), landing: ghost.dataset.landing, direction: ghost.dataset.direction,
        titleHidden: title ? getComputedStyle(title).opacity === '0' : null });
    } else if (window.__ghost.length) quiet += 1;
    if (window.__ghost.length ? quiet < 5 : frames < 90) requestAnimationFrame(step);
    else window.__ghostDone = true;
  };
  requestAnimationFrame(step);
});
async function ghostFrames(page) {
  await expect.poll(() => page.evaluate(() => window.__ghostDone), { timeout: 10_000 }).toBe(true);
  return page.evaluate(() => window.__ghost);
}
function near(actual, expected, tolerance, message) {
  for (const side of ['x', 'y', 'width', 'height']) assert.ok(Math.abs(actual[side] - expected[side]) <= tolerance, `${message}: ${side} ${JSON.stringify({ actual, expected })}`);
}
const heading = (page, name) => page.getByRole('region', { name: '对象页' }).getByRole('heading', { level: 2, name });
/** Moves the keyboard focus through the tags until the tag with `id` holds it. */
async function focusId(page, id) {
  const graph = page.locator('section.ontology-graph');
  await graph.focus();
  const current = () => page.locator('[data-graph]').evaluate(container => container._cyreg.cy.nodes('.focused').map(node => node.id())[0]);
  for (let step = 0; step < 20 && await current() !== id; step += 1) await graph.press('ArrowRight');
  assert.equal(await current(), id);
}

test('opening a tag grows it into the page title, and Back collapses the title into the tag, the focus following each way', async t => {
  const { page, shot } = await open(t);
  await page.getByRole('tab', { name: '关系图' }).click();
  await focusTag(page, 'Graph Transformer');
  const tag = await focusedBox(page);
  await watchGhost(page);
  await page.locator('section.ontology-graph').press('Enter');
  const title = heading(page, 'Graph Transformer');
  await expect(title).toBeFocused();
  const opening = await ghostFrames(page);
  assert.ok(opening.length > 5 && opening.every(frame => frame.direction === 'open' && frame.landing !== 'fade'), JSON.stringify(opening.slice(0, 3)));
  near(opening[0], tag, 2, 'it starts as the tag');
  const place = await textBox(title);
  near(opening.at(-1), place, 2, 'and lands on the title');
  assert.ok(Math.abs(opening.at(-1).font - place.font) < 0.2 && opening[0].font < place.font, 'its type grows to the heading size');
  assert.ok(opening.some(frame => frame.landing === 'fly' && frame.titleHidden), 'the title waits under the ghost');
  await expect(title).toHaveCSS('opacity', '1');
  await expect(page.locator('.ontology-shared')).toHaveCount(0);

  await watchGhost(page);
  await page.getByRole('button', { name: '返回关系图' }).click();
  await expect(page.locator('section.ontology-graph')).toBeFocused();
  assert.deepEqual(await focusedTags(page), ['Graph Transformer']);
  const closing = await ghostFrames(page);
  assert.ok(closing.length > 5 && closing.every(frame => frame.direction === 'back' && frame.landing !== 'fade'));
  near(closing[0], place, 2, 'it leaves from the title');
  near(closing.at(-1), await focusedBox(page), 2, 'and lands on the tag where the graph draws it now');
  await expect(page.locator('.ontology-shared')).toHaveCount(0);
  await shot('shared-back-zh.png');
});

/* The flight finds the page by the object it shows, not by its name: a tag and its title can read differently. */
for (const row of [
  { name: 'a same-name candidate tag', id: 'label:' + JSON.stringify(['dataset', 'Measurements']), tag: 'Measurements（同名）', title: 'Measurements' },
  { name: 'an object whose page carries another name', id: 'object:' + QM9, tag: 'QM9', title: 'QM9（13.4 万分子）', titles: { [QM9]: 'QM9（13.4 万分子）' } },
]) test(`${row.name} still grows into its page title, though the two read differently`, async t => {
  const { page } = await open(t, { host: ontologyHost({ titles: row.titles }) });
  await page.getByRole('tab', { name: '关系图' }).click();
  await focusId(page, row.id);
  assert.deepEqual(await focusedTags(page), [row.tag]);
  const tag = await focusedBox(page);
  await watchGhost(page);
  await page.locator('section.ontology-graph').press('Enter');
  const title = heading(page, row.title);
  await expect(title).toBeFocused();
  const opening = await ghostFrames(page);
  assert.ok(opening.length > 5 && opening.every(frame => frame.direction === 'open' && frame.landing !== 'fade'), JSON.stringify(opening.map(frame => frame.landing)));
  assert.ok(opening.some(frame => frame.landing === 'fly' && frame.titleHidden), 'the title waits under the ghost');
  near(opening[0], tag, 2, 'it starts as the tag');
  near(opening.at(-1), await textBox(title), 2, 'and lands on the title');
  await expect(title).toHaveCSS('opacity', '1');
});

test('a Back during the open turns the ghost around, and opening another tag during the Back settles on the new page', async t => {
  const { page } = await open(t);
  await page.getByRole('tab', { name: '关系图' }).click();
  await focusTag(page, 'Graph Transformer');
  await watchGhost(page);
  const graphTab = page.getByRole('tab', { name: '关系图' });
  await page.locator('section.ontology-graph').press('Enter');
  await graphTab.click();
  const turned = await ghostFrames(page);
  const turn = turned.findIndex(frame => frame.direction === 'back');
  assert.ok(turn > 0, JSON.stringify(turned.map(frame => frame.direction)));
  near(turned[turn], turned[turn - 1], 30, 'the turnaround starts where the ghost was');
  await expect(page.locator('.ontology-shared')).toHaveCount(0);
  await expect(graphTab).toBeFocused();
  await expect(graphTab).toHaveAttribute('aria-selected', 'true');

  await page.locator('section.ontology-graph').press('Enter');
  await expect(heading(page, 'Graph Transformer')).toBeFocused();
  await expect(page.locator('.ontology-shared')).toHaveCount(0);
  await watchGhost(page);
  await page.getByRole('button', { name: '返回关系图' }).click();
  const graph = page.locator('section.ontology-graph');
  await expect(graph).toBeFocused();
  await graph.press('ArrowRight');
  const next = (await focusedTags(page))[0];
  await graph.press('Enter');
  await ghostFrames(page);
  await expect(page.locator('.ontology-shared')).toHaveCount(0);
  const title = page.getByRole('region', { name: '对象页' }).getByRole('heading', { level: 2 });
  await expect(title).toBeFocused();
  await expect(title).toHaveCSS('opacity', '1');
  assert.ok(next && (await title.textContent()).startsWith(next.split(/\s[（(]/)[0]), `${next} → ${await title.textContent()}`);
});

test('under reduced motion the page and the graph swap at once, with no ghost, and the focus still follows', async t => {
  const { page } = await open(t);
  await page.emulateMedia({ reducedMotion: 'reduce' });
  await page.getByRole('tab', { name: '关系图' }).click();
  await focusTag(page, 'Graph Transformer');
  await watchGhost(page);
  await page.locator('section.ontology-graph').press('Enter');
  await expect(heading(page, 'Graph Transformer')).toBeFocused();
  assert.deepEqual(await ghostFrames(page), []);
  await watchGhost(page);
  await page.getByRole('button', { name: '返回关系图' }).click();
  await expect(page.locator('section.ontology-graph')).toBeFocused();
  assert.deepEqual(await ghostFrames(page), []);
});

/** Stops the page's clock where it is: frames and timers then run only on `runFor`; fetches and React still settle. */
const pauseClock = async page => page.clock.pauseAt(await page.evaluate(() => Date.now()) + 50);
const ghost = page => page.evaluate(() => {
  const ghost = document.querySelector('.ontology-shared'), title = document.querySelector('#ontology-object .pero-inspector-title');
  return { landing: ghost?.dataset.landing ?? null, titleOpacity: title ? getComputedStyle(title).opacity : null };
});

test('turning reduced motion on mid-flight ends the flight at its next frame and shows the title', async t => {
  const { page } = await open(t, { clock: true });
  await page.getByRole('tab', { name: '关系图' }).click();
  await focusTag(page, 'Graph Transformer');
  await pauseClock(page);
  await page.locator('section.ontology-graph').press('Enter');
  await expect(heading(page, 'Graph Transformer')).toBeVisible();
  await page.clock.runFor(48);
  assert.deepEqual(await ghost(page), { landing: 'fly', titleOpacity: '0' }, 'the ghost is in the air over the hidden title');
  await page.emulateMedia({ reducedMotion: 'reduce' });
  await page.clock.runFor(20);
  assert.equal((await ghost(page)).landing, null, 'the ghost is gone');
  await expect(heading(page, 'Graph Transformer')).toHaveCSS('opacity', '1');
});

test('Back fades the ghost where the title was when its tag is gone, or panned out of view mid-flight', async t => {
  const { page } = await open(t);
  await page.getByRole('tab', { name: '关系图' }).click();
  await focusId(page, 'object:' + QM9);
  await page.locator('section.ontology-graph').press('Enter');
  await expect(heading(page, 'QM9')).toBeFocused();
  await expect(page.locator('.ontology-shared')).toHaveCount(0);
  await page.locator('.ontology-dossier-row').filter({hasText: 'QM9'}).locator('summary').click();
  await page.getByRole('button', { name: /^解除宾语对齐：/ }).click();
  const dialog = page.getByRole('dialog', { name: '解除与此对象的对齐' });
  await dialog.getByRole('textbox', { name: '理由' }).fill('这里的 QM9 指另一份数据');
  await dialog.getByRole('button', { name: '确认' }).click();
  await expect(dialog).toHaveCount(0);
  const place = await textBox(heading(page, 'QM9'));
  await watchGhost(page);
  await page.getByRole('button', { name: '返回关系图' }).click();
  const gone = await ghostFrames(page);
  assert.ok(gone.length > 3 && gone.every(frame => frame.landing !== 'fly'), JSON.stringify(gone.map(frame => frame.landing)));
  assert.ok(gone.some(frame => frame.landing === 'fade') && gone.at(-1).opacity < 0.2);
  near(gone.at(-1), place, 1, 'it dissolves in place');
  await expect(page.locator('section.ontology-graph')).toBeFocused();
  assert.deepEqual(await focusedTags(page), []);

  await focusTag(page, 'Graph Transformer');
  await page.locator('section.ontology-graph').press('Enter');
  await expect(heading(page, 'Graph Transformer')).toBeFocused();
  await expect(page.locator('.ontology-shared')).toHaveCount(0);
  await watchGhost(page);
  /* The tag is panned away in the very frame the ghost is first seen flying to it, so the flight has its far end and cannot land first. */
  await page.evaluate(() => {
    window.__panned = null;
    let frames = 0;
    const step = () => {
      const ghost = document.querySelector('.ontology-shared');
      if (ghost?.dataset.direction === 'back' && ghost.dataset.landing === 'fly') {
        const box = ghost.getBoundingClientRect();
        document.querySelector('[data-graph]')._cyreg.cy.panBy({ x: 4000, y: 0 });
        window.__panned = { x: box.left, y: box.top, after: window.__ghost.length };
      } else if ((frames += 1) < 300) requestAnimationFrame(step);
    };
    requestAnimationFrame(step);
  });
  await page.getByRole('button', { name: '返回关系图' }).click();
  const panned = await ghostFrames(page), flying = await page.evaluate(() => window.__panned);
  assert.ok(flying, 'the ghost was in the air toward the tag: ' + JSON.stringify(panned.map(frame => frame.landing)));
  const later = panned.slice(flying.after), fade = later.findIndex(frame => frame.landing === 'fade');
  assert.ok(fade >= 0 && later.slice(fade).every(frame => frame.landing === 'fade'), JSON.stringify(later.map(frame => frame.landing)));
  assert.ok(Math.hypot(later[fade].x - flying.x, later[fade].y - flying.y) < 30, 'it fades from where it was flying: ' + JSON.stringify({ flying, fade: later[fade] }));
  assert.ok(later.at(-1).opacity < 0.2);
  await expect(page.locator('.ontology-shared')).toHaveCount(0);
});
