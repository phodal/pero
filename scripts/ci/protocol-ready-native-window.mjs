/**
 * Opt-in: launch the real GPUI `pero-native` window (built with
 * `--features native,protocol-ready-harness`) and dispatch protocol-ready
 * agent envelopes into that process's NativeApps.serve via the local loopback.
 * Envelopes enter via the harness loopback, not via the Wry webview `pero-app`
 * scheme from an App frame. Host agentrun is answered by the recording shim.
 * Not part of normal CI.
 *
 *   node scripts/ci/protocol-ready-native-window.mjs
 */
import { spawn, spawnSync } from 'node:child_process';
import { createInterface } from 'node:readline';
import { createHash, randomBytes } from 'node:crypto';
import { mkdirSync, mkdtempSync, readFileSync, writeFileSync, existsSync, chmodSync, rmSync } from 'node:fs';
import { tmpdir } from 'node:os';
import { dirname, join, resolve } from 'node:path';
import { fileURLToPath } from 'node:url';

const root = resolve(dirname(fileURLToPath(import.meta.url)), '../..');
const runDir = process.env.PERO_PROTOCOL_READY_RUN_DIR
  ? resolve(process.env.PERO_PROTOCOL_READY_RUN_DIR)
  : mkdtempSync(join(tmpdir(), 'pero-protocol-ready-native-'));
const evidenceDir = join(runDir, 'evidence');
const dataDir = join(runDir, 'native-data');
const homeDir = join(runDir, 'home');
mkdirSync(evidenceDir, { recursive: true });
mkdirSync(dataDir, { recursive: true });
mkdirSync(homeDir, { recursive: true });

const evidencePath = join(evidenceDir, 'native-window.json');
const hostLog = join(evidenceDir, 'host-commands.jsonl');
const addrFile = join(runDir, 'addr.json');
const token = randomBytes(16).toString('hex'); // 32 hex chars
const cargoTarget = process.env.CARGO_TARGET_DIR
  ? resolve(process.env.CARGO_TARGET_DIR)
  : resolve(root, 'target');
const binary = process.env.PERO_TEST_NATIVE_BINARY
  || resolve(cargoTarget, 'debug/pero-native');
if (!existsSync(binary)) {
  throw new Error(`Missing pero-native at ${binary}. Build with: node scripts/cargo.mjs +nightly-2026-10-28 build -j 4 -p pero-ui --features native,protocol-ready-harness --bin pero-native`);
}

const hostName = process.platform === 'win32' ? 'pero-host.exe' : 'pero-host';
const realHostCandidates = [
  process.env.PERO_TEST_HOST_BINARY,
  resolve(cargoTarget, 'debug', hostName),
  resolve(root, 'target/debug', hostName),
].filter(Boolean);
const realHost = realHostCandidates.find((path) => existsSync(path));
let hostMode = 'stub';
let hostPath = join(runDir, 'pero-host-stub');
let hostSha256 = null;
if (realHost) {
  hostMode = 'real-host-shim';
  hostPath = join(runDir, 'pero-host');
  hostSha256 = createHash('sha256').update(readFileSync(realHost)).digest('hex');
  writeFileSync(hostPath, `#!/bin/sh\nexec ${JSON.stringify(process.execPath)} ${JSON.stringify(resolve(root, 'tests/fixtures/protocol-ready-host.mjs'))} ${JSON.stringify(realHost)} ${JSON.stringify(hostLog)}\n`);
} else {
  writeFileSync(hostPath, `#!/bin/sh\nexec ${JSON.stringify(process.execPath)} ${JSON.stringify(resolve(root, 'tests/fixtures/protocol-ready-stub-host.mjs'))} ${JSON.stringify(hostLog)}\n`);
}
chmodSync(hostPath, 0o755);

