import type { PaperReadTransport } from './resource-read.mjs';
import type { ResearchDispatch, ResearchDispatchRequest } from './run-lifecycle.mjs';

interface RemoteProject {
  origin: string;
  token: string;
  project: string;
  fetchImpl?: typeof fetch;
}

export function remotePaperTransport(options: RemoteProject): PaperReadTransport;
export function dispatchRemoteResearchRun(options: RemoteProject & {
  request: Omit<ResearchDispatchRequest, 'project'>;
}): Promise<ResearchDispatch>;
