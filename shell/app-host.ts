import { createCapabilityClient, createCapabilitySnapshot } from '../packages/app-sdk/src/capability-client.mjs';
import { dispatchRemoteResearchRun, observeRemoteRun, remotePaperTransport } from '../packages/app-sdk/src/remote-research.mjs';
import { readPaperResource } from '../packages/app-sdk/src/resource-read.mjs';
import type { ResearchDispatch, ResearchDispatchRequest, RunObservation, RunObservationRequest } from '../packages/app-sdk/src/run-lifecycle.mjs';
import type { Artifact, ArtifactFile, ArtifactPage, Detail, Identity, Run, RunEvent, Task, TaskPage, Worker } from '../protocol/generated/remote.ts';

export type { Artifact, ArtifactFile, Detail, Run, RunObservation, Task, Worker };
export type RunDraft = Omit<ResearchDispatchRequest, 'project'>;
export type RunObserve = { requestId: string; operation: 'status' | 'events'; cursor?: number };

function invalid(kind: string): never {
  throw new Error(`invalid client ${kind}`);
}

export function controlPlaneOrigin(input: string) {
  const url = new URL(input.trim());
  const loopback = url.hostname === '127.0.0.1' || url.hostname === 'localhost';
  if ((url.protocol !== 'https:' && !(loopback && url.protocol === 'http:')) ||
      url.username || url.password || url.pathname !== '/' || url.search || url.hash) {
    throw new Error('Enter an HTTPS server origin. HTTP is available for localhost.');
  }
  return url.origin;
}

function clientRun(value: unknown): Run {
  if (!value || typeof value !== 'object' || Array.isArray(value)) invalid('run');
  const run = value as Run;
  if (typeof run.id !== 'string' || !run.id || typeof run.task_id !== 'string' || !run.task_id ||
      typeof run.status !== 'string' || !run.status || !Number.isInteger(run.generation) || run.generation < 1) {
    invalid('run');
  }
  return run;
}

function clientTask(value: unknown): Task {
  if (!value || typeof value !== 'object' || Array.isArray(value)) invalid('task');
  const task = value as Task;
  if (typeof task.id !== 'string' || !task.id || typeof task.title !== 'string' || !task.title.trim() ||
      typeof task.prompt !== 'string' || typeof task.acceptance !== 'string' ||
      typeof task.project_id !== 'string' || !task.project_id || typeof task.state !== 'string' || !task.state ||
      typeof task.workspace_key !== 'string' || typeof task.agent_id !== 'string') {
    invalid('task');
  }
  if (task.run) clientRun(task.run);
  return task;
}

export function clientTaskPage(value: unknown): TaskPage {
  if (!value || typeof value !== 'object' || Array.isArray(value)) invalid('task');
  const page = value as Record<string, unknown>;
  if (page.tasks != null && !Array.isArray(page.tasks)) invalid('task');
  const next = page.next_cursor;
  if (next != null && (typeof next !== 'string' || next.length === 0 || next.length > 128)) invalid('task');
  return {
    tasks: (page.tasks ?? []).map(clientTask),
    has_more: page.has_more === true,
    next_cursor: typeof next === 'string' ? next : null,
  };
}

export function clientDetail(value: unknown): Detail {
  if (!value || typeof value !== 'object' || Array.isArray(value)) invalid('task');
  const body = value as Record<string, unknown>;
  const task = clientTask(body.task);
  if (body.events != null && !Array.isArray(body.events)) invalid('task');
  if (body.events_truncated !== undefined && typeof body.events_truncated !== 'boolean') invalid('task');
  const events = (body.events ?? []) as RunEvent[];
  for (const event of events) {
    if (!event || !Number.isInteger(event.seq) || event.seq < 1 || typeof event.kind !== 'string' || !event.kind) invalid('task');
  }
  return {
    task,
    run: body.run == null ? task.run ?? null : clientRun(body.run),
    events,
    events_truncated: body.events_truncated === true,
    events_first_seq: typeof body.events_first_seq === 'number' ? body.events_first_seq : null,
    events_last_seq: typeof body.events_last_seq === 'number' ? body.events_last_seq : null,
  };
}

export function detailFromTask(task: Task): Detail {
  return {
    task, run: task.run ?? null, events: [], events_truncated: false,
    events_first_seq: null, events_last_seq: null,
  };
}

export function taskFromRun(task: Task, run: Run): Task {
  return { ...task, state: run.status, current_run_id: run.id, run };
}

export function retainedObserveCursor(firstSeq?: number | null, previous?: number): number | undefined {
  if (previous != null) return previous;
  if (firstSeq != null && firstSeq > 1) return firstSeq - 1;
  return undefined;
}

