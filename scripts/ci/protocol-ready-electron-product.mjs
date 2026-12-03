/**
 * Opt-in: dispatch protocol-ready agent envelopes through the REAL Pero desktop
 * workbench window (`clients/electron/src/main/index.ts` / `npm run start --workspace
 * @pero/desktop`), via `protocol.handle('pero-app')` → `DesktopApps.serve`,
 * from a workbench-opened App iframe (paper-agent via real prepare/open, or
 * another products/pero.json App with host `agent` that opens without prepare).
 * Host is real pero-host behind the recording pass-through; only `agentrun`
 * is answered locally. Not part of normal CI.
 *
 *   node scripts/ci/protocol-ready-electron-product.mjs
 */
import { createHash } from 'node:crypto';
import { spawnSync } from 'node:child_process';
import { mkdirSync, mkdtempSync, readFileSync, writeFileSync, existsSync, chmodSync, realpathSync } from 'node:fs';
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

if (!existsSync(resolve(root, 'clients/electron/dist/main.cjs'))) {
  throw new Error('Missing clients/electron/dist/main.cjs. Run node scripts/build/desktop.mjs first.');
}

const preferredApp = process.env.PERO_PROTOCOL_READY_APP || 'paper-agent';
const preferredEntry = resolve(root, `apps/${preferredApp}/dist/index.html`);
if (!existsSync(preferredEntry)) {
  throw new Error(`Missing ${preferredEntry}. Build or stage the real ${preferredApp} App.`);
}
// paper-agent / notebook backends import a generated copy of the shared
// source-extraction module; without it Host resolve fails after prepare.
if (preferredApp === 'paper-agent' || preferredApp === 'notebook') {
  const generated = resolve(root, `apps/${preferredApp}/backend/pero_source_tools.py`);
  if (!existsSync(generated)) {
    throw new Error(`Missing ${generated}. Run node scripts/build/source-parsers.mjs first.`);
  }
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
// Do not bind a synthetic empty venv. Managed Python under the isolated profile
// is prepared by the workbench "Prepare environment" action when needed.
writeFileSync(join(runDir, 'settings.json'), JSON.stringify({
  chat_agent: 'fixture',
  locale: 'en',
}));

const env = {
  ...process.env,
  PERO_DESKTOP_DATA_DIR: profile,
  PERO_LOCALE: 'en',
  PERO_SETTINGS_PATH: join(runDir, 'settings.json'),
  PERO_HISTORY_PATH: join(runDir, 'sessions.jsonl'),
  PERO_AGENTS_FILE: agents,
  PERO_HOST_EXECUTABLE: wrappedHost,
  PERO_BUILTIN_APPS: process.env.PERO_BUILTIN_APPS || preferredApp,
  PERO_REQUIRED_APPS: process.env.PERO_REQUIRED_APPS || preferredApp,
  PERO_PROTOCOL_READY_EVIDENCE: evidencePath,
};
delete env.ELECTRON_RUN_AS_NODE;
delete env.PERO_APP_PYTHON;

const electronApp = await electron.launch({
  args: [...(process.platform === 'darwin' ? ['--use-mock-keychain'] : []), resolve(root, 'clients/electron')],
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
  const readySnapshot = await waitUntil(`${preferredApp} sidebar shortcut was not painted`, (snapshot) => {
    const bounds = snapshot?.sidebarButtonBounds?.[preferredApp];
    return !!(bounds && bounds.width > 0 && bounds.height > 0
      && snapshot?.apps?.some((item) => item.name === preferredApp && item.enabled));
  });
  const shortcut = readySnapshot.sidebarButtonBounds[preferredApp];
  await page.mouse.click(shortcut.x + shortcut.width / 2, shortcut.y + shortcut.height / 2);

  let frameOpenPath = `sidebar-click:${preferredApp}`;
  const appOrigin = `pero-app://${preferredApp}`;
  const findAppFrame = () => page.frames().find((item) => item.url().startsWith(appOrigin));

  // Wait briefly for a natural open (env already ready) before driving prepare.
  const naturalUntil = Date.now() + 20000;
  while (Date.now() < naturalUntil && !findAppFrame()) {
    await new Promise((resolveWait) => setTimeout(resolveWait, 200));
  }

  if (!findAppFrame()) {
    // Product path: panel status button "Prepare environment" → apps_prepare →
    // on ready the workbench re-issues apps_open and creates the iframe itself.
    const prepareButton = page.locator('.app-panel-status button', { hasText: 'Prepare environment' });
    const prepareVisible = await prepareButton.isVisible().catch(() => false);
    const snapshot = await snapshotOf();
    writeFileSync(join(evidenceDir, 'electron-before-prepare.json'), JSON.stringify({
      appError: snapshot?.appError || null,
      activeApp: snapshot?.activeApp || null,
      prepareVisible,
      frames: page.frames().map((item) => item.url()),
    }, null, 2));
    if (!prepareVisible) {
      throw new Error(
        `${preferredApp} App iframe did not open after sidebar click, and the workbench `
        + `Prepare environment control was not shown. See electron-before-prepare.json `
        + `(appError=${snapshot?.appError || 'none'}).`,
      );
    }
    frameOpenPath = `sidebar-click:${preferredApp}+Prepare-environment-button`;
    await prepareButton.click();
    const preparedUntil = Date.now() + 300000;
    while (Date.now() < preparedUntil && !findAppFrame()) {
      const failed = page.locator('.app-panel-status button', { hasText: 'Retry' });
      if (await failed.isVisible().catch(() => false)) {
        const after = await snapshotOf();
        writeFileSync(join(evidenceDir, 'electron-prepare-failed.json'), JSON.stringify({
          appError: after?.appError || null,
          frames: page.frames().map((item) => item.url()),
        }, null, 2));
        throw new Error(
          `${preferredApp} Prepare environment failed in the isolated profile. `
          + `See electron-prepare-failed.json (appError=${after?.appError || 'none'}).`,
        );
      }
      await new Promise((resolveWait) => setTimeout(resolveWait, 500));
    }
  }

  const frame = findAppFrame();
  if (!frame) {
    const last = await snapshotOf();
    writeFileSync(join(evidenceDir, 'electron-last-snapshot.json'), JSON.stringify(last, null, 2));
    throw new Error(
      `workbench-created ${preferredApp} App iframe did not open `
      + `(path=${frameOpenPath}; appError=${last?.appError || 'none'}). `
      + 'No synthetic iframe injection is permitted.',
    );
  }

  const windowMeta = await page.evaluate(() => ({
    title: document.title || '',
    url: location.href,
    productTitle: document.title,
  }));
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
  windowMeta.app = preferredApp;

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
    entry: 'clients/electron/src/main/index.ts',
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
  let closeError;
  try {
    await closeOwnedElectron(electronApp);
  } catch (error) {
    closeError = error;
  }
  // App backends live under this run's profile. Wait for the Host to stop them;
  // anything still running from this run dir is a leak: record it and stop it.
  const leftovers = await waitForRunProcesses(runDir, 15000);
  for (const pid of leftovers.map((item) => item.pid)) {
    try { process.kill(pid, 'SIGTERM'); } catch { /* already gone */ }
  }
  writeFileSync(join(evidenceDir, 'started-pids.json'), JSON.stringify({
    startedPids,
    leftoverRunProcesses: leftovers,
    cleaned: true,
  }, null, 2));
  if (leftovers.length) {
    console.error(`stopped ${leftovers.length} leftover process(es) from ${runDir}`);
    process.exitCode = 1;
  }
  if (closeError) {
    console.error(closeError);
    process.exitCode = 1;
  }
}

async function waitForRunProcesses(dir, timeoutMs) {
  const deadline = Date.now() + timeoutMs;
  let found = [];
  while (Date.now() < deadline) {
    found = runProcesses(dir);
    if (!found.length) return found;
    await new Promise((resolveWait) => setTimeout(resolveWait, 250));
  }
  return found;
}

function runProcesses(dir) {
  if (process.platform === 'win32') return [];
  const result = spawnSync('ps', ['-axo', 'pid=,command='], { encoding: 'utf8' });
  const real = realpathSync(dir);
  return (result.stdout || '').split('\n')
    .map((line) => line.trim().match(/^(\d+)\s+(.*)$/))
    .filter(Boolean)
    .map(([, pid, command]) => ({ pid: Number(pid), command }))
    .filter((item) => item.pid !== process.pid && (item.command.includes(dir) || item.command.includes(real)));
}
