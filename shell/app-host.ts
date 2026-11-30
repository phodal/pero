import { createCapabilityClient, createCapabilitySnapshot } from '../packages/app-sdk/src/capability-client.mjs';
import { dispatchRemoteResearchRun, remotePaperTransport } from '../packages/app-sdk/src/remote-research.mjs';
import { readPaperResource } from '../packages/app-sdk/src/resource-read.mjs';
import type { ResearchDispatchRequest } from '../packages/app-sdk/src/run-lifecycle.mjs';

type ClientIdentity = { role: string; name: string; projects: string[] };
type WorkerCapability = { project_id: string; workspace_key: string; agent_id: string };
export type Worker = {
  id: string;
  name: string;
  projects: string[];
  enabled?: boolean;
  available_capabilities?: WorkerCapability[];
  capabilities?: WorkerCapability[];
};
export type Task = { id: string; project_id: string; title: string; state: string; current_run_id?: string; run?: Run };
export type Run = { id: string; status: string; generation: number; summary: string };
export type ArtifactFile = { id: string; path: string; bytes: number; sha256: string };
export type Artifact = {
  id: string;
  generation: number;
  phase: string;
  outcome?: string;
  manifest_digest?: string;
  files: ArtifactFile[];
};
export type RunDraft = Omit<ResearchDispatchRequest, 'project'>;

export function controlPlaneOrigin(input: string) {
  const url = new URL(input.trim());
  const loopback = url.hostname === '127.0.0.1' || url.hostname === 'localhost';
  if ((url.protocol !== 'https:' && !(loopback && url.protocol === 'http:')) ||
      url.username || url.password || url.pathname !== '/' || url.search || url.hash) {
    throw new Error('Enter an HTTPS server origin. HTTP is available for localhost.');
  }
  return url.origin;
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
  const me: ClientIdentity = await (await get('me')).json();
  if (me.role !== 'client' || !Array.isArray(me.projects)) {
    throw new Error('This server did not return a project client identity.');
  }

  const capabilities = createCapabilityClient({
    snapshot: createCapabilitySnapshot({
      providerGeneration: 'control-plane-v1',
      operations: { 'paper/read': { version: 1 }, 'run/dispatch': { version: 1 } },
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
        const page: { tasks: Task[] | null; next_cursor: string | null } =
          await (await get(`tasks?limit=50${cursor ? `&cursor=${part(cursor)}` : ''}`)).json();
        tasks.push(...(page.tasks ?? []).filter(task => task.project_id === project));
        if (tasks.length >= 20 || !page.next_cursor) return tasks.slice(0, 20);
        cursor = page.next_cursor;
      }
    },
    async task(id: string) {
      const detail: { task: Task; run?: Run } = await (await get(`tasks/${part(id)}`)).json();
      return { ...detail.task, run: detail.run ?? detail.task.run };
    },
    async workers(project: string) {
      const data: { workers: Worker[] | null } = await (await get('workers?view=observed')).json();
      return (data.workers ?? []).filter(worker => worker.projects.includes(project) && worker.enabled !== false);
    },
    readPaper: (project: string, id: string, revision: string) =>
      capabilities.call('paper', 'read', { project, id, revision }) as ReturnType<typeof readPaperResource>,
    dispatch: (project: string, draft: RunDraft) =>
      capabilities.call('run', 'dispatch', { project, draft }) as ReturnType<typeof dispatchRemoteResearchRun>,
    async artifacts(run: string) {
      const data: { artifacts: Artifact[] } = await (await get(`runs/${part(run)}/artifacts`)).json();
      return data.artifacts;
    },
    async readArtifact(run: string, artifact: Artifact, file: ArtifactFile) {
      const response = await get(`runs/${part(run)}/artifacts/${part(artifact.id)}/files/${part(file.id)}`);
      const body = await response.arrayBuffer();
      const digest = await crypto.subtle.digest('SHA-256', body);
      const hex = Array.from(new Uint8Array(digest), byte => byte.toString(16).padStart(2, '0')).join('');
      if (body.byteLength !== file.bytes || hex !== file.sha256.replace(/^sha256:/, '')) {
        throw new Error('Artifact content does not match the published digest.');
      }
      return new TextDecoder().decode(body);
    },
    dispose: capabilities.dispose,
  };
}

export type AppHost = Awaited<ReturnType<typeof connectAppHost>>;
