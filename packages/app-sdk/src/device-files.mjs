export const MAX_DEVICE_BYTES = 32 * 1024 * 1024;

function fail(code) {
  const error = new Error(code);
  error.code = code;
  return error;
}

function badPath(value) {
  return typeof value === 'string' && (value.includes('..') || value.includes('/') || value.includes('\\'));
}

/**
 * Interpret one user gesture from a browser, desktop or native file picker.
 * The result is an opaque handle. A path is refused.
 */
export function interpretDevicePick(provider, gesture) {
  if (provider !== 'browser' && provider !== 'desktop' && provider !== 'native') throw fail('foreign');
  if (!gesture || gesture.outcome === 'offline' || gesture.offline) return { outcome: 'offline' };
  if (gesture.outcome === 'denied') return { outcome: 'denied' };
  if (gesture.outcome === 'cancelled') return { outcome: 'cancelled' };
  if (badPath(gesture.path) || badPath(gesture.absolutePath) || badPath(gesture.handle?.id) || badPath(gesture.handle?.name)) throw fail('traversal');
  const handle = gesture.handle;
  if (!handle || !handle.id || !handle.name || handle.mediaType !== 'application/pdf') throw fail('foreign');
  if (handle.size > MAX_DEVICE_BYTES) throw fail('over_limit');
  return { outcome: 'selected', handle: { id: handle.id, provider, mediaType: handle.mediaType, size: handle.size, name: handle.name } };
}

export function planDeviceTransfer(handle, target) {
  if (!handle || !target || badPath(target.project) || badPath(target.app) || badPath(handle.id)) throw fail('traversal');
  if (target.app !== 'paper-agent') throw fail('wrong_app');
  return { uploadId: target.uploadId, project: target.project, app: target.app, handleId: handle.id, digest: target.digest, size: handle.size, mediaType: handle.mediaType };
}

export function createBrowserFileProvider(online = () => true) {
  return { pick: gesture => online() ? interpretDevicePick('browser', gesture) : { outcome: 'offline' } };
}

export function createDesktopFileProvider() {
  return { pick: gesture => interpretDevicePick('desktop', gesture) };
}


/** Upload only the file selected for this project. The same finalization can be retried. */
export async function stageRemotePaper({ origin, token, project, provider, name, bytes, fetchImpl = globalThis.fetch }) {
  if (!(bytes instanceof Uint8Array) || new TextDecoder().decode(bytes.subarray(0, 5)) !== '%PDF-') throw fail('invalid_pdf');
  const stamp = crypto.randomUUID();
  const { handle } = interpretDevicePick(provider, {
    outcome: 'selected',
    handle: { id: `handle-${stamp}`, name, mediaType: 'application/pdf', size: bytes.byteLength },
  });
  const hash = new Uint8Array(await crypto.subtle.digest('SHA-256', bytes));
  const digest = Array.from(hash, byte => byte.toString(16).padStart(2, '0')).join('');
  const plan = planDeviceTransfer(handle, { project, app: 'paper-agent', uploadId: `upload-${stamp}`, digest });
  const base = `${origin}/api/client/v1/projects/${encodeURIComponent(project)}`;
  const transfer = `${base}/device-transfers/${plan.uploadId}`;
  const authorization = `Bearer ${token}`;
  const headers = { Authorization: authorization, 'Content-Type': 'application/json' };

  async function post(url, options) {
    const response = await fetchImpl(url, { method: 'POST', redirect: 'error', ...options });
    if (!response.ok) {
      const payload = await response.json().catch(() => ({}));
      throw fail(typeof payload?.error === 'string' ? payload.error : `HTTP ${response.status}`);
    }
    return response;
  }

  await post(`${base}/device-handles`, { headers, body: JSON.stringify(handle) });
  const upload = await post(transfer, {
    headers: { Authorization: authorization, 'X-Pero-Handle': handle.id, 'Content-Type': plan.mediaType },
    body: bytes,
  });
  if (upload.status !== 202) throw fail('interrupted');
  return {
    async finalize() {
      const response = await post(`${transfer}/finalize`, {
        headers,
        body: JSON.stringify({ app: plan.app, digest, mediaType: plan.mediaType, size: plan.size, handle: handle.id }),
      });
      const receipt = await response.json();
      if (typeof receipt?.paperId !== 'string' || !receipt.paperId || receipt.digest !== digest ||
          receipt.revision !== digest || typeof receipt.created !== 'boolean') throw fail('invalid_receipt');
      return { paperId: receipt.paperId, revision: digest, digest, created: receipt.created };
    },
  };
}
