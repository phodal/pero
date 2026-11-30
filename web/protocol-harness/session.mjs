import { capabilityOutcome, createCapabilitySnapshot, wireAdmissionToOutcome } from '../../packages/app-sdk/src/capability-client.mjs';
import { interpretDevicePick, planDeviceTransfer } from '../../packages/app-sdk/src/device-files.mjs';
import { readPaperResource } from '../../packages/app-sdk/src/resource-read.mjs';
import { observeRun } from '../../packages/app-sdk/src/run-lifecycle.mjs';
import { remotePaperTransport } from '../../packages/app-sdk/src/remote-research.mjs';

export { dispatchRemoteResearchRun } from '../../packages/app-sdk/src/remote-research.mjs';

const textEncoder = new TextEncoder();

async function negotiateRemote(origin, token, capability, operation, fetchImpl) {
  const response = await fetchImpl(`${origin}/api/client/v1/capabilities/negotiate`, {
    method: 'POST',
    headers: { Authorization: `Bearer ${token}`, 'Content-Type': 'application/json' },
    body: JSON.stringify({
      protocolVersion: 1,
      capability,
      operation,
      declaredHost: [capability],
      advertised: true,
    }),
  });
  if (response.status === 401) throw Object.assign(new Error('revoked'), { code: 'revoked' });
  const payload = await response.json();
  if (payload?.outcome === 'accepted' && payload.grant === false) return 'accepted';
  return typeof payload?.code === 'string' ? payload.code : 'invalid_input';
}

async function sha256(bytes) {
  const digest = await crypto.subtle.digest('SHA-256', bytes);
  return [...new Uint8Array(digest)].map(part => part.toString(16).padStart(2, '0')).join('');
}

function paperResource(corpus, id, revision) {
  return {
    ownerHost: corpus.ownerHost,
    sharedProject: corpus.project,
    localProject: corpus.localProject,
    app: corpus.app,
    appInstance: corpus.appInstance,
    appVersion: corpus.appVersion,
    kind: 'paper',
    id,
    revision,
    class: 'immutable',
  };
}

/**
 * One browser session against the protocol harness.
 * The token is a project client. This function does not send an operator credential
 * and it does not call a route outside the selected set.
 */