export function controlPlaneRunObserve(project: string, run: Pick<Run, 'id' | 'generation'>, call: RunObserve): RunObservationRequest {
  return {
    binding: {
      kind: 'control_plane_run', ownerHost: 'control-plane', project,
      id: run.id, generation: run.generation, scope: project,
    },
    request: {
      operation: call.operation, requestId: call.requestId, inputHash: call.operation,
      generation: run.generation, ...(call.cursor != null ? { cursor: call.cursor } : {}),
    },
  };
}

export async function dispatchClaimedTask(
  post: (path: string, body: unknown, requestId?: string) => Promise<unknown>,
  taskId: string, workerId: string, requestId: string,
): Promise<Run> {
  await post(`tasks/${encodeURIComponent(taskId)}/claim`, {});
  return clientRun(await post(`tasks/${encodeURIComponent(taskId)}/dispatch`, { worker_id: workerId }, requestId));
}

export async function cancelClaimedTask(
  post: (path: string, body: unknown, requestId?: string) => Promise<unknown>,
  taskId: string, requestId: string,
): Promise<Run> {
  return clientRun(await post(`tasks/${encodeURIComponent(taskId)}/cancel`, {}, requestId));
}

export async function releaseClaimedTask(
  post: (path: string, body: unknown, requestId?: string) => Promise<unknown>,
  taskId: string, requestId: string,
): Promise<Task> {
  return clientTask(await post(`tasks/${encodeURIComponent(taskId)}/release`, {}, requestId));
}

export function taskFromDispatch(draft: RunDraft, receipt: ResearchDispatch): Task {
  const spec = {
    title: draft.title, prompt: draft.prompt, acceptance: draft.acceptance,
    project_id: receipt.project, workspace_key: draft.workspaceKey, agent_id: draft.agentId,
  };
  return {
    ...spec,
    id: receipt.taskId,
    state: receipt.status as Task['state'],
    current_run_id: receipt.runId,
    run: {
      id: receipt.runId, task_id: receipt.taskId, generation: receipt.generation,
      status: receipt.status as Run['status'], spec, worker_id: receipt.workerId, summary: '',
    },
  };
}

export async function verifiedArtifactBytes(body: BufferSource, file: Pick<ArtifactFile, 'bytes' | 'sha256'>) {
  const bytes = body instanceof ArrayBuffer ? new Uint8Array(body) : new Uint8Array(body.buffer, body.byteOffset, body.byteLength);
  const digest = await crypto.subtle.digest('SHA-256', bytes);
  const hex = Array.from(new Uint8Array(digest), byte => byte.toString(16).padStart(2, '0')).join('');
  if (bytes.byteLength !== file.bytes || hex !== file.sha256.replace(/^sha256:/, '')) {
    throw new Error('Artifact content does not match the published digest.');
  }
  return bytes;
}

export function clientArtifacts(value: unknown): Artifact[] {
  if (!value || typeof value !== 'object' || Array.isArray(value)) invalid('artifact');
  const artifacts = (value as ArtifactPage).artifacts;
  if (artifacts == null) return [];
  if (!Array.isArray(artifacts)) invalid('artifact');
  return artifacts.map(item => {
    if (!item || typeof item !== 'object' || Array.isArray(item)) invalid('artifact');
    const artifact = item as Artifact;
    if (typeof artifact.id !== 'string' || !artifact.id || typeof artifact.run_id !== 'string' || !artifact.run_id ||
        typeof artifact.phase !== 'string' || !artifact.phase ||
        !Number.isInteger(artifact.generation) || artifact.generation < 1 || !Array.isArray(artifact.files) ||
        (artifact.missing != null && !Array.isArray(artifact.missing))) {
      invalid('artifact');
    }
    for (const file of artifact.files) {
      if (!file || typeof file !== 'object' || typeof file.id !== 'string' || !file.id ||
          typeof file.path !== 'string' || !file.path || !Number.isInteger(file.bytes) || file.bytes < 0 ||
          typeof file.sha256 !== 'string' || !file.sha256) {
        invalid('artifact');
      }
    }
    return artifact;
  });
}