const startedPids = [];
const child = spawn(binary, [], {
  cwd: root,
  env: {
    ...process.env,
    HOME: homeDir,
    PERO_NATIVE_BUNDLED: '1',
    PERO_NATIVE_DATA_DIR: dataDir,
    PERO_NATIVE_HOST: hostPath,
    PERO_NATIVE_EPHEMERAL_SECRETS: '1',
    PERO_LOCALE: 'en',
    PERO_PROTOCOL_READY_NATIVE: '1',
    PERO_PROTOCOL_READY_ADDR_FILE: addrFile,
    PERO_PROTOCOL_READY_TOKEN: token,
    PERO_BUILTIN_APPS_ROOT: resolve(root, 'apps'),
    PERO_REQUIRED_APPS: '',
    PERO_BUILTIN_APPS: 'paper-agent',
  },
  stdio: ['ignore', 'pipe', 'pipe'],
});
startedPids.push(child.pid);
const stderrLog = join(evidenceDir, 'native-stderr.log');
const stdoutLog = join(evidenceDir, 'native-stdout.log');
writeFileSync(stderrLog, '');
writeFileSync(stdoutLog, '');
child.stderr.on('data', (chunk) => writeFileSync(stderrLog, chunk, { flag: 'a' }));
createInterface({ input: child.stdout }).on('line', (line) => {
  writeFileSync(stdoutLog, line + '\n', { flag: 'a' });
});

function captureWindow(pid) {
  const proof = { pid, windows: [], screenshot: null, error: null };
  if (process.platform !== 'darwin') {
    proof.error = 'window capture only implemented on macOS';
    return proof;
  }
  const swift = `
import Cocoa
let pid = Int32(CommandLine.arguments[1])!
let options = CGWindowListOption(arrayLiteral: .optionOnScreenOnly, .excludeDesktopElements)
guard let info = CGWindowListCopyWindowInfo(options, kCGNullWindowID) as? [[String: Any]] else { exit(1) }
for window in info {
  guard let owner = window[kCGWindowOwnerPID as String] as? Int else { continue }
  if owner != Int(pid) { continue }
  let id = window[kCGWindowNumber as String] as? Int ?? 0
  let name = window[kCGWindowName as String] as? String ?? ""
  let bounds = window[kCGWindowBounds as String] as? [String: Any] ?? [:]
  let layer = window[kCGWindowLayer as String] as? Int ?? -1
  print("\\(id)\\t\\(layer)\\t\\(name)\\t\\(bounds)")
}
`;
  const swiftFile = join(runDir, 'list-windows.swift');
  writeFileSync(swiftFile, swift);
  const listed = spawnSync('swift', [swiftFile, String(pid)], { encoding: 'utf8', timeout: 15000 });
  if (listed.status !== 0) {
    proof.error = listed.stderr || listed.stdout || `swift exit ${listed.status}`;
    return proof;
  }
  for (const line of listed.stdout.trim().split('\n').filter(Boolean)) {
    const [id, layer, name, ...rest] = line.split('\t');
    proof.windows.push({ id: Number(id), layer: Number(layer), name, bounds: rest.join('\t') });
  }
  const target = proof.windows.find((item) => item.layer === 0) || proof.windows[0];
  if (target?.id) {
    // Bring the process forward so screencapture -l can sample pixels.
    spawnSync('osascript', ['-e', `tell application "System Events" to set frontmost of (first process whose unix id is ${pid}) to true`], { encoding: 'utf8', timeout: 5000 });
    const shot = join(evidenceDir, `native-window-${target.id}.png`);
    let capture = spawnSync('screencapture', ['-l', String(target.id), '-x', shot], { encoding: 'utf8', timeout: 15000 });
    if (capture.status !== 0 || !existsSync(shot)) {
      // Fallback: crop from interactive display using CG bounds.
      const match = /Width":\s*([\d.]+).*Height":\s*([\d.]+).*Y":\s*([\d.]+).*X":\s*([\d.]+)/.exec(target.bounds.replace(/\n/g, ' '));
      if (match) {
        const [, w, h, y, x] = match.map(Number);
        capture = spawnSync('screencapture', ['-R', `${x},${y},${w},${h}`, '-x', shot], { encoding: 'utf8', timeout: 15000 });
      }
    }
    if (existsSync(shot)) {
      proof.screenshot = shot;
      proof.error = null;
    } else {
      proof.error = capture.stderr || capture.stdout || `screencapture failed (${capture.status})`;
    }
  } else {
    proof.error = 'no CGWindow for pid';
  }
  return proof;
}

async function killOwned(pid) {
  try { process.kill(pid, 0); } catch { return; }
  try { process.kill(pid, 'SIGTERM'); } catch { /* gone */ }
  const start = Date.now();
  while (Date.now() - start < 5000) {
    try { process.kill(pid, 0); } catch { return; }
    await new Promise((resolveWait) => setTimeout(resolveWait, 50));
  }
  try { process.kill(pid, 'SIGKILL'); } catch { /* gone */ }
}

