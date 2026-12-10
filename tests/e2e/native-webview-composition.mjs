// Visible macOS-only Wry/GPUI acceptance; run against the opt-in native-probe target.
import assert from 'node:assert/strict';
import {spawn} from 'node:child_process';
import {createServer} from 'node:http';
import {mkdir, mkdtemp, readFile, writeFile} from 'node:fs/promises';
import {tmpdir} from 'node:os';
import {resolve} from 'node:path';

assert.equal(process.platform, 'darwin', 'The official NativeView compositor is macOS-only');
const root = resolve(import.meta.dirname, '../..');
const temp = await mkdtemp(resolve(tmpdir(), 'pero-native-composition-'));
const receipt = resolve(temp, 'result.json');
const out = resolve(root, 'test-results/native-webview-composition');
await mkdir(out, {recursive: true});
const server = createServer((_, response) => {
  response.setHeader('Content-Type', 'text/html; charset=utf-8');
  response.end(`<!doctype html><html><head><title>Pero composition fixture</title>
<style>html{background:#f9ba4c}body{margin:12px}input{width:170px}</style></head>
<body><input aria-label="Retained text">
<script>window.clicks=0;document.addEventListener('click',()=>window.clicks++);</script></body></html>`);
});
await new Promise(done => server.listen(0, '127.0.0.1', done));
const binary = resolve(root, 'target/debug/pero-native');
const child = spawn(binary, ['--verify-webview-composition', `http://127.0.0.1:${server.address().port}/`, receipt], {
  cwd: root,
  env: {...process.env, PERO_ENV_FILE: '/dev/null', PERO_NATIVE_BUNDLED: '1', PERO_NATIVE_DATA_DIR: temp},
  stdio: ['ignore', 'pipe', 'pipe'],
});
let log = '';
child.stdout.on('data', bytes => { log += bytes; });
child.stderr.on('data', bytes => { log += bytes; });
const timer = setTimeout(() => child.kill('SIGKILL'), 45_000);
try {
  const exit = await new Promise((done, reject) => {
    child.once('error', reject);
    child.once('exit', (code, signal) => done({code, signal}));
  });
  const result = JSON.parse(await readFile(receipt, 'utf8'));
  await writeFile(resolve(out, 'result.json'), JSON.stringify(result, null, 2));
  assert.equal(result.passed, true, JSON.stringify(result));
  assert.deepEqual(exit, {code: 0, signal: null});
  console.log('Visible WKWebView: fixed viewport clipped, GPUI menu won hit testing, original page regained focus.');
} finally {
  clearTimeout(timer);
  await writeFile(resolve(out, 'native.log'), log);
  await new Promise(done => server.close(done));
}
