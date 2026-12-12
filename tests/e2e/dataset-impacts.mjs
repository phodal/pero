// Run via the DatasetArrival PostgreSQL integration test.
// Electron reads the same authorized control plane, not a simulated impact response.
import assert from 'node:assert/strict';
import { mkdtemp, mkdir, rm, rename, writeFile } from 'node:fs/promises';
import { tmpdir } from 'node:os';
import { join, resolve } from 'node:path';
import { expect } from '@playwright/test';
import { electron } from './electron.mjs';

const origin = new URL(process.env.PERO_DATASET_IMPACT_TEST_ORIGIN);
const token = process.env.PERO_DATASET_IMPACT_TEST_READER;
assert.equal(origin.hostname, '127.0.0.1');
assert.equal(origin.protocol, 'http:');
const ready = process.env.PERO_DATASET_IMPACT_TEST_READY;
const refreshFault = process.env.PERO_DATASET_IMPACT_TEST_REFRESH_FAULT;
assert.ok(token && ready && refreshFault);
const root = resolve(import.meta.dirname, '../..');
const profile = await mkdtemp(join(tmpdir(), 'pero-dataset-impact-ui-'));
const output = resolve(root, 'test-results/dataset-impacts');
let app;
try {
  app = await electron.launch({
    args: [...(process.platform === 'darwin' ? ['--use-mock-keychain'] : []), resolve(root, 'clients/electron')],
    cwd: root, env: { ...process.env, PERO_DESKTOP_DATA_DIR: profile, PERO_SETTINGS_PATH: join(profile, 'settings.json'),
      PERO_HISTORY_PATH: join(profile, 'history.jsonl'), PERO_ENV_FILE: '/dev/null',
      PERO_CLOUD_URL: origin.origin, PERO_CLIENT_TOKEN: token, PERO_LOCALE: process.env.PERO_TEST_DATASET_LOCALE || 'en' },
  });
  const page = await app.firstWindow();
  await app.evaluate(({ BrowserWindow }) => BrowserWindow.getAllWindows()[0].setContentSize(1440, 990));
  const snapshot = () => page.evaluate(() => window.peroDiagnostics && JSON.parse(window.peroDiagnostics.snapshot()));
  await page.waitForFunction(() => window.peroDiagnostics && !document.getElementById('loading'), undefined, {timeout: 90000});
  const click = async key => {
    let hit;
    await expect.poll(async () => {
      hit = (await snapshot())?.projectControls?.[key];
      return hit?.width > 0 && hit?.height > 0;
    }, {timeout: 30000, message: key}).toBe(true);
    await page.mouse.click(hit.x + hit.width / 2, hit.y + hit.height / 2);
  };
  await click('sidebar:open:shared:lab');
  const notices = async () => (await snapshot())?.projectDatasetImpact?.page?.notices;
  const initialNotices = Number(process.env.PERO_DATASET_IMPACT_TEST_INITIAL_NOTICES || 0);
  await expect.poll(async () => (await notices())?.length, {timeout: 30000}).toBe(initialNotices);
  await writeFile(ready, '');
  let receipt = '';
  for await (const chunk of process.stdin) receipt += chunk;
  const expected = JSON.parse(receipt);
  assert.ok(expected.affected_run.run_id);
  if (expected.lineage?.length) {
    const index = (await notices()).findIndex(item => item.to.version === expected.to.version && item.from.version === expected.from.version);
    assert.ok(index >= 0);
    expect((await notices())[index].lineage).toEqual(expected.lineage);
    await click(`dataset-impact:original:${index}`);
    await expect.poll(async () => (await snapshot()).projectDatasetImpact.run?.id).toBe(expected.affected_run.run_id);
    await mkdir(output, { recursive: true });
    await page.screenshot({path: join(output, 'ancestor-original-run.png')});
    await click(`dataset-impact:notebook:${index}`);
    const finding = async () => (await snapshot()).projectDatasetImpact?.notebook?.page?.findings?.[0];
    await expect.poll(finding, {timeout: 30000}).toMatchObject({
      id: expected.Finding.findingId, revision: expected.Finding.revision, claim: expected.Finding.claim, reviews: [],
    });
    await page.screenshot({path: join(output, 'ancestor-notebook-finding.png'), clip: {x: 1120, y: 0, width: 320, height: 740}});
    await click('dataset-finding:review:0');
    await click('dataset-finding:reason');
    await page.keyboard.type('Re-reviewed version one after version four.');
    await click('dataset-finding:reviewed');
    await expect.poll(async () => (await finding())?.reviews?.[0]?.reason).toBe('Re-reviewed version one after version four.');
    const direct = (await notices()).findIndex(item => item.to.version === expected.lineage[0] && item.from.version === expected.from.version);
    assert.ok(direct >= 0);
    await click(`dataset-impact:notebook:${index}`);
    await click(`dataset-impact:notebook:${direct}`);
    await expect.poll(async () => (await finding())?.reviews?.[0]?.reason).toBe('Desktop readback of the original Finding.');
    await click(`dataset-impact:notebook:${direct}`);
    await click(`dataset-impact:notebook:${index}`);
    await expect.poll(async () => (await finding())?.reviews?.[0]?.reason).toBe('Re-reviewed version one after version four.');
  } else {
    await verifyDirect({page, click, snapshot, expected, notices});
  }
} finally {
  await rm(refreshFault, { force: true });
  await app?.close();
  await rm(profile, { recursive: true, force: true });
}

