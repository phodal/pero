import { findingResult, notebookResult } from './notebook-finding.ts';
import type { NotebookFindingRequest } from '../../protocol/generated/remote.ts';
import { conversationList, conversationMessage, conversationView, matchesReceipt, type ConversationInput } from './conversation.ts';
import { runArtifactLocation } from '../../packages/app-sdk/src/host-client/run-artifact.ts';
import type { HighlightPage, HighlightRequest } from './reader/highlights';
import { createCapabilityClient, createCapabilitySnapshot } from '../../packages/app-sdk/src/host-client/capability-client.ts';
import { dispatchRemoteResearchRun, observeRemoteRun, remotePaperTransport } from '../../packages/app-sdk/src/host-client/remote-research.ts';
import { stageRemotePaper, type DeviceProvider } from '../../packages/app-sdk/src/host-client/device-files.ts';
import { readPaperResource } from '../../packages/app-sdk/src/host-client/resource-read.ts';
import { dispatchResearchRun, type ResearchDispatch, type ResearchDispatchRequest, type RunObservation } from '../../packages/app-sdk/src/host-client/run-lifecycle.ts';
import type { Artifact, ArtifactFile, ArtifactPage, Detail, GitHubStatus, Identity, PendingToolRun, Run, RunEvent, Task, TaskPage, ToolApproval, ToolApprovalDecision, Worker } from '../../protocol/generated/remote.ts';

import { controlPlaneRunObserve } from '../../packages/app-sdk/src/host-client/run-lifecycle.ts';

export { controlPlaneRunObserve };
export type { Artifact, ArtifactFile, Detail, GitHubStatus, PendingToolRun, Run, RunObservation, Task, ToolApproval, ToolApprovalDecision, Worker };
export type RunDraft = Omit<ResearchDispatchRequest, 'project'>;
export type RunObserve = { requestId: string; operation: 'status' | 'events'; cursor?: number };

function invalid(kind: string): never {
  throw new Error(`invalid client ${kind}`);
}

