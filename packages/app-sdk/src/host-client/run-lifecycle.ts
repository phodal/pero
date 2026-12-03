export interface RunObservationRequest {
  binding: { kind: string; ownerHost: string; project: string; id: string; generation: number; path?: string; scope?: string };
  request: { operation: string; requestId: string; inputHash: string; consumerClosed?: boolean; cursor?: number; generation?: number };
  prompt?: string;
  fallbackHost?: string;
  knownStatus?: string;
}

export interface RunObservation {
  status: string;
  outcome: string;
  effect: string;
  cursor?: number;
  events?: number[];
  continuation: string;
}

export interface RunObservationTransport {
  observe(request: RunObservationRequest): Promise<RunObservation & { ownerHost?: string; bindingId?: string }>;
}

// A blank workerId is no_enrolled_machine. path, token, fallbackHost, ownerHost,
// operatorToken, and consumerClosed are refused and are not sent.
export interface ResearchDispatchRequest {
  requestId: string;
  project: string;
  title: string;
  prompt: string;
  acceptance: string;
  workspaceKey: string;
  agentId: string;
  workerId: string;
  path?: string;
  token?: string;
  fallbackHost?: string;
  ownerHost?: string;
  operatorToken?: string;
  consumerClosed?: boolean;
}

export interface ResearchDispatch {
  outcome: string;
  taskId: string;
  runId: string;
  generation: number;
  status: string;
  workerId: string;
  project: string;
}

export interface ResearchDispatchTransport {
  dispatch(request: ResearchDispatchRequest): Promise<ResearchDispatch>;
}

/** Bind an observation to the exact control-plane Run in its original Project. */
export function controlPlaneRunObserve(project: string, run: { id: string; generation: number }, call: { operation: 'status' | 'events'; requestId: string; cursor?: number }): RunObservationRequest {
  return {
    binding: { kind: 'control_plane_run', ownerHost: 'control-plane', project, id: run.id, generation: run.generation, scope: project },
    request: { operation: call.operation, requestId: call.requestId, inputHash: call.operation, generation: run.generation,
      ...(call.cursor != null ? { cursor: call.cursor } : {}) },
  };
}

/**
 * Observe one existing Run. A closed consumer is a transport abort.
 * This client does not resend a prompt and does not choose another Host.
 */
export async function observeRun(transport: RunObservationTransport, request: RunObservationRequest): Promise<RunObservation> {
  if (!transport || typeof transport.observe !== 'function' || !request?.binding || !request?.request) {
    throw runError('missing');
  }
  if (request.prompt || request.binding.path || request.fallbackHost) {
    throw runError('spoofed');
  }
  if (!Number.isInteger(request.binding.generation) || request.binding.generation < 1) {
    throw runError('generation_changed');
  }
  let value;
  try {
    value = await transport.observe(request);
  } catch (error) {
    if (request.request.consumerClosed) {
      return { outcome: 'transport_abort', effect: 'none', status: request.knownStatus ?? 'running', continuation: request.binding.kind === 'acp_session' ? 'unsupported' : 'not_applicable' };
    }
    if (error && typeof error === 'object' && 'code' in error && error.code) throw error;
    throw runError('unknown');
  }
  if (!value || value.bindingId && value.bindingId !== request.binding.id) {
    throw runError('stale_binding');
  }
  if (value.ownerHost && value.ownerHost !== request.binding.ownerHost) {
    throw runError('stale_binding');
  }
  return {
    status: value.status,
    outcome: value.outcome,
    effect: value.effect,
    cursor: value.cursor,
    events: value.events ?? [],
    continuation: value.continuation,
  };
}

function runError(code: string) { return Object.assign(new Error(code), { code }); }

/**
 * Dispatch one research Run through the existing control-plane owner.
 * A closed consumer is not sent. This function does not enroll a machine
 * and does not choose another Host.
 */
export async function dispatchResearchRun(transport: ResearchDispatchTransport, request: ResearchDispatchRequest): Promise<ResearchDispatch> {
  if (!transport || typeof transport.dispatch !== 'function' || !request) throw runError('missing');
  if (request.path || request.token || request.fallbackHost || request.ownerHost || request.operatorToken) throw runError('spoofed');
  if (request.consumerClosed) throw runError('transport_abort');
  for (const field of ['requestId', 'project', 'title', 'prompt', 'acceptance', 'workspaceKey', 'agentId'] as const) {
    if (typeof request[field] !== 'string' || request[field].trim() === '') throw runError('missing');
  }
  if (typeof request.workerId !== 'string' || request.workerId.trim() === '') throw runError('no_enrolled_machine');
  let value;
  try {
    value = await transport.dispatch(request);
  } catch (error) {
    if (error && typeof error === 'object' && 'code' in error && error.code) throw error;
    throw runError('unknown');
  }
  if (!value || typeof value.runId !== 'string' || typeof value.taskId !== 'string' || !Number.isInteger(value.generation) || value.generation < 1) {
    throw runError('unknown');
  }
  return {
    outcome: value.outcome,
    taskId: value.taskId,
    runId: value.runId,
    generation: value.generation,
    status: value.status,
    workerId: value.workerId,
    project: value.project,
  };
}
