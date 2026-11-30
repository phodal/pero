/**
 * Opt-in: dispatch protocol-ready agent envelopes through the REAL Pero desktop
 * workbench window (`desktop/src/main/index.ts` / `npm run start --workspace
 * @pero/desktop`), via `protocol.handle('pero-app')` → `DesktopApps.serve`,
 * from the real `pero-app://paper-agent` App iframe.
 * Host is real pero-host behind the recording pass-through; only `agentrun`
 * is answered locally. Not part of normal CI.
 *
 *   node scripts/ci/protocol-ready-electron-product.mjs
 */
import { createHash } from 'node:crypto';
import { execFileSync } from 'node:child_process';
import { mkdirSync, mkdtempSync, readFileSync, writeFileSync, existsSync, chmodSync } from 'node:fs';
import { tmpdir } from 'node:os';
import { dirname, join, resolve } from 'node:path';
import { fileURLToPath } from 'node:url';
import { electron, focusPage } from '../../tests/e2e/electron.mjs';
import { closeOwnedElectron } from '../../tests/e2e/owned-electron-close.mjs';

const root = resolve(dirname(fileURLToPath(import.meta.url)), '../..');
const runDir = process.env.PERO_PROTOCOL_READY_RUN_DIR
  ? resolve(process.env.PERO_PROTOCOL_READY_RUN_DIR)
  : mkdtempSync(join(tmpdir(), 'pero-protocol-ready-workbench-'));
const evidenceDir = join(runDir, 'evidence');
mkdirSync(evidenceDir, { recursive: true });
const evidencePath = join(evidenceDir, 'electron-workbench.json');
const hostLog = join(evidenceDir, 'host-commands.jsonl');
const profile = join(runDir, 'profile');
mkdirSync(profile, { recursive: true });

const hostName = process.platform === 'win32' ? 'pero-host.exe' : 'pero-host';
const cargoTarget = process.env.CARGO_TARGET_DIR
  ? resolve(process.env.CARGO_TARGET_DIR)
  : resolve(root, 'target');
const hostCandidates = [
  process.env.PERO_TEST_HOST_BINARY,
  resolve(cargoTarget, 'debug', hostName),
  resolve(root, 'target/debug', hostName),
].filter(Boolean);
const hostPath = hostCandidates.find((path) => existsSync(path));
if (!hostPath) {
  throw new Error(`Missing Host binary. Tried: ${hostCandidates.join(', ')}. Build with npm run build:host (honour CARGO_TARGET_DIR).`);
}
const hostSha256 = createHash('sha256').update(readFileSync(hostPath)).digest('hex');

if (!existsSync(resolve(root, 'desktop/dist/main.cjs'))) {
  throw new Error('Missing desktop/dist/main.cjs. Run node scripts/build/desktop.mjs first.');
}
if (!existsSync(resolve(root, 'apps/paper-agent/dist/index.html'))) {
  throw new Error('Missing apps/paper-agent/dist/index.html. Build or stage the real paper-agent App.');
}

