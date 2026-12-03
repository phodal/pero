import { createContext, useCallback, useContext, useSyncExternalStore } from "react";

export type SourceJson = string | number | boolean | null | readonly SourceJson[] | { readonly [key: string]: SourceJson };

export interface LiveSource<T = SourceJson> {
  readonly value: T;
  readonly asOf: string;
  readonly fresh: boolean;
  readonly updating?: boolean;
  readonly error?: string;
}

export interface CanvasPageSourceSnapshot extends LiveSource {
  readonly refreshStatus?: "snapshot-only" | "connection-required";
}

export interface CanvasPageSources {
  subscribe(listener: () => void): () => void;
  /** Return the same snapshot object until the named source changes. */
  getSnapshot(id: string): CanvasPageSourceSnapshot | undefined;
  refresh(ids: readonly string[]): void;
}

export const PageSourcesContext = createContext<CanvasPageSources | undefined>(undefined);

const unavailable: LiveSource = { value: null, asOf: "", fresh: false, error: "Source unavailable" };
const doNothing = () => undefined;

export function useSource<T = SourceJson>(id: string): LiveSource<T> {
  const sources = useContext(PageSourcesContext);
  const subscribe = useCallback((listener: () => void) => sources?.subscribe(listener) ?? doNothing, [sources]);
  const snapshot = useCallback(() => sources?.getSnapshot(id) ?? unavailable, [sources, id]);
  return useSyncExternalStore(subscribe, snapshot, snapshot) as LiveSource<T>;
}

let interaction: { event: Event; sources: CanvasPageSources } | undefined;

export function recordSourceInteraction(event: Event, element: HTMLElement, sources: CanvasPageSources) {
  const document = element.ownerDocument;
  const view = document.defaultView;
  if (!event.isTrusted || !view || !document.hasFocus()) return;
  const target = event.target;
  if (!(target instanceof view.Element) || target.closest("[data-canvas-host]") !== element) return;
  const current = { event, sources };
  interaction = current;
  view.setTimeout(() => {
    if (interaction === current) interaction = undefined;
  }, 0);
}

export function refreshSources(ids: readonly string[]): void {
  const current = interaction;
  // Browsers reset eventPhase to NONE when dispatch finishes, before deferred callbacks.
  if (!current || current.event.eventPhase === current.event.NONE || !Array.isArray(ids)) return;
  const { sources } = current;
  const declared = [...new Set(ids)].filter(id => typeof id === "string" && sources.getSnapshot(id) !== undefined);
  if (declared.length) sources.refresh(declared);
}