export function controlPlaneOrigin(input: string, invalidOrigin = 'Enter an HTTPS server origin. HTTP is available for localhost.') {
  let url: URL;
  try { url = new URL(input.trim()); }
  catch { throw new Error(invalidOrigin); }
  const loopback = url.hostname === '127.0.0.1' || url.hostname === 'localhost';
  if ((url.protocol !== 'https:' && !(loopback && url.protocol === 'http:')) ||
      url.username || url.password || url.pathname !== '/' || url.search || url.hash) {
    throw new Error(invalidOrigin);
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

function object(value: unknown, kind: string): Record<string, unknown> {
  if (!value || typeof value !== 'object' || Array.isArray(value)) invalid(kind);
  return value as Record<string, unknown>;
}

function listed<T>(value: unknown, key: string, kind: string, item: (entry: unknown) => T): T[] {
  const values = object(value, kind)[key];
  if (values == null) return [];
  if (!Array.isArray(values)) invalid(kind);
  return values.map(item);
}

export function clientToolApproval(value: unknown, generation: number): ToolApproval {
  const row = object(value, 'tool approval');
  for (const key of ['request_id', 'session_id', 'tool_call_id', 'workspace', 'workdir', 'command']) {
    if (typeof row[key] !== 'string' || !(row[key] as string).trim()) invalid('tool approval');
  }
  if (row.generation !== generation || row.operation !== 'shell' || row.enforcement !== 'required' ||
      row.network !== 'deny' || (row.sandbox_mode !== 'workspace-write' && row.sandbox_mode !== 'read-only') ||
      (row.state !== 'pending' && row.state !== 'allowed' && row.state !== 'denied')) invalid('tool approval');
  return row as unknown as ToolApproval;
}

export type WebSourceSummary = {
  id: string; title: string; url: string; scope: string;
  truncated: boolean; sha256: string; savedAt: number;
};

export function clientWebSources(value: unknown): WebSourceSummary[] {
  return listed(value, 'sources', 'web source', entry => {
    const source = object(entry, 'web source');
    if (typeof source.id !== 'string' || !source.id || typeof source.title !== 'string' || !source.title.trim() ||
        typeof source.url !== 'string' || typeof source.scope !== 'string' || typeof source.truncated !== 'boolean' ||
        typeof source.sha256 !== 'string' || !source.sha256 || typeof source.savedAt !== 'number') {
      invalid('web source');
    }
    return {
      id: source.id, title: source.title, url: source.url, scope: source.scope,
      truncated: source.truncated, sha256: source.sha256, savedAt: source.savedAt,
    } as WebSourceSummary;
  });
}

export type WebSource = {
  projectId: string;
  sha256: string;
  savedAt: number;
  source: {
    id: string; url: string; title: string; content: string; reason: string; question: string;
    scope: string; truncated: boolean; capturedAt: number;
  };
};

export function clientWebSource(value: unknown): WebSource {
  const snap = object(object(value, 'web source').source, 'web source');
  const draft = object(snap.source, 'web source');
  if (typeof snap.projectId !== 'string' || !snap.projectId || typeof snap.sha256 !== 'string' || !snap.sha256 ||
      typeof snap.savedAt !== 'number' || typeof draft.id !== 'string' || !draft.id ||
      typeof draft.title !== 'string' || !draft.title.trim() || typeof draft.url !== 'string' ||
      typeof draft.content !== 'string' || typeof draft.reason !== 'string' || typeof draft.question !== 'string' ||
      typeof draft.scope !== 'string' || typeof draft.truncated !== 'boolean' || typeof draft.capturedAt !== 'number') {
    invalid('web source');
  }
  return {
    projectId: snap.projectId as string, sha256: snap.sha256 as string, savedAt: snap.savedAt as number,
    source: {
      id: draft.id as string, url: draft.url as string, title: draft.title as string, content: draft.content as string,
      reason: draft.reason as string, question: draft.question as string, scope: draft.scope as string,
      truncated: draft.truncated as boolean, capturedAt: draft.capturedAt as number,
    },
  };
}

export type CampaignSummary = { id: string; title: string };

export function clientCampaigns(value: unknown): CampaignSummary[] {
  return listed(value, 'campaigns', 'campaign', entry => {
    const campaign = object(entry, 'campaign');
    if (typeof campaign.id !== 'string' || !campaign.id || typeof campaign.title !== 'string' || !campaign.title.trim()) {
      invalid('campaign');
    }
    return { id: campaign.id as string, title: campaign.title as string };
  });
}

export function campaignsFromResponse(status: number, value: unknown): CampaignSummary[] {
  if (status === 404) return [];
  return clientCampaigns(value);
}

export type Campaign = {
  id: string; phase: string; trial_titles: string[]; can_review: boolean;
  plan_digest?: string; workflow_run_id?: string; cancel_requested: boolean;
};

export function clientCampaign(value: unknown): Campaign {
  const body = object(value, 'campaign');
  const plan = object(body.plan, 'campaign');
  if (typeof plan.id !== 'string' || !plan.id || typeof body.phase !== 'string' || !body.phase ||
      typeof body.can_review !== 'boolean') {
    invalid('campaign');
  }
  const titles = body.trial_titles;
  if (titles != null && (!Array.isArray(titles) || titles.some(title => typeof title !== 'string'))) invalid('campaign');
  return {
    id: plan.id as string,
    phase: body.phase as string,
    trial_titles: Array.isArray(titles) ? titles as string[] : [],
    can_review: body.can_review as boolean,
    plan_digest: typeof plan.plan_digest === 'string' ? plan.plan_digest : undefined,
    workflow_run_id: typeof body.workflow_run_id === 'string' ? body.workflow_run_id : undefined,
    cancel_requested: body.cancel_requested === true,
  };
}

export const deliveryEvidenceKinds = ['proposal', 'candidate', 'approval', 'report'] as const;
export type DeliveryEvidenceKind = typeof deliveryEvidenceKinds[number];
export type DeliveryBinding = { export_id: string; file_id: string; sha256: string };
export type Delivery = {
  id: string; project_id: string; title: string; base_sha: string; campaign_id?: string; created_at?: string;
  proposal?: DeliveryBinding; candidate?: DeliveryBinding; approval?: DeliveryBinding; report?: DeliveryBinding;
};
export type DeliveryEvidence = { sha256: string; content: string; path?: string };

function deliveryBinding(value: unknown): DeliveryBinding | undefined {
  if (value == null) return undefined;
  const body = object(value, 'delivery');
  if (typeof body.export_id !== 'string' || !body.export_id || typeof body.file_id !== 'string' || !body.file_id ||
      typeof body.sha256 !== 'string' || !body.sha256) {
    invalid('delivery');
  }
  return { export_id: body.export_id as string, file_id: body.file_id as string, sha256: body.sha256 as string };
}

function clientDeliveryFields(value: unknown): Delivery {
  const body = object(value, 'delivery');
  if (typeof body.id !== 'string' || !body.id || typeof body.project_id !== 'string' || !body.project_id ||
      typeof body.title !== 'string' || !body.title.trim() || typeof body.base_sha !== 'string' || !body.base_sha) {
    invalid('delivery');
  }
  return {
    id: body.id as string, project_id: body.project_id as string, title: body.title as string,
    base_sha: body.base_sha as string,
    campaign_id: typeof body.campaign_id === 'string' ? body.campaign_id : undefined,
    created_at: typeof body.created_at === 'string' ? body.created_at : undefined,
    proposal: deliveryBinding(body.proposal), candidate: deliveryBinding(body.candidate),
    approval: deliveryBinding(body.approval), report: deliveryBinding(body.report),
  };
}

export function clientDeliveries(value: unknown): Delivery[] {
  return listed(value, 'deliveries', 'delivery', clientDeliveryFields);
}

export function clientDelivery(value: unknown): Delivery {
  return clientDeliveryFields(value);
}

export function boundDeliveryKinds(delivery: Delivery): DeliveryEvidenceKind[] {
  return deliveryEvidenceKinds.filter(kind => delivery[kind]);
}

export function clientDeliveryEvidence(value: unknown): DeliveryEvidence {
  const body = object(value, 'delivery');
  if (typeof body.sha256 !== 'string' || !body.sha256 || typeof body.content !== 'string') invalid('delivery');
  return {
    sha256: body.sha256, content: body.content,
    path: typeof body.path === 'string' ? body.path : undefined,
  };
}

export type Contribution = {
  task_id: string; title: string; description: string; project: string;
  source_url: string; repository: string; state: string;
  claimed_by?: { id: string; name: string };
  pull_request?: { url: string; branch: string; head_sha: string; source_revision: string };
};

function clientContributionFields(value: unknown): Contribution {
  const body = object(value, 'contribution');
  if (typeof body.task_id !== 'string' || !body.task_id || typeof body.title !== 'string' || !body.title.trim() ||
      typeof body.description !== 'string' || typeof body.project !== 'string' || !body.project ||
      typeof body.source_url !== 'string' || typeof body.repository !== 'string' || typeof body.state !== 'string' ||
      !body.state) {
    invalid('contribution');
  }
  let claimed_by: Contribution['claimed_by'];
  if (body.claimed_by != null) {
    const claimed = object(body.claimed_by, 'contribution');
    if (typeof claimed.id !== 'string' || !claimed.id || typeof claimed.name !== 'string') invalid('contribution');
    claimed_by = { id: claimed.id as string, name: claimed.name as string };
  }
  let pull_request: Contribution['pull_request'];
  if (body.pull_request != null) {
    const pr = object(body.pull_request, 'contribution');
    if (typeof pr.url !== 'string' || !pr.url || typeof pr.branch !== 'string' || typeof pr.head_sha !== 'string' ||
        typeof pr.source_revision !== 'string') {
      invalid('contribution');
    }
    pull_request = {
      url: pr.url as string, branch: pr.branch as string, head_sha: pr.head_sha as string,
      source_revision: pr.source_revision as string,
    };
  }
  return {
    task_id: body.task_id as string, title: body.title as string, description: body.description as string,
    project: body.project as string, source_url: body.source_url as string, repository: body.repository as string,
    state: body.state as string, claimed_by, pull_request,
  };
}

export function clientContributions(value: unknown): Contribution[] {
  return listed(value, 'contributions', 'contribution', clientContributionFields);
}

export function clientContribution(value: unknown): Contribution {
  return clientContributionFields(value);
}

export function clientGitHubStatus(value: unknown): GitHubStatus {
  const body = object(value, 'github');
  if (typeof body.configured !== 'boolean' || typeof body.running !== 'boolean' ||
      !Array.isArray(body.repositories) || !Array.isArray(body.errors) ||
      body.errors.some(item => typeof item !== 'string')) {
    invalid('github');
  }
  const repositories = body.repositories.map(entry => {
    const repo = object(entry, 'github');
    if (typeof repo.project_id !== 'string' || !repo.project_id || typeof repo.owner !== 'string' || !repo.owner ||
        typeof repo.repo !== 'string' || !repo.repo || typeof repo.auto_dispatch !== 'boolean' ||
        typeof repo.required_label !== 'string' || typeof repo.partial !== 'boolean') {
      invalid('github');
    }
    return {
      project_id: repo.project_id as string, owner: repo.owner as string, repo: repo.repo as string,
      auto_dispatch: repo.auto_dispatch as boolean, required_label: repo.required_label as string,
      partial: repo.partial as boolean,
      last_synced_at: typeof repo.last_synced_at === 'string' ? repo.last_synced_at : undefined,
      error: typeof repo.error === 'string' ? repo.error : undefined,
      roadmap_path: typeof repo.roadmap_path === 'string' ? repo.roadmap_path : undefined,
    };
  });
  return {
    configured: body.configured as boolean, running: body.running as boolean,
    errors: body.errors as string[], repositories,
  };
}

export type ProjectPaper = { id: string; revision: string; title: string };

export async function connectAppHost(input: string, token: string, t: typeof import('nsh/i18n').t) {
  const origin = controlPlaneOrigin(input, t('invalid_server_origin'));
  let rejected = false;
  const deniedPaperProjects = new Set<string>();
  const request: typeof fetch = async (url, options) => {
    const response = await fetch(url, {
      ...options, redirect: 'error', signal: options?.signal ?? AbortSignal.timeout(30_000),
    });
    if (response.status === 401) rejected = true;
    return response;
  };
  const get = async (path: string, allowAbsent = false) => {
    const response = await request(`${origin}/api/client/v1/${path}`, {
      headers: { Authorization: `Bearer ${token}` },
    });
    if (response.status === 401) throw new Error(t('project_token_rejected'));
    if (response.status === 403) throw new Error(t('account_access_denied'));
    if (!response.ok && !(allowAbsent && response.status === 404)) throw new Error(t('server_http_status', { status: response.status }));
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
    if (response.status === 401) throw new Error(t('project_token_rejected'));
    if (!response.ok) {
      let detail = '';
      try {
        const payload = await response.json() as { error?: string };
        if (typeof payload.error === 'string') detail = payload.error;
      } catch { /* keep the status text */ }
      if (response.status === 403) throw new Error(detail || t('account_access_denied'));
      if (response.status === 409) throw new Error(detail || t('task_already_claimed'));
      throw new Error(detail || t('server_http_status', { status: response.status }));
    }
    return response.json();
  };
  const me: Identity = await (await get('me')).json();
  if (me?.role !== 'client' || typeof me.id !== 'string' || !me.id.trim() || !Array.isArray(me.projects)) {
    throw new Error(t('invalid_project_identity'));
  }

  const paperRequest = (project: string, id: string, revision: string) => ({
    resource: {
      ownerHost: 'pero-paper', appInstance: 'paper-agent@pero-paper', appVersion: '1',
      sharedProject: project, localProject: project, app: 'paper-agent',
      kind: 'paper', id, revision, class: 'immutable' as const,
    },
  });

  const capabilities = createCapabilityClient({
    snapshot: createCapabilitySnapshot({
      providerGeneration: 'control-plane-v1',
      operations: { 'paper/read': { version: 1 }, 'run/dispatch': { version: 1 }, 'run/observe': { version: 1 } },
    }),
    transport: {
      call(capability, operation, input) {
        if (capability === 'paper' && operation === 'read') {
          const { project, id, revision } = input as { project: string; id: string; revision: string };
          return readPaperResource(remotePaperTransport({ origin, token, project, fetchImpl: request }), paperRequest(project, id, revision));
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
    origin,
    clientId: me.id,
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
    async workers(project: string, pairedOnly = false) {
      const data: { workers: Worker[] | null } = await (await get('workers?view=observed' + (pairedOnly ? '&owned=true' : ''))).json();
      return (data.workers ?? []).filter(worker => worker.projects.includes(project) && worker.enabled !== false);
    },
    async projectPapers(project: string, search: string, after: string) {
      const response = await request(`${origin}/api/client/v1/projects/${part(project)}/papers?q=${part(search)}&after=${part(after)}`, {
        headers: { Authorization: `Bearer ${token}` },
      });
      if (response.status === 403) deniedPaperProjects.add(project);
      if (!response.ok) throw new Error(response.status === 403 ? t('project_access_ended') : t('papers_http_status', { status: response.status }));
      const page = await response.json();
      if (!Array.isArray(page?.papers) || typeof page.next !== 'string' || page.papers.some((paper: ProjectPaper) =>
        !paper || typeof paper.id !== 'string' || !paper.id || typeof paper.title !== 'string' ||
        typeof paper.revision !== 'string' || !/^[a-f0-9]{64}$/.test(paper.revision))) invalid('project papers');
      return { papers: page.papers as ProjectPaper[], next: page.next as string };
    },
    async importPaper(project: string, provider: DeviceProvider, name: string, bytes: Uint8Array) {
      const transfer = await stageRemotePaper({ origin, token, project, provider, name, bytes, fetchImpl: request });
      return transfer.finalize();
    },
    async highlights(project: string, id: string, revision: string, input: HighlightRequest): Promise<HighlightPage> {
      const response = await request(`${origin}/api/client/v1/projects/${part(project)}/papers/${part(id)}/revisions/${part(revision)}/highlights`, {
        method: 'POST', headers: { Authorization: `Bearer ${token}`, 'Content-Type': 'application/json' },
        body: JSON.stringify(input),
      });
      const value = await response.json();
      if (!response.ok) {
        if (value.error === 'owner_unavailable') throw new Error(t('paper_agent_unavailable'));
        throw new Error(value.detail || value.error || t('highlights_http_status', { status: response.status }));
      }
      if (value.revision !== revision || value.page !== input.page || typeof value.text !== 'string' || !Array.isArray(value.annotations)) {
        throw new Error(t('paper_source_mismatch'));
      }
      return value;
    },
    async readPaper(project: string, id: string, revision: string) {
      try {
        const source = await (capabilities.call('paper', 'read', { project, id, revision }) as ReturnType<typeof readPaperResource>);
        if (source.mediaType !== 'application/pdf') throw new Error(t('revision_not_pdf'));
        return source;
      } catch (cause) {
        if (cause instanceof Error && ['revoked', 'disabled_app'].includes(cause.message)) deniedPaperProjects.add(project);
        throw cause;
      }
    },
    async checkPaperDownload(project: string, id: string, revision: string) {
      if (rejected || !me.projects.includes(project) || deniedPaperProjects.has(project)) return 'project_denied' as const;
      const result = await remotePaperTransport({ origin, token, project, fetchImpl: request })
        .checkDownload(paperRequest(project, id, revision));
      if (result === 'project_denied') deniedPaperProjects.add(project);
      return rejected ? 'project_denied' as const : result;
    },
    dispatch: (project: string, draft: RunDraft) =>
      capabilities.call('run', 'dispatch', { project, draft }) as ReturnType<typeof dispatchRemoteResearchRun>,
    observe: (project: string, run: Run, call: RunObserve) =>
      capabilities.call('run', 'observe', { project, run, call }) as ReturnType<typeof observeRemoteRun>,
    dispatchTask: (taskId: string, workerId: string, requestId: string) =>
      dispatchClaimedTask(post, taskId, workerId, requestId),
    cancelTask: (taskId: string, requestId: string) => cancelClaimedTask(post, taskId, requestId),
    releaseTask: (taskId: string, requestId: string) => releaseClaimedTask(post, taskId, requestId),
    async pendingToolRuns(project: string): Promise<PendingToolRun[]> {
      const response = await get(`projects/${part(project)}/approvals`, true);
      if (response.status === 404) return [];
      const page = object(await response.json(), 'project approvals');
      if (!Array.isArray(page.runs)) invalid('project approvals');
      return page.runs.map(entry => {
        const run = object(entry, 'project approval');
        if (typeof run.run_id !== 'string' || !run.run_id || typeof run.task_id !== 'string' || !run.task_id ||
            typeof run.title !== 'string' || !run.title || typeof run.generation !== 'number' ||
            !Number.isSafeInteger(run.generation) || run.generation < 1 || !Array.isArray(run.requests) ||
            !run.requests.length || run.requests.some(id => typeof id !== 'string' || !id)) invalid('project approval');
        return run as unknown as PendingToolRun;
      });
    },
    async projectConversations(project: string) {
      const response = await get(`projects/${part(project)}/conversations`, true);
      return response.status === 404 ? [] : conversationList(await response.json());
    },
    async startConversation(project: string, draft: RunDraft) {
      const receipt = await dispatchResearchRun({ dispatch: async () => {
        try {
          return await post(`projects/${part(project)}/conversations`, draft);
        } catch (error) {
          if (error instanceof Error) throw Object.assign(error, { code: 'conversation_start' });
          throw error;
        }
      } }, { ...draft, project });
      if (receipt.project !== project || receipt.workerId !== draft.workerId) invalid('conversation dispatch');
      const task = taskFromDispatch(draft, receipt);
      if (task.run) task.run.conversation = true;
      return task;
    },
    async conversation(run: Run) {
      const response = await get(`runs/${part(run.id)}/conversation`, true);
      return response.status === 404 ? undefined : conversationView(await response.json());
    },
    async sendConversation(run: Run, input: ConversationInput) {
      const receipt = conversationMessage(await post(`runs/${part(run.id)}/conversation`, input));
      if (!matchesReceipt(input, receipt)) invalid('conversation input receipt');
      return receipt;
    },
    async toolApprovals(run: Run) {
      const response = await get(`runs/${part(run.id)}/approvals`, true);
      if (response.status === 404) return [];
      const page = object(await response.json(), 'tool approvals');
      if (!Array.isArray(page.approvals)) invalid('tool approvals');
      return page.approvals.map(row => clientToolApproval(row, run.generation));
    },
    async decideToolApproval(run: Run, approval: ToolApproval, decision: ToolApprovalDecision['decision']) {
      const value = await post(`runs/${part(run.id)}/approvals/${part(approval.request_id)}/decision`, { decision });
      const receipt = clientToolApproval(value, run.generation);
      if (receipt.request_id !== approval.request_id || receipt.state !== decision) invalid('tool approval receipt');
      return receipt;
    },
    async sharedNotebook(project: string) {
      const result = await request(`${origin}/api/client/v1/projects/${part(project)}/app-resources/notebook`, {
        headers: { Authorization: `Bearer ${token}` }, redirect: 'error',
      });
      return notebookResult(result);
    },
    async saveFinding(project: string, value: NotebookFindingRequest) {
      const result = await request(`${origin}/api/client/v1/projects/${part(project)}/app-resources/notebook/findings`, {
        method: 'POST', headers: { Authorization: `Bearer ${token}`, 'Content-Type': 'application/json' }, redirect: 'error', body: JSON.stringify(value),
      });
      return findingResult(result);
    },
    async artifacts(run: string) {
      return clientArtifacts(await (await get(`runs/${part(run)}/artifacts`)).json());
    },
    async readArtifact(project: string, run: Run, artifact: Artifact, file: ArtifactFile) {
      if (artifact.phase !== 'committed' || artifact.run_id !== run.id || artifact.generation !== run.generation || run.spec.project_id !== project) {
        throw new Error(t('artifact_run_mismatch'));
      }
      const response = await get(`runs/${part(run.id)}/artifacts/${part(artifact.id)}/files/${part(file.id)}`);
      const bytes = await verifiedArtifactBytes(await response.arrayBuffer(), file);
      return { bytes, reference: runArtifactLocation(origin, project, artifact, file) };
    },
    async webSources(project: string) {
      return clientWebSources(await (await get(`projects/${part(project)}/web-sources`)).json());
    },
    async webSource(project: string, id: string) {
      return clientWebSource(await (await get(`projects/${part(project)}/web-sources/${part(id)}`)).json());
    },
    async campaigns(project: string) {
      const response = await request(`${origin}/api/client/v1/projects/${part(project)}/campaigns`, {
        headers: { Authorization: `Bearer ${token}` },
      });
      if (response.status === 404) return campaignsFromResponse(404, null);
      if (response.status === 401) throw new Error(t('project_token_rejected'));
      if (response.status === 403) throw new Error(t('account_access_denied'));
      if (!response.ok) throw new Error(t('server_http_status', { status: response.status }));
      return campaignsFromResponse(response.status, await response.json());
    },
    async campaign(project: string, id: string) {
      return clientCampaign(await (await get(`projects/${part(project)}/campaigns/${part(id)}`)).json());
    },
    async deliveries(project: string) {
      return clientDeliveries(await (await get(`projects/${part(project)}/coding-deliveries`)).json());
    },
    async delivery(project: string, id: string) {
      return clientDelivery(await (await get(`projects/${part(project)}/coding-deliveries/${part(id)}`)).json());
    },
    async deliveryEvidence(project: string, id: string, kind: DeliveryEvidenceKind) {
      if (!deliveryEvidenceKinds.includes(kind)) invalid('delivery');
      return clientDeliveryEvidence(await (await get(
        `projects/${part(project)}/coding-deliveries/${part(id)}/evidence/${kind}`,
      )).json());
    },
    async contributions(project: string) {
      return clientContributions(await (await get('contributions?limit=50')).json())
        .filter(item => item.project === project);
    },
    async contribution(id: string) {
      return clientContribution(await (await get(`contributions/${part(id)}`)).json());
    },
    async githubStatus() {
      return clientGitHubStatus(await (await get('github/status')).json());
    },
    dispose: capabilities.dispose,
  };
}

export type AppHost = Awaited<ReturnType<typeof connectAppHost>>;