export async function connectAppHost(input: string, token: string) {
  const origin = controlPlaneOrigin(input);
  const request: typeof fetch = (url, options) => fetch(url, {
    ...options, redirect: 'error', signal: options?.signal ?? AbortSignal.timeout(30_000),
  });
  const get = async (path: string) => {
    const response = await request(`${origin}/api/client/v1/${path}`, {
      headers: { Authorization: `Bearer ${token}` },
    });
    if (response.status === 401) throw new Error('The project token was rejected.');
    if (response.status === 403) throw new Error('Your account cannot access this item.');
    if (!response.ok) throw new Error(`The server returned HTTP ${response.status}.`);
    return response;
  };
  const post = async (path: string, body: unknown, requestId?: string) => {
    const response = await request(`${origin}/api/client/v1/${path}`, {
      method: 'POST',
      headers: {
        Authorization: `Bearer ${token}`,
        'Content-Type': 'application/json',
        ...(requestId ? { 'Idempotency-Key': requestId } : {}),
      },
      body: JSON.stringify(body ?? {}),
    });
    if (response.status === 401) throw new Error('The project token was rejected.');
    if (!response.ok) {
      let detail = '';
      try {
        const payload = await response.json() as { error?: string };
        if (typeof payload.error === 'string') detail = payload.error;
      } catch { /* keep the status text */ }
      if (response.status === 403) throw new Error(detail || 'Your account cannot access this item.');
      if (response.status === 409) throw new Error(detail || 'This task is already claimed or the run is busy.');
      throw new Error(detail || `The server returned HTTP ${response.status}.`);
    }
    return response.json();
  };
  const me: Identity = await (await get('me')).json();
  if (me.role !== 'client' || !Array.isArray(me.projects)) {
    throw new Error('This server did not return a project client identity.');
  }

  const capabilities = createCapabilityClient({
    snapshot: createCapabilitySnapshot({
      providerGeneration: 'control-plane-v1',
      operations: { 'paper/read': { version: 1 }, 'run/dispatch': { version: 1 }, 'run/observe': { version: 1 } },
    }),
    transport: {
      call(capability, operation, input) {
        if (capability === 'paper' && operation === 'read') {
          const { project, id, revision } = input as { project: string; id: string; revision: string };
          return readPaperResource(remotePaperTransport({ origin, token, project, fetchImpl: request }), {
            resource: {
              ownerHost: 'pero-paper', appInstance: 'paper-agent@pero-paper', appVersion: '1',
              sharedProject: project, localProject: project, app: 'paper-agent',
              kind: 'paper', id, revision, class: 'immutable',
            },
          });
        }
        if (capability === 'run' && operation === 'dispatch') {
          const { project, draft } = input as { project: string; draft: RunDraft };
          return dispatchRemoteResearchRun({ origin, token, project, request: draft, fetchImpl: request });
        }
        if (capability === 'run' && operation === 'observe') {
          const { project, run, call } = input as { project: string; run: Run; call: RunObserve };
          return observeRemoteRun({
            origin, token, project, fetchImpl: request,
            request: controlPlaneRunObserve(project, run, call),
          });
        }
        return Promise.reject(new Error('Unsupported workspace operation.'));
      },
    },
  });
  const part = encodeURIComponent;
  return {
    name: me.name,
    projects: me.projects,
    async tasks(project: string) {
      const tasks: Task[] = [];
      let cursor: string | null = null;
      while (true) {
        const page = clientTaskPage(await (await get(`tasks?limit=50${cursor ? `&cursor=${part(cursor)}` : ''}`)).json());
        tasks.push(...page.tasks.filter(task => task.project_id === project));
        if (tasks.length >= 20 || !page.next_cursor) return tasks.slice(0, 20);
        cursor = page.next_cursor;
      }
    },
    async task(id: string) {
      return clientDetail(await (await get(`tasks/${part(id)}`)).json());
    },
    async workers(project: string) {
      const data: { workers: Worker[] | null } = await (await get('workers?view=observed')).json();
      return (data.workers ?? []).filter(worker => worker.projects.includes(project) && worker.enabled !== false);
    },
    readPaper: (project: string, id: string, revision: string) =>
      capabilities.call('paper', 'read', { project, id, revision }) as ReturnType<typeof readPaperResource>,
    dispatch: (project: string, draft: RunDraft) =>
      capabilities.call('run', 'dispatch', { project, draft }) as ReturnType<typeof dispatchRemoteResearchRun>,
    observe: (project: string, run: Run, call: RunObserve) =>
      capabilities.call('run', 'observe', { project, run, call }) as ReturnType<typeof observeRemoteRun>,
    dispatchTask: (taskId: string, workerId: string, requestId: string) =>
      dispatchClaimedTask(post, taskId, workerId, requestId),
    cancelTask: (taskId: string, requestId: string) => cancelClaimedTask(post, taskId, requestId),
    releaseTask: (taskId: string, requestId: string) => releaseClaimedTask(post, taskId, requestId),
    async artifacts(run: string) {
      return clientArtifacts(await (await get(`runs/${part(run)}/artifacts`)).json());
    },
    async readArtifact(run: string, artifact: Artifact, file: ArtifactFile) {
      const response = await get(`runs/${part(run)}/artifacts/${part(artifact.id)}/files/${part(file.id)}`);
      return verifiedArtifactBytes(await response.arrayBuffer(), file);
    },
    dispose: capabilities.dispose,
  };
}

export type AppHost = Awaited<ReturnType<typeof connectAppHost>>;
