/**
 * Opt-in: dispatch protocol-ready agent envelopes through the REAL product
 * Electron window (desktop/src/main/product.ts → protocol.handle('pero-app') →
 * DesktopApps.serve), from an App iframe fetch('/host/capability').
 * Fake only the Host agentrun boundary. Not part of normal CI.
 *
 *   node scripts/ci/protocol-ready-electron-product.mjs
 *
 * Evidence lands under a per-run mkdtemp (or PERO_PROTOCOL_READY_RUN_DIR).
 * Only the Electron pid started here is closed.
 */
import { _electron } from '@playwright/test';
import { build } from 'esbuild';
import { mkdirSync, mkdtempSync, readFileSync, writeFileSync, cpSync, existsSync } from 'node:fs';
import { tmpdir } from 'node:os';
import { dirname, join, resolve } from 'node:path';
import { fileURLToPath } from 'node:url';
import { productShellStyle } from '../build/shell-style.mjs';
import { assertDesktopAccess } from '../../tests/e2e/electron.mjs';
import { closeOwnedElectron } from '../../tests/e2e/owned-electron-close.mjs';

const root = resolve(dirname(fileURLToPath(import.meta.url)), '../..');
const runDir = process.env.PERO_PROTOCOL_READY_RUN_DIR
  ? resolve(process.env.PERO_PROTOCOL_READY_RUN_DIR)
  : mkdtempSync(join(tmpdir(), 'pero-protocol-ready-product-'));
const evidenceDir = join(runDir, 'evidence');
mkdirSync(evidenceDir, { recursive: true });
const evidencePath = join(evidenceDir, 'electron-product.json');
const hostLog = join(evidenceDir, 'host-commands.jsonl');
const profile = join(runDir, 'profile');
const distribution = join(runDir, 'distribution');
mkdirSync(join(distribution, 'desktop/dist'), { recursive: true });
mkdirSync(join(distribution, 'bin'), { recursive: true });
mkdirSync(profile, { recursive: true });

const hostName = process.platform === 'win32' ? 'pero-host.exe' : 'pero-host';
const realHost = process.env.PERO_TEST_HOST_BINARY
  || resolve(root, 'target/debug', hostName);
if (!existsSync(realHost)) {
  throw new Error(`Missing Host binary at ${realHost}. Build with npm run build:host (or set PERO_TEST_HOST_BINARY).`);
}

