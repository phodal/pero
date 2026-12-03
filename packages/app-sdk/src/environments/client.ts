import { METHOD_IDS, readInspection } from './model.ts';

import type { ScientificMethod } from './view.ts';

import type { EnvironmentObservation, InspectionRecord } from './model.ts';

export type InspectEnvironment = (target:ScientificMethod, options:{signal:AbortSignal})=>Promise<EnvironmentObservation>;

/** This operation observes existing software; it cannot install, launch or approve. */
export async function inspectEnvironment(target: ScientificMethod, { signal, fetchFn = globalThis.fetch }: {signal?:AbortSignal;fetchFn?:typeof fetch} = {}): Promise<EnvironmentObservation> {
  if (!METHOD_IDS.includes(target)) throw new Error('Unknown scientific method');
  const response = await fetchFn('/host/environment', {
    method: 'POST', credentials: 'same-origin', cache: 'no-store',
    headers: { 'Content-Type': 'application/json' }, body: JSON.stringify({ target }), signal,
  });
  if (!response.ok) {
    const detail = (await response.text()).trim().slice(0, 600);
    const message = response.status === 404 || response.status === 405
      ? 'Environment inspection is unavailable in this Host. Update Pero and retry.'
      : detail || `Environment inspection failed (${response.status})`;
    throw Object.assign(new Error(message), { status: response.status });
  }
  const raw = await response.text();
  if (raw.length > 131072) throw new Error('Environment observation is too large');
  let value;
  try { value = JSON.parse(raw); } catch { throw new Error('The Host did not return an environment observation'); }
  return readInspection(value, target);
}

/** A view-local request owner. Closing a view never pretends to stop a Host process. */
export function createInspectionSession({ inspect = inspectEnvironment, changed = () => {} }: {inspect?:InspectEnvironment;changed?:(records:Record<string,InspectionRecord>)=>void} = {}): {records:Record<string,InspectionRecord>;check(target:ScientificMethod):Promise<void>;dispose():void} {
  const records: Record<string, InspectionRecord> = Object.create(null);
  const requests = new Map<ScientificMethod, { controller: AbortController; promise: Promise<void> | null }>();
  let disposed = false;
  async function check(target: ScientificMethod) {
    if (disposed) return;
    if (!METHOD_IDS.includes(target)) throw new Error('Unknown scientific method');
    const current = requests.get(target);
    if (current) { await current.promise; return; }
    const controller = new AbortController();
    const request = { controller, promise: null as Promise<void> | null };
    requests.set(target, request);
    const previous = records[target]?.report;
    records[target] = { state: 'loading', report: previous };
    changed(records);
    request.promise = Promise.resolve().then(() => inspect(target, { signal: controller.signal })).then(report => {
      if (!disposed && requests.get(target) === request) records[target] = { state: 'observed', report };
    }).catch(error => {
      if (!disposed && requests.get(target) === request) records[target] = {
        state: 'error', error: error instanceof Error ? error.message : String(error),
        // An ordinary probe failure does not invalidate the last observation.
        // Authorization or removed-source replies revoke access to that report.
        report: [401, 403, 404, 410].includes(error?.status) ? undefined : previous,
      };
    }).finally(() => {
      if (requests.get(target) === request) requests.delete(target);
      if (!disposed) changed(records);
    });
    return request.promise;
  }
  return {
    records, check,
    dispose() { disposed = true; for (const request of requests.values()) request.controller.abort(); requests.clear(); },
  };
}
