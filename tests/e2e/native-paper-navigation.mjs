// Native Workbench sidebar and Paper destination smoke. No provider, model,
// seeded user data or outbound literature search is used by the probe.
import { spawn, execFileSync } from 'node:child_process';
import { access, copyFile, mkdir, mkdtemp, readFile, realpath, rm, writeFile } from 'node:fs/promises';
import { resolve } from 'node:path';
import { tmpdir } from 'node:os';
import assert from 'node:assert/strict';

const root = resolve(import.meta.dirname, '../..');
const target = resolve(root, process.env.CARGO_TARGET_DIR || 'target');
const temp = await mkdtemp(resolve(tmpdir(), 'pero-paper-navigation-'));
const out = resolve(root, process.env.PERO_NATIVE_PAPER_NAV_OUTPUT || 'test-results/native-paper-navigation');
const binary = resolve(temp, 'pero-native');
let child;
try {
  await mkdir(out, { recursive: true });
  await copyFile(resolve(root, process.env.PERO_NATIVE_PAPER_BINARY || resolve(target, 'debug/pero-native')), binary);
  const host = resolve(root, process.env.PERO_NATIVE_HOST || resolve(target, 'debug/pero-host'));
  const builtinApps = resolve(root, process.env.PERO_BUILTIN_APPS_ROOT || 'apps');
  const appEntry = resolve(builtinApps, 'paper-agent/dist/index.html');
  await access(appEntry).catch(() => {
    throw new Error(`Missing Paper build: ${appEntry}. Build Paper or set PERO_BUILTIN_APPS_ROOT.`);
  });
  if (process.platform === 'darwin') execFileSync('/usr/bin/codesign', ['--force', '--sign', '-', binary], { stdio: 'pipe' });
  const data = resolve(temp, 'data');
  const envFile = resolve(temp, 'empty.env');
  const receipt = resolve(out, 'result.json');
  const venv = process.env.PERO_NATIVE_PAPER_VENV && await realpath(process.env.PERO_NATIVE_PAPER_VENV);
  await mkdir(data);
  await writeFile(envFile, '');
  await writeFile(resolve(data, 'settings.json'), JSON.stringify(venv ? { app_python: { default: venv } } : {}));
  await rm(receipt, { force: true });
  const env = {
    ...process.env,
    PERO_NATIVE_EPHEMERAL_SECRETS: '1', PERO_NATIVE_BUNDLED: '1',
    PERO_NATIVE_HOST: host, PERO_NATIVE_DATA_DIR: data, PERO_ENV_FILE: envFile,
    PERO_BUILTIN_APPS_ROOT: builtinApps, PERO_BUILTIN_APPS: 'paper-agent', PERO_REQUIRED_APPS: '', PERO_LOCALE: 'zh-CN',
  };
  let log = '';
  child = spawn(binary, ['--verify-apps', receipt, 'paper-navigation'], { cwd: root, env, stdio: ['ignore', 'pipe', 'pipe'] });
  child.stdout.on('data', chunk => { log += chunk; });
  child.stderr.on('data', chunk => { log += chunk; });
  const timeout = setTimeout(() => child.kill('SIGKILL'), 90000);
  const exit = await new Promise((resolveExit, reject) => {
    child.once('error', reject);
    child.once('exit', (code, signal) => resolveExit({ code, signal }));
  }).finally(() => clearTimeout(timeout));
  await writeFile(resolve(out, 'native.log'), log);
  assert.equal(exit.signal, null, log);
  assert.equal(exit.code, 0, log);
  const result = JSON.parse(await readFile(receipt, 'utf8'));
  assert.equal(result.passed, true, JSON.stringify(result));
  assert.equal(result.removedOnExit, true);
  assert.equal(result.collapseKeepsPage, true);
  assert.equal(result.expandRestoresDestinations, true);
  assert.deepEqual(result.visited, [
    'paper-sidebar-discover', 'paper-sidebar-results', 'paper-sidebar-programs', 'paper-sidebar-library',
  ]);
  console.log(JSON.stringify(result));
} finally {
  if (child?.exitCode === null) child.kill();
  await rm(temp, { recursive: true, force: true });
}
