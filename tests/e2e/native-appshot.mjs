// Opt-in Native GPUI draft acceptance with a test-owned external window.
import assert from 'node:assert/strict';
import { execFileSync, spawn } from 'node:child_process';
import { once } from 'node:events';
import { existsSync } from 'node:fs';
import { mkdir, mkdtemp, readFile, realpath, rename, rm, writeFile } from 'node:fs/promises';
import { tmpdir } from 'node:os';
import { dirname, resolve } from 'node:path';
import { computerFixture, waitFor } from '../fixtures/computer-app.mjs';

const pick = process.env.PERO_NATIVE_PICK_PROBE;
if (pick) assert(['send','arrow','attach','composer','cancel','live','full'].includes(pick));
const bundle = process.env.PERO_NATIVE_APPSHOT_APP;
const app = bundle || (pick && resolve(import.meta.dirname, '../../target/debug/pero-native'));
const physical = process.env.PERO_NATIVE_APPSHOT_PHYSICAL === '1';
assert(process.platform === 'darwin' && app, 'Set PERO_NATIVE_APPSHOT_APP to a signed Native probe app.');
assert(!(pick && physical));
const installed = await realpath(app);
if (bundle) for (const signed of [installed, resolve(dirname(installed), 'Pero Computer Use.app')]) {
  execFileSync('/usr/bin/codesign', ['--verify', '--strict', '--deep', signed]);
}
const root = resolve(import.meta.dirname, '../..');
const run = await mkdtemp(resolve(tmpdir(), 'pero-native-appshot-'));
const profile = resolve(run, 'profile');
const workspace = resolve(run, 'workspace');
const agents = resolve(run, 'agents.json');
const receipt = resolve(run, 'appshot.json');
const acpLog = resolve(run, 'acp.jsonl');
let fixture, child, secondary;
try {
  await Promise.all([mkdir(profile), mkdir(workspace)]);
  await writeFile(resolve(profile, 'settings.json'), JSON.stringify({ chat_agent: 'appshot-fixture' }));
  await writeFile(agents, JSON.stringify([{ id: 'appshot-fixture', name: 'Appshot fixture', command: process.execPath,
    args: [resolve(root, 'tests/fixtures/session-preparation.mjs'), 'appshot-fixture', acpLog] }]));
  fixture = await computerFixture(root, run, false, { name: 'PeroNativeAppshot', background: true });
  child = spawn(bundle ? resolve(installed, 'Contents/MacOS/pero-native') : installed, ['--verify-apps', receipt, 'appshot'], {
    cwd: workspace, stdio: ['ignore', 'ignore', 'inherit'],
    env: {
      ...process.env, PERO_NATIVE_DATA_DIR: profile, PERO_NATIVE_APPSHOT_WORKSPACE: workspace,
      PERO_NATIVE_EPHEMERAL_SECRETS: '1', PERO_ENV_FILE: '/dev/null', PERO_AGENTS_FILE: agents,
      PERO_LOCALE: 'en',
    },
  });
  const exited = once(child, 'exit');
  const deadline = setTimeout(() => child.kill('SIGTERM'), physical ? 310_000 : 40_000);
  try {
    await waitFor(() => {
      if (existsSync(receipt)) return true;
      assert(child.exitCode === null && child.signalCode === null,
        `Native Appshot exited before its draft was ready (${child.exitCode ?? child.signalCode})`);
      return existsSync(resolve(run, 'appshot.ready'));
    }, 'Native image-capable draft', 36_000);
    if (!existsSync(receipt)) {
      if (pick === 'live') {
        secondary = await computerFixture(root, run, true, { name: 'PeroSecondPick', background: true, arguments: ['second-pick'] });
        await secondary.activate();
      }
      await fixture.activate();
      await waitFor(async () => {
        const state = await fixture.state();
        return state.active && state.keyWindow && state.foregroundPID === fixture.pid;
      }, 'Appshot key window');
      if (physical) {
        console.log('With “Pero Computer Fixture” in front, press Control+Shift+Command+7 once.');
      } else {
        if (pick === 'live') {
          const { X, Y } = (await fixture.state()).cgFrame;
          const other = (await secondary.state()).cgFrame;
          assert(other.X + 76 < X || other.X + 76 >= X + 600 || other.Y + 85 < Y || other.Y + 85 >= Y + 472, "Second target must be visible outside the primary window");
          await writeFile(resolve(run, 'appshot.point'), JSON.stringify([[X + 76, Y + 85], [other.X + 76, other.Y + 85]]));
        }
        // The probe consumes this signal as soon as it exists.
        const capture = resolve(run, 'appshot.capture');
        await writeFile(capture + '.tmp', String(fixture.pid));
        await rename(capture + '.tmp', capture);
      }
    }
    assert.deepEqual(await exited, [0, null]);
  } finally { clearTimeout(deadline); }
  const result = JSON.parse(await readFile(receipt, 'utf8'));
  assert.equal(result.passed, true, result.error);
  const calls = (await readFile(acpLog, 'utf8')).trim().split('\n').map(line => JSON.parse(line));
  assert(calls.some(call => call.method === 'session/new'));
  const prompts = calls.filter(call => call.method === 'session/prompt');
  if (pick) assert.equal((await fixture.state()).count, 0, 'Selection clicked through to the original app');
  if (pick === 'cancel' || pick === 'full') {
    assert.equal(prompts.length, 0);
    assert.equal(result.draft, 'Original Appshot draft');
    assert.equal(result.attachments, pick === 'full' ? 16 : 0);
  } else if (['send','arrow','live'].includes(pick)) {
    assert.equal(prompts.length, 1);
    const blocks = prompts[0].params.prompt;
    assert.equal(blocks[0].text, pick === 'live' ? '问' : 'what');
    if (pick === 'live') {
      assert.equal((await secondary.state()).count, 0);
      assert.equal(blocks.filter(b => b.type === 'image').length, 2);
      assert.match(blocks[3].resource.text, /screen-pick:.*\n\nIncrement$/);
    }
    const selection = blocks[1].resource.text;
    assert.match(selection, pick === 'live' ? /screen-pick:.*\n\nSecond$/ : /screen-pick:.*\n\nIncrement$/);
    assert.doesNotMatch(selection, /Fixture text|Gesture canvas/);
    const png = Buffer.from(blocks[2].data, 'base64');
    assert(png.readUInt32BE(16) < 300 && png.readUInt32BE(20) < 100);
    assert.match(result.reply, pick === 'live' ? /问/ : /what/);
  } else {
    assert.equal(prompts.length, 0);
    assert.equal(result.draft, 'Original Appshot draft');
    assert.equal(result.image?.label, 'Pero Computer Fixture');
    assert.equal(result.image?.mimeType, pick ? 'image/png' : 'image/jpeg');
    assert.equal(Buffer.from(result.image.data, 'base64').readUInt16BE(), pick ? 0x8950 : 0xffd8);
    assert.match(result.text, pick ? /^Increment$/ : /Increment/);
  }
  console.log('Native capture passed:', pick || (physical ? 'physical Appshot' : 'Appshot'));
} finally {
  child?.kill();
  await secondary?.close();
  await fixture?.close();
  await rm(run, { recursive: true, force: true, maxRetries: 5 });
}
