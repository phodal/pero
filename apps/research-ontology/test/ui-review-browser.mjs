/** Real Research Ontology + SDK DOM; the fake is only the `/host/project-ontology` seam and the parent's messages. */
import assert from 'node:assert/strict';
import { after, before, test } from 'node:test';
import { mkdir, mkdtemp, readFile, rm, writeFile } from 'node:fs/promises';
import { tmpdir } from 'node:os';
import { resolve } from 'node:path';
import { build } from 'esbuild';
import { chromium, expect } from '@playwright/test';
import { appSdkAliases } from '../../../scripts/build/app-sdk.mjs';
import { DATASET_ID, MEASUREMENTS, NOW, PROJECT_ID, ontologyHost, serveOntology } from './fixtures/ontology-host.mjs';

const root = resolve(import.meta.dirname, '../../..'), appRoot = resolve(root, 'apps/research-ontology');
const screenshots = process.env.PERO_ONTOLOGY_SCREENSHOTS ?? resolve(root, 'test-results/research-ontology');
let browser, directory, bundle, css, themes;

before(async () => {
  await mkdir(screenshots, { recursive: true });
  directory = await mkdtemp(resolve(tmpdir(), 'pero-research-ontology-'));
  await build({ entryPoints: [resolve(appRoot, 'ui-src/frame.tsx')], outfile: resolve(directory, 'app.js'),
    bundle: true, platform: 'browser', format: 'esm', jsx: 'automatic', alias: appSdkAliases(root),
    nodePaths: [resolve(appRoot, 'node_modules')], loader: { '.woff2': 'dataurl', '.woff': 'dataurl', '.ttf': 'dataurl', '.svg': 'dataurl' },
    plugins: [{ name: 'app-react-runtime', setup(builder) {
      builder.onResolve({ filter: /^(react|react-dom)(\/|$)/ }, args => args.resolveDir === appRoot ? undefined : builder.resolve(args.path, { kind: args.kind, resolveDir: appRoot }));
    } }] });
  [bundle, css] = await Promise.all(['app.js', 'app.css'].map(name => readFile(resolve(directory, name))));
  /* The Host context only says light or dark; any other SDK theme reaches an App through the SDK's own `applyTheme`. */
  themes = (await build({ stdin: { contents: "import { applyTheme } from '@pero/app-sdk/themes'; globalThis.peroThemes = { applyTheme };", resolveDir: appRoot },
    bundle: true, platform: 'browser', format: 'iife', alias: appSdkAliases(root), write: false })).outputFiles[0].text;
  browser = await chromium.launch({ ...(process.env.PERO_CHROMIUM_EXECUTABLE ? { executablePath: process.env.PERO_CHROMIUM_EXECUTABLE } : {}), headless: true });
});
after(async () => { await browser?.close(); if (directory) await rm(directory, { recursive: true, force: true }); });

/**
 * Opens the App as the Desktop does: an appearance context, then a Project (and optionally dataset) location.
 * `clock` installs Playwright's fake timers (frames included) instead of only fixing the date; `init` runs before the App.
 */
async function open(t, { location = 'project/' + PROJECT_ID, locale = 'zh-CN', dark = false, host = ontologyHost(), waitForData = true, clock = false, init, scale = 1, touch = false } = {}) {
  const errors = [], consoleErrors = [];
  const server = await serveOntology({ bundle, css, host });
  const context = await browser.newContext({ viewport: { width: 1280, height: 800 }, deviceScaleFactor: scale, locale, timezoneId: 'Asia/Shanghai', hasTouch: touch });
  const page = await context.newPage();
  page.on('pageerror', error => errors.push(error.message));
  page.on('console', message => { if (message.type() === 'error') consoleErrors.push(message.text()); });
  t.after(async () => { await context.close(); await server.close(); assert.deepEqual(errors, []); });
  if (clock) await page.clock.install({ time: NOW });
  else await page.clock.setFixedTime(NOW);
  await page.addInitScript({ content: themes });
  if (init) await page.addInitScript({ content: init });
  await page.goto(server.url);
  await expect(page.locator('.ontology-app')).toBeVisible();
  const post = message => page.evaluate(message => window.postMessage(message, '*'), message);
  const appearance = async (locale, dark) => {
    await post({ type: 'pero:app:context', context: { locale, dark, active: true } });
    await expect(page.locator('html')).toHaveAttribute('data-theme', dark ? 'pero-dark' : 'pero-light');
    await expect(page.locator('html')).toHaveAttribute('lang', locale);
  };
  await appearance(locale, dark);
  await post({ type: 'pero:app:location', location });
  if (waitForData) await expect(page.getByRole('tab', { name: locale === 'en' ? 'Graph' : '关系图' })).toBeVisible();
  /** An SDK theme id, or null to drop the html theme as `applyTheme(null)` does. */
  const theme = async id => { await page.evaluate(id => window.peroThemes.applyTheme(id), id); };
  /**
   * Cytoscape paints on animation frames, so a capture waits until every canvas has taken the current stage colour
   * (a theme change restyles it asynchronously) and its style transitions have finished, then two frames.
   */
  const shot = async (name, options = {}) => {
    await page.waitForFunction(() => [...document.querySelectorAll('[data-graph]')].every(node => {
      const cy = node._cyreg?.cy;
      if (!cy) throw new Error('No cytoscape instance on a mounted [data-graph]; the capture cannot wait for the canvas');
      const context = document.createElement('canvas').getContext('2d');
      const normal = value => { context.fillStyle = '#000000'; context.fillStyle = value; return context.fillStyle; };
      const stage = normal(getComputedStyle(node).getPropertyValue('--ontology-stage').trim());
      return cy.nodes().every(item => normal(item.style('background-color')) === stage) && !cy.elements().some(item => item.animated());
    }));
    await page.evaluate(() => new Promise(done => requestAnimationFrame(() => requestAnimationFrame(done))));
    await page.screenshot({ path: resolve(screenshots, name), animations: 'disabled', ...options });
  };
  return { page, host, post, appearance, theme, shot, consoleErrors };
}

/** The App's stage, the colour behind every pane, as the browser resolved it. */
const stageColor = page => page.locator('.ontology-app').evaluate(node => getComputedStyle(node).backgroundColor);

const datasetPage = 'project/' + PROJECT_ID + '/dataset/' + DATASET_ID;

