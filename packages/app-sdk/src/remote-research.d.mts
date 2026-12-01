import type { PaperReadRequest, PaperReadTransport } from './resource-read.mjs';
import type {
  ResearchDispatch, ResearchDispatchRequest, RunObservation, RunObservationRequest, RunObservationTransport,
} from './run-lifecycle.mjs';

interface RemoteProject {
  origin: string;
  token: string;
  project: string;
  fetchImpl?: typeof fetch;
}

export function remotePaperTransport(options: RemoteProject): PaperReadTransport & {
  checkDownload(request: PaperReadRequest): Promise<'available' | 'offline' | 'denied' | 'project_denied'>;
};
export function remoteRunTransport(options: RemoteProject): RunObservationTransport;
export function observeRemoteRun(options: RemoteProject & {
  request: RunObservationRequest;
}): Promise<RunObservation>;
export function dispatchRemoteResearchRun(options: RemoteProject & {
  request: Omit<ResearchDispatchRequest, 'project'>;
}): Promise<ResearchDispatch>;
