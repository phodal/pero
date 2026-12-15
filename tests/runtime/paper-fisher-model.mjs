// Bounded Fisher model and independent-review handoff. No provider I/O except explicit live mode.
import assert from 'node:assert/strict';
import { execFile, spawn } from 'node:child_process';
import { createInterface } from 'node:readline';
import { createHash } from 'node:crypto';
import { lstat, mkdir, readFile, writeFile } from 'node:fs/promises';
import { join, resolve } from 'node:path';
import { pathToFileURL } from 'node:url';
import { promisify } from 'node:util';
import { researchExecutablePaths, researchTarget } from './research-quality/preflight.mjs';

const execute = promisify(execFile);
const root = resolve(import.meta.dirname, '../..');
const systemEnv = Object.fromEntries(['PATH', 'SYSTEMROOT'].filter(name => process.env[name])
  .map(name => [name, process.env[name]]));
const checker = join(root, 'apps/paper-agent/backend/paper_agent/fisher_verify.py');
const sha = bytes => createHash('sha256').update(bytes).digest('hex');
const bytes = async (path, max = 128 * 1024) => {
  const info = await lstat(path);
  assert(info.isFile() && info.size <= max, 'Expected a bounded, non-symlink file');
  return readFile(path);
};
const json = value => Buffer.from(JSON.stringify(value, null, 2) + '\n');
const save = (path, content) => writeFile(path, content, { flag: 'wx', mode: 0o600 });
const readJSON = async path => JSON.parse(await bytes(path));

const claims = [
  { id: 'result', ask: 'Give the within-species sum of squares for sepal length, in cm², and identify the corresponding Table III cell.' },
  { id: 'method-and-coverage', ask: 'Explain the within-group calculation and identify the Table I measurements and species included.' },
  { id: 'scope', ask: 'State what this numerical agreement establishes and what it cannot establish about the rest of the paper or independent laboratory replication.' },
];

async function frozenQuestion(evidenceDir) {
  const gate = await bytes(join(evidenceDir, 'quality-receipt.json'));
  const receipt = JSON.parse(gate);
  assert(receipt.schema === 'pero.fisher-scientific-quality.v1' && receipt.gate === 'PASS');
  const row = receipt.attempts.baseline;
  assert.match(row.attempt_id, /^[a-f0-9]{32}$/);
  assert.equal(row.artifact, 'baseline/attempts/' + row.attempt_id);
  assert.equal(row.fresh_local_execution, 'PASS');
  const artifact = join(evidenceDir, row.artifact);
  const { stdout } = await execute(process.env.PERO_RESEARCH_PYTHON || 'python3',
    ['-I', '-S', checker, '--bundle', artifact], { env: systemEnv, timeout: 20_000, maxBuffer: 128 * 1024 });
  const checked = JSON.parse(stdout);
  assert(checked.numeric_recomputation === 'PASS' && checked.result_verdict === 'REPRODUCED');
  assert(checked.attempt_id === row.attempt_id && checked.spec_id === row.spec_id);
  const [spec, selection, data, observations, manifest, pinnedChecker] = await Promise.all([
    readJSON(join(artifact, 'spec.json')), readJSON(join(artifact, 'selection.json')),
    bytes(join(artifact, 'data.csv')), bytes(join(artifact, 'observations.json')),
    readJSON(join(artifact, 'manifest.json')), bytes(checker),
  ]);
  assert.equal(sha(pinnedChecker), manifest['verify.py'], 'Checker version differs from the frozen attempt');
  assert.equal(sha(data), spec.data_sha256);
  assert.equal(sha(observations), row.observations_sha256);
  const prompt = Buffer.from([
    'Answer only the three claims below. Work from the supplied measurements and distinguish calculation from what you did not inspect.',
    'Source: R. A. Fisher (1936), The use of multiple measurements in taxonomic problems.',
    'DOI: ' + spec.doi,
    'Input: ' + spec.data_location + '. The CSV below is a reviewed transcription, not the PDF image.',
    'Result location: ' + spec.result_location + '. The original cell value and checker result are not given to you.',
    'Frozen comparison tolerance: ' + spec.comparison.tolerance + ' cm².',
    ...claims.map(({ id, ask }) => id + ': ' + ask),
    'Table I measurements (CSV):\n' + data.toString('ascii').trimEnd(),
  ].join('\n') + '\n');
  const packet = {
    schema: 'pero.fisher-model-input.v1',
    question_sha256: sha(prompt), gate_sha256: sha(gate),
    evidence: {
      artifact: row.artifact, attempt_id: row.attempt_id, spec_id: row.spec_id,
      paper_id: selection.paper_id, document_id: selection.document_id,
      annotation_id: selection.annotation.id, doi: spec.doi,
      pdf_sha256: spec.pdf_sha256, anchor: selection.annotation.anchor,
      data_sha256: spec.data_sha256, comparison: spec.comparison,
      observations_sha256: row.observations_sha256, pipeline_sha256: spec.pipeline_digest,
      interpreter_sha256: spec.interpreter_digest,
      checker_sha256: sha(pinnedChecker), checker_report_sha256: sha(stdout),
    },
    claims,
  };
  return { packet, prompt, checkerReport: Buffer.from(stdout) };
}