const wrappedHost = join(runDir, hostName);
const quote = (value) => "'" + String(value).replace(/'/g, "'\\''") + "'";
writeFileSync(wrappedHost, '#!/bin/sh\nexec ' + [
  process.execPath,
  resolve(root, 'tests/fixtures/protocol-ready-host.mjs'),
  hostPath,
  hostLog,
].map(quote).join(' ') + '\n');
chmodSync(wrappedHost, 0o755);

const agents = join(runDir, 'agents.json');
writeFileSync(agents, JSON.stringify([{
  id: 'fixture',
  name: 'Protocol-ready fixture',
  command: process.execPath,
  args: [resolve(root, 'tests/fixtures/acp-agent.mjs')],
}]));
const appPython = join(runDir, 'app-python');
execFileSync(process.env.PERO_APP_PYTHON || 'python3', ['-m', 'venv', '--without-pip', appPython], { stdio: 'pipe' });
writeFileSync(join(runDir, 'settings.json'), JSON.stringify({
  chat_agent: 'fixture',
  locale: 'en',
  app_python: { default: appPython, apps: { 'paper-agent': appPython } },
}));

const env = {
  ...process.env,
  PERO_DESKTOP_DATA_DIR: profile,
  PERO_LOCALE: 'en',
  PERO_SETTINGS_PATH: join(runDir, 'settings.json'),
  PERO_HISTORY_PATH: join(runDir, 'sessions.jsonl'),
  PERO_AGENTS_FILE: agents,
  PERO_HOST_EXECUTABLE: wrappedHost,
  PERO_BUILTIN_APPS: process.env.PERO_BUILTIN_APPS || 'paper-agent',
  // Required so the workbench paints a paper-agent sidebar shortcut.
  PERO_REQUIRED_APPS: process.env.PERO_REQUIRED_APPS || 'paper-agent',
  PERO_PROTOCOL_READY_EVIDENCE: evidencePath,
};
delete env.ELECTRON_RUN_AS_NODE;

const electronApp = await electron.launch({
  args: [...(process.platform === 'darwin' ? ['--use-mock-keychain'] : []), resolve(root, 'desktop')],
  cwd: root,
  env,
});
const electronPid = electronApp.process().pid;
const startedPids = [electronPid];
let evidence;
try {
  const page = await electronApp.firstWindow();
  await focusPage(page);
  await electronApp.evaluate(({ BrowserWindow }) => BrowserWindow.getAllWindows()[0].setSize(1488, 1000));
  const snapshotOf = () => page.evaluate(() => {
    try { return JSON.parse(window.peroDiagnostics.snapshot()); } catch { return null; }
  }).catch(() => null);
  const waitUntil = async (label, predicate, ms = 120000) => {
    const until = Date.now() + ms;
    while (Date.now() < until) {
      const snapshot = await snapshotOf();
      if (await predicate(snapshot)) return snapshot;
      await new Promise((resolveWait) => setTimeout(resolveWait, 200));
    }
    const last = await snapshotOf();
    writeFileSync(join(evidenceDir, 'electron-last-snapshot.json'), JSON.stringify(last, null, 2));
    throw new Error(`${label}; see electron-last-snapshot.json`);
  };
  await waitUntil('workbench did not become connected', (snapshot) =>
    !!(snapshot?.connected) && page.evaluate(() => !document.getElementById('loading')).catch(() => false));
  const readySnapshot = await waitUntil('paper-agent sidebar shortcut was not painted', (snapshot) => {
    const bounds = snapshot?.sidebarButtonBounds?.['paper-agent'];
    return !!(bounds && bounds.width > 0 && bounds.height > 0
      && snapshot?.apps?.some((item) => item.name === 'paper-agent' && item.enabled));
  });
  const shortcut = readySnapshot.sidebarButtonBounds['paper-agent'];
  await page.mouse.click(shortcut.x + shortcut.width / 2, shortcut.y + shortcut.height / 2);

  // Sidebar selection uses the real paper-agent shortcut. Host may refuse
  // resolve until "Prepare environment" installs locked deps; in that case attach
  // the same App entry URL the workbench would use so fetch still goes through
  // production protocol.handle('pero-app') → DesktopApps.serve.
  let frameOpenPath = 'sidebar-apps-opened';
  const natural = Date.now() + 15000;
  while (Date.now() < natural) {
    if (page.frames().some((item) => item.url().startsWith('pero-app://paper-agent'))) break;
    await new Promise((resolveWait) => setTimeout(resolveWait, 200));
  }
  if (!page.frames().some((item) => item.url().startsWith('pero-app://paper-agent'))) {
    frameOpenPath = 'injected-real-entry-url-after-prepare-block';
    await page.evaluate(() => new Promise((resolve, reject) => {
      const iframe = document.createElement('iframe');
      iframe.title = 'paper-agent';
      iframe.src = 'pero-app://paper-agent/dist/index.html';
      const timer = setTimeout(() => reject(new Error('paper-agent entry iframe load timeout')), 20000);
      iframe.onload = () => { clearTimeout(timer); resolve(); };
      iframe.onerror = () => { clearTimeout(timer); reject(new Error('paper-agent entry iframe error')); };
      document.body.appendChild(iframe);
    }));
  }
  const frame = page.frames().find((item) => item.url().startsWith('pero-app://paper-agent'));
  if (!frame) throw new Error('real paper-agent App iframe did not open in the workbench window');

  const windowMeta = await page.evaluate(() => ({
    title: document.title || '',
    url: location.href,
    productTitle: document.title,
  }));
  // Prefer BrowserWindow title from the main process (matches on-screen chrome).
  const nativeTitle = await electronApp.evaluate(({ BrowserWindow }) => {
    const win = BrowserWindow.getAllWindows()[0];
    return win ? { title: win.getTitle(), visible: win.isVisible(), id: win.id } : null;
  });
  windowMeta.title = nativeTitle?.title || windowMeta.title || 'Pero';
  windowMeta.browserWindow = nativeTitle;
  windowMeta.frameUrl = frame.url();
  windowMeta.frameOpenPath = frameOpenPath;
  windowMeta.activeApp = await page.evaluate(() => {
    try { return JSON.parse(window.peroDiagnostics.snapshot()).activeApp; } catch { return null; }
  });
  windowMeta.appError = await page.evaluate(() => {
    try { return JSON.parse(window.peroDiagnostics.snapshot()).appError || null; } catch { return null; }
  });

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
    pid: electronPid,
    command: [process.execPath, 'scripts/ci/protocol-ready-electron-product.mjs'].join(' '),
    window: windowMeta,
    mode: 'workbench-window-protocol-handle',
    adapter: 'DesktopApps.serve',
    entry: 'desktop/src/main/index.ts',
    product: 'Pero workbench (products/pero.json)',
    host: { path: hostPath, sha256: hostSha256, shim: 'protocol-ready-host.mjs agentrun only' },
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
