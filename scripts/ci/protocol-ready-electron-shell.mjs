import { _electron } from '@playwright/test';
import { readFileSync, writeFileSync } from 'node:fs';
import { resolve, dirname } from 'node:path';
import { fileURLToPath } from 'node:url';

const root = resolve(dirname(fileURLToPath(import.meta.url)), '../..');
const main = resolve('/tmp/pero-protocol-ready-256/electron-main-pw.cjs');
writeFileSync(main, `
const { app, protocol, net, BrowserWindow } = require('electron');
const { readFileSync, writeFileSync } = require('node:fs');
const { pathToFileURL } = require('node:url');
protocol.registerSchemesAsPrivileged([
  { scheme: 'pero-app', privileges: { standard: true, secure: true, supportFetchAPI: true } },
]);
async function run() {
  await app.whenReady();
  new BrowserWindow({ show: false, webPreferences: { offscreen: true } });
  const { dispatchEnvelope } = await import(pathToFileURL(${JSON.stringify(resolve(root, 'desktop/src/main/capability-dispatch.mjs'))}).href);
  const corpus = JSON.parse(readFileSync(${JSON.stringify(resolve(root, 'protocol/fixtures/protocol-ready/corpus.json'))}, 'utf8'));
  const cases = corpus.dispatch.filter(item => item.id === 'agent-status' || item.id === 'agent-start-stays-local');
  protocol.handle('pero-app', async (request) => {
    const url = new URL(request.url);
    if (url.pathname !== '/host/capability' || request.method !== 'POST') return new Response('absent', { status: 404 });
    const body = await request.json();
    const decision = dispatchEnvelope(body);
    if (!decision.ok) return Response.json(decision.error, { status: 403 });
    return Response.json({ ok: true, route: decision.route, body: decision.body, owner: decision.owner });
  });
  const results = [];
  for (const item of cases) {
    const response = await net.fetch('pero-app://paper-agent/host/capability', {
      method: 'POST',
      headers: { Origin: 'pero-app://paper-agent', 'Content-Type': 'application/json' },
      body: JSON.stringify(item.body),
    });
    const payload = await response.json();
    results.push({ id: item.id, status: response.status, route: payload.route, forward: payload.body, expectedRoute: item.route, expectedForward: item.forward, remote: item.remote });
  }
  const ok = results.every(item => item.status === 200 && item.route === '/host/app-agent' && item.remote === false && JSON.stringify(item.forward) === JSON.stringify(item.expectedForward));
  writeFileSync('/tmp/pero-protocol-ready-256/evidence/electron-shell.json', JSON.stringify({ ok, results, electron: process.versions.electron, pid: process.pid, mode: 'running-electron-protocol-handle' }, null, 2));
  app.quit();
}
run().catch(err => { console.error(err); app.exit(1); });
`);

const electronApp = await _electron.launch({
  args: ['--use-mock-keychain', main],
  env: { ...process.env, PERO_TEST_BACKGROUND: '1' },
});
try {
  const start = Date.now();
  while (Date.now() - start < 30000) {
    try {
      const evidence = JSON.parse(readFileSync('/tmp/pero-protocol-ready-256/evidence/electron-shell.json', 'utf8'));
      if (evidence.results) {
        console.log(JSON.stringify(evidence, null, 2));
        if (!evidence.ok) process.exitCode = 1;
        break;
      }
    } catch {}
    await new Promise(r => setTimeout(r, 200));
  }
  if (process.exitCode !== 1) {
    try { JSON.parse(readFileSync('/tmp/pero-protocol-ready-256/evidence/electron-shell.json', 'utf8')); }
    catch { throw new Error('timeout waiting for electron evidence'); }
  }
} finally {
  await electronApp.close().catch(() => {});
}
