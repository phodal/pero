import { dispatchResearchRun, observeRun } from './run-lifecycle.ts';
import { readPaperResource } from './resource-read.ts';

import type { PaperReadRequest, PaperReadTransport } from './resource-read.ts';

import type {
  ResearchDispatch, ResearchDispatchRequest, RunObservation, RunObservationRequest, RunObservationTransport,
} from './run-lifecycle.ts';

interface RemoteProject {
  origin: string;
  token: string;
  project: string;
  fetchImpl?: typeof fetch;
}

export function remotePaperTransport({ origin, token, project, fetchImpl = globalThis.fetch }: RemoteProject): PaperReadTransport & {
  checkDownload(request: PaperReadRequest): Promise<'available' | 'offline' | 'denied' | 'project_denied'>;
} {
  const send = (request: PaperReadRequest, minimal = false) => fetchImpl(`${origin}/api/client/v1/projects/${encodeURIComponent(project)}/app-resources/paper`, {
    method: 'POST', redirect: 'error',
    headers: { Authorization: `Bearer ${token}`, 'Content-Type': 'application/json', ...(minimal && { Prefer: 'return=minimal' }) },
    body: JSON.stringify(request.resource),
  });
  return {
    async read(request) {
      const response = await send(request);
      const payload = await response.json();
      if (!response.ok) {
        const code = payload.error || 'owner_unavailable';
        throw Object.assign(new Error(code), { code });
      }
      return payload;
    },
    async checkDownload(request) {
      let response;
      try {
        response = await send(request, true);
      } catch {
        return 'offline';
      }
      if (response.status === 204) return 'available';
      if (response.status === 401) return 'project_denied';
      if (response.status === 403) {
        const { error } = await response.json();
        return ['revoked', 'disabled_app'].includes(error) ? 'project_denied' : 'denied';
      }
      if (response.status === 404) return 'denied';
      if (response.status === 409) {
        return (await response.json()).error === 'owner_unavailable' ? 'offline' : 'denied';
      }
      if (!response.ok) throw new Error(`Could not check this download (HTTP ${response.status}).`);
      // Older control planes return the complete evidence for the same resource.
      await readPaperResource({ read: () => response.json() }, request);
      return 'available';
    },
  };
}

const dispatchErrors: Record<string, string> = {
  'no enrolled machine': 'no_enrolled_machine',
  'worker unavailable': 'worker_unavailable',
  'worker busy': 'worker_busy',
  'wrong project': 'wrong_project',
  'authentication required': 'unauthorized',
  'invalid client credentials': 'unauthorized',
  'invalid research dispatch': 'invalid',
};

function dispatchFailure(status: number, error?: string) {
  let code = error ? dispatchErrors[error] : undefined;
  if (!code && status === 401) code = 'unauthorized';
  if (!code && status === 403) code = 'wrong_project';
  if (!code && status === 409 && String(error).includes('conflict')) code = 'conflict';
  if (!code) code = 'unknown';
  return Object.assign(new Error(error || code), { code });
}

function observeFailure(status: number, payload: { outcome?: string; error?: string }) {
  const code = payload.outcome || payload.error || 'unknown';
  if (status === 404 && code === 'unknown') return Object.assign(new Error('absent'), { code: 'absent' });
  return Object.assign(new Error(code), { code });
}

/**
 * Observe one control-plane Run. The body is the existing observe envelope:
 * binding plus request. Extra fields on the SDK call are not sent.
 */
export function remoteRunTransport({ origin, token, project, fetchImpl = globalThis.fetch }: RemoteProject): RunObservationTransport {
  return {
    async observe(call) {
      const request: RunObservationRequest["request"] = {
        operation: call.request.operation,
        requestId: call.request.requestId,
        inputHash: call.request.inputHash,
        generation: call.request.generation ?? call.binding.generation,
      };
      if (call.request.cursor != null) request.cursor = call.request.cursor;
      if (call.request.consumerClosed) request.consumerClosed = true;
      const response = await fetchImpl(`${origin}/api/client/v1/projects/${encodeURIComponent(project)}/runs/observe`, {
        method: 'POST', redirect: 'error',
        headers: { Authorization: `Bearer ${token}`, 'Content-Type': 'application/json' },
        body: JSON.stringify({
          binding: {
            kind: call.binding.kind,
            ownerHost: call.binding.ownerHost,
            project: call.binding.project,
            id: call.binding.id,
            generation: call.binding.generation,
            scope: call.binding.scope ?? project,
          },
          request,
        }),
      });
      const payload = await response.json();
      if (!response.ok) throw observeFailure(response.status, payload);
      return payload;
    },
  };
}

export function observeRemoteRun({ origin, token, project, request, fetchImpl = globalThis.fetch }: RemoteProject & {
  request: RunObservationRequest;
}): Promise<RunObservation> {
  return observeRun(remoteRunTransport({ origin, token, project, fetchImpl }), request);
}

/**
 * Create and dispatch one research Run on the persistent control plane.
 * The token is a project client. An empty machine is refused before the request.
 */
export async function dispatchRemoteResearchRun({ origin, token, project, request, fetchImpl = globalThis.fetch }: RemoteProject & {
  request: Omit<ResearchDispatchRequest, 'project'>;
}): Promise<ResearchDispatch> {
  const headers = { Authorization: `Bearer ${token}`, 'Content-Type': 'application/json' };
  return dispatchResearchRun({
    async dispatch(call) {
      const response = await fetchImpl(`${origin}/api/client/v1/projects/${encodeURIComponent(project)}/runs/dispatch`, {
        method: 'POST',
        redirect: 'error',
        headers,
        body: JSON.stringify({
          requestId: call.requestId,
          workerId: call.workerId,
          title: call.title,
          prompt: call.prompt,
          acceptance: call.acceptance,
          workspaceKey: call.workspaceKey,
          agentId: call.agentId,
        }),
      });
      const payload = await response.json();
      if (!response.ok) throw dispatchFailure(response.status, payload.error);
      return payload;
    },
  }, { ...request, project });
}
