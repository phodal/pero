export interface RunObservationRequest {
  binding: { kind: string; ownerHost: string; project: string; id: string; generation: number; path?: string; scope?: string };
  request: { operation: string; requestId: string; inputHash: string; consumerClosed?: boolean; cursor?: number; generation?: number };
  prompt?: string;
  fallbackHost?: string;
  knownStatus?: string;
}

export function controlPlaneRunObserve(project: string, run: { id: string; generation: number },
  call: { operation: 'status' | 'events'; requestId: string; cursor?: number }): RunObservationRequest;

export interface RunObservation {
  status: string;
  outcome: string;
  effect: string;
  cursor?: number;
  events: number[];
  continuation: string;
}

export interface RunObservationTransport {
  observe(request: RunObservationRequest): Promise<RunObservation & { ownerHost?: string; bindingId?: string }>;
}

export function observeRun(transport: RunObservationTransport, request: RunObservationRequest): Promise<RunObservation>;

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

export function dispatchResearchRun(transport: ResearchDispatchTransport, request: ResearchDispatchRequest): Promise<ResearchDispatch>;