/** The narrowest gap, in screen pixels, between a drawn edge and a tag it does not connect, read from the canvas cytoscape renders. */
function edgeClearance(page) {
  return page.locator('[data-graph]').evaluate(container => {
    const cy = container._cyreg.cy;
    const distance = (p, box) => Math.hypot(Math.max(box.x1 - p.x, 0, p.x - box.x2), Math.max(box.y1 - p.y, 0, p.y - box.y2));
    const toSegment = (p, a, b) => {
      const dx = b.x - a.x, dy = b.y - a.y, along = Math.max(0, Math.min(1, ((p.x - a.x) * dx + (p.y - a.y) * dy) / (dx * dx + dy * dy || 1)));
      return Math.hypot(p.x - a.x - along * dx, p.y - a.y - along * dy);
    };
    const enters = (a, b, box) => {
      let low = 0, high = 1;
      for (const [p, q] of [[a.x - b.x, a.x - box.x1], [b.x - a.x, box.x2 - a.x], [a.y - b.y, a.y - box.y1], [b.y - a.y, box.y2 - a.y]]) {
        if (p === 0) { if (q < 0) return false; continue; }
        if (p < 0) low = Math.max(low, q / p); else high = Math.min(high, q / p);
        if (low > high) return false;
      }
      return true;
    };
    const gaps = cy.edges().filter(edge => !edge.isLoop()).flatMap(edge => {
      const path = [edge.renderedSourceEndpoint(), ...edge.data('weights') ? edge.renderedSegmentPoints() : [], edge.renderedTargetEndpoint()];
      return cy.nodes().difference(edge.connectedNodes()).map(node => {
        const box = node.renderedBoundingBox({ includeLabels: false, includeOverlays: false, includeOutlines: false });
        const corners = [{ x: box.x1, y: box.y1 }, { x: box.x2, y: box.y1 }, { x: box.x1, y: box.y2 }, { x: box.x2, y: box.y2 }];
        const gap = Math.min(...path.slice(1).map((b, at) => enters(path[at], b, box) ? 0
          : Math.min(distance(path[at], box), distance(b, box), ...corners.map(corner => toSegment(corner, path[at], b)))));
        return { gap, between: edge.source().data('label') + ' → ' + edge.target().data('label') + ' / ' + node.data('label') };
      });
    });
    return gaps.sort((a, b) => a.gap - b.gap)[0];
  });
}

test('an aligned dataset object shows its identity, owner facts, relations, evidence and newest-first history', async t => {
  const { page, appearance, theme, shot } = await open(t, { location: datasetPage });
  const pane = page.getByRole('region', { name: '对象页' });
  const header = pane.locator('.pero-content-header');
  await expect(header.getByRole('heading', { level: 2, name: 'Measurements' })).toBeVisible();
  await expect(header.locator('.pero-inspector-status')).toHaveText(/已核实身份\s*已接受\s*2\s*待审核\s*1/);
  const facts = header.getByRole('definition');
  await expect(header.getByLabel('关键属性')).toContainText('7f3e7f3e7f3e');
  await expect(header.getByLabel('关键属性')).toContainText('已保存');
  await expect(facts).toHaveCount(5);
  await expect(header.getByRole('button', { name: '在数据中打开' })).toBeVisible();
  await expect(header.getByRole('button', { name: '对齐身份' })).toHaveCount(0);

  await expect(header.getByLabel('关键属性').locator('code[title^="9a4f"]')).toHaveText('9a4f9a4f9a4f…');
  await expect(pane.getByText('来源属性')).toHaveCount(0);

  const outgoing = pane.getByRole('region', { name: /出向关系/ });
  await expect(outgoing.getByRole('button')).toHaveText(/^比较\s*QM9\s*同名候选$/);
  const incoming = pane.getByRole('region', { name: /入向关系/ });
  await expect(incoming.getByRole('button')).toHaveText([/Graph Transformer\s*使用/, /GNN 基准研究 2025\s*应用于/]);
  await expect(pane.getByRole('list', { name: '证据与引用' }).getByRole('listitem')).toHaveCount(3);
  await shot('object-page-zh-light.png');

  const identifiers = pane.locator('.ontology-identifiers');
  await identifiers.getByText('标识符').click();
  await expect(identifiers).toContainText(/对象 ID\s*obj-a1c3/);
  await expect(identifiers.locator('code').filter({ hasText: /^9a4f/ })).toHaveText(/^(9a4f){16}$/);
  await identifiers.evaluate(node => node.scrollIntoView({ block: 'end' }));
  await shot('object-page-attributes-zh.png');
  await identifiers.getByText('标识符').click();

  const history = pane.getByRole('list', { name: '审核历史，最新在前' });
  await expect(history.locator('.ontology-event-title strong')).toHaveText([
    '将主语合并到此对象', '将宾语合并到此对象', '撤回决定', '解除宾语的对齐', '撤回决定', '拒绝', '接受', '将宾语合并到此对象', '以宾语新建此对象', '早期决定：已接受',
  ]);
  const events = history.getByRole('listitem');
  await expect(events.first().locator('time')).toHaveText('6小时前');
  await expect(events.first().locator('time')).toHaveAttribute('datetime', '2026-12-06T01:20:00.000Z');
  await expect(events.first().locator('q')).toHaveText('比较对象是同一份 Measurements');
  await expect(events.nth(2)).toHaveAttribute('data-kind', 'invalid');
  const refused = events.nth(2).getByRole('status');
  await expect(refused).toHaveText('此断言没有可撤回的审核决定');
  await expect(refused).toHaveAttribute('title', 'This assertion has no review decision to revert');
  const shown = await events.nth(2).evaluate(node => node.innerText);
  assert.ok(shown.includes('此断言没有可撤回的审核决定'), shown);
  assert.ok(!shown.includes('This assertion has no review decision to revert'), shown);
  await expect(events.last()).toContainText('未记录操作人、时间与理由');
  await pane.locator('#ontology-object-history').evaluate(node => node.scrollIntoView({ block: 'start' }));
  await shot('review-timeline-zh.png');

  await pane.locator('#ontology-object-history').evaluate(node => node.closest('.pero-content-body').scrollTo(0, 0));
  await appearance('zh-CN', true);
  await shot('object-page-zh-dark.png');
  await theme('pero-high-contrast');
  assert.equal(await stageColor(page), 'rgb(0, 0, 0)');
  await shot('object-page-zh-hc.png');
  await appearance('en', false);
  await expect(page.getByRole('region', { name: 'Object page' }).locator('.pero-inspector-status')).toHaveText(/Verified identity\s*Accepted\s*2\s*Needs review\s*1/);
  await expect(page.getByRole('list', { name: 'Review history, newest first' }).getByRole('listitem').nth(2).getByRole('status'))
    .toHaveText('This assertion had no decision to revert');
  await shot('object-page-en.png');
});

/** From Graph: select a relationship, focus its object end, then open that entity's page. */
async function openFromGraph(page, relation, name) {
  await page.getByRole('tab', { name: '关系图' }).click();
  await page.getByRole('complementary', { name: '关系' }).getByRole('button', { name: relation }).click();
  await page.getByRole('complementary', { name: '原文证据' }).getByRole('button', { name: '聚焦 ' + name }).click();
  await page.getByRole('complementary', { name: '相邻实体' }).getByRole('button', { name: '打开对象页' }).click();
}

