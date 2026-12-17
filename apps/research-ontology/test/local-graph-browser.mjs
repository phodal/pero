import assert from 'node:assert/strict';
import { test } from 'node:test';
import { expect } from '@playwright/test';
import { ontologyApp } from './fixtures/ontology-app.mjs';
import { MEASUREMENTS } from './fixtures/ontology-host.mjs';

const { open } = ontologyApp();
const canvasData = page => page.locator('[data-graph]').evaluate(node => {
  const cy = node._cyreg.cy, focused = cy.nodes('.focused');
  return {focus: focused.id(), nodes: cy.nodes().map(item => item.id()), edges: cy.edges().map(item => item.data())};
});

test('local graph opens on exact neighbors; clicking a claim opens only its evidence and Escape returns focus', async t => {
  const { page, shot, appearance } = await open(t, {init: `(() => {
    window.sourceRequests = [];
    window.addEventListener('message', ({data}) => {
      if (data?.type !== 'pero:app:sdk' || data.operation !== 'open-research-source') return;
      window.sourceRequests.push(data.input.href);
      window.postMessage({type: 'pero:app:sdk-result', id: data.id, ok: true}, '*');
    });
  })();`});
  const graph = page.getByRole('region', {name: '关系图画布'});
  const tray = page.getByRole('complementary', {name: '原文证据'});
  await expect(page.getByRole('heading', {name: 'Measurements', exact: true})).toBeVisible();
  await expect(tray).toHaveCount(0);
  await expect.poll(async () => (await canvasData(page)).focus).toBe('object:' + MEASUREMENTS);
  const local = await canvasData(page);
  assert.equal(local.nodes.length, 4);
  assert.equal(local.edges.length, 3);
  assert.ok(local.edges.every(edge => edge.source === local.focus || edge.target === local.focus));
  const point = await page.locator('[data-graph]').evaluate(node => {
    const edge = node._cyreg.cy.edges().filter(item => item.data('pending')).first();
    const at = edge.renderedMidpoint(), box = node.getBoundingClientRect();
    return { x: at.x + box.left, y: at.y + box.top };
  });
  await page.mouse.click(point.x, point.y);
  await expect(tray.locator('blockquote')).toContainText('Unlike QM9');
  await expect(tray).toContainText('Measurements 比较 QM9');
  await shot('local-graph-zh.png');
  await tray.getByRole('button', {name: '查看原文'}).click();
  await expect.poll(() => page.evaluate(() => window.sourceRequests)).toEqual([
    'pero-app-location://paper-agent/main/paper/paper-graph-transformer/pdf/pdf-main/' + '3b'.repeat(32) + '/page/4',
  ]);
  await page.keyboard.press('Escape');
  await expect(tray).toHaveCount(0);
  await expect(graph).toBeFocused();

  await page.getByRole('button', {name: '选择关系'}).click();
  await page.getByRole('option', {name: /Graph Transformer 使用 Measurements/}).click();
  await expect(tray).toContainText('Graph Transformer 使用 Measurements');
  await expect(tray).not.toContainText('Unlike QM9');
  await appearance('zh-CN', true);
  await page.setViewportSize({width: 640, height: 760});
  await shot('local-graph-narrow-dark.png');
  await tray.getByRole('button', {name: '关闭证据'}).click();
  await expect(tray).toHaveCount(0);

  const search = page.getByRole('searchbox', {name: '搜索对象'});
  await search.fill('Measurements');
  const results = page.locator('.ontology-local-matches');
  await expect(results.getByRole('button')).toHaveCount(2);
  await results.getByRole('button', {name: /同名候选/}).click();
  await expect.poll(async () => (await canvasData(page)).focus).toBe('label:["dataset","Measurements"]');
  await expect(tray).toHaveCount(0);
  await page.getByRole('button', {name: '完整图谱'}).click();
  await expect(page.getByRole('complementary', {name: '关系'})).toBeVisible();
});

test('native presentation gets only the selected relation and quote with the frozen page', async t => {
  const { page, post } = await open(t, {init: `(() => {
    window.citationRequests = [];
    window.addEventListener('message', ({data}) => {
      if (data?.type !== 'pero:app:sdk' || data.operation !== 'open-research-source') return;
      window.citationRequests.push(data.input);
      window.postMessage({type: 'pero:app:sdk-result', id: data.id, ok: true}, '*');
    });
  })();`});
  await post({type: 'pero:app:context', context: {locale: 'zh-CN', dark: false, active: true, ontologyCitation: true}});
  await page.getByRole('button', {name: '选择关系'}).click();
  await page.getByRole('option', {name: /Measurements 比较 QM9/}).click();
  const tray = page.getByRole('complementary', {name: '原文证据'});
  const quote = await tray.locator('blockquote').textContent();
  await tray.getByRole('button', {name: '查看原文'}).click();
  await expect.poll(() => page.evaluate(() => window.citationRequests)).toEqual([{
    href: 'pero-app-location://paper-agent/main/paper/paper-graph-transformer/pdf/pdf-main/' + '3b'.repeat(32) + '/page/4',
    citation: {relation: 'Measurements 比较 QM9', quote},
  }]);
});
