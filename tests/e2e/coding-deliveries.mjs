import assert from 'node:assert/strict';
import { createHash, randomUUID } from 'node:crypto';
import { spawn } from 'node:child_process';
import { once } from 'node:events';
import { createServer, request } from 'node:http';
import { mkdir, mkdtemp, rm } from 'node:fs/promises';
import { join, resolve } from 'node:path';
import { expect } from '@playwright/test';
import { electron } from './electron.mjs';

const root = resolve(import.meta.dirname, '../..');
const [binary, output] = process.argv.slice(2).map(path => resolve(path));
assert(binary && output && process.env.PERO_TEST_DATABASE_URL, 'Use an isolated PostgreSQL database and the Go server binary.');
const database = new URL(process.env.PERO_TEST_DATABASE_URL);
assert(['', '127.0.0.1', 'localhost', '[::1]'].includes(database.hostname), 'The fixture database must be local.');
assert(database.searchParams.getAll('host').every(host => host.startsWith('/')), 'A host override must be a local Unix socket.');
await mkdir(output, { recursive: true });
const profile = await mkdtemp(join(output, 'desktop-profile-'));
const operator = randomUUID();
const control = spawn(binary, [], {
  env: { ...process.env, PERO_DATABASE_URL: database.toString(), PERO_OPERATOR_TOKEN: operator, PERO_LISTEN: '127.0.0.1:0' },
  stdio: ['ignore', 'ignore', 'pipe'],
});
const controlExit = once(control, 'exit');
let log = '';
control.stderr.on('data', chunk => { log += chunk; });
let origin;
let app;
let page;
let connectionFixture;
const snapshot = () => page.evaluate(() => JSON.parse(window.peroDiagnostics.snapshot()));

async function api(path, token, payload, key = '', method = payload ? 'POST' : 'GET') {
  const result = await fetch(origin + path, {
    method,
    headers: { Authorization: 'Bearer ' + token, 'Content-Type': 'application/json', ...(key && { 'Idempotency-Key': key }) },
    body: payload ? JSON.stringify(payload) : undefined,
  });
  assert.ok(result.ok, `Request failed with status ${result.status} for ${path}`);
  return result.json();
}

async function publishReviewedDelivery(endpoint, project, owner, operator) {
  const reviewer = await api('/api/v1/clients', operator, { name: 'Delivery reviewer', projects: [project] });
  const projectWorker = await api('/api/v1/workers', operator, { name: 'Evidence Worker', projects: [project] });
  const stages = {};
  const worker = '/api/worker/v1';
  const base = '7f4425c9'.repeat(5);
  const patch = 'diff --git a/api.py b/api.py\n+def archive(id): ...\n';
  const digest = content => createHash('sha256').update(content).digest('hex');
  async function complete(stage, tags = []) {
    const task = await api('/api/v1/tasks', operator, {
      title: 'Evidence ' + stage, prompt: 'Produce an output', acceptance: 'Retain the output',
      project_id: project, workspace_key: 'task-inbox', agent_id: 'fixture', tags,
    }, project + '-evidence-' + stage);
    const run = await api('/api/v1/tasks/' + task.id + '/dispatch', operator, { worker_id: projectWorker.worker.id }, task.id);
    const instance_id = 'delivery-fixture';
    const claim = await api(worker + '/claims', projectWorker.token, { request_id: stage, instance_id });
    assert.equal(claim.run.id, run.id);
    await api(worker + '/runs/' + run.id + '/complete', projectWorker.token, {
      instance_id, generation: run.generation, outcome: 'succeeded',
    });
    stages[stage] = { task_id: task.id, run_id: run.id, generation: run.generation };
  }
  await complete('analysis');
  await complete('implementation');
  const manifest = { title: 'Reviewed archive and restore', base_sha: base, analysis: stages.analysis, implementation: stages.implementation };
  const delivery = await api(endpoint, owner, manifest, 'reviewed-delivery');
  const route = endpoint + '/' + delivery.id;
  const publish = (kind, run, content) => api(route + '/evidence/' + kind, owner,
    { run, base_sha: base, sha256: digest(content), content }, '', 'PUT');
  await publish('proposal', stages.analysis, 'Archive and restore the Task Inbox.');
  await publish('candidate', stages.implementation, patch);
  await api(route + '/review', reviewer.token, { approved: true, base_sha: base, patch_sha256: digest(patch) });
  await complete('verification', ['delivery:' + delivery.id, 'candidate-sha256:' + digest(patch)]);
  await api(route, owner, { ...manifest, verification: stages.verification }, '', 'PUT');
  await publish('report', stages.verification, JSON.stringify({
    passed: true, base_sha: base, patch_sha256: digest(patch), checks: ['HTTP', 'SQLite'],
  }, null, 2));
  return delivery;
}

