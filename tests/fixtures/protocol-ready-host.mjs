/**
 * Opt-in Host shim for protocol-ready window harnesses.
 * Passes through a real pero-host, but answers agentrun locally so the
 * production DesktopApps / NativeApps adapter can complete without a model.
 * Records every apps command and any client-API-shaped traffic.
 *
 *   node tests/fixtures/protocol-ready-host.mjs <real-host> <log.jsonl>
 */
import { spawn } from 'node:child_process';
import { createInterface } from 'node:readline';
import { appendFileSync, writeFileSync } from 'node:fs';

const [host, logPath] = process.argv.slice(2);
if (!host || !logPath) {
  console.error('Usage: protocol-ready-host.mjs <real-host> <log.jsonl>');
  process.exit(1);
}
writeFileSync(logPath, '');
const record = (entry) => appendFileSync(logPath, JSON.stringify({ at: new Date().toISOString(), ...entry }) + '\n');

const child = spawn(host, ['--stdio'], { stdio: ['pipe', 'pipe', 'pipe'], env: process.env });
child.stderr.pipe(process.stderr);
child.on('error', (error) => { console.error(error); process.exit(1); });
child.on('exit', (code) => process.exit(code ?? 1));
// Shut the real Host down the way the shells do: close its stdin and let it
// stop its App backends. Signal only if it has not exited after a grace period.
let stopping = false;
const stop = () => {
  if (stopping) return;
  stopping = true;
  child.stdin.end();
  setTimeout(() => child.kill('SIGTERM'), 10000).unref();
};
process.on('SIGTERM', stop);
process.on('SIGINT', stop);

createInterface({ input: child.stdout }).on('line', (line) => {
  process.stdout.write(line + '\n');
});

const input = createInterface({ input: process.stdin });
input.on('close', stop);
input.on('line', (line) => {
  let message;
  try { message = JSON.parse(line); } catch {
    record({ kind: 'host-stdin-unparsed', line });
    child.stdin.write(line + '\n');
    return;
  }
  const text = JSON.stringify(message);
  const clientApi = /\/api\/client\/v1\//.test(text);
  if (clientApi) record({ kind: 'client-api', message });
  if (message.method === 'apps' && message.action === 'agentrun') {
    record({ kind: 'agentrun', id: message.id, action: message.action, request: message.request, name: message.name, clientApi });
    process.stdout.write(JSON.stringify({
      version: 1,
      kind: 'apps_result',
      request_id: message.id,
      text: '',
      data: { ok: true, value: { state: 'queued' } },
    }) + '\n');
    return;
  }
  if (message.method === 'apps') {
    record({ kind: 'apps', id: message.id, action: message.action, name: message.name, clientApi });
  } else {
    record({ kind: 'host-stdin', method: message.method ?? null, action: message.action ?? null, clientApi });
  }
  child.stdin.write(line + '\n');
});