test('an unresolved same-name dataset is compared with each existing object and merges only after a reason', async t => {
  const { page, host, appearance, theme, shot } = await open(t);
  await openFromGraph(page, /Message Passing Neural Network\s*使用 Measurements/, 'Measurements');
  const pane = page.getByRole('region', { name: '对象页' });
  await expect(pane.getByRole('heading', { level: 2, name: 'Measurements' })).toBeVisible();
  await expect(pane.locator('.pero-inspector-status')).toHaveText(/同名候选\s*待审核\s*2\s*已拒绝\s*1/);
  const review = pane.getByRole('region', { name: '身份对齐' });
  await expect(review.getByRole('status')).toHaveCount(0);
  await expect(review.locator('.ontology-compare-actions')).toContainText('选择已有对象或另建对象，再写明理由。不会按名称自动合并。');
  const source = review.getByRole('article', { name: 'Measurements' });
  await expect(source).toContainText('未解析名称');
  await expect(pane.getByLabel('关键属性')).toContainText(/断言\s*3/);
  await expect(source.locator('blockquote')).toHaveText(/Message passing baseline uses the Measurements set/i);
  await expect(source.getByRole('button', { name: /Benchmarking Message Passing Networks.*第 3 页/ })).toBeVisible();
  const candidates = review.getByRole('radiogroup', { name: /同类型的已有对象/ }).getByRole('radio');
  await expect(candidates).toHaveCount(2);
  await expect(candidates.first()).toContainText(/Measurements\s*同名/);
  await expect(candidates.first()).toContainText('Measurements，版本 7f3e7f3e7f3e');
  await expect(candidates.first().locator('code')).toHaveAttribute('title', MEASUREMENTS);
  await expect(candidates.first()).toContainText(/3 条断言\s*已接受\s*2\s*待审核\s*1/);
  await expect(candidates.nth(1)).toContainText('QM9');
  await expect(candidates.nth(1)).not.toContainText('同名');
  await expect(candidates.first()).toHaveAttribute('aria-checked', 'false');
  const merge = review.getByRole('button', { name: '合并到所选对象' });
  await expect(merge).toBeDisabled();
  await shot('candidate-compare-zh.png');

  await candidates.first().click();
  await expect(merge).toBeEnabled();
  await appearance('zh-CN', true);
  await shot('candidate-compare-zh-dark.png');
  await theme('pero-high-contrast');
  await shot('candidate-compare-zh-hc.png');
  await appearance('zh-CN', false);
  await merge.click();
  const dialog = page.getByRole('dialog', { name: '对齐身份' });
  await expect(dialog.getByRole('checkbox', { name: /^Message Passing Neural Network 使用 Measurements（作为宾语）\s*Benchmarking Message Passing Networks/ })).toBeChecked();
  await expect(dialog.getByRole('checkbox')).toHaveCount(3);
  await expect(dialog.getByRole('radio', { name: '合并到已有对象' })).toBeChecked();
  await expect(dialog.getByRole('button', { name: '确认' })).toBeDisabled();
  await shot('align-dialog-zh.png');
  await appearance('zh-CN', true);
  await shot('align-dialog-zh-dark.png');
  await theme('pero-high-contrast');
  await shot('align-dialog-zh-hc.png');
  await appearance('zh-CN', false);
  await dialog.press('Escape');
  await expect(dialog).toHaveCount(0);
  await expect(merge).toBeFocused();
  assert.equal(host.requests.filter(request => request.operation === 'align').length, 0);

  await merge.click();
  host.fail('align', 'This object belongs to a different Project or is unavailable');
  await dialog.getByRole('textbox', { name: '理由' }).fill('三处引用都指向校准后的同一数据集');
  await dialog.getByRole('button', { name: '确认' }).click();
  await expect(dialog.getByText('This object belongs to a different Project or is unavailable')).toBeVisible();
  await expect(dialog.getByRole('textbox', { name: '理由' })).toHaveValue('三处引用都指向校准后的同一数据集');
  await dialog.getByRole('button', { name: '确认' }).click();
  await expect(dialog).toHaveCount(0);
  const aligns = host.requests.filter(request => request.operation === 'align');
  assert.equal(aligns.length, 2);
  assert.deepEqual(aligns[1].target, { kind: 'existing', objectId: MEASUREMENTS });
  assert.deepEqual(aligns[1].ends.map(end => end.assertionId + ':' + end.end), ['as-04:object', 'as-08:object', 'as-09:object']);
  assert.equal(aligns[1].reason, '三处引用都指向校准后的同一数据集');
  await expect(pane.locator('.pero-inspector-status')).toHaveText(/已核实身份/);
  await expect(pane.getByRole('list', { name: '审核历史，最新在前' }).locator('.ontology-event-title strong').first()).toHaveText('将宾语合并到此对象');
});

test('the first load shows a skeleton, a failed load offers retry, and a failed refresh keeps the loaded ontology', async t => {
  const host = ontologyHost();
  const release = host.hold('view');
  const { page, shot } = await open(t, { host });
  await expect(page.getByRole('status').filter({ hasText: '正在加载本体…' })).toBeVisible();
  await expect(page.locator('.ontology-workspace-skeleton [aria-hidden=true]')).toBeVisible();
  await shot('loading-state-zh.png');
  host.fail('view', 'Research Project storage is unavailable');
  release();
  const failed = page.getByRole('alert');
  await expect(failed).toContainText('无法加载项目本体');
  await expect(failed).toContainText('Research Project storage is unavailable');
  await failed.getByRole('button', { name: '重试' }).click();
  await expect(page.getByRole('heading', { level: 1, name: '图神经网络分子性质预测综述' })).toBeVisible();
  await expect(page.getByRole('alert')).toHaveCount(0);

  host.fail('view', 'Research Project storage is unavailable');
  await page.getByRole('button', { name: '刷新项目本体' }).click();
  await expect(page.getByText('刷新失败，仍显示上次加载的本体。Research Project storage is unavailable')).toBeVisible();
  await expect(page.getByRole('complementary', { name: '关系' }).getByRole('button')).not.toHaveCount(0);
});

test('a failed object reload keeps the loaded page and its open reason dialog, and Retry recovers', async t => {
  const { page, host } = await open(t, { location: datasetPage });
  const pane = page.getByRole('region', { name: '对象页' });
  await expect(pane.getByRole('heading', { level: 2, name: 'Measurements' })).toBeVisible();
  await pane.getByRole('list', { name: '证据与引用' }).getByRole('listitem').filter({ hasText: 'Unlike QM9' }).getByRole('button', { name: '接受' }).click();
  const dialog = page.getByRole('dialog', { name: '接受断言' });
  await dialog.getByRole('textbox', { name: '理由' }).fill('尚未提交的理由');

  host.fail('object', 'Research Project storage is unavailable');
  // The open dialog covers the toolbar, so dispatch the Refresh click the keyboard or a pointer outside would send.
  await page.getByRole('button', { name: '刷新项目本体' }).dispatchEvent('click');
  await expect(page.getByText('刷新失败，仍显示上次加载的对象。Research Project storage is unavailable')).toBeVisible();
  await expect(page.getByRole('alert').filter({ hasText: '无法加载此对象' })).toHaveCount(0);
  await expect(pane.getByRole('heading', { level: 2, name: 'Measurements' })).toBeVisible();
  await expect(pane.getByRole('list', { name: '证据与引用' }).getByRole('listitem')).toHaveCount(3);
  await expect(dialog.getByRole('textbox', { name: '理由' })).toHaveValue('尚未提交的理由');

  await dialog.getByRole('button', { name: '取消' }).click();
  await expect(dialog).toHaveCount(0);
  await pane.getByRole('button', { name: '重试' }).click();
  await expect(page.getByText('刷新失败，仍显示上次加载的对象。')).toHaveCount(0);
  await expect(pane.getByRole('heading', { level: 2, name: 'Measurements' })).toBeVisible();
});

