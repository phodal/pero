import { test } from 'node:test';
import { expect } from '@playwright/test';
import { ontologyApp } from './fixtures/ontology-app.mjs';
import { QM9 } from './fixtures/ontology-host.mjs';

const { open } = ontologyApp();

test('class instances keep same-label candidates and stable objects distinct and open by exact identity', async t => {
  const { page } = await open(t);
  await page.getByRole('tab', { name: '本体结构' }).click();
  await page.getByRole('button', { name: '数据集', exact: true }).click();
  const instances = page.getByRole('region', { name: '项目实例' });
  const qm9 = instances.getByRole('listitem').filter({ has: page.getByRole('button', { name: 'QM9', exact: true }) });
  await expect(qm9).toHaveCount(2);
  await expect(qm9.filter({ hasText: '未对齐候选' })).toHaveCount(1);
  await qm9.filter({ hasText: QM9 }).getByRole('button').click();
  const pane = page.getByRole('region', { name: '对象页' });
  await expect(pane.getByRole('heading', { name: 'QM9', exact: true })).toBeVisible();
  await expect(pane.locator('.pero-inspector-status')).toContainText('已核实身份');
});