export async function runProtocolSlice({ origin, corpus, pdfBytes, fetchImpl = globalThis.fetch }) {
  const operations = {};
  for (const [capability, operation] of [['paper', 'read'], ['run', 'observe'], ['device', 'pick']]) {
    const admission = await negotiateRemote(origin, corpus.clientToken, capability, operation, fetchImpl);
    const outcome = wireAdmissionToOutcome(admission);
    if (outcome !== 'ready') {
      throw Object.assign(new Error(outcome), { code: outcome });
    }
    operations[`${capability}/${operation}`] = { version: 1 };
  }
  const snapshot = createCapabilitySnapshot({ providerGeneration: 'browser-1', operations });
  for (const [capability, operation] of [['paper', 'read'], ['run', 'observe'], ['device', 'pick']]) {
    if (capabilityOutcome(snapshot, capability, operation) !== 'ready') {
      throw Object.assign(new Error('incompatible'), { code: 'incompatible' });
    }
  }
  const headers = { Authorization: `Bearer ${corpus.clientToken}` };
  const meResponse = await fetchImpl(`${origin}/api/client/v1/me`, { headers });
  const me = await meResponse.json();
  if (!meResponse.ok || me.role !== 'client' || !me.projects?.includes(corpus.project) || me.token || me.operatorToken) {
    throw Object.assign(new Error('revoked'), { code: 'revoked' });
  }
  const jsonHeaders = { ...headers, 'Content-Type': 'application/json' };
  const papers = remotePaperTransport({ origin, token: corpus.clientToken, project: corpus.project, fetchImpl });
  let opened;
  try {
    opened = await readPaperResource(papers, { resource: paperResource(corpus, corpus.paperId, corpus.revision) });
  } catch (error) {
    if (!error || error.code !== 'missing') throw error;
  }
  const pdf = pdfBytes ?? textEncoder.encode(corpus.pdf);
  const digest = await sha256(pdf);
  const stamp = globalThis.crypto?.randomUUID?.() ?? `${Date.now().toString(16)}${Math.random().toString(16).slice(2)}`;
  const handleId = `handle-${stamp}`;
  const uploadId = `upload-${stamp}`;
  const requestId = `req-${stamp}`;
  const pick = interpretDevicePick('browser', {
    outcome: 'selected',
    handle: { id: handleId, name: 'note.pdf', mediaType: 'application/pdf', size: pdf.byteLength },
  });
  const plan = planDeviceTransfer(pick.handle, {
    project: corpus.project, app: 'paper-agent', uploadId, digest,
  });
  if (plan.path || pick.handle.path) throw Object.assign(new Error('traversal'), { code: 'traversal' });
  const registered = await fetchImpl(`${origin}/api/client/v1/projects/${corpus.project}/device-handles`, {
    method: 'POST', headers: jsonHeaders,
    body: JSON.stringify({ id: pick.handle.id, provider: 'browser', mediaType: pick.handle.mediaType, size: pick.handle.size, name: pick.handle.name }),
  });
  if (!registered.ok) throw Object.assign(new Error('foreign'), { code: 'foreign' });
  const uploaded = await fetchImpl(`${origin}/api/client/v1/projects/${corpus.project}/device-transfers/${plan.uploadId}`, {
    method: 'POST',
    headers: { Authorization: headers.Authorization, 'X-Pero-Handle': pick.handle.id, 'Content-Type': 'application/pdf' },
    body: pdf,
  });
  if (uploaded.status !== 202) throw Object.assign(new Error('interrupted'), { code: 'interrupted' });
  async function finalize() {
    const response = await fetchImpl(`${origin}/api/client/v1/projects/${corpus.project}/device-transfers/${plan.uploadId}/finalize`, {
      method: 'POST', headers: jsonHeaders,
      body: JSON.stringify({ app: 'paper-agent', digest, mediaType: 'application/pdf', size: pdf.byteLength, handle: pick.handle.id }),
    });
    const payload = await response.json();
    if (!response.ok) throw Object.assign(new Error(payload.error || 'unavailable'), { code: payload.error || 'unavailable' });
    return payload;
  }
  const first = await finalize();
  const second = await finalize();
  const imported = await readPaperResource(papers, { resource: paperResource(corpus, first.paperId, first.revision) });
  const reopened = await readPaperResource(papers, { resource: paperResource(corpus, first.paperId, first.revision) });
  const observeStatus = new Map();
  const runs = {
    async observe(call) {
      let response;
      try {
        response = await fetchImpl(`${origin}/api/client/v1/projects/${corpus.project}/runs/observe`, {
          method: 'POST', headers: jsonHeaders, body: JSON.stringify({ binding: call.binding, request: call.request }),
        });
      } catch (error) {
        throw Object.assign(new Error('unknown'), { code: 'unknown', cause: error });
      }
      let payload;
      try {
        payload = await response.json();
      } catch (error) {
        observeStatus.set(call.request.requestId, response.status);
        throw Object.assign(new Error('unknown'), { code: 'unknown', cause: error });
      }
      observeStatus.set(call.request.requestId, response.status);
      if (!response.ok) {
        const code = payload.outcome || payload.error;
        // Control plane answers a missing Run with 404 + outcome unknown.
        if (response.status === 404 && code === 'unknown') {
          throw Object.assign(new Error('absent'), { code: 'absent' });
        }
        throw Object.assign(new Error(code || 'unknown'), { code: code || 'unknown' });
      }
      return payload;
    },
  };
  const binding = {
    kind: 'control_plane_run', ownerHost: corpus.runOwner, project: corpus.project,
    id: corpus.runId, generation: 1, scope: corpus.project,
  };
  // Production may have no seeded Run. Soft-fail only that absent first observe.
  let observed;
  let disconnected;
  let replay;
  try {
    observed = await observeRun(runs, {
      binding, request: { operation: 'status', requestId, inputHash: 'same', generation: 1 },
    });
  } catch (error) {
    if (!error || error.code !== 'absent') throw error;
    observed = { outcome: 'unknown', effect: 'none' };
    disconnected = { outcome: 'unknown', effect: 'none' };
    replay = { outcome: 'unknown', effect: 'none' };
  }
  if (disconnected === undefined) {
    disconnected = await observeRun(runs, {
      binding, knownStatus: observed.status,
      request: { operation: 'status', requestId: `disconnect-${stamp}`, inputHash: 'same', generation: 1, consumerClosed: true },
    });
    replay = await observeRun(runs, {
      binding, request: { operation: 'status', requestId, inputHash: 'same', generation: 1 },
    });
  }
  return {
    me, opened, first, second, imported, reopened, observed, disconnected, replay, digest,
    disconnectStatus: observeStatus.get(`disconnect-${stamp}`),
  };
}

/**
 * Issue a short-lived machine pairing for projects this client already has.
 * The code is confirmed on the machine. This call does not send an operator credential.
 */
export async function issueWorkerPairing({ origin, token, projects, operatorToken, fetchImpl = globalThis.fetch }) {
  if (operatorToken) throw Object.assign(new Error('operator token'), { code: 'operator_token' });
  const response = await fetchImpl(`${origin}/api/client/v1/worker-pairings`, {
    method: 'POST',
    headers: { Authorization: `Bearer ${token}`, 'Content-Type': 'application/json' },
    body: JSON.stringify({ projects }),
  });
  const payload = await response.json();
  if (!response.ok) throw Object.assign(new Error(payload.error || 'pairing failed'), { code: payload.error || 'pairing_failed' });
  return payload;
}

export async function listProjectWorkers({ origin, token, fetchImpl = globalThis.fetch }) {
  const response = await fetchImpl(`${origin}/api/client/v1/workers?view=observed`, {
    headers: { Authorization: `Bearer ${token}` },
  });
  const payload = await response.json();
  if (!response.ok) throw Object.assign(new Error(payload.error || 'workers failed'), { code: payload.error || 'workers_failed' });
  return payload.workers ?? [];
}
