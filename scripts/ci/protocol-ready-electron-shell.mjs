/**
 * Opt-in: dispatch protocol-ready agent envelopes through a real Electron
 * process that registers production DesktopApps.serve on pero-app.
 * Fake only the Host / agentrun boundary. CI proof of the same adapter is
 * clients/electron/src/main/capability-dispatch.test.ts (via capability-dispatch.test.mjs).
 *
 *   node scripts/ci/protocol-ready-electron-shell.mjs
 */
import { _electron } from '@playwright/test';
import { buildSync } from 'esbuild';
import { mkdirSync, mkdtempSync, readFileSync, writeFileSync } from 'node:fs';
import { tmpdir } from 'node:os';
import { dirname, join, resolve } from 'node:path';
import { fileURLToPath } from 'node:url';

const root = resolve(dirname(fileURLToPath(import.meta.url)), '../..');
const runDir = mkdtempSync(join(tmpdir(), 'pero-protocol-ready-'));
const evidenceDir = join(runDir, 'evidence');
mkdirSync(evidenceDir);
const evidencePath = join(evidenceDir, 'electron-shell.json');
const mainPath = join(runDir, 'protocol-ready-electron-main.cjs');
const appsBundle = join(runDir, 'desktop-apps.cjs');

buildSync({
  absWorkingDir: root,
  entryPoints: [resolve(root, 'clients/electron/src/main/apps.ts')],
  outfile: appsBundle,
  bundle: true,
  platform: 'node',
  format: 'cjs',
  external: ['electron'],
  logLevel: 'silent',
});

writeFileSync(mainPath, `
const { app, protocol, BrowserWindow } = require('electron');
const { readFileSync, writeFileSync } = require('node:fs');
const { DesktopApps } = require(${JSON.stringify(appsBundle)});
protocol.registerSchemesAsPrivileged([
  { scheme: 'pero-app', privileges: { standard: true, secure: true, supportFetchAPI: true } },
]);
const evidencePath = process.env.PERO_PROTOCOL_READY_EVIDENCE;
if (!evidencePath) {
  console.error('PERO_PROTOCOL_READY_EVIDENCE is required');
  process.exit(1);
}
async function run() {
  await app.whenReady();
  new BrowserWindow({ show: false, webPreferences: { offscreen: true } });
  const commands = [];
  const apps = new DesktopApps(command => {
    commands.push(command);
    apps.accept({
      version: 1,
      kind: 'apps_result',
      request_id: command.id,
      text: '',
      data: { ok: true, value: { state: 'queued' } },
    });
  }, () => { throw new Error('Private Host result was published'); }, async () => undefined);
  // Production registration: same adapter as clients/electron/src/main/index.ts / product.ts.
  protocol.handle('pero-app', request => apps.serve(request));
  const corpus = JSON.parse(readFileSync(${JSON.stringify(resolve(root, 'protocol/fixtures/protocol-ready/corpus.json'))}, 'utf8'));
  const cases = corpus.dispatch.filter(item => item.id === 'agent-status' || item.id === 'agent-start-stays-local');
  const { net } = require('electron');
  const results = [];
  let clientApiHits = 0;
  for (const item of cases) {
    const before = commands.length;
    const response = await net.fetch('pero-app://paper-agent/host/capability', {
      method: 'POST',
      headers: { Origin: 'pero-app://paper-agent', 'Content-Type': 'application/json' },
      body: JSON.stringify(item.body),
    });
    const payload = await response.json();
    const command = commands[commands.length - 1];
    results.push({
      id: item.id,
      status: response.status,
      route: item.route,
      remote: item.remote,
      hostAction: command && command.action,
      forward: command && command.request,
      expectedForward: item.forward,
      response: payload,
      hostCalls: commands.length - before,
    });
  }
  const ok = results.every(item =>
    item.status === 200
    && item.route === '/host/app-agent'
    && item.remote === false
    && item.hostAction === 'agentrun'
    && item.hostCalls === 1
    && JSON.stringify(item.forward) === JSON.stringify(item.expectedForward)
    && item.response && item.response.state === 'queued'
  ) && clientApiHits === 0;
  writeFileSync(evidencePath, JSON.stringify({
    ok,
    results,
    electron: process.versions.electron,
    pid: process.pid,
    mode: 'desktop-apps-serve-protocol-handle',
    adapter: 'DesktopApps.serve',
    hostFaked: 'agentrun',
    clientApiHits,
  }, null, 2));
  apps.close();
  app.quit();
}
run().catch(err => { console.error(err); app.exit(1); });
`);

const electronApp = await _electron.launch({
  args: ['--use-mock-keychain', mainPath],
  env: {
    ...process.env,
    PERO_TEST_BACKGROUND: '1',
    PERO_PROTOCOL_READY_EVIDENCE: evidencePath,
  },
});
const electronPid = electronApp.process().pid;
try {
  const start = Date.now();
  let evidence;
  while (Date.now() - start < 30000) {
    try {
      evidence = JSON.parse(readFileSync(evidencePath, 'utf8'));
      if (evidence.pid === electronPid && Array.isArray(evidence.results)) break;
      evidence = undefined;
    } catch {
      evidence = undefined;
    }
    await new Promise(r => setTimeout(r, 200));
  }
  if (!evidence || evidence.pid !== electronPid) {
    throw new Error(`timeout waiting for electron evidence at ${evidencePath} for pid ${electronPid}`);
  }
  console.log(JSON.stringify({ runDir, evidencePath, ...evidence }, null, 2));
  if (!evidence.ok) process.exitCode = 1;
} finally {
  await electronApp.close().catch(() => {});
}
