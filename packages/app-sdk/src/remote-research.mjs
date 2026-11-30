import { dispatchResearchRun } from './run-lifecycle.mjs';

export function remotePaperTransport({ origin, token, project, fetchImpl = globalThis.fetch }) {
  return {
    async read(request) {
      const response = await fetchImpl(`${origin}/api/client/v1/projects/${encodeURIComponent(project)}/app-resources/paper`, {
        method: 'POST', redirect: 'error',
        headers: { Authorization: `Bearer ${token}`, 'Content-Type': 'application/json' },
        body: JSON.stringify(request.resource),
      });
      const payload = await response.json();
      if (!response.ok) {
        const code = payload.error || 'owner_unavailable';
        throw Object.assign(new Error(code), { code });
      }
      return payload;
    },
  };
}

const dispatchErrors = {
  'no enrolled machine': 'no_enrolled_machine',
  'worker unavailable': 'worker_unavailable',
  'worker busy': 'worker_busy',
  'wrong project': 'wrong_project',
  'authentication required': 'unauthorized',
  'invalid client credentials': 'unauthorized',
  'invalid research dispatch': 'invalid',
};

function dispatchFailure(status, error) {
  let code = dispatchErrors[error];
  if (!code && status === 401) code = 'unauthorized';
  if (!code && status === 403) code = 'wrong_project';
  if (!code && status === 409 && String(error).includes('conflict')) code = 'conflict';
  if (!code) code = 'unknown';
  return Object.assign(new Error(error || code), { code });
}

/**
 * Create and dispatch one research Run on the persistent control plane.
 * The token is a project client. An empty machine is refused before the request.
 */
export async function dispatchRemoteResearchRun({ origin, token, project, request, fetchImpl = globalThis.fetch }) {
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
