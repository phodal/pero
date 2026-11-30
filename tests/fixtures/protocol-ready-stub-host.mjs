/**
 * Minimal Host for the opt-in Native protocol-ready window harness.
 * Emits ready, answers apps (including agentrun), and never opens a remote
 * surface. Used only when PERO_NATIVE_HOST points here.
 *
 *   node tests/fixtures/protocol-ready-stub-host.mjs <log.jsonl>
 */
import { createInterface } from 'node:readline';
import { appendFileSync, writeFileSync } from 'node:fs';

const logPath = process.argv[2];
if (!logPath) {
  console.error('Usage: protocol-ready-stub-host.mjs <log.jsonl>');
  process.exit(1);
}
writeFileSync(logPath, '');
const record = (entry) => appendFileSync(logPath, JSON.stringify({ at: new Date().toISOString(), ...entry }) + '\n');

process.stdout.write(JSON.stringify({ version: 1, kind: 'ready', request_id: null, text: '' }) + '\n');
process.stdout.write(JSON.stringify({ version: 1, kind: 'settings', request_id: null, text: process.env.PERO_LOCALE || 'en' }) + '\n');

const input = createInterface({ input: process.stdin });
input.on('close', () => process.exit(0));
input.on('line', (line) => {
  let message;
  try { message = JSON.parse(line); } catch {
    record({ kind: 'host-stdin-unparsed', line });
    return;
  }
  const text = JSON.stringify(message);
  const clientApi = /\/api\/client\/v1\//.test(text);
  if (clientApi) record({ kind: 'client-api', message });
  if (message.method === 'apps') {
    const value = message.action === 'agentrun'
      ? { state: 'queued' }
      : message.action === 'apps_list'
        ? []
        : message.action === 'apps_open'
          ? { name: message.name, panel: message.panel || 'main' }
          : {};
    record({
      kind: message.action === 'agentrun' ? 'agentrun' : 'apps',
      id: message.id,
      action: message.action,
      request: message.request,
      name: message.name,
      clientApi,
    });
    process.stdout.write(JSON.stringify({
      version: 1,
      kind: 'apps_result',
      request_id: message.id,
      text: '',
      data: { ok: true, value },
    }) + '\n');
    return;
  }
  record({ kind: 'host-stdin', method: message.method ?? null, action: message.action ?? null, clientApi });
});
