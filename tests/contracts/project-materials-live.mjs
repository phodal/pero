// Opt-in: real repository, publisher, docs and a live ACP model.
import assert from 'node:assert/strict';
import { spawn } from 'node:child_process';
import { cp, mkdir, mkdtemp, readFile, rm, writeFile } from 'node:fs/promises';
import { tmpdir } from 'node:os';
import { basename, join, resolve } from 'node:path';
import { createInterface } from 'node:readline';

assert.equal(process.env.PERO_PROJECT_MATERIALS_LIVE, '1', 'Opt in to real source and model calls');
const root = resolve(import.meta.dirname, '../..');
const home = await mkdtemp(join(tmpdir(), 'pero-project-materials-'));
const projectId = 'battery-models';
const settings = join(home, 'settings.json');
const registry = join(home, 'agents.json');
const source = join(home, 'paper-source');
const output = join(root, 'test-results/project-materials');
await mkdir(join(source, 'dist'), { recursive: true });
await cp(join(root, 'apps/paper-agent/backend'), join(source, 'backend'), {
  recursive: true, filter: path => basename(path) !== '__pycache__',
});
const bootstrap = process.env.PERO_PROJECT_MATERIALS_LIVE_BOOTSTRAP;
if (bootstrap) await cp(bootstrap, join(source, 'backend/live_bootstrap.py'));
await writeFile(join(source, 'dist/index.html'), '<title>Paper live acceptance</title>');
await writeFile(join(source, 'app.json'), JSON.stringify({
  schemaVersion: 1, name: 'paper-agent', version: '0.1.0', displayName: 'Paper',
  permissions: { host: ['agent'] }, contributes: { panels: [{ id: 'main', title: 'Paper', entry: 'dist/index.html' }] },
  backend: { type: 'python', entry: bootstrap ? 'backend/live_bootstrap.py' : 'backend/server.py' },
}));
await writeFile(settings, JSON.stringify({ workbench: { research_projects: [{
  id: projectId, title: 'Battery model sources',
  goal: 'Understand the PyBaMM modelling method, architecture and tutorial evidence.', resources: [],
}] } }));
const endpoint = process.env.PERO_PROJECT_MATERIALS_ENDPOINT;
const model = process.env.PERO_PROJECT_MATERIALS_MODEL;
if (endpoint) assert(model, 'Set the model used by the explicit endpoint');
await writeFile(registry, JSON.stringify([{ id: 'live-analyst', name: 'Live ACP analyst',
  command: endpoint ? join(root, 'target/debug/pero-agent-acp') : process.env.PERO_PROJECT_MATERIALS_AGENT || 'codex-acp',
  args: endpoint ? ['--endpoint', endpoint, '--model', model, '--api-key-env',
    process.env.PERO_PROJECT_MATERIALS_KEY_ENV || 'AGENT_PROVIDER_API_KEY',
    '--disable-streaming', '--disable-thinking', '--max-requests', '8', '--max-tokens', '2048', '--max-retries', '1',
    '--session-dir', join(home, 'sessions')] : [],
  model: endpoint ? undefined : model,
}]));

const env = { ...process.env, PERO_SETTINGS_PATH: settings, PERO_HISTORY_PATH: join(home, 'history.jsonl'),
  PERO_AGENTS_FILE: registry, PERO_ENV_FILE: join(home, 'no-env'),
  PERO_APPS_ROOT: join(home, 'apps'), PERO_BUILTIN_APPS_ROOT: '', PERO_REQUIRED_APPS: '', PERO_BUILTIN_APPS: '' };
for (const key of ['PERO_CLOUD_URL', 'PERO_CLIENT_TOKEN', 'PERO_OPERATOR_TOKEN']) delete env[key];
const modelEvents = [];
let host;