test('an unextracted Project explains each empty pane and offers the next step', async t => {
  const { page, shot } = await open(t, { host: ontologyHost({ empty: true }) });
  await expect(page.getByRole('heading', { level: 1, name: '图神经网络分子性质预测综述' })).toBeVisible();
  await expect(page.getByRole('tab', { name: '本体结构' })).toHaveAttribute('aria-selected', 'true');
  await page.getByRole('tab', { name: '关系图' }).click();
  const canvas = page.getByRole('region', { name: '关系图画布' });
  await expect(canvas).toContainText('还没有关系');
  await expect(canvas).toContainText('让项目 Agent 从关联论文抽取关系，然后刷新。');
  await expect(page.getByRole('complementary', { name: '关系' })).not.toContainText('没有匹配的关系');
  await shot('empty-state-zh.png');
  await page.getByRole('tab', { name: '对象' }).click();
  await expect(page.getByText('未打开对象')).toBeVisible();
  await page.getByRole('button', { name: '打开关系图' }).click();
  await expect(page.getByRole('tab', { name: '关系图' })).toHaveAttribute('aria-selected', 'true');
});

test('a filter that matches nothing can be cleared from the empty canvas', async t => {
  const { page } = await open(t);
  await page.getByRole('tab', { name: '关系图' }).click();
  await page.getByRole('searchbox', { name: '搜索关系' }).fill('不存在的实体');
  const canvas = page.getByRole('region', { name: '关系图画布' });
  await expect(canvas).toContainText('调整搜索或筛选条件以查看更多关系。');
  await canvas.getByRole('button', { name: '清除筛选' }).click();
  await expect(page.getByRole('searchbox', { name: '搜索关系' })).toHaveValue('');
  await expect(page.getByRole('complementary', { name: '关系' }).getByRole('button')).not.toHaveCount(0);
});

test('Graph explains its marks and opens either end of a selected relationship as an object page', async t => {
  const { page, appearance, theme, shot } = await open(t);
  await expect(page.getByRole('tab', { name: '关系图' })).toHaveAttribute('aria-selected', 'true');
  const invalid = page.getByRole('button', { name: '1 条记录未生效' });
  await invalid.click();
  await expect(page.getByRole('dialog', { name: '1 条记录未生效' })).toContainText('该文件可能在 Pero 之外被修改');
  await page.keyboard.press('Escape');
  await expect(page.getByRole('dialog', { name: '1 条记录未生效' })).toHaveCount(0);
  await expect(invalid).toBeFocused();
  const legend = page.getByRole('group', { name: '图例' });
  await expect(legend.getByRole('list', { name: '实体身份' })).toHaveText(/已核实身份\s*同名候选\s*未对齐/);
  await expect(legend.getByRole('list', { name: '关系审核' })).toHaveText(/已接受或待审核\s*已拒绝/);
  const relations = page.getByRole('complementary', { name: '关系' });
  await expect(relations.getByRole('heading', { name: /关系\s*13/ })).toBeVisible();
  const row = relations.getByRole('button', { name: /Message Passing Neural Network\s*使用 Measurements/ });
  await row.click();
  await expect(row).toHaveAttribute('aria-pressed', 'true');
  const inspector = page.getByRole('complementary', { name: '原文证据' });
  await expect(inspector.getByRole('heading', { name: '使用' })).toBeVisible();
  await expect(inspector.locator('.ontology-edge-head')).toContainText('待审核');
  const claim = inspector.getByRole('group', { name: '关系两端' });
  await expect(claim.getByRole('group', { name: '主语' })).toContainText(/Message Passing Neural Network\s*方法\s*未对齐/);
  await expect(claim.getByRole('group', { name: '宾语' })).toContainText(/Measurements\s*数据集\s*同名候选/);
  await expect(inspector.locator('blockquote')).toContainText('message passing baseline');
  const graphClearance = await edgeClearance(page);
  assert.ok(graphClearance.gap >= 14, JSON.stringify(graphClearance));
  await shot('graph-zh.png');
  await claim.getByRole('group', { name: '宾语' }).getByRole('button', { name: '打开 Measurements 的对象页' }).click();
  await expect(page.getByRole('tab', { name: '对象' })).toHaveAttribute('aria-selected', 'true');
  await expect(page.getByRole('region', { name: '身份对齐' })).toBeVisible();

  await page.getByRole('tab', { name: '关系图' }).click();
  await relations.getByRole('button', { name: /Message Passing Neural Network\s*使用 Measurements/ }).click();
  await inspector.getByRole('group', { name: '宾语' }).getByRole('button', { name: '聚焦 Measurements' }).click();
  const neighbors = page.getByRole('complementary', { name: '相邻实体' });
  await expect(neighbors.getByRole('heading', { name: 'Measurements' })).toBeVisible();
  await shot('graph-selected-zh.png');
  await appearance('zh-CN', true);
  await shot('graph-zh-dark.png');

  /* The focused Measurements is also the same-name candidate: its focus outline and its amber ring must stay two colours. */
  const marks = () => page.locator('[data-graph]').evaluate(node => {
    const cy = node._cyreg.cy, focused = cy.$('node.focused');
    return { identity: focused.data('identity'), ring: focused.style('border-color'), focus: focused.style('outline-color'), motion: focused.style('transition-property') };
  });
  await theme('pero-high-contrast');
  assert.equal(await stageColor(page), 'rgb(0, 0, 0)');
  await shot('graph-zh-hc.png');
  const contrast = await marks();
  assert.equal(contrast.identity, 'candidate');
  assert.notEqual(contrast.ring, contrast.focus, JSON.stringify(contrast));

  await theme('pero-dark');
  await theme(null);
  await expect(page.locator('html')).not.toHaveAttribute('data-theme');
  await expect(page.locator('body')).toHaveAttribute('data-ds-dark-theme', '');
  assert.equal(await stageColor(page), 'rgb(5, 6, 8)');
  await shot('graph-zh-dark-fallback.png');

  assert.notEqual((await marks()).motion, 'none');
  await page.emulateMedia({ reducedMotion: 'reduce' });
  await expect.poll(async () => (await marks()).motion).toBe('none');
});

test('Schema summarises the ontology and defines the selected relation type or class', async t => {
  const { page, shot } = await open(t);
  await page.getByRole('tab', { name: '本体结构' }).click();
  await expect(page.locator('.ontology-schema-summary')).toHaveText('本体 v1：6 个概念类，5 种关系');
  const nav = page.getByRole('navigation', { name: '概念类' });
  await expect(nav.getByRole('button', { name: '使用' })).toHaveAttribute('aria-pressed', 'true');
  const details = page.getByRole('complementary', { name: '定义' });
  await expect(details.getByRole('heading', { name: '使用' })).toBeVisible();
  await expect(details).toContainText('uses');
  await expect(details.locator('dd').nth(0)).toHaveText(/研究\s*方法/);
  await expect(details.locator('dd').nth(1)).toHaveText(/方法\s*数据集\s*指标/);
  await expect(details).toContainText('项目中 5 条断言');
  const schemaClearance = await edgeClearance(page);
  assert.ok(schemaClearance.gap >= 14, JSON.stringify(schemaClearance));
  await shot('schema-zh.png');
  await nav.getByRole('button', { name: '数据集' }).click();
  await expect(details.getByRole('heading', { name: '数据集' })).toBeVisible();
  await expect(details).toContainText('项目中 4 个实体');
  await expect(details.getByRole('button', { name: '比较' })).toHaveCount(2);
  await details.getByRole('button', { name: '比较' }).first().click();
  await expect(nav.getByRole('button', { name: '比较' })).toHaveAttribute('aria-pressed', 'true');
  await expect(details).toContainText('两端类型须相同');
});

