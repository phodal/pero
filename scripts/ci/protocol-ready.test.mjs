import assert from 'node:assert/strict';
import { spawnSync } from 'node:child_process';
import { readFileSync } from 'node:fs';
import test from 'node:test';
import { capabilityOutcome, createCapabilitySnapshot, wireAdmissionToOutcome } from '../../packages/app-sdk/src/host-client/capability-client.ts';
import { dispatchEnvelope } from '../../clients/electron/src/main/capability-dispatch.mjs';
import { admitNegotiation, remoteNegotiationKnown } from '../../clients/electron/src/main/capability-negotiate.mjs';

const root = new URL('../../', import.meta.url);
const corpus = JSON.parse(readFileSync(new URL('protocol/fixtures/protocol-ready/corpus.json', root), 'utf8'));
const inventory = JSON.parse(readFileSync(new URL('protocol/inventory/capabilities.json', root), 'utf8'));

test('Electron dispatch matches the protocol corpus', () => {
  for (const item of corpus.dispatch) {
    const result = dispatchEnvelope(item.body);
    if (item.error) {
      assert.equal(result.ok, false, item.id);
      assert.equal(result.error.code, item.error, item.id);
      continue;
    }
    assert.equal(result.ok, true, item.id);
    assert.equal(result.route, item.route, item.id);
    assert.equal(result.owner, item.owner, item.id);
    assert.equal(result.injectOperation, item.injectOperation, item.id);
    assert.deepEqual(result.body, item.forward, item.id);
    assert.equal(item.remote, false, item.id);
    assert.equal(result.route.startsWith('/host/'), true, item.id);
  }
});

test('session soft-fail distinguishes absent Run from transport failures', () => {
  const result = spawnSync(process.execPath, ['--test', 'clients/web/protocol-harness/session-soft-fail.test.mjs'], {
    encoding: 'utf8',
  });
  if (result.status !== 0) {
    console.log(result.stdout);
    console.error(result.stderr);
  }
  assert.equal(result.status, 0);
});

test('version negotiation fails closed before a transport call', () => {
  for (const item of corpus.version) {
    const snapshot = createCapabilitySnapshot({
      protocolVersion: item.protocolVersion,
      providerGeneration: 'browser-1',
      operations: { 'paper/read': { version: 1 }, 'run/observe': { version: 1 }, 'run/dispatch': { version: 1 }, 'device/pick': { version: 1 } },
    });
    assert.equal(capabilityOutcome(snapshot, item.capability, item.operation), item.outcome, item.id);
  }
});

test('wire admission maps to SDK outcomes and remote known matches corpus', () => {
  assert.equal(wireAdmissionToOutcome('accepted'), 'ready');
  assert.equal(wireAdmissionToOutcome('missing_version'), 'incompatible');
  assert.equal(wireAdmissionToOutcome('version_mismatch'), 'incompatible');
  assert.equal(wireAdmissionToOutcome('denied'), 'denied');
  assert.equal(wireAdmissionToOutcome('unavailable'), 'offline');
  assert.equal(wireAdmissionToOutcome('unknown_operation'), 'unsupported');
  const known = remoteNegotiationKnown();
  for (const item of corpus.version) {
    const wire = admitNegotiation({
      protocolVersion: item.protocolVersion,
      capability: item.capability,
      operation: item.operation,
      declaredHost: [item.capability],
      advertised: true,
    }, known);
    assert.equal(wireAdmissionToOutcome(wire), item.outcome, item.id);
  }
  assert.equal(admitNegotiation({
    capability: 'paper', operation: 'read', declaredHost: ['paper'], advertised: true,
  }, known), 'missing_version');
  assert.equal(admitNegotiation({
    protocolVersion: 1, capability: 'agent', operation: 'start', declaredHost: ['agent'], advertised: true,
  }, known), 'unknown_operation');
});

test('local-only operations are not remote grants', () => {
  const local = new Set();
  const dotted = new Set();
  for (const family of inventory.families) {
    for (const operation of family.operations ?? []) {
      if (operation.exposure === 'local_only' || operation.exposure === 'privileged') {
        const slash = `${family.id}/${operation.name}`;
        local.add(slash);
        dotted.add(slash.replace('/', '.'));
      }
    }
  }
  for (const name of corpus.notRemote) {
    assert.equal(local.has(name), true, name);
    assert.equal(corpus.remoteAllow.includes(name), false, name);
    assert.equal(corpus.remoteAllow.includes(name.replace('/', '.')), false, name);
  }
  assert.equal(dotted.has('agent.start'), true);
  assert.equal(corpus.remoteAllow.includes('paper.read'), true);
  for (const grant of corpus.remoteAllow) {
    assert.equal(dotted.has(grant), false, grant);
    assert.equal(local.has(grant.replaceAll('.', '/')), false, grant);
  }
  const clients = readFileSync(new URL('server/internal/httpapi/clients.go', root), 'utf8');
  assert.match(clients, /app-resources\/paper/);
  assert.match(clients, /runs\/observe/);
  assert.match(clients, /runs\/dispatch/);
  assert.match(clients, /device-handles/);
  assert.match(clients, /capabilities\/negotiate/);
  assert.doesNotMatch(clients, /\/host\/app-agent/);
  const electron = readFileSync(new URL('clients/electron/src/main/capability-dispatch.mjs', root), 'utf8');
  const native = readFileSync(new URL('crates/pero-ui/src/capability_dispatch.rs', root), 'utf8');
  assert.match(electron, /protocol\/inventory\/capabilities\.json/);
  assert.match(native, /protocol\/inventory\/capabilities\.json/);
  const harness = readFileSync(new URL('clients/web/protocol-harness/session.mjs', root), 'utf8');
  assert.doesNotMatch(harness, /electron|capacitor|preload/);
  const exports = JSON.parse(readFileSync(new URL('packages/app-sdk/test/contracts/public-exports.json', root), 'utf8'));
  for (const name of ['readPaperResource', 'observeRun', 'dispatchResearchRun', 'interpretDevicePick', 'planDeviceTransfer', 'capabilityOutcome', 'wireAdmissionToOutcome']) {
    assert.equal(exports.entries['.'].includes(name), true, name);
  }
});