export async function prepare(evidence, target) {
  const { packet, prompt } = await frozenQuestion(evidence);
  await mkdir(target, { mode: 0o700 });
  await save(join(target, 'input.json'), json(packet));
  await save(join(target, 'question.txt'), prompt);
  return packet;
}

async function prepared(evidence, target) {
  const value = await frozenQuestion(evidence);
  assert.deepEqual(await readJSON(join(target, 'input.json')), value.packet, 'Frozen packet/evidence changed');
  assert.deepEqual(await bytes(join(target, 'question.txt')), value.prompt, 'Frozen question changed');
  return value;
}

async function ensureUnanswered(target) {
  for (const path of ['answer.txt', 'answer.json', 'checker-report.json', 'review-template.json']) {
    assert(await lstat(join(target, path)).then(() => false, error => {
      if (error.code !== 'ENOENT') throw error;
      return true;
    }), 'This frozen directory already has answer evidence; prepare a new one for a new run');
  }
}

async function writeAnswer(target, frozen, answer, acquisition) {
  assert(Buffer.isBuffer(answer) && answer.length <= 32 * 1024
    && new TextDecoder('utf-8', { fatal: true }).decode(answer).trim(), 'Answer must be bounded nonblank UTF-8');
  const binding = {
    input_sha256: sha(json(frozen.packet)), answer_sha256: sha(answer),
    acquisition_sha256: sha(json(acquisition)), ...frozen.packet.evidence,
  };
  await save(join(target, 'answer.txt'), answer);
  await save(join(target, 'checker-report.json'), frozen.checkerReport);
  await save(join(target, 'answer.json'), json({
    schema: 'pero.fisher-model-answer.v1', binding, acquisition, review: 'pending_human_review',
  }));
  await save(join(target, 'review-template.json'), json({
    schema: 'pero.fisher-human-review.v1', binding, reviewer: '',
    decisions: claims.map(({ id }) => ({ id, verdict: null, reason: '' })),
  }));
}

export async function attach(evidence, target, inputAnswer) {
  const frozen = await prepared(evidence, target);
  await ensureUnanswered(target);
  await writeAnswer(target, frozen, await bytes(inputAnswer, 32 * 1024),
    { mode: 'imported_answer', provider_execution: 'not_verified' });
}

// The test seam accepts a loopback provider with an explicit fixture label;
// the public CLI only calls this after researchTarget and an explicit opt-in.
export async function runWithHarness(target, agent, { provider, model, credential, mode }, prompt) {
  const run = join(target, 'harness');
  await mkdir(run, { mode: 0o700 });
  const workspace = join(run, 'workspace');
  const audit = join(run, 'attempts.log');
  await mkdir(workspace, { mode: 0o700 });
  await save(audit, '');
  // No --workspace flag: the existing ACP binary does not mount native file
  // tools. Session cwd is an empty directory, with no client capabilities/MCP.
  const options = ['--endpoint', provider.href, '--model', model, '--api-key-env', 'DEEPSEEK_API_KEY',
    '--session-dir', join(run, 'sessions'), '--pdf-renderer', '-',
    '--approval', 'ask', '--max-requests', '1', '--max-retries', '0', '--max-turn-steps', '1',
    '--max-tokens', '1536', '--disable-thinking', '--http-attempt-audit', audit];
  const child = spawn(agent, options, {
    cwd: workspace, env: { ...systemEnv, HOME: run, USERPROFILE: run, DEEPSEEK_API_KEY: credential },
    stdio: ['pipe', 'pipe', 'ignore'], windowsHide: true,
  });
  const ended = new Promise(done => {
    child.once('error', () => done(null));
    child.once('close', done);
  });
  child.stdin.on('error', () => {}); // Early exit is observed by the reader/close result.
  const lines = createInterface({ input: child.stdout });
  const output = lines[Symbol.asyncIterator]();
  const timer = setTimeout(() => child.kill('SIGKILL'), 90_000);
  let answer = '', id = 0, sessionId;
  async function call(method, params) {
    const current = ++id;
    child.stdin.write(JSON.stringify({ jsonrpc: '2.0', id: current, method, params }) + '\n');
    for (;;) {
      const next = await output.next();
      assert(!next.done && Buffer.byteLength(next.value) <= 64 * 1024, 'Incomplete or oversized ACP reply');
      const message = JSON.parse(next.value);
      if (message.id === current && !message.method) {
        assert(message.result && !message.error, 'ACP request failed');
        return message.result;
      }
      assert(message.id === undefined, 'Fisher accepts no client-side tool or approval requests');
      const update = message.params?.update;
      if (message.method !== 'session/update' || message.params.sessionId !== sessionId || !update) continue;
      assert(!['tool_call', 'tool_call_update'].includes(update.sessionUpdate), 'Fisher accepts no provider tool calls');
      if (update.sessionUpdate === 'agent_message_chunk' && update.content?.type === 'text') {
        answer += update.content.text;
        assert(Buffer.byteLength(answer) <= 32 * 1024, 'Fisher answer exceeded the local cap');
      }
    }
  }
  try {
    const initial = await call('initialize', { protocolVersion: 1, clientCapabilities: {} });
    assert.equal(initial.protocolVersion, 1);
    ({ sessionId } = await call('session/new', { cwd: workspace, mcpServers: [] }));
    assert(typeof sessionId === 'string' && sessionId);
    const completed = await call('session/prompt', { sessionId, prompt: [{ type: 'text', text: prompt }] });
    assert.equal(completed.stopReason, 'end_turn');
    assert(!answer.includes(credential), 'Provider output contains the local credential');
    child.stdin.end();
    assert.equal(await ended, 0, 'Fisher Harness exited unsuccessfully');
  } catch {
    // Keep the attempt audit on all outcomes, never expose provider/child errors.
    child.kill('SIGKILL');
    await ended;
    throw Error('Fisher Harness run failed; inspect the local attempt count before retrying');
  } finally {
    clearTimeout(timer);
    lines.close();
  }
  assert.equal((await bytes(audit)).toString(), 'attempt\n', 'Expected exactly one audited provider attempt');
  return { answer: Buffer.from(answer), acquisition: { mode, provider: provider.origin, model, session_id: sessionId, provider_requests: 1 } };
}