test('accepting a pending reference records it at the top of the timeline and updates the counts', async t => {
  const { page, host, appearance, theme, shot } = await open(t, { location: datasetPage });
  const pane = page.getByRole('region', { name: '对象页' });
  await expect(pane.locator('.pero-inspector-status')).toHaveText(/已接受\s*2\s*待审核\s*1/);
  const pending = pane.getByRole('list', { name: '证据与引用' }).getByRole('listitem').filter({ hasText: 'Unlike QM9' });
  const accept = pending.getByRole('button', { name: '接受' });
  await accept.click();
  const dialog = page.getByRole('dialog', { name: '接受断言' });
  await dialog.getByRole('textbox', { name: '理由' }).fill('原文明确对比了两个数据集');
  await shot('reason-dialog-zh.png');
  await appearance('zh-CN', true);
  await shot('reason-dialog-zh-dark.png');
  await theme('pero-high-contrast');
  await shot('reason-dialog-zh-hc.png');
  await appearance('zh-CN', false);
  await dialog.getByRole('button', { name: '确认' }).click();
  await expect(dialog).toHaveCount(0);
  assert.deepEqual(host.requests.filter(request => request.operation === 'review').map(({ assertionId, choice, reason }) => ({ assertionId, choice, reason })),
    [{ assertionId: 'as-11', choice: 'accept', reason: '原文明确对比了两个数据集' }]);
  await expect(pane.locator('.pero-inspector-status')).toHaveText(/已接受\s*3/);
  const first = pane.getByRole('list', { name: '审核历史，最新在前' }).getByRole('listitem').first();
  await expect(first.locator('.ontology-event-title strong')).toHaveText('接受');
  await expect(first.locator('q')).toHaveText('原文明确对比了两个数据集');
  await expect(first.locator('time').first()).toHaveText('现在');
});

test('a candidate is chosen with the keyboard and the align dialog returns focus on Escape', async t => {
  const { page } = await open(t);
  await openFromGraph(page, /Message Passing Neural Network\s*使用 Measurements/, 'Measurements');
  const review = page.getByRole('region', { name: '身份对齐' });
  const candidates = review.getByRole('radio');
  await candidates.first().focus();
  await expect(candidates.first()).toBeFocused();
  await page.keyboard.press('Space');
  await expect(candidates.first()).toHaveAttribute('aria-checked', 'true');
  await page.keyboard.press('ArrowDown');
  await expect(candidates.nth(1)).toBeFocused();
  await expect(candidates.nth(1)).toHaveAttribute('aria-checked', 'true');
  await page.keyboard.press('Tab');
  const merge = review.getByRole('button', { name: '合并到所选对象' });
  await expect(merge).toBeFocused();
  await expect(merge).toHaveCSS('outline-style', /solid|auto/);
  await page.keyboard.press('Enter');
  const dialog = page.getByRole('dialog', { name: '对齐身份' });
  await expect(dialog.getByRole('button', { name: '对象', exact: true })).toHaveText('QM9');
  await page.keyboard.press('Escape');
  await expect(dialog).toHaveCount(0);
  await expect(merge).toBeFocused();
});

/** What the zoom controls are drawn with: the WebGL2 lens (`glass`) or the CSS sheet, and what the lens motion is doing. */
const lensState = page => page.locator('.ontology-view-controls').evaluate(node => ({
  optics: node.dataset.optics ?? null, motion: node.dataset.motion ?? null, backdrop: getComputedStyle(node).backdropFilter,
  canvases: node.querySelectorAll('.ontology-lens canvas').length, dial: getComputedStyle(node.querySelector('.ontology-lens-dial')).display,
}));
const graphZoom = page => page.locator('[data-graph]').evaluate(node => new Promise(done => {
  const cy = node._cyreg.cy, settle = () => cy.animated() ? requestAnimationFrame(settle) : done(cy.zoom());
  settle();
}));
/** Pans the graph so a tag runs under the lens from its left bevel, where refraction and dispersion are strongest. */
const panUnderLens = (page, label) => page.locator('[data-graph]').evaluate((container, label) => {
  const cy = container._cyreg.cy, lens = document.querySelector('.ontology-view-controls').getBoundingClientRect(), stage = container.getBoundingClientRect();
  const at = cy.nodes().filter(node => node.data('label') === label).renderedPosition();
  cy.panBy({ x: lens.left - stage.left + 6 - at.x, y: lens.top - stage.top + 58 - at.y });
}, label);
const noWebGL2 = `{ const getContext = HTMLCanvasElement.prototype.getContext;
  HTMLCanvasElement.prototype.getContext = function (type, ...rest) { return type === 'webgl2' ? null : getContext.call(this, type, ...rest); }; }`;

test('the zoom controls are one WebGL2 lens over the graph, and return to the CSS glass when the context is lost', async t => {
  const { page, appearance, theme, shot, consoleErrors } = await open(t, { scale: 2 });
  const controls = page.locator('.ontology-view-controls');
  await expect(controls).toHaveAttribute('data-optics', 'glass');
  assert.deepEqual({ ...await lensState(page), motion: null }, { optics: 'glass', motion: null, backdrop: 'none', canvases: 2, dial: 'block' });
  assert.equal(await controls.locator('.ontology-lens').evaluate(node => getComputedStyle(node).pointerEvents), 'none');
  const dial = controls.getByRole('img', { name: /^缩放 \d+%$/ });
  await expect(dial).toHaveAttribute('aria-label', `缩放 ${Math.round(await graphZoom(page) * 100)}%`);
  await controls.getByRole('button', { name: '放大' }).click();
  const zoomed = Math.round(await graphZoom(page) * 100);
  await expect(dial).toHaveAttribute('aria-label', `缩放 ${zoomed}%`);
  /* The dial's name follows the language even when the zoom, and so its figure, stays the same. */
  const dialName = controls.locator('.ontology-lens-dial');
  await appearance('en', false);
  await expect(dialName).toHaveAttribute('aria-label', `Zoom ${zoomed}%`);
  await appearance('zh-CN', false);
  await expect(dialName).toHaveAttribute('aria-label', `缩放 ${zoomed}%`);
  assert.equal(Math.round(await graphZoom(page) * 100), zoomed);

  await page.mouse.move(640, 10);
  await panUnderLens(page, 'QM9（同名）');
  const box = await controls.boundingBox();
  const detail = { clip: { x: box.x - 150, y: box.y - 24, width: box.width + 162, height: box.height + 36 } };
  await shot('graph-lens-zh-light.png');
  await shot('graph-lens-zh-light-detail.png', detail);
  await appearance('zh-CN', true);
  await shot('graph-lens-zh-dark.png');
  await shot('graph-lens-zh-dark-detail.png', detail);
  await theme('pero-high-contrast');
  /* The dial's one accent is the App's high-contrast cyan, never the theme's yellow, which means "same-name candidate". */
  const accents = await controls.evaluate(node => {
    const style = getComputedStyle(node);
    return { accent: style.getPropertyValue('--ontology-accent-ice').trim(), warning: style.getPropertyValue('--pero-warning').trim() };
  });
  assert.notEqual(accents.accent, accents.warning, JSON.stringify(accents));
  await shot('graph-lens-zh-hc.png');
  await shot('graph-lens-zh-hc-detail.png', detail);

  await appearance('zh-CN', false);
  await controls.locator('.ontology-lens canvas').first().evaluate(canvas => canvas.getContext('webgl2').getExtension('WEBGL_lose_context').loseContext());
  await expect(controls).not.toHaveAttribute('data-optics');
  const lost = await lensState(page);
  assert.deepEqual({ ...lost, backdrop: /blur/.test(lost.backdrop) }, { optics: null, motion: null, backdrop: true, canvases: 0, dial: 'none' });
  await controls.getByRole('button', { name: '缩小' }).click();
  assert.ok(Math.round(await graphZoom(page) * 100) < zoomed);
  await shot('graph-lens-zh-context-lost-detail.png', detail);
  assert.deepEqual(consoleErrors.filter(text => !/favicon|Failed to load resource/.test(text)), []);
});

