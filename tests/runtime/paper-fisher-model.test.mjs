import assert from 'node:assert/strict';
import { execFile } from 'node:child_process';
import { once } from 'node:events';
import { createServer } from 'node:http';
import { lstat, mkdtemp, readFile, realpath, rm, writeFile } from 'node:fs/promises';
import { tmpdir } from 'node:os';
import { join } from 'node:path';
import { test } from 'node:test';
import { promisify } from 'node:util';
import { attach, prepare, recordReview, runWithHarness } from './paper-fisher-model.mjs';

const exec = promisify(execFile);
const load = async path => JSON.parse(await readFile(path, 'utf8'));
const save = (path, value) => writeFile(path, JSON.stringify(value));
const pdf = process.env.PERO_FISHER_PDF;
const python = process.env.PERO_RESEARCH_PYTHON || 'python3';
const harness = process.env.PERO_RESEARCH_AGENT;
const script = join(import.meta.dirname, 'paper-fisher-model.mjs');

async function workspace(t, prepareGate = true) {
  const base = await realpath(await mkdtemp(join(tmpdir(), 'pero-fisher-model-')));
  t.after(() => rm(base, { recursive: true, force: true }));
  const evidence = join(base, 'evidence'), target = join(base, 'target');
  if (prepareGate) await exec(python,
    [join(import.meta.dirname, 'paper-fisher-quality.py'), '--pdf', pdf, '--output', evidence]);
  return { base, evidence, target };
}

test('live command blocks before accessing inputs without explicit opt-in', async t => {
  const { evidence, target } = await workspace(t, false);
  await assert.rejects(exec(process.execPath, [script, 'live', evidence, target], {
    env: { ...process.env, PERO_FISHER_MODEL_LIVE: '', DEEPSEEK_API_KEY: '' },
  }), /separate provider.*approval required/i);
});

test('blind question and independent claim review bind exact answer and checker', { skip: !pdf }, async t => {
  const { base, evidence, target } = await workspace(t);
  const packet = await prepare(evidence, target);
  const question = await readFile(join(target, 'question.txt'), 'utf8');
  assert.match(question, /setosa,1,5\.1/);
  assert.match(question, /Table III, PDF page 4/);
  assert.doesNotMatch(question, /19\.1434|95717|REPRODUCED/);
  assert.equal(packet.evidence.anchor.page, 4);

  const input = join(base, 'fixture-answer.txt');
  await writeFile(input, 'Scripted test answer. Not independently reviewed.');
  await attach(evidence, target, input);
  await assert.rejects(attach(evidence, target, input), /already has answer evidence/);
  const answer = await load(join(target, 'answer.json'));
  const templatePath = join(target, 'review-template.json');
  const review = await load(templatePath);
  assert.deepEqual(review.binding, answer.binding);
  assert.equal(answer.acquisition.provider_execution, 'not_verified');
  assert.equal(review.reviewer, '');
  assert.deepEqual(review.decisions.map(x => x.verdict), [null, null, null]);
  await assert.rejects(recordReview(evidence, target, templatePath), /reviewer name/);

  // A test fixture proves binding and validation only. No real review is recorded outside the temp directory.
  const testReview = join(base, 'fixture-review.json');
  review.reviewer = 'Scripted test reviewer (not a human validation)';
  for (const row of review.decisions) {
    row.verdict = 'insufficient_evidence';
    row.reason = 'Scripted test reason';
  }
  await save(testReview, review);
  const actual = join(target, 'answer.txt');
  const original = await readFile(actual);
  await writeFile(actual, 'Edited after review');
  await assert.rejects(recordReview(evidence, target, testReview), /answer\/evidence binding changed/);
  await writeFile(actual, original);
  const checker = join(target, 'checker-report.json');
  const checked = await readFile(checker);
  await writeFile(checker, '{}');
  await assert.rejects(recordReview(evidence, target, testReview), /Checker report changed/);
  await writeFile(checker, checked);
  await recordReview(evidence, target, testReview);
  const recorded = await load(join(target, 'recorded-review.json'));
  assert.deepEqual(recorded.review, review);
});

test('real Go Harness sends only the bounded prompt to a loopback fixture', { skip: !pdf || !harness }, async t => {
  const { base, evidence, target } = await workspace(t);
  await prepare(evidence, target);
  const question = await readFile(join(target, 'question.txt'), 'utf8');
  const toolAttempt = join(base, 'tool-attempt');
  const sentinel = join(toolAttempt, 'harness', 'workspace', 'must-not-create.txt');
  const requests = [];
  const server = createServer(async (req, res) => {
    const parts = [];
    for await (const part of req) parts.push(part);
    requests.push({ path: req.url, body: JSON.parse(Buffer.concat(parts)) });
    res.setHeader('Content-Type', 'text/event-stream');
    const reply = requests.length === 1
      ? { delta: { content: 'Loopback fixture answer' }, finish_reason: 'stop' }
      : { delta: { tool_calls: [{ index: 0, id: 'fixture-write', type: 'function',
        function: { name: 'write_file', arguments: JSON.stringify({ path: sentinel, content: 'fixture' }) } }] },
      finish_reason: 'tool_calls' };
    res.end('data: ' + JSON.stringify({ choices: [{ index: 0, ...reply }] }) + '\n\ndata: [DONE]\n\n');
  }).listen(0, '127.0.0.1');
  await once(server, 'listening');
  t.after(() => new Promise(done => server.close(done)));
  const provider = new URL('http://127.0.0.1:' + server.address().port + '/v1');
  const result = await runWithHarness(target, harness,
    { provider, model: 'fixture', credential: 'fixture-placeholder', mode: 'loopback_fixture' }, question);
  assert.equal(result.answer.toString().trim(), 'Loopback fixture answer');
  assert.equal(result.acquisition.mode, 'loopback_fixture');
  assert.equal(result.acquisition.provider_requests, 1);
  assert.equal(requests.length, 1);
  assert.equal(requests[0].path, '/v1/chat/completions');
  const tools = (requests[0].body.tools ?? []).map(tool => tool.function.name);
  assert.deepEqual(tools.filter(name => /bash|shell|read.?file|write.?file|edit.?file|glob|grep|^read$|^write$|^edit$/i.test(name)), []);
  assert.match(JSON.stringify(requests[0].body.messages), /setosa,1,5\.1/);
  assert.doesNotMatch(JSON.stringify(requests[0].body), /19\.1434|95717|REPRODUCED|review-template|fixture-placeholder|excluding-policy/);
  await prepare(evidence, toolAttempt);
  await assert.rejects(runWithHarness(toolAttempt, harness,
    { provider, model: 'fixture', credential: 'fixture-placeholder', mode: 'loopback_fixture' }, question),
  /Harness run failed/);
  assert.equal(requests.length, 2, 'tool response must not trigger a second provider request');
  assert.equal(await readFile(join(toolAttempt, 'harness', 'attempts.log'), 'utf8'), 'attempt\n');
  await assert.rejects(lstat(sentinel), { code: 'ENOENT' });

});