async function bounds(key) {
  let hit;
  await expect.poll(async () => {
    hit = (await snapshot()).projectControls[key];
    return hit?.width ?? 0;
  }, { timeout: 30000, message: 'Visible Project control ' + key }).toBeGreaterThan(0);
  return hit;
}

async function click(key) {
  const hit = await bounds(key);
  await page.mouse.click(hit.x + hit.width / 2, hit.y + hit.height / 2);
}

try {
  await expect.poll(() => {
    assert.equal(control.exitCode, null, log);
    origin = log.match(/listening on (127\.0\.0\.1:\d+)/)?.[1];
    return origin;
  }, { timeout: 20000 }).toBeTruthy();
  origin = 'http://' + origin;
  const project = 'delivery-' + randomUUID().slice(0, 8);
  const other = project + '-other';
  const account = await api('/api/v1/clients', operator, { name: 'Project collaborator', projects: [project, other] });
  const outsider = await api('/api/v1/clients', operator, {
    name: 'Separate account', projects: [other],
  });
  const stages = {};
  for (const [stage, worker, agent] of [
    ['analysis', 'Mac Studio', 'dsh-go'],
    ['implementation', 'MacBook Pro', 'codex-acp'],
    ['verification', 'Verification runner', 'dsh-go'],
  ]) {
    const { worker: machine } = await api('/api/v1/workers', operator, { name: worker, projects: [project] });
    const task = await api('/api/v1/tasks', operator, {
      title: stage, prompt: 'Exercise delivery projection', acceptance: 'Retain exact Run',
      project_id: project, workspace_key: 'task-inbox', agent_id: agent,
    }, project + '-' + stage);
    const run = await api('/api/v1/tasks/' + task.id + '/dispatch', operator, { worker_id: machine.id }, task.id);
    stages[stage] = { task_id: task.id, run_id: run.id, generation: run.generation };
  }
  const endpoint = '/api/client/v1/projects/' + project + '/coding-deliveries';
  const delivery = await api(endpoint, account.token, {
    title: 'Archive and restore tasks', base_sha: '7f4425c9'.repeat(5), ...stages,
  }, 'archive-and-restore');
  const reviewedDelivery = await publishReviewedDelivery(endpoint, project, account.token, operator);
  // Change the active identity at the loopback HTTP seam. The test covers
  // delivery cache isolation independently of the runner's OS keychain.
  let activeToken = account.token;
  connectionFixture = createServer((incoming, outgoing) => {
    if (incoming.headers.authorization !== `Bearer ${account.token}`) {
      outgoing.writeHead(401).end();
      return;
    }
    const upstream = request(origin + incoming.url, {
      method: incoming.method,
      headers: { ...incoming.headers, authorization: `Bearer ${activeToken}` },
    }, response => {
      outgoing.writeHead(response.statusCode, response.headers);
      response.pipe(outgoing);
    });
    upstream.on('error', () => outgoing.destroy());
    incoming.pipe(upstream);
  });
  connectionFixture.listen(0, '127.0.0.1');
  await once(connectionFixture, 'listening');
  const fixtureOrigin = `http://127.0.0.1:${connectionFixture.address().port}`;
  app = await electron.launch({
    args: [...(process.platform === 'darwin' ? ['--use-mock-keychain'] : []), resolve(root, 'clients/electron')],
    cwd: root,
    env: { ...process.env, PERO_DESKTOP_DATA_DIR: profile, PERO_SETTINGS_PATH: join(profile, 'settings.json'),
      PERO_HISTORY_PATH: join(profile, 'history.jsonl'), PERO_CLOUD_URL: fixtureOrigin, PERO_CLIENT_TOKEN: account.token, PERO_LOCALE: 'en' },
  });
  page = await app.firstWindow();
  await app.evaluate(({ BrowserWindow }) => BrowserWindow.getAllWindows()[0].setContentSize(1400, 900));
  await page.waitForFunction(() => window.peroDiagnostics &&
    (!document.getElementById('loading') || document.querySelector('#loading[role="alert"]')), undefined, { timeout: 90000 });
  assert.equal(await page.locator('#loading').count(), 0, 'Desktop Workbench failed to open');
  await click('sidebar:open:shared:' + project);
  const splitter = await bounds('agent:splitter');
  const x = splitter.x + splitter.width / 2;
  const y = splitter.y + splitter.height / 2;
  if (x > 800) {
    await page.mouse.move(x, y);
    await page.mouse.down();
    await page.mouse.move(780, y, { steps: 8 });
    await page.mouse.up();
    await expect.poll(async () => (await bounds('agent:splitter')).x).toBeLessThan(800);
  }
  await click('tab:delivery.title');
  await click('delivery:record:' + delivery.id);
  for (const ref of Object.values(stages)) await bounds('delivery:run:' + ref.run_id);
  const runId = stages.analysis.run_id;
  await bounds(`delivery:status:${runId}:queued`);
  await api('/api/v1/tasks/' + stages.analysis.task_id + '/cancel', operator, {});
  await click('delivery:refresh');
  await bounds(`delivery:status:${runId}:cancelled`);
  const savedProject = (await snapshot()).selectedProject;
  assert.match(savedProject, /^research:/);
  await click('sidebar:open:shared:' + other);
  await expect.poll(async () => {
    const { selectedProject } = await snapshot();
    return selectedProject?.startsWith('research:') && selectedProject !== savedProject;
  }).toBe(true);
  await click('tab:delivery.title');
  await expect.poll(async () => (await snapshot()).projectTab).toBe('deliveries');
  await bounds('delivery:empty');
  await click('sidebar:open:' + savedProject);
  await expect.poll(async () => {
    const { selectedProject, projectTab } = await snapshot();
    return [selectedProject, projectTab];
  }).toEqual([savedProject, 'deliveries']);
  await click('delivery:record:' + delivery.id);
  await bounds(`delivery:status:${runId}:cancelled`);
  await click('delivery:record:' + reviewedDelivery.id);
  for (const [kind, file] of [['proposal', 'proposal.md'], ['candidate', 'candidate.patch'],
    ['approval', 'approval.json'], ['report', 'verified.json']]) {
    await click('delivery:evidence:' + kind);
    await bounds('delivery:preview:' + file);
  }
  await page.screenshot({ path: join(output, 'coding-delivery.png'), scale: 'css' });
  activeToken = outsider.token;
  await page.evaluate(() => window.pero.remoteCommand({ action: 'remote_refresh' }));
  await expect.poll(async () => (await snapshot()).remote.state.identity?.id, {
    timeout: 15000, message: 'The Desktop observed the second Project client',
  }).toBe(outsider.client.id);
  await expect.poll(async () => {
    const controls = (await snapshot()).projectControls;
    return Boolean(controls['delivery:record:' + delivery.id] || controls['delivery:record:' + reviewedDelivery.id] ||
      controls['delivery:run:' + runId] || controls['delivery:preview:verified.json']);
  }).toBe(false);
  console.log('Desktop retained three exact Runs through refresh and Project switching, opened all four evidence previews, and cleared the Project on account change.');
} catch (error) {
  await page?.screenshot({ path: join(output, 'coding-delivery-failure.png'), scale: 'css' }).catch(() => {});
  throw error;
} finally {
  try {
    await app?.close();
  } finally {
    if (connectionFixture) {
      const closed = once(connectionFixture, 'close');
      connectionFixture.close();
      connectionFixture.closeAllConnections();
      await closed;
    }
    if (control.exitCode === null) control.kill();
    await controlExit;
    await rm(profile, { recursive: true, force: true, maxRetries: 3 });
  }
}
