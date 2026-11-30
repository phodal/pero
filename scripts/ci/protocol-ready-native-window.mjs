/**
 * Opt-in: launch the real GPUI `pero-native` window and dispatch protocol-ready
 * agent envelopes through that process's NativeApps.serve via the disabled-by-
 * default local loopback bridge. Fake only the Host agentrun boundary.
 * Not part of normal CI.
 *
 *   node scripts/ci/protocol-ready-native-window.mjs
 *
 * Evidence under a per-run mkdtemp (or PERO_PROTOCOL_READY_RUN_DIR).
 * Only pids started here are signalled.
 */
import { spawn } from 'node:child_process';
import { createInterface } from 'node:readline';
import { mkdirSync, mkdtempSync, readFileSync, writeFileSync, existsSync, rmSync } from 'node:fs';
import { tmpdir } from 'node:os';
import { dirname, join, resolve } from 'node:path';
import { fileURLToPath } from 'node:url';
import { randomBytes } from 'node:crypto';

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
const token = randomBytes(16).toString('hex');
const cargoTarget = process.env.CARGO_TARGET_DIR
  || '/Volumes/P7/build/pero-protocol-ready-256-target';
const binary = process.env.PERO_TEST_NATIVE_BINARY
  || resolve(cargoTarget, 'debug/pero-native');
if (!existsSync(binary)) {
  throw new Error(`Missing pero-native at ${binary}. Build with: CARGO_TARGET_DIR=${cargoTarget} node scripts/cargo.mjs +nightly-2026-10-28 build -j 4 -p pero-ui --features native --bin pero-native`);
}

const stubHost = join(runDir, 'pero-host');
writeFileSync(stubHost, `#!/bin/sh\nexec ${JSON.stringify(process.execPath)} ${JSON.stringify(resolve(root, 'tests/fixtures/protocol-ready-stub-host.mjs'))} ${JSON.stringify(hostLog)}\n`, { mode: 0o755 });

const startedPids = [];
const child = spawn(binary, [], {
  cwd: root,
  env: {
    ...process.env,
    HOME: homeDir,
    PERO_NATIVE_BUNDLED: '1',
    PERO_NATIVE_DATA_DIR: dataDir,
    PERO_NATIVE_HOST: stubHost,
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
writeFileSync(stderrLog, '');
child.stderr.on('data', (chunk) => {
  writeFileSync(stderrLog, chunk, { flag: 'a' });
});
const stdoutLog = join(evidenceDir, 'native-stdout.log');
writeFileSync(stdoutLog, '');
createInterface({ input: child.stdout }).on('line', (line) => {
  writeFileSync(stdoutLog, line + '\n', { flag: 'a' });
});

async function killOwned(pid) {
  try {
    process.kill(pid, 0);
  } catch {
    return;
  }
  try { process.kill(pid, 'SIGTERM'); } catch { /* already gone */ }
  const start = Date.now();
  while (Date.now() - start < 5000) {
    try {
      process.kill(pid, 0);
    } catch {
      return;
    }
    await new Promise((resolve) => setTimeout(resolve, 50));
  }
  try { process.kill(pid, 'SIGKILL'); } catch { /* already gone */ }
}

let evidence;
try {
  const deadline = Date.now() + 60000;
  let addrInfo;
  while (Date.now() < deadline) {
    if (child.exitCode !== null) {
      throw new Error(`pero-native exited early with code ${child.exitCode}; see ${stderrLog}`);
    }
    try {
      addrInfo = JSON.parse(readFileSync(addrFile, 'utf8'));
      if (addrInfo.pid === child.pid && addrInfo.addr) break;
      addrInfo = undefined;
    } catch {
      addrInfo = undefined;
    }
    await new Promise((resolve) => setTimeout(resolve, 100));
  }
  if (!addrInfo || addrInfo.pid !== child.pid) {
    throw new Error(`timeout waiting for protocol-ready addr at ${addrFile} for pid ${child.pid}`);
  }

  const corpus = JSON.parse(readFileSync(resolve(root, 'protocol/fixtures/protocol-ready/corpus.json'), 'utf8'));
  const cases = corpus.dispatch.filter((item) => item.id === 'agent-status' || item.id === 'agent-start-stays-local');
  const results = [];
  for (const item of cases) {
    const before = existsSync(hostLog) ? readFileSync(hostLog, 'utf8').trim().split('\n').filter(Boolean).length : 0;
    const response = await fetch(`http://${addrInfo.addr}/host/capability`, {
      method: 'POST',
      headers: {
        Origin: 'pero-app://paper-agent',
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
  ) && clientApiHits === 0;

  evidence = {
    ok,
    results,
    pid: child.pid,
    command: binary,
    window: { title: 'Pero Preview / pero-native', addr: addrInfo.addr },
    mode: 'gpui-window-loopback',
    adapter: 'NativeApps.serve',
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
  // Keep evidence; drop ephemeral HOME contents that are not evidence.
  try { rmSync(homeDir, { recursive: true, force: true }); } catch { /* ignore */ }
}