test('without WebGL2 the zoom controls keep the CSS glass and still zoom', async t => {
  const { page, shot, consoleErrors } = await open(t, { init: noWebGL2 });
  const controls = page.locator('.ontology-view-controls');
  await expect(page.locator('[data-graph] canvas')).not.toHaveCount(0);
  const fallback = await lensState(page);
  assert.deepEqual({ ...fallback, backdrop: /blur/.test(fallback.backdrop) }, { optics: null, motion: null, backdrop: true, canvases: 0, dial: 'none' });
  await expect(controls.getByRole('img')).toHaveCount(0);
  const before = await graphZoom(page);
  await controls.getByRole('button', { name: '放大' }).click();
  assert.ok(await graphZoom(page) > before);
  await page.mouse.move(640, 10);
  await shot('graph-lens-fallback-zh.png');
  assert.deepEqual(consoleErrors.filter(text => !/favicon|Failed to load resource/.test(text)), []);
});

const viewport = page => page.locator('[data-graph]').evaluate(node => {
  const cy = node._cyreg.cy, { x, y } = cy.pan();
  return { zoom: +cy.zoom().toFixed(6), pan: { x: +x.toFixed(3), y: +y.toFixed(3) }, animated: cy.animated() };
});

test('a fit wins over a zoom spring still in flight, from the Fit button and from a resize', async t => {
  const { page } = await open(t, { clock: true });
  await page.emulateMedia({ reducedMotion: 'no-preference' });
  const controls = page.locator('.ontology-view-controls'), fitButton = controls.getByRole('button', { name: '适应画布' });
  await expect(controls).toHaveAttribute('data-optics', 'glass');
  await page.clock.pauseAt(await page.evaluate(() => Date.now() + 50));
  const zoomInFlight = async () => {
    await controls.getByRole('button', { name: '放大' }).click();
    await page.clock.runFor(120);
    assert.equal((await viewport(page)).animated, true, 'the 420 ms zoom spring is still running');
  };
  const fitted = async () => { await fitButton.click(); await page.clock.runFor(100); return viewport(page); };
  /* The load's style transitions shift the bounding box by about a pixel, so the reference fit waits for them. */
  await page.clock.runFor(1000);
  const fit = await fitted();
  assert.equal(fit.animated, false);

  await zoomInFlight();
  await fitButton.click();
  await page.clock.runFor(1000);
  assert.deepEqual(await viewport(page), fit);

  await zoomInFlight();
  /* Resize observers run in creation order, so this one reads the canvas right after the App's resize fit. */
  await page.locator('[data-graph]').evaluate(node => {
    window.__afterResizeFit = new Promise(done => {
      const width = node.clientWidth, observer = new ResizeObserver(() => {
        if (node.clientWidth === width) return;
        observer.disconnect();
        done(node._cyreg.cy.animated());
      });
      observer.observe(node);
    });
  });
  await page.setViewportSize({ width: 1180, height: 740 });
  assert.equal(await page.evaluate(() => window.__afterResizeFit), false, 'the resize fit stopped the zoom spring');
  await page.clock.runFor(1000);
  const resized = await viewport(page);
  assert.notDeepEqual(resized, fit);
  assert.deepEqual(resized, await fitted());
});

/** A fake clock paused after the load settles, a zoom-in spring's settled viewport, and a way to start that spring again from a fit. */
async function zoomSpring(page) {
  await page.emulateMedia({ reducedMotion: 'no-preference' });
  const controls = page.locator('.ontology-view-controls');
  await expect(controls).toHaveAttribute('data-optics', 'glass');
  await page.clock.pauseAt(await page.evaluate(() => Date.now() + 50));
  await page.clock.runFor(1000);
  const start = async () => {
    await controls.getByRole('button', { name: '适应画布' }).click();
    await page.clock.runFor(100);
    await controls.getByRole('button', { name: '放大' }).click();
  };
  await start();
  await page.clock.runFor(1000);
  const target = await viewport(page);
  assert.equal(target.animated, false);
  /** Starts the spring and leaves it 120 ms into its 420 ms, short of its target. */
  const inFlight = async () => {
    await start();
    await page.clock.runFor(120);
    const mid = await viewport(page);
    assert.equal(mid.animated, true, 'the 420 ms zoom spring is still running');
    assert.notEqual(mid.zoom, target.zoom);
    return mid;
  };
  return { target, inFlight };
}

test('turning on reduced motion lands a zoom spring in flight on its target, and a theme change leaves the spring running', async t => {
  const { page, appearance } = await open(t, { clock: true });
  const { target, inFlight } = await zoomSpring(page);

  await inFlight();
  await appearance('zh-CN', true);
  await page.clock.runFor(20);
  assert.equal((await viewport(page)).animated, true, 'a theme change does not touch the viewport animation');
  await page.clock.runFor(1000);
  assert.deepEqual(await viewport(page), target);

  await inFlight();
  /* Registered after the App's own listener, so it settles once the App has handled the change. */
  await page.evaluate(() => {
    window.__reduced = new Promise(done => matchMedia('(prefers-reduced-motion: reduce)').addEventListener('change', done, { once: true }));
  });
  await page.emulateMedia({ reducedMotion: 'reduce' });
  await page.evaluate(() => window.__reduced);
  await page.clock.runFor(20);
  assert.deepEqual(await viewport(page), target);
});

