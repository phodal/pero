import type { RunDraft } from './app-host.ts';

export type RunDraftInput = Pick<RunDraft, 'title' | 'prompt' | 'acceptance' | 'workspaceKey' | 'agentId' | 'workerId'>;
export type DeviceRunDraft = { input: RunDraftInput; requestId: string | null };

export const blankRunInput: RunDraftInput = {
  title: '', prompt: '', acceptance: '', workspaceKey: '', agentId: '', workerId: '',
};

export function runDraftKey(origin: string, clientId: string, project: string) {
  return 'run-draft.v1:' + JSON.stringify([origin, clientId, project]);
}

export function restoreRunDraft(raw: string | null): DeviceRunDraft | undefined {
  if (raw === null) return undefined;
  const value = JSON.parse(raw);
  if (!value || typeof value !== 'object' || !value.input || typeof value.input !== 'object' ||
      (value.requestId !== null && (typeof value.requestId !== 'string' || !value.requestId.trim()))) {
    throw new Error('Invalid saved run draft.');
  }
  const input = { ...blankRunInput };
  for (const key of Object.keys(input) as (keyof RunDraftInput)[]) {
    const field = value.input[key];
    if (typeof field !== 'string' || (value.requestId !== null && !field.trim())) {
      throw new Error('Invalid saved run draft.');
    }
    input[key] = field;
  }
  return { input, requestId: value.requestId };
}

// An unconfirmed dispatch always reuses its original inputs and receipt key.
export function submittedRun(draft: DeviceRunDraft, newRequestId: string): RunDraftInput & { requestId: string } {
  return { ...draft.input, requestId: draft.requestId ?? newRequestId };
}