function startHost() {
  const child = spawn(join(root, 'target/debug/pero-host'), ['--stdio'], { cwd: home, env, stdio: ['pipe', 'pipe', 'inherit'] });
  const events = [];
  const waiters = new Set();
  const closed = new Promise(done => child.once('close', done));
  const send = value => child.stdin.write(JSON.stringify(value) + '\n');
  createInterface({ input: child.stdout }).on('line', line => {
    const event = JSON.parse(line);
    events.push(event);
    if (event.kind === 'session_update' && event.data?.sessionUpdate === 'tool_call')
      modelEvents.push({ title: event.data.title, id: event.data.toolCallId });
    if (event.kind === 'permission' && /project_materials/i.test(JSON.stringify(event.data.toolCall ?? event.data.tool_call ?? {}))) {
      const option = event.data.options.find(option => option.kind === 'allow_once');
      if (option) send({ action: 'permission', thread_id: event.thread_id, request_id: event.data.permission_id, option_id: option.optionId });
    }
    for (const accept of waiters) if (accept(event)) waiters.delete(accept);
  });
  const wait = (predicate, label, timeout = 120_000) => new Promise((done, reject) => {
    const accept = event => {
      if (!predicate(event)) return false;
      clearTimeout(timer); done(event); return true;
    };
    const timer = setTimeout(() => {
      waiters.delete(accept);
      reject(Error(`${label}: ${JSON.stringify(events.slice(-8).map(({ kind, text, data }) => ({
        kind, text: text?.slice(0, 350), stop: data?.stopReason,
      })))}`));
    }, timeout);
    if (!events.some(accept)) waiters.add(accept);
  });
  const request = async (value, reply) => {
    const id = crypto.randomUUID();
    const handle = wait(event => event.request_id === id && reply(event), value.method + ' ' + (value.action ?? ''), 45_000);
    send({ ...value, ...(value.method === 'apps' || value.method === 'automation' ? { id } : { request_id: id }) });
    const event = await handle;
    if (event.kind.endsWith('_error') || event.data?.ok === false)
      throw Error(event.data?.error || event.text);
    return event.data?.ok ? event.data.value : event.data;
  };
  return { wait, request, send, close() { child.stdin.end(); return closed; } };
}

const project = (action, extra) => host.request({ method: 'project_agent', action, ...extra }, event => /^project_agent(?:_error)?$/.test(event.kind));
const app = (action, extra) => host.request({ method: 'apps', action, ...extra }, event => event.kind === 'apps_result');
const automation = () => host.request({ method: 'automation', command: { action: 'query' } }, event => /^automation_(result|error)$/.test(event.kind));
const material = (kind, extra = {}) => host.request({ method: 'project_sources', request: { kind, projectId, ...extra } }, event => event.kind === 'project_sources_result');
const ontology = () => app('project-ontology', { name: 'research-ontology', request: { operation: 'view', projectId } });