test('the reader’s own wheel zoom, drag pan and pinch take over from a zoom spring in flight', async t => {
  const { page } = await open(t, { clock: true, touch: true });
  const { inFlight } = await zoomSpring(page);
  /** A point of bare stage, clear of every tag and relation and of the panes laid over the graph. */
  const bare = () => page.locator('[data-graph]').evaluate(container => {
    const cy = container._cyreg.cy, stage = container.getBoundingClientRect();
    const boxes = cy.elements().map(item => item.renderedBoundingBox());
    for (let y = 40; y < stage.height - 40; y += 20) {
      for (let x = 40; x < stage.width - 40; x += 20) {
        const clear = boxes.every(box => x < box.x1 - 30 || x > box.x2 + 30 || y < box.y1 - 30 || y > box.y2 + 30);
        if (clear && document.elementFromPoint(stage.left + x, stage.top + y)?.closest('[data-graph]')) return { x: stage.left + x, y: stage.top + y };
      }
    }
    throw new Error('No bare stage to start a gesture on');
  });
  const cdp = await page.context().newCDPSession(page);
  const gestures = {
    wheel: async at => { await page.mouse.move(at.x, at.y); await page.mouse.wheel(0, 120); },
    drag: async at => {
      await page.mouse.move(at.x, at.y);
      await page.mouse.down();
      await page.mouse.move(at.x + 60, at.y + 30, { steps: 6 });
      await page.mouse.up();
    },
    /* Cytoscape reads fingers that land under 200 px apart as a context tap, so this pinch starts wider and closes in. */
    pinch: async () => {
      const stage = await page.locator('[data-graph]').boundingBox(), at = { x: stage.x + stage.width / 2, y: stage.y + stage.height / 2 };
      const fingers = spread => [{ x: at.x - spread, y: at.y, id: 0 }, { x: at.x + spread, y: at.y, id: 1 }];
      await cdp.send('Input.dispatchTouchEvent', { type: 'touchStart', touchPoints: fingers(120) });
      for (const spread of [110, 100, 90]) await cdp.send('Input.dispatchTouchEvent', { type: 'touchMove', touchPoints: fingers(spread) });
      await cdp.send('Input.dispatchTouchEvent', { type: 'touchEnd', touchPoints: [] });
    },
  };
  for (const [name, gesture] of Object.entries(gestures)) {
    const mid = await inFlight();
    await gesture(await bare());
    const taken = await viewport(page);
    assert.notDeepEqual({ ...taken, animated: true }, mid, `${name} moved the viewport`);
    assert.equal(taken.animated, false, `${name} stopped the zoom spring`);
    await page.clock.runFor(1000);
    assert.deepEqual(await viewport(page), taken, `${name} keeps the viewport it chose`);
  }
});

test('zoom presses that land while a spring is still running add up to full steps', async t => {
  const { page } = await open(t, { clock: true });
  await page.emulateMedia({ reducedMotion: 'no-preference' });
  const controls = page.locator('.ontology-view-controls');
  await expect(controls).toHaveAttribute('data-optics', 'glass');
  await page.clock.pauseAt(await page.evaluate(() => Date.now() + 50));
  await page.clock.runFor(1000);
  const limits = await page.locator('[data-graph]').evaluate(node => ({ min: node._cyreg.cy.minZoom(), max: node._cyreg.cy.maxZoom() }));
  const zoomIn = controls.getByRole('button', { name: '放大' }), zoomOut = controls.getByRole('button', { name: '缩小' });
  const fitted = async () => {
    await controls.getByRole('button', { name: '适应画布' }).click();
    await page.clock.runFor(100);
    return (await viewport(page)).zoom;
  };
  const settled = async () => { await page.clock.runFor(1000); return (await viewport(page)).zoom; };
  const clamp = zoom => Math.min(limits.max, Math.max(limits.min, zoom));
  const assertZoom = (actual, expected, message) => assert.ok(Math.abs(actual - expected) < 1e-5, `${message}: ${actual} is not ${expected}`);

  let start = await fitted();
  await zoomIn.click();
  await page.clock.runFor(120);
  const mid = await viewport(page);
  assert.equal(mid.animated, true, 'the first spring is still running');
  assert.ok(mid.zoom > start && mid.zoom < start * 1.2, 'the first spring is short of its target');
  await zoomIn.click();
  assertZoom(await settled(), clamp(start * 1.2 * 1.2), 'a second press mid-spring');

  start = await fitted();
  await zoomIn.click();
  await zoomIn.click();
  assert.equal((await viewport(page)).zoom, start, 'no frame has run between the two presses');
  assertZoom(await settled(), clamp(start * 1.2 * 1.2), 'two presses in the same frame');

  /* A pending target does not outlive its spring: the next press starts from where the viewport settled, in either direction. */
  await zoomOut.click();
  assertZoom(await settled(), clamp(start * 1.2), 'a press after the spring settled');

  /* The clamp applies to the pending target, so presses past the limit stop at it. */
  await fitted();
  for (let press = 0; press < 12; press++) await zoomIn.click();
  assertZoom(await settled(), limits.max, 'presses past the zoom limit');

  /* A fit drops the pending target. */
  start = await fitted();
  await zoomIn.click();
  await page.clock.runFor(120);
  await controls.getByRole('button', { name: '适应画布' }).click();
  await page.clock.runFor(100);
  await zoomIn.click();
  assertZoom(await settled(), clamp(start * 1.2), 'a press after a fit');
});

test('the lens loops after five idle seconds, yields to the pointer, and holds still under a dialog, a hidden page or reduced motion', async t => {
  const { page } = await open(t, { clock: true });
  const controls = page.locator('.ontology-view-controls');
  await expect(controls).toHaveAttribute('data-optics', 'glass');
  /* Dialog-role elements kept in the DOM but hidden by CSS are closed: they must not hold the loop. */
  await page.evaluate(() => {
    const style = document.createElement('style');
    style.textContent = '.closed-sheet { display: none }';
    document.head.append(style);
    const sheet = Object.assign(document.createElement('div'), { className: 'closed-sheet' }), ghost = document.createElement('div');
    ghost.style.visibility = 'hidden';
    for (const node of [sheet, ghost]) { node.setAttribute('role', 'dialog'); document.body.append(node); }
  });
  const graph = await page.locator('.ontology-graph').boundingBox();
  await page.mouse.move(graph.x + 24, graph.y + 24);
  await page.clock.pauseAt(await page.evaluate(() => Date.now() + 50));
  await page.clock.runFor(200);
  await expect(controls).toHaveAttribute('data-motion', 'follow');
  await page.clock.runFor(4500);
  await expect(controls).toHaveAttribute('data-motion', 'follow');
  await page.clock.runFor(500);
  await expect(controls).toHaveAttribute('data-motion', 'loop');

  /* The lens never takes a click: a tag picked through the running loop focuses it, and the loop yields. */
  const tag = await page.locator('[data-graph]').evaluate(container => {
    const at = container._cyreg.cy.nodes().filter(node => node.data('label') === 'Random Forest').renderedPosition(), box = container.getBoundingClientRect();
    return { x: box.left + at.x, y: box.top + at.y };
  });
  await page.mouse.click(tag.x, tag.y);
  await page.clock.runFor(100);
  await expect(controls).toHaveAttribute('data-motion', 'follow');
  await expect(page.getByRole('complementary', { name: '相邻实体' }).getByRole('heading', { name: 'Random Forest' })).toBeVisible();
  await page.mouse.move(graph.x + 24, 10);
  await page.clock.runFor(1000);
  await expect(controls).toHaveAttribute('data-motion', 'rest');
  await page.clock.runFor(4200);
  await expect(controls).toHaveAttribute('data-motion', 'loop');

  /* A dialog opened without a pointer or key (so only the dialog can stop the loop) holds it at rest until it closes. */
  const invalid = page.getByRole('button', { name: '1 条记录未生效' });
  await invalid.dispatchEvent('click');
  await expect(page.getByRole('dialog', { name: '1 条记录未生效' })).toBeVisible();
  await page.clock.runFor(100);
  await expect(controls).toHaveAttribute('data-motion', 'rest');
  await page.clock.runFor(6000);
  await expect(controls).toHaveAttribute('data-motion', 'rest');
  await invalid.dispatchEvent('click');
  await expect(page.getByRole('dialog', { name: '1 条记录未生效' })).toHaveCount(0);
  await page.clock.runFor(1100);
  await expect(controls).toHaveAttribute('data-motion', 'loop');

  const hide = hidden => page.evaluate(hidden => {
    Object.defineProperty(document, 'hidden', { configurable: true, get: () => hidden });
    document.dispatchEvent(new Event('visibilitychange'));
  }, hidden);
  await hide(true);
  await expect(controls).toHaveAttribute('data-motion', 'paused');
  await page.clock.runFor(6000);
  await expect(controls).toHaveAttribute('data-motion', 'paused');
  await hide(false);
  await page.clock.runFor(100);
  await expect(controls).toHaveAttribute('data-motion', 'loop');

  await page.emulateMedia({ reducedMotion: 'reduce' });
  await page.clock.runFor(100);
  await expect(controls).toHaveAttribute('data-motion', 'rest');
  await page.clock.runFor(6000);
  await expect(controls).toHaveAttribute('data-motion', 'rest');
});

