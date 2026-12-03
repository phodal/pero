import type { NotebookEntry, NotebookFilePin, NotebookFindingReceipt } from '../../protocol/generated/remote.ts';
import { parseRunArtifactLocation } from '../../packages/app-sdk/src/host-client/run-artifact.ts';

export type FindingDraft = {
  source: string; entry: string; revision: number; claim: string; limitations: string; requestId: string | null;
};

export function findingFile(source: string, origin: string, project: string): NotebookFilePin {
  const pin = parseRunArtifactLocation(source);
  if (pin.origin !== origin || pin.project !== project) throw new Error('The artifact belongs to another connection or Project.');
  return { runId: pin.run, generation: pin.generation, artifactId: pin.artifact, fileId: pin.file, bytes: pin.bytes, sha256: pin.sha256, manifest: pin.manifest };
}

export function storedFinding(raw: string | null, origin: string, project: string): FindingDraft | undefined {
  if (!raw) return undefined;
  const value = JSON.parse(raw);
  if (!value || typeof value !== 'object' || typeof value.source !== 'string' || typeof value.entry !== 'string' ||
      !/^[a-f0-9]{32}$/.test(value.entry) || !Number.isSafeInteger(value.revision) || value.revision < 1 ||
      typeof value.claim !== 'string' || typeof value.limitations !== 'string' ||
      (value.requestId !== null && (typeof value.requestId !== 'string' || !value.requestId))) throw new Error('Invalid saved Finding draft.');
  findingFile(value.source, origin, project);
  return { source: value.source, entry: value.entry, revision: value.revision, claim: value.claim, limitations: value.limitations, requestId: value.requestId };
}

function notebookEntry(value: unknown): NotebookEntry {
  const entry = value as NotebookEntry;
  if (!entry || typeof entry.id !== 'string' || !/^[a-f0-9]{32}$/.test(entry.id) ||
      !Number.isSafeInteger(entry.revision) || entry.revision < 1 || typeof entry.title !== 'string' || typeof entry.updatedAt !== 'string' ||
      (entry.latestFinding !== undefined && typeof entry.latestFinding !== 'string')) {
    throw new Error('The Notebook owner returned an invalid entry.');
  }
  return entry;
}

export class NotebookOwnerError extends Error {
  readonly status: number;
  readonly code: string;
  constructor(status: number, message: string, code: string) { super(message); this.status=status; this.code=code; }
}

export async function notebookResult(response: Response) {
  const value = await response.json();
  if (!response.ok) throw new NotebookOwnerError(response.status, typeof value?.error === 'string' ? value.error : `Notebook returned HTTP ${response.status}.`, typeof value?.code === 'string' ? value.code : '');
  return notebookEntry(value);
}

export async function findingResult(response: Response): Promise<NotebookFindingReceipt> {
  const entry = await notebookResult(response) as NotebookFindingReceipt;
  if (!entry.evidenceId || typeof entry.evidenceId !== 'string' || !entry.findingId || typeof entry.findingId !== 'string') throw new Error('The Notebook receipt is incomplete.');
  return entry;
}
