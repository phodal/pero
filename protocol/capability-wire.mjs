/**
 * Fail-closed Admit for CapabilityNegotiation.
 * JS twin of server/internal/capabilitywire.Admit and
 * pero_contracts::capability_wire::admit. Accepted is not a grant.
 *
 * @param {unknown} value parsed negotiation document
 * @param {Set<string>} known capability\\0operation pairs this transport admits
 * @returns {string} admission code
 */
export function admit(value, known) {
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
