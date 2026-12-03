export interface PaperResourceRef {
  ownerHost: string;
  sharedProject?: string;
  localProject: string;
  app: string;
  appInstance: string;
  appVersion: string;
  kind: string;
  id: string;
  revision: string;
  class: 'immutable' | 'observed';
}

export interface PaperReadRequest {
  resource: PaperResourceRef;
}

export interface PaperReadResult {
  ownerHost: string;
  revision: string;
  digest: string;
  mediaType: string;
  body: Uint8Array;
  provenance: string;
}

export interface PaperReadTransport {
  read(request: PaperReadRequest): Promise<{
    ownerHost: string;
    revision: string;
    digest: string;
    mediaType: string;
    body: string | Uint8Array;
    provenance: string;
  }>;
}

export const PAPER_EVIDENCE: string = 'pero-paper-evidence-v1';
export const PAPER_DIGEST: string = '34ad712113ddbb4f4c4dc5f46380924a5ff69f53e0e5bc1b63e03c5bb6d44f90';
export const DOMAIN_PROVENANCE: string = 'domain:paper';

const forbidden = ['path', 'url', 'token', 'backend', 'workerToken', 'operatorToken', 'absolutePath'];

function fail(code: string) { return Object.assign(new Error(code), { code }); }

function containsForbidden(value: unknown) {
  return Boolean(value) && typeof value === 'object' && forbidden.some(key => Object.prototype.hasOwnProperty.call(value, key));
}

function bytes(value: string | Uint8Array) {
  if (typeof value !== 'string') return value instanceof Uint8Array ? value : new Uint8Array(value ?? []);
  const binary = atob(value);
  const out = new Uint8Array(binary.length);
  for (let i = 0; i < binary.length; i += 1) out[i] = binary.charCodeAt(i);
  return out;
}

async function sha256(body: Uint8Array) {
  const input = body.buffer instanceof ArrayBuffer ? body as Uint8Array<ArrayBuffer> : new Uint8Array(body);
  const digest = await crypto.subtle.digest('SHA-256', input);
  return [...new Uint8Array(digest)].map(part => part.toString(16).padStart(2, '0')).join('');
}

/**
 * Read one Paper revision through the caller's transport.
 * A response from any other owner, or one that carries a path or credential, is refused.
 * This function has no second transport and does not upload the object.
 */
export async function readPaperResource(transport: PaperReadTransport, request: PaperReadRequest): Promise<PaperReadResult> {
  const resource = request?.resource;
  if (!transport || typeof transport.read !== 'function' || !resource) throw fail('missing');
  if (containsForbidden(request) || containsForbidden(resource)) throw fail('spoofed');
  if (resource.class !== 'immutable' || resource.app !== 'paper-agent' || resource.kind !== 'paper') throw fail('unsupported');
  let value;
  try {
    value = await transport.read(request);
  } catch (error) {
    if (error && typeof error === 'object' && 'code' in error && error.code) throw error;
    throw fail('owner_unavailable');
  }
  if (!value || value.ownerHost !== resource.ownerHost) throw fail('owner_unavailable');
  if (value.revision !== resource.revision || value.digest !== resource.revision || value.provenance !== DOMAIN_PROVENANCE) throw fail('stale');
  if (containsForbidden(value)) throw fail('spoofed');
  const ownerHost = value.ownerHost;
  const digest = value.digest;
  const mediaType = value.mediaType;
  const provenance = value.provenance;
  const body = bytes(value.body);
  if (await sha256(body) !== digest) throw fail('stale');
  return { ownerHost, revision: resource.revision, digest, mediaType, body, provenance };
}