const quote = (value) => "'" + value.replace(/'/g, "'\\''") + "'";
if (process.platform === 'win32') {
  cpSync(realHost, join(distribution, 'bin', hostName));
} else {
  const wrapped = join(distribution, 'bin', hostName);
  writeFileSync(wrapped, '#!/bin/sh\nexec ' + [
    process.execPath,
    resolve(root, 'tests/fixtures/protocol-ready-host.mjs'),
    realHost,
    hostLog,
  ].map(quote).join(' ') + '\n', { mode: 0o755 });
}

await build({
  entryPoints: {
    product: resolve(root, 'desktop/src/main/product.ts'),
    'product-preload': resolve(root, 'desktop/src/product/preload.ts'),
  },
  outdir: join(distribution, 'desktop/dist'),
  outExtension: { '.js': '.cjs' },
  bundle: true,
  platform: 'node',
  format: 'cjs',
  external: ['electron'],
  logLevel: 'silent',
});
const shell = await build({
  entryPoints: [resolve(root, 'desktop/src/product/shell.ts')],
  bundle: true,
  platform: 'browser',
  format: 'iife',
  write: false,
  logLevel: 'silent',
});
const style = productShellStyle(root);
writeFileSync(
  join(distribution, 'desktop/dist/product.html'),
  `<!doctype html><html><head><meta charset="utf-8"><style>${style}</style></head><body><script>${shell.outputFiles[0].text}</script></body></html>`,
);
writeFileSync(join(distribution, 'package.json'), JSON.stringify({ main: 'desktop/dist/product.cjs' }));
writeFileSync(join(distribution, 'product.json'), JSON.stringify({
  schemaVersion: 1,
  id: 'com.openpero.protocolready',
  name: 'Protocol Ready',
  version: '1.0.0',
  shell: 'app',
  apps: ['paper-agent'],
  entry: { app: 'paper-agent', panel: 'main' },
  python: 'system',
  chat: false,
}));

const appDir = join(distribution, 'apps/paper-agent');
mkdirSync(join(appDir, 'dist'), { recursive: true });
writeFileSync(join(appDir, 'app.json'), JSON.stringify({
  schemaVersion: 1,
  name: 'paper-agent',
  version: '1.0.0',
  displayName: 'Paper Agent',
  permissions: { host: ['agent'] },
  contributes: { panels: [{ id: 'main', title: 'Paper Agent', entry: 'dist/index.html' }] },
}));
writeFileSync(join(appDir, 'dist/index.html'), `<!doctype html>
<html><head><meta charset="utf-8"><title>Paper Agent</title></head>
<body><h1>Protocol Ready Fixture</h1>
<script>parent.postMessage({type:'pero:app:ready'},'*');</script>
</body></html>`);

assertDesktopAccess();
const env = {
  ...process.env,
  PERO_DESKTOP_DATA_DIR: profile,
  PERO_LOCALE: 'en',
  PERO_TEST_BACKGROUND: '1',
  PERO_PROTOCOL_READY_EVIDENCE: evidencePath,
};
delete env.ELECTRON_RUN_AS_NODE;

const electronApp = await _electron.launch({
  args: [...(process.platform === 'darwin' ? ['--use-mock-keychain'] : []), distribution],
  cwd: root,
  env,
});
const electronPid = electronApp.process().pid;
const startedPids = [electronPid];
let evidence;
try {
  const page = await electronApp.firstWindow();
  const deadline = Date.now() + 60000;
  let connected = false;
  let productName = '';
  while (Date.now() < deadline) {
    try {
      const context = await page.evaluate(async () => await window.product.connect());
      connected = !!context.connected;
      productName = context.product?.name || '';
      if (connected) break;
    } catch { /* shell still booting */ }
    await new Promise((resolve) => setTimeout(resolve, 200));
  }
  if (!connected) throw new Error('product window did not become connected');
  while (Date.now() < deadline) {
    const ready = page.frames().some((item) => item.url().startsWith('pero-app://paper-agent'));
    if (ready) break;
    await new Promise((resolve) => setTimeout(resolve, 200));
  }
  const frame = page.frames().find((item) => item.url().startsWith('pero-app://paper-agent'));
  if (!frame) throw new Error('paper-agent App iframe did not open in the product window');
  const windowMeta = {
    title: productName || await page.title(),
    url: page.url(),
    frameUrl: frame.url(),
  };

  const corpus = JSON.parse(readFileSync(resolve(root, 'protocol/fixtures/protocol-ready/corpus.json'), 'utf8'));
  const cases = corpus.dispatch.filter((item) => item.id === 'agent-status' || item.id === 'agent-start-stays-local');
  const results = [];
  for (const item of cases) {
    const before = existsSync(hostLog) ? readFileSync(hostLog, 'utf8').trim().split('\n').filter(Boolean).length : 0;
    const response = await frame.evaluate(async (body) => {
      const reply = await fetch('/host/capability', {
        method: 'POST',
        headers: { 'Content-Type': 'application/json' },
        body: JSON.stringify(body),
      });
      return { status: reply.status, payload: await reply.json(), url: reply.url, origin: location.origin };
    }, item.body);
    const lines = existsSync(hostLog)
      ? readFileSync(hostLog, 'utf8').trim().split('\n').filter(Boolean).map((line) => JSON.parse(line))
      : [];
    const hostCalls = lines.slice(before);
    const agentrun = hostCalls.find((entry) => entry.kind === 'agentrun');
    results.push({
      id: item.id,
      status: response.status,
      origin: response.origin,
      route: item.route,
      remote: item.remote,
      hostAction: agentrun && 'agentrun',
      forward: agentrun && agentrun.request,
      expectedForward: item.forward,
      response: response.payload,
      hostCalls: hostCalls.filter((entry) => entry.kind === 'agentrun').length,
      clientApiInBatch: hostCalls.some((entry) => entry.clientApi || entry.kind === 'client-api'),
    });
  }

  const hostLines = existsSync(hostLog)
    ? readFileSync(hostLog, 'utf8').trim().split('\n').filter(Boolean).map((line) => JSON.parse(line))
    : [];
  const clientApiHits = hostLines.filter((entry) => entry.clientApi || entry.kind === 'client-api').length;
  const ok = results.every((item) =>
    item.status === 200
    && item.route === '/host/app-agent'
    && item.remote === false
    && item.hostAction === 'agentrun'
    && item.hostCalls === 1
    && JSON.stringify(item.forward) === JSON.stringify(item.expectedForward)
    && item.response && item.response.state === 'queued'
    && !item.clientApiInBatch
  ) && clientApiHits === 0;

  evidence = {
    ok,
    results,
    electron: process.versions.electron || undefined,
    pid: electronPid,
    command: [process.execPath, 'scripts/ci/protocol-ready-electron-product.mjs'].join(' '),
    window: windowMeta,
    mode: 'product-window-protocol-handle',
    adapter: 'DesktopApps.serve',
    entry: 'desktop/src/main/product.ts',
    hostFaked: 'agentrun',
    clientApiHits,
    runDir,
    evidencePath,
    hostLog,
  };
  writeFileSync(evidencePath, JSON.stringify(evidence, null, 2));
  console.log(JSON.stringify(evidence, null, 2));
  if (!ok) process.exitCode = 1;
} finally {
  await closeOwnedElectron(electronApp).catch(() => {});
  writeFileSync(join(evidenceDir, 'started-pids.json'), JSON.stringify({ startedPids, cleaned: true }, null, 2));
}