async function verifyDirect({page, click, snapshot, expected, notices}) {
  // Do not click Refresh or re-open the tab: only live refresh may reveal v2.

  await expect.poll(async () => (await notices())?.length, {timeout: 30000}).toBe(1);
  await mkdir(output, { recursive: true });
  await page.screenshot({path: join(output, 'impact-card.png')});
  await click('dataset-impact:original:0');
  await expect.poll(async () => (await snapshot()).projectDatasetImpact.selected).toEqual({dataset: expected.dataset, version: expected.to.version});
  expect((await snapshot()).projectDatasetImpact.page.notices[0]).toMatchObject({
    dataset: expected.dataset, from: expected.from, to: expected.to, affected_run: expected.affected_run,
  });
  await expect.poll(async () => (await snapshot()).projectDatasetImpact.run, { timeout: 30000 }).toMatchObject({
    id: expected.affected_run.run_id,
    task_id: expected.affected_run.task_id,
    generation: expected.affected_run.generation,
    status: expected.run_status,
    spec: { project_id: 'lab', title: 'Inspect dataset public' },
  });
  await mkdir(output, { recursive: true });
  await page.screenshot({path: join(output, 'original-run.png')});
  const setRefresh = async status => {
    const temp = refreshFault + '.next';
    await writeFile(temp, status);
    await rename(temp, refreshFault);
  };
  if (expected.Finding) {
    const findings = async () => (await snapshot()).projectDatasetImpact?.notebook?.page;
    await click('dataset-impact:notebook:0');
    await expect.poll(async () => (await findings())?.findings?.[0], {timeout: 30000}).toMatchObject({
      id: expected.Finding.findingId, revision: expected.Finding.revision, claim: expected.Finding.claim,
      title: 'Original notebook',
    });
    expect((await snapshot()).projectDatasetImpact.run).toBeNull();
    expect((await snapshot()).projectDatasetImpact.notebook.details).toBeNull();
    await page.screenshot({path: join(output, 'notebook-finding-card.png')});
    await click('dataset-finding:details:0');
    await expect.poll(async () => (await snapshot()).projectDatasetImpact.notebook.details)
      .toEqual([expected.Finding.findingId, expected.Finding.revision]);
    await click('dataset-finding:details:0');
    await expect.poll(async () => (await snapshot()).projectDatasetImpact.notebook.details).toBeNull();
    await click('dataset-finding:review:0');
    await click('dataset-finding:reason');
    await page.keyboard.type('Desktop readback of the original Finding.');
    await click('dataset-finding:reviewed');
    await expect.poll(async () => (await findings())?.findings?.[0]?.reviews?.[0], {timeout: 30000})
      .toMatchObject({decision: 'reviewed', reason: 'Desktop readback of the original Finding.'});
    await click('dataset-impact:notebook:0');
    await click('dataset-impact:notebook:0');
    await expect.poll(async () => (await findings())?.findings?.[0]?.reviews?.length, {timeout: 30000}).toBe(2);
    await page.screenshot({path: join(output, 'notebook-review.png')});
    await click('dataset-finding:add');
    await click('dataset-finding:claim');
    await page.keyboard.type('Another observation from the frozen analysis.');
    await click('dataset-finding:limitations');
    await page.keyboard.type('A claim, not a verification verdict.');
    await setRefresh('notebook-write-503');
    await click('dataset-finding:save');
    await expect.poll(async () => (await snapshot()).projectDatasetImpact.notebook, {timeout: 30000})
      .toMatchObject({failed: true, writeRetry: true});
    await setRefresh('');
    // A successful background read must not hide recovery of the failed write.
    await expect.poll(async () => (await snapshot()).projectDatasetImpact.notebook, {timeout: 30000})
      .toMatchObject({failed: false, writeRetry: true});
    await click('dataset-finding:retry');
    await expect.poll(async () => (await findings())?.findings?.[1], {timeout: 30000}).toMatchObject({
      revision: 4, claim: 'Another observation from the frozen analysis.',
      limitations: 'A claim, not a verification verdict.', reviews: [],
    });
    expect((await findings()).findings[0].reviews).toHaveLength(2);
    // Remove the Notebook binding without changing Project access. Regular
    // Overview refresh must stop showing that Notebook while the panel stays open.
    await setRefresh('notebook-404');
    await expect.poll(async () => (await snapshot()).projectDatasetImpact?.notebook, {timeout: 30000})
      .toMatchObject({page: null, failed: true});
    expect((await snapshot()).projectDatasetImpact.page.notices).toHaveLength(1);
    await setRefresh('');
    await click('dataset-impact:refresh');
    await expect.poll(async () => (await findings())?.findings?.[0]?.id, {timeout: 30000})
      .toBe(expected.Finding.findingId);
    await click('dataset-impact:original:0');
    await expect.poll(async () => (await snapshot()).projectDatasetImpact.run?.id).toBe(expected.affected_run.run_id);
    expect((await snapshot()).projectDatasetImpact.notebook).toBeNull();
  }
  const impact = async () => (await snapshot())?.projectDatasetImpact;
  const selected = {dataset: expected.dataset, version: expected.to.version};
  await setRefresh('503');
  await expect.poll(async () => (await impact())?.stale, { timeout: 30000 }).toBe(true);
  expect(await impact()).toMatchObject({ selected, unavailable: false, run: { id: expected.affected_run.run_id } });
  const controls = (await snapshot()).projectControls;
  assert.ok(controls['dataset-impact:original:0'].y - controls['dataset-impact:refresh'].y < 120,
    'a stale badge must not collapse the section heading and push the notice down');
  await page.screenshot({path: join(output, 'stale-original-run.png')});
  await setRefresh('');
  await expect.poll(async () => (await impact())?.stale, { timeout: 30000 }).toBe(false);
  expect(await impact()).toMatchObject({ selected, run: { id: expected.affected_run.run_id } });
  await setRefresh('403');
  await expect.poll(async () => (await impact())?.unavailable, { timeout: 30000 }).toBe(true);
  expect(await impact()).toMatchObject({ page: null, selected: null, run: null, stale: false });
}