/** Counts the lens's WebGL2 draws (it is the App's only WebGL2 user) and keeps its contexts, to see frames stop and GL being released. */
const watchGL = `{ window.__lens = { draws: 0, contexts: [], refuseUpload: null };
  const getContext = HTMLCanvasElement.prototype.getContext;
  HTMLCanvasElement.prototype.getContext = function (type, ...rest) {
    const context = getContext.call(this, type, ...rest);
    if (type === 'webgl2' && context) window.__lens.contexts.push(context);
    return context;
  };
  const drawArrays = WebGL2RenderingContext.prototype.drawArrays, upload = WebGL2RenderingContext.prototype.texImage2D;
  WebGL2RenderingContext.prototype.drawArrays = function (...args) { window.__lens.draws += 1; return drawArrays.apply(this, args); };
  WebGL2RenderingContext.prototype.texImage2D = function (...args) {
    if (window.__lens.refuseUpload === 'throw') throw new DOMException("Failed to execute 'texImage2D': the canvas has been tainted by cross-origin data.", 'SecurityError');
    /* An RGBA texture from RGB data is an invalid combination: WebGL records INVALID_OPERATION and returns without throwing. */
    if (window.__lens.refuseUpload === 'error') return upload.call(this, args[0], args[1], this.RGBA, this.RGB, ...args.slice(4));
    return upload.apply(this, args);
  }; }`;
const lensDraws = page => page.evaluate(() => window.__lens.draws);

test('the idle loop rests in an unfocused window and draws nothing there, then glides back into the loop on focus', async t => {
  const { page } = await open(t, { clock: true, init: watchGL });
  const controls = page.locator('.ontology-view-controls');
  await expect(controls).toHaveAttribute('data-optics', 'glass');
  await page.mouse.move(10, 10);
  await page.clock.pauseAt(await page.evaluate(() => Date.now() + 50));
  await page.clock.runFor(5300);
  await expect(controls).toHaveAttribute('data-motion', 'loop');

  const focus = focused => page.evaluate(focused => {
    Object.defineProperty(document, 'hasFocus', { configurable: true, value: () => focused });
    window.dispatchEvent(new Event(focused ? 'focus' : 'blur'));
  }, focused);
  await focus(false);
  await page.clock.runFor(100);
  await expect(controls).toHaveAttribute('data-motion', 'rest');
  await page.clock.runFor(1500);
  const settled = await lensDraws(page);
  await page.clock.runFor(6000);
  await expect(controls).toHaveAttribute('data-motion', 'rest');
  assert.equal(await lensDraws(page), settled, 'no lens frames while the window is unfocused');

  await focus(true);
  await page.clock.runFor(100);
  await expect(controls).toHaveAttribute('data-motion', 'loop');
  assert.ok(await lensDraws(page) > settled);
});

for (const [refusal, cause] of [['throw', 'a tainted canvas throws'], ['error', 'a GL error without a throw']]) test(`a refused scene upload (${cause}) returns the zoom controls to the CSS glass and releases the GL context`, async t => {
  const { page, consoleErrors } = await open(t, { init: watchGL });
  const controls = page.locator('.ontology-view-controls');
  await expect(controls).toHaveAttribute('data-optics', 'glass');
  await page.evaluate(refusal => { window.__lens.refuseUpload = refusal; }, refusal);
  await page.locator('[data-graph]').evaluate(container => container._cyreg.cy.panBy({ x: 30, y: 0 }));
  await expect(controls).not.toHaveAttribute('data-optics');
  const fallback = await lensState(page);
  assert.deepEqual({ ...fallback, backdrop: /blur/.test(fallback.backdrop) }, { optics: null, motion: null, backdrop: true, canvases: 0, dial: 'none' });
  const lost = await page.evaluate(() => window.__lens.contexts.map(context => context.isContextLost()));
  assert.ok(lost.length && lost.every(Boolean), JSON.stringify(lost));
  const before = await graphZoom(page);
  await controls.getByRole('button', { name: '放大' }).click();
  assert.ok(await graphZoom(page) > before);
  assert.deepEqual(consoleErrors.filter(text => !/favicon|Failed to load resource/.test(text)), []);
});

/** Opt-in (`PERO_ONTOLOGY_FRAME_TIMING=1`): real frames of the idle loop in this browser, written next to the screenshots. */
test('frame timing of the idle loop', { skip: !process.env.PERO_ONTOLOGY_FRAME_TIMING }, async t => {
  const { page } = await open(t);
  const controls = page.locator('.ontology-view-controls');
  await expect(controls).toHaveAttribute('data-optics', 'glass');
  await page.mouse.move(10, 10);
  await expect(controls).toHaveAttribute('data-motion', 'loop', { timeout: 10_000 });
  const timing = await page.evaluate(() => new Promise(done => {
    const intervals = [];
    let last = 0;
    const end = performance.now() + 4000;
    const frame = now => {
      if (last) intervals.push(now - last);
      last = now;
      if (now < end) requestAnimationFrame(frame);
      else {
        const sorted = [...intervals].sort((a, b) => a - b);
        done({ frames: intervals.length, averageMs: intervals.reduce((a, b) => a + b, 0) / intervals.length,
          p95Ms: sorted[Math.floor(sorted.length * 0.95)], maxMs: sorted.at(-1), over20Ms: intervals.filter(value => value > 20).length });
      }
    };
    requestAnimationFrame(frame);
  }));
  await expect(controls).toHaveAttribute('data-motion', 'loop');
  const renderer = await page.evaluate(() => {
    const gl = document.createElement('canvas').getContext('webgl2'), info = gl.getExtension('WEBGL_debug_renderer_info');
    return gl.getParameter(info ? info.UNMASKED_RENDERER_WEBGL : gl.RENDERER);
  });
  await writeFile(resolve(screenshots, 'frame-timing.json'), JSON.stringify({ ...timing, renderer, browser: browser.version() }, null, 2));
  t.diagnostic(JSON.stringify({ ...timing, renderer }));
});
