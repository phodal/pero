// Opt-in macOS drag test. Uses a separate AppKit receiver, never System Settings.
import assert from 'node:assert/strict';
import { execFileSync, spawn } from 'node:child_process';
import { existsSync } from 'node:fs';
import { mkdir, mkdtemp, realpath, rename, rm, writeFile } from 'node:fs/promises';
import { tmpdir } from 'node:os';
import { dirname, resolve } from 'node:path';
import { waitFor } from '../fixtures/computer-app.mjs';

assert(process.platform === 'darwin' && process.env.PERO_COMPUTER_NATIVE === '1',
  'PERO_COMPUTER_NATIVE=1 is required. This test moves the pointer.');
const root = resolve(import.meta.dirname, '../..');
const bundle = process.env.PERO_NATIVE_APPSHOT_APP;
const app = await realpath(bundle || resolve(root, 'target/debug/pero-native'));
const helper = await realpath(resolve(dirname(app), 'Pero Computer Use.app'));
const run = await mkdtemp(resolve(tmpdir(), 'pero-drop-'));
const profile = resolve(run, 'profile');
const agents = resolve(run, 'agents.json');
const receiver = resolve(run, 'receiver');
let child;
try {
  execFileSync('swiftc', [resolve(root, 'tests/fixtures/computer-drop.swift'), '-o', receiver]);
  await mkdir(profile);
  await writeFile(resolve(profile, 'settings.json'), JSON.stringify({ chat_agent: 'appshot-fixture' }));
  await writeFile(agents, JSON.stringify([{ id: 'appshot-fixture', name: 'Appshot fixture', command: process.execPath,
    args: [resolve(root, 'tests/fixtures/session-preparation.mjs'), 'appshot-fixture', resolve(run, 'acp.jsonl')] }]));
  child = spawn(bundle ? resolve(app, 'Contents/MacOS/pero-native') : app,
    ['--verify-apps', resolve(run, 'appshot.json'), 'appshot'], {
      cwd: run, stdio: ['ignore', 'ignore', 'inherit'],
      env: { ...process.env, PERO_NATIVE_PICK_PROBE: 'setup', PERO_NATIVE_DATA_DIR: profile,
        PERO_NATIVE_APPSHOT_WORKSPACE: run, PERO_NATIVE_EPHEMERAL_SECRETS: '1',
        PERO_ENV_FILE: '/dev/null', PERO_AGENTS_FILE: agents },
    });
  await waitFor(() => {
    assert(child.exitCode === null && child.signalCode === null, 'Native probe exited before setup');
    return existsSync(resolve(run, 'appshot.ready'));
  }, 'Native probe', 30_000);
  await writeFile(resolve(run, 'trigger'), String(child.pid));
  await rename(resolve(run, 'trigger'), resolve(run, 'appshot.capture'));
  execFileSync(receiver, [String(child.pid), helper], { timeout: 12_000, stdio: 'inherit' });
} finally {
  child?.kill();
  await rm(run, { recursive: true, force: true, maxRetries: 5 });
}
