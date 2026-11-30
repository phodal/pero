// Launch the actual portable GPUI package from a clean home outside the checkout.
import { spawn, execFileSync } from 'node:child_process';
import { cpSync, mkdtempSync, mkdirSync, readFileSync, writeFileSync, rmSync, realpathSync } from 'node:fs';
import { resolve, join } from 'node:path';
import { tmpdir } from 'node:os';
import assert from 'node:assert/strict';
const root = resolve(import.meta.dirname, '../..');
const packageRoot = resolve(root, process.env.PERO_NATIVE_PACKAGE_DIR ?? 'target/native-package');
const source = join(packageRoot, 'Pero.app');
const scratch = mkdtempSync(join(tmpdir(), 'pero-native-installation-'));
const output = join(root, 'test-results/native-package');
mkdirSync(output, { recursive: true });
const app = join(scratch, 'Pero.app');
cpSync(source, app, { recursive: true, verbatimSymlinks: true });
const payload = join(app, 'Contents/Resources/app');
const executable = join(app, 'Contents/MacOS/pero-native');
const node = join(payload, 'bin/node');
const python = realpathSync(join(payload, 'runtime/python/bin/python3'));
const computer = join(scratch, 'Pero Computer Use.app');
cpSync(join(packageRoot, 'Pero Computer Use.app'), computer, { recursive: true, verbatimSymlinks: true });
execFileSync('/usr/bin/codesign', ['--verify', '--strict', computer]);
const helperId = execFileSync('/usr/bin/plutil', ['-extract', 'CFBundleIdentifier', 'raw', join(computer, 'Contents/Info.plist')], { encoding: 'utf8' }).trim();
assert.equal(helperId, 'com.openpero.computer-use');
const env = { ...process.env, HOME: scratch, PATH: '/usr/bin:/bin', DEVELOPER_DIR: join(scratch, 'no-developer-tools'),
  PERO_NATIVE_DATA_DIR: join(scratch, 'data'), PERO_NATIVE_EPHEMERAL_SECRETS: '1', PERO_ENV_FILE: '/dev/null' };
for (const key of ['PERO_NATIVE_HOST', 'PERO_ADAPTER_NODE', 'PERO_AGENT_ROOT', 'PERO_BUILTIN_APPS_ROOT', 'PERO_BUILTIN_APPS', 'PERO_REQUIRED_APPS', 'DEEPSEEK_API_KEY', 'GH_TOKEN', 'GITHUB_TOKEN']) delete env[key];
for (const name of ['codex-acp', 'claude-agent-acp']) assert.ok(execFileSync(node, [join(payload, 'adapters', `${name}.mjs`), '--version'], { cwd: scratch, env, timeout: 30000 }).toString().trim());
execFileSync('/usr/bin/codesign', ['--verify', '--strict', python]);
const pythonInfo = JSON.parse(execFileSync(python, ['-I', '-S', '-c',
  'import asyncio, json, platform, sys; print(json.dumps({"executable": sys.executable, "version": platform.python_version()}))',
], { cwd: scratch, env, timeout: 10_000, encoding: 'utf8' }));
assert.equal(pythonInfo.executable, python);
const receipt = join(scratch, 'receipt.json');
const child = spawn(executable, ['--verify-installation', receipt], { cwd: scratch, env, stdio: ['ignore', 'pipe', 'pipe'] });
let log = '';
child.stdout.on('data', chunk => log += chunk);
child.stderr.on('data', chunk => log += chunk);
const timeout = setTimeout(() => child.kill('SIGKILL'), 60000);
try {
  const exit = await new Promise((done, reject) => { child.once('error', reject); child.once('exit', (code, signal) => done({ code, signal })); });
  writeFileSync(join(output, 'native.log'), log);
  assert.equal(exit.signal, null, log);
  assert.equal(exit.code, 0, log);
  assert.doesNotMatch(log, /\bEPIPE\b/, log);
  const result = JSON.parse(readFileSync(receipt, 'utf8'));
  assert.equal(result.passed, true, JSON.stringify(result));
  assert.equal(result.researchWorkspace, true);
  assert.equal(result.computer.enabled, false);
  assert.match(result.computer.status.message, /^Permission owner: Pero Computer Use\./);
  assert.equal(result.root, realpathSync(payload));
  const product = JSON.parse(readFileSync(join(payload, 'products/pero.json'), 'utf8'));
  assert.deepEqual(result.apps, product.apps);
  writeFileSync(join(output, 'smoke.json'), JSON.stringify({ ...result, python: pythonInfo }, null, 2) + '\n');
  console.log('Portable Native passed: GPUI window and bundled Research Workspace, Host, Node, adapters, Apps and CPython from a clean profile.');
} finally { clearTimeout(timeout); child.kill(); rmSync(scratch, { recursive: true, force: true }); }
