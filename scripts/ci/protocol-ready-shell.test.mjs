/**
 * CI: protocol-ready agent envelopes through production DesktopApps.serve.
 * Fake only the Host / agentrun boundary. No Electron process required.
 */
import assert from 'node:assert/strict';
import { buildSync } from 'esbuild';
import { mkdtempSync, readFileSync, rmSync, writeFileSync } from 'node:fs';
import { createRequire } from 'node:module';
import { tmpdir } from 'node:os';
import { dirname, join, resolve } from 'node:path';
import test from 'node:test';
import { fileURLToPath } from 'node:url';

const root = resolve(dirname(fileURLToPath(import.meta.url)), '../..');
const corpus = JSON.parse(readFileSync(resolve(root, 'protocol/fixtures/protocol-ready/corpus.json'), 'utf8'));

test('DesktopApps.serve forwards protocol-ready agent envelopes to agentrun', async () => {
  const dir = mkdtempSync(join(tmpdir(), 'pero-protocol-ready-shell-'));
  try {
    const electronMock = join(dir, 'electron-mock.cjs');
    writeFileSync(electronMock, `
      module.exports = { net: { fetch() { throw new Error('Unexpected Electron HTTP'); } } };
    `);
    const appsBundle = join(dir, 'desktop-apps.cjs');
    buildSync({
      absWorkingDir: root,
      entryPoints: [resolve(root, 'clients/electron/src/main/apps.ts')],
      outfile: appsBundle,
      bundle: true,
      platform: 'node',
      format: 'cjs',
      alias: { electron: electronMock },
      logLevel: 'silent',
    });
    const require = createRequire(import.meta.url);
    const { DesktopApps } = require(appsBundle);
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
    try {
      for (const item of corpus.dispatch) {
        if (item.id !== 'agent-status' && item.id !== 'agent-start-stays-local') continue;
        assert.equal(item.remote, false, item.id);
        assert.equal(item.route, '/host/app-agent', item.id);
        const before = commands.length;
        const response = await apps.serve(new Request('pero-app://paper-agent/host/capability', {
          method: 'POST',
          headers: { Origin: 'pero-app://paper-agent', 'Content-Type': 'application/json' },
          body: JSON.stringify(item.body),
        }));
        assert.equal(response.status, 200, item.id);
        assert.equal(commands.length, before + 1, item.id);
        const command = commands.at(-1);
        assert.equal(command.action, 'agentrun', item.id);
        assert.deepEqual(command.request, item.forward, item.id);
        assert.deepEqual(await response.json(), { state: 'queued' }, item.id);
      }
      assert.equal(commands.every(command => command.action === 'agentrun'), true);

      const wireOutcome = {
        accepted: 'ready',
        missing_version: 'incompatible',
        version_mismatch: 'incompatible',
        unknown_operation: 'unsupported',
        invalid_input: 'unsupported',
      };
      const beforeNegotiate = commands.length;
      for (const item of corpus.version) {
        const response = await apps.serve(new Request('pero-app://paper-agent/host/capability/negotiate', {
          method: 'POST',
          headers: { Origin: 'pero-app://paper-agent', 'Content-Type': 'application/json' },
          body: JSON.stringify({
            protocolVersion: item.protocolVersion,
            capability: item.capability,
            operation: item.operation,
            declaredHost: [item.capability],
            advertised: true,
          }),
        }));
        const payload = await response.json();
        const wire = payload.outcome === 'accepted' ? 'accepted' : payload.code;
        if (wire === 'accepted') {
          assert.equal(response.status, 200, item.id);
          assert.equal(payload.grant, false, item.id);
        } else {
          assert.equal(response.status, 403, item.id);
        }
        assert.equal(wireOutcome[wire], item.outcome, item.id);
      }
      const missing = await apps.serve(new Request('pero-app://paper-agent/host/capability/negotiate', {
        method: 'POST',
        headers: { Origin: 'pero-app://paper-agent', 'Content-Type': 'application/json' },
        body: JSON.stringify({
          capability: 'paper', operation: 'read', declaredHost: ['paper'], advertised: true,
        }),
      }));
      assert.equal(missing.status, 403);
      assert.equal((await missing.json()).code, 'missing_version');
      const malformed = await apps.serve(new Request('pero-app://paper-agent/host/capability/negotiate', {
        method: 'POST',
        headers: { Origin: 'pero-app://paper-agent', 'Content-Type': 'application/json' },
        body: '{"protocolVersion":1,',
      }));
      assert.equal(malformed.status, 403);
      assert.equal((await malformed.json()).code, 'invalid_input');
      const foreign = await apps.serve(new Request('pero-app://paper-agent/host/capability/negotiate', {
        method: 'POST',
        headers: { Origin: 'pero-app://notebook', 'Content-Type': 'application/json' },
        body: JSON.stringify({ protocolVersion: 1, capability: 'paper', operation: 'read', declaredHost: ['paper'], advertised: true }),
      }));
      assert.equal(foreign.status, 403);
      assert.equal(commands.length, beforeNegotiate);
    } finally {
      apps.close();
    }
  } finally {
    rmSync(dir, { recursive: true, force: true });
  }
});