let evidence;
try {
  const deadline = Date.now() + 90000;
  let addrInfo;
  while (Date.now() < deadline) {
    if (child.exitCode !== null) {
      throw new Error(`pero-native exited early with code ${child.exitCode}; see ${stderrLog}`);
    }
    try {
      addrInfo = JSON.parse(readFileSync(addrFile, 'utf8'));
      if (addrInfo.pid === child.pid && addrInfo.addr && addrInfo.token === undefined) break;
      if (addrInfo.token !== undefined) throw new Error('addr file must not contain token');
      addrInfo = undefined;
    } catch (error) {
      if (String(error.message).includes('must not contain')) throw error;
      addrInfo = undefined;
    }
    await new Promise((resolveWait) => setTimeout(resolveWait, 100));
  }
  if (!addrInfo || addrInfo.pid !== child.pid) {
    throw new Error(`timeout waiting for protocol-ready addr at ${addrFile} for pid ${child.pid}`);
  }

  let windowProof = captureWindow(child.pid);
  while (windowProof.windows.length === 0 && Date.now() < deadline) {
    if (child.exitCode !== null) {
      throw new Error(`pero-native exited early with code ${child.exitCode}; see ${stderrLog}`);
    }
    await new Promise((resolveWait) => setTimeout(resolveWait, 100));
    windowProof = captureWindow(child.pid);
  }
  writeFileSync(join(evidenceDir, 'window-proof.json'), JSON.stringify(windowProof, null, 2));

  const corpus = JSON.parse(readFileSync(resolve(root, 'protocol/fixtures/protocol-ready/corpus.json'), 'utf8'));
  const cases = corpus.dispatch.filter((item) => item.id === 'agent-status' || item.id === 'agent-start-stays-local');
  const results = [];
  for (const item of cases) {
    const before = existsSync(hostLog) ? readFileSync(hostLog, 'utf8').trim().split('\n').filter(Boolean).length : 0;
    const response = await fetch(`http://${addrInfo.addr}/host/capability`, {
      method: 'POST',
      headers: {
        Origin: 'https://should-be-ignored.example',
        Authorization: `Bearer ${token}`,
        'Content-Type': 'application/json',
      },
      body: JSON.stringify(item.body),
    });
    const payload = await response.json();
    const lines = existsSync(hostLog)
      ? readFileSync(hostLog, 'utf8').trim().split('\n').filter(Boolean).map((line) => JSON.parse(line))
      : [];
    const hostCalls = lines.slice(before);
    const agentrun = hostCalls.find((entry) => entry.kind === 'agentrun');
    results.push({
      id: item.id,
      status: response.status,
      route: item.route,
      remote: item.remote,
      hostAction: agentrun && 'agentrun',
      forward: agentrun && agentrun.request,
      expectedForward: item.forward,
      response: payload,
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
  ) && clientApiHits === 0 && windowProof.windows.length > 0;

  evidence = {
    ok,
    results,
    pid: child.pid,
    command: binary,
    window: {
      proof: windowProof,
      title: windowProof.windows.find((item) => item.name)?.name || windowProof.windows[0]?.name || null,
      path: 'harness-loopback-not-wry-pero-app-scheme',
      note: 'envelopes enter the running pero-native process NativeApps.serve via the harness loopback, not via the Wry webview pero-app scheme from an App frame',
    },
    mode: 'gpui-window-loopback',
    adapter: 'NativeApps.serve',
    host: { mode: hostMode, path: realHost || hostPath, sha256: hostSha256, shim: hostMode === 'real-host-shim' ? 'protocol-ready-host.mjs agentrun only' : 'stub-host' },
    hostFaked: 'agentrun',
    clientApiHits,
    runDir,
    evidencePath,
    hostLog,
    addrFile,
  };
  writeFileSync(evidencePath, JSON.stringify(evidence, null, 2));
  console.log(JSON.stringify(evidence, null, 2));
  if (!ok) process.exitCode = 1;
} finally {
  for (const pid of startedPids) await killOwned(pid);
  writeFileSync(join(evidenceDir, 'started-pids.json'), JSON.stringify({ startedPids, cleaned: true }, null, 2));
  try { rmSync(homeDir, { recursive: true, force: true }); } catch { /* ignore */ }
}