async function live(evidence, target) {
  assert(process.env.PERO_FISHER_MODEL_LIVE === '1', 'Separate provider, public-data and spending approval required; set PERO_FISHER_MODEL_LIVE=1 only after authorization');
  const credential = process.env.DEEPSEEK_API_KEY;
  assert(credential, 'Configure the existing provider credential securely');
  assert(process.env.DEEPSEEK_BASE_URL, 'Set the explicitly approved HTTPS provider target');
  const { provider, model } = researchTarget(process.env);
  const { agent } = researchExecutablePaths(root, process.env);
  const frozen = await prepared(evidence, target);
  await ensureUnanswered(target);
  const { answer, acquisition } = await runWithHarness(target, agent,
    { provider, model, credential, mode: 'live_provider' }, frozen.prompt.toString('utf8'));
  await writeAnswer(target, frozen, answer, acquisition);
}

export async function recordReview(evidence, target, reviewPath) {
  const frozen = await prepared(evidence, target);
  const fullAnswer = await bytes(join(target, 'answer.txt'), 32 * 1024);
  const checkerReport = await bytes(join(target, 'checker-report.json'));
  assert.deepEqual(checkerReport, frozen.checkerReport, 'Checker report changed');
  const answer = await readJSON(join(target, 'answer.json'));
  const binding = { input_sha256: sha(json(frozen.packet)), answer_sha256: sha(fullAnswer),
    acquisition_sha256: sha(json(answer.acquisition)), ...frozen.packet.evidence };
  assert.deepEqual(answer.binding, binding, 'Exact answer/evidence binding changed');
  const review = await readJSON(reviewPath);
  assert.equal(review.schema, 'pero.fisher-human-review.v1');
  assert.deepEqual(review.binding, binding, 'Review does not concern this answer and its frozen evidence');
  assert(typeof review.reviewer === 'string' && review.reviewer.trim() && review.reviewer.length <= 200,
    'Supply an independent reviewer name; it is self-declared, not authenticated');
  assert(Array.isArray(review.decisions) && review.decisions.length === claims.length
    && new Set(review.decisions.map(row => row.id)).size === claims.length
    && claims.every(({ id }) => review.decisions.some(row => row.id === id
      && ['supported', 'unsupported', 'insufficient_evidence'].includes(row.verdict)
      && typeof row.reason === 'string' && row.reason.trim() && row.reason.length <= 2000)),
  'Each claim must have a unique decision and reason grounded in its evidence');
  await save(join(target, 'recorded-review.json'), json({
    schema: 'pero.fisher-recorded-review.v1', identity: 'self_declared_independent_human',
    review, acquisition: answer.acquisition,
  }));
}

async function main() {
  const [action, evidenceArg, targetArg, inputArg, ...extra] = process.argv.slice(2);
  assert(['prepare', 'attach-answer', 'live', 'record-review'].includes(action) && evidenceArg && targetArg
    && Boolean(inputArg) === ['attach-answer', 'record-review'].includes(action) && extra.length === 0,
  'Usage: node tests/runtime/paper-fisher-model.mjs prepare|attach-answer|live|record-review <quality-output> <handoff-dir> [answer-or-review-file]');
  const evidence = resolve(evidenceArg), target = resolve(targetArg);
  if (action === 'prepare') await prepare(evidence, target);
  else if (action === 'attach-answer') await attach(evidence, target, resolve(inputArg));
  else if (action === 'live') await live(evidence, target);
  else await recordReview(evidence, target, resolve(inputArg));
  console.log(JSON.stringify({ action, target }));
}

if (process.argv[1] && import.meta.url === pathToFileURL(resolve(process.argv[1])).href) {
  main().catch(error => {
    console.error(error instanceof assert.AssertionError ? error.message : error.message.split('\n')[0]);
    process.exitCode = 1;
  });
}