try {
  host = startHost();
  await host.wait(event => event.kind === 'ready', 'Host ready', 20_000);
  await app('install', { path: source });
  await app('enable', { name: 'paper-agent' });
  await app('install', { path: join(root, 'apps/research-ontology') });
  await app('enable', { name: 'research-ontology' });
  const start = await project('start', { project_id: projectId, agent_id: 'live-analyst' });
  const primary = start.selected_thread;
  await host.wait(event => event.kind === 'session_ready' && event.thread_id === primary, 'ACP Agent ready', 35_000);
  await project('followup', { thread_id: primary, prompt:
    'Save https://github.com/pybamm-team/PyBaMM and its cited paper and docs in this project. Call project_materials with operation ingest. Return the receipt and let its Automation analyze the sources.' });
  const save = await host.wait(event => event.kind === 'project_materials_saved' && event.text === projectId
    || ['turn_finished', 'session_error', 'session_auth_required'].includes(event.kind)
      && event.thread_id === primary, 'Real material save');
  if (save.kind !== 'project_materials_saved') {
    const current = await project('snapshot', { project_id: projectId });
    const session = current.sessions.find(session => session.thread_id === primary);
    assert.fail(JSON.stringify({ event: save.kind, error: session?.error || save.text, result: session?.result.slice(0, 1000) }));
  }
  const { sources } = await material('list');
  assert.equal(sources.length, 3, JSON.stringify(sources));
  const stored = await Promise.all(sources.map(async ({ id }) => (await material('read', { id })).source));
  const repo = stored.find(item => item.source.material.kind === 'github');
  const paper = stored.find(item => item.source.material.kind === 'paper');
  assert.match(repo.source.material.revision, /^[a-f0-9]{40}$/);
  assert.match(paper.source.material.revision, /10\.5334\/jors\.309/);
  assert.equal(repo.source.material.related.length, 2);
  for (const edge of repo.source.material.related)
    assert(stored.some(item => item.source.id === edge.id && item.sha256 === edge.sha256));
  console.log('Saved real GitHub README, paper, and docs with exact related material references.');

  let run, snapshot;
  const deadline = Date.now() + 180_000;
  while (Date.now() < deadline) {
    snapshot = await automation();
    run = snapshot.state.requests.find(request => request.definition.method.kind === 'project_materials');
    if (run && ['completed', 'failed', 'cancelled', 'not_started', 'reconcile'].includes(run.status.kind)) break;
    await new Promise(done => setTimeout(done, 400)); // Poll the real scheduler.
  }
  const analysis = snapshot?.evidence.observations.find(row => row.execution_id === run?.execution_id && row.record.materialAnalysis)?.record.materialAnalysis;
  if (run && run.status.kind !== 'completed') {
    const history = (await readFile(join(home, 'history.jsonl'), 'utf8')).trim().split('\n').map(JSON.parse);
    const response = history.filter(event => event.thread_id === run.execution_id
      && event.data?.sessionUpdate === 'agent_message_chunk').map(event => event.data.content.text).join('');
    console.error('Material analysis output:', response.slice(0, 4000));
  }
  assert.equal(run?.status.kind, 'completed', JSON.stringify({ status: run?.status, analysis, attention: snapshot?.attention }));
  assert(analysis?.assertionIds.length, 'The actual model returned no supported assertions');
  const savedOntology = await ontology();
  assert(savedOntology.assertions.some(assertion => assertion.evidence.source.id === paper.source.id),
    'A candidate should cite the saved paper itself');
  for (const assertion of savedOntology.assertions) {
    assert(analysis.assertionIds.includes(assertion.id));
    assert.equal(assertion.decision, null);
    const evidence = assertion.evidence.source;
    assert.equal(evidence.kind, 'material');
    const source = stored.find(item => item.source.id === evidence.id && item.sha256 === evidence.sha256);
    assert(source);
    assert.equal(Buffer.from(source.source.content).subarray(evidence.startByte, evidence.endByte).toString(), assertion.evidence.quote);
  }
  await host.close();
  host = startHost();
  await host.wait(event => event.kind === 'ready', 'Host restart', 20_000);
  const restored = await automation();
  assert.equal(restored.state.requests.filter(request => request.definition.method.kind === 'project_materials').length, 1);
  assert.deepEqual((await material('list')).sources, sources);
  assert.deepEqual((await ontology()).assertions, savedOntology.assertions);
  await mkdir(output, { recursive: true });
  await writeFile(join(output, 'live.json'), JSON.stringify({
    sourceTransport: bootstrap ? 'live custom transport through isolated Paper bootstrap' : 'Paper public metadata transport',
    model,
    toolCalls: modelEvents, sources, links: repo.source.material.related, runId: run.id, project: savedOntology.project,
    executionId: run.execution_id, status: run.status.kind, assertions: savedOntology.assertions, restored: true,
  }, null, 2));
  console.log(`Automation ${run.id} saved ${analysis.assertionIds.length} pending assertions. Reopened after Host restart.`);
} finally {
  await host?.close();
  await rm(home, { recursive: true, force: true });
}
