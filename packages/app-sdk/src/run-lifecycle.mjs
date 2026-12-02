/** Bind an observation to the exact control-plane Run in its original Project. */
export function controlPlaneRunObserve(project, run, call) {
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
export async function observeRun(transport, request) {
  if (!transport || typeof transport.observe !== 'function' || !request?.binding || !request?.request) {
    const error = new Error('missing');
    error.code = 'missing';
    throw error;
  }
  if (request.prompt || request.binding.path || request.fallbackHost) {
    const error = new Error('spoofed');
    error.code = 'spoofed';
    throw error;
  }
  if (!Number.isInteger(request.binding.generation) || request.binding.generation < 1) {
    const error = new Error('generation_changed');
    error.code = 'generation_changed';
    throw error;
  }
  let value;
  try {
    value = await transport.observe(request);
  } catch (error) {
    if (request.request.consumerClosed) {
      return { outcome: 'transport_abort', effect: 'none', status: request.knownStatus ?? 'running', continuation: request.binding.kind === 'acp_session' ? 'unsupported' : 'not_applicable' };
    }
    if (error && typeof error === 'object' && error.code) throw error;
    const lost = new Error('unknown');
    lost.code = 'unknown';
    throw lost;
  }
  if (!value || value.bindingId && value.bindingId !== request.binding.id) {
    const error = new Error('stale_binding');
    error.code = 'stale_binding';
    throw error;
  }
  if (value.ownerHost && value.ownerHost !== request.binding.ownerHost) {
    const error = new Error('stale_binding');
    error.code = 'stale_binding';
    throw error;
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

function dispatchError(code) {
  const error = new Error(code);
  error.code = code;
  return error;
}

/**
 * Dispatch one research Run through the existing control-plane owner.
 * A closed consumer is not sent. This function does not enroll a machine
 * and does not choose another Host.
 */
export async function dispatchResearchRun(transport, request) {
  if (!transport || typeof transport.dispatch !== 'function' || !request) throw dispatchError('missing');
  if (request.path || request.token || request.fallbackHost || request.ownerHost || request.operatorToken) throw dispatchError('spoofed');
  if (request.consumerClosed) throw dispatchError('transport_abort');
  for (const field of ['requestId', 'project', 'title', 'prompt', 'acceptance', 'workspaceKey', 'agentId']) {
    if (typeof request[field] !== 'string' || request[field].trim() === '') throw dispatchError('missing');
  }
  if (typeof request.workerId !== 'string' || request.workerId.trim() === '') throw dispatchError('no_enrolled_machine');
  let value;
  try {
    value = await transport.dispatch(request);
  } catch (error) {
    if (error && typeof error === 'object' && error.code) throw error;
    throw dispatchError('unknown');
  }
  if (!value || typeof value.runId !== 'string' || typeof value.taskId !== 'string' || !Number.isInteger(value.generation) || value.generation < 1) {
    throw dispatchError('unknown');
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
