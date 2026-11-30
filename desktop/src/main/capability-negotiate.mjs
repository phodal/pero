import inventory from '../../../protocol/inventory/capabilities.json' with { type: 'json' };
import corpus from '../../../protocol/fixtures/protocol-ready/corpus.json' with { type: 'json' };

/** Map a corpus remoteAllow id onto a capability/operation pair. */
export function remoteAllowPair(id) {
  if (id === 'device.files.pick') return ['device', 'pick'];
  if (id === 'device.files.transfer') return ['device', 'transfer'];
  const dot = id.indexOf('.');
  if (dot <= 0 || id.indexOf('.', dot + 1) !== -1) return null;
  return [id.slice(0, dot), id.slice(dot + 1)];
}

function knownFromInventory() {
  const known = new Set();
  for (const family of inventory.families) {
    for (const operation of family.operations ?? []) {
      known.add(`${family.id}\0${operation.name}`);
    }
  }
  return known;
}

function knownFromRemoteAllow() {
  const known = new Set();
  for (const id of corpus.remoteAllow) {
    const pair = remoteAllowPair(id);
    if (pair) known.add(`${pair[0]}\0${pair[1]}`);
  }
  return known;
}

/** Local shells admit inventory ops plus the remoteAllow set (equivalent fixtures). */
export function localNegotiationKnown() {
  return new Set([...knownFromInventory(), ...knownFromRemoteAllow()]);
}

/** Remote HTTP admits only remoteAllow. notRemote stays unknown_operation. */
export function remoteNegotiationKnown() {
  return knownFromRemoteAllow();
}

/** Fail-closed Admit twin of server/internal/capabilitywire.Admit. */
export function admitNegotiation(value, known) {
  if (!value || typeof value !== 'object' || Array.isArray(value)) return 'invalid_input';
  const allowed = new Set(['protocolVersion', 'capability', 'operation', 'declaredHost', 'advertised']);
  if (Object.keys(value).some(key => !allowed.has(key))) return 'invalid_input';
  if (!Object.hasOwn(value, 'protocolVersion')) return 'missing_version';
  const version = value.protocolVersion;
  if (typeof version !== 'number' || !Number.isInteger(version) || version < 0 || version > 4294967295) {
    return 'invalid_input';
  }
  if (version !== 1) return 'version_mismatch';
  if (typeof value.capability !== 'string' || value.capability.length < 1 || value.capability.length > 64) {
    return 'invalid_input';
  }
  if (typeof value.operation !== 'string' || value.operation.length < 1 || value.operation.length > 64) {
    return 'invalid_input';
  }
  if (!Array.isArray(value.declaredHost) || value.declaredHost.some(item => typeof item !== 'string')) {
    return 'invalid_input';
  }
  if (typeof value.advertised !== 'boolean') return 'invalid_input';
  return known.has(`${value.capability}\0${value.operation}`) ? 'accepted' : 'unknown_operation';
}

export function negotiationResponse(result, capability, operation) {
  if (result === 'accepted') {
    return Response.json({ outcome: 'accepted', grant: false }, { headers: { 'Cache-Control': 'no-store' } });
  }
  const body = { code: result, message: 'capability negotiation refused' };
  if (typeof capability === 'string') body.capability = capability;
  if (typeof operation === 'string') body.operation = operation;
  return Response.json(body, { status: 403, headers: { 'Cache-Control': 'no-store' } });
}

const localKnown = localNegotiationKnown();

/** Answer a CapabilityNegotiation on the local /host surface. Not a grant. */
export function negotiateLocal(value) {
  const result = admitNegotiation(value, localKnown);
  const capability = value && typeof value === 'object' ? value.capability : undefined;
  const operation = value && typeof value === 'object' ? value.operation : undefined;
  return negotiationResponse(result, capability, operation);
}
