import {
  createContext, useCallback, useContext, useMemo, useState, useSyncExternalStore, type CSSProperties, type ReactNode, type SyntheticEvent,
} from "react";
import { canvasCssVariables, createCanvasTheme, type CanvasHostTheme } from "./theme.js";
import { PageSourcesContext, recordSourceInteraction, type CanvasPageSources } from "./components/sources.js";

type StoragePort = Pick<Storage, "getItem" | "setItem">;
export type SetCanvasState<T> = (update: T | ((previous: T) => T)) => void;
export type CanvasOpenFileSelection = {
  startLineNumber: number;
  startColumn?: number;
  endLineNumber?: number;
  endColumn?: number;
};
export type CanvasAction =
  | { type: "openAgent"; agentId: string }
  | { type: "newComposerChat"; userPrompt?: string }
  | { type: "openFile"; path: string; selection?: CanvasOpenFileSelection };
type ActionHandler = (action: CanvasAction) => void;

function createStateStore(canvasId = "", storage?: StoragePort) {
  const state = new Map<string, unknown>();
  const listeners = new Map<string, Set<() => void>>();
  const storageKey = (key: string) => "pero.pages:" + encodeURIComponent(canvasId) + ":" + encodeURIComponent(key);

  function readPersisted<T>(key: string, fallback: T): T {
    const raw = storage?.getItem(storageKey(key));
    if (raw == null) return fallback;
    try {
      const payload: unknown = JSON.parse(raw);
      if (payload && typeof payload === "object" && "value" in payload) return payload.value as T;
      return fallback;
    } catch (error) {
      if (!(error instanceof SyntaxError)) throw error;
      // Interruption or an older writer can leave malformed JSON. The next update rewrites the entry.
      return fallback;
    }
  }

  function get<T>(key: string, fallback: T): T {
    if (!state.has(key)) state.set(key, readPersisted(key, fallback));
    return state.get(key) as T;
  }

  function set<T>(key: string, fallback: T, update: Parameters<SetCanvasState<T>>[0]) {
    const current = get(key, fallback);
    const next = typeof update === "function" ? (update as (prior: T) => T)(current) : update;
    if (Object.is(next, current)) return;
    storage?.setItem(storageKey(key), JSON.stringify({ value: next }));
    state.set(key, next);
    for (const listen of listeners.get(key) ?? []) listen();
  }

  function subscribe(key: string, listener: () => void) {
    const subscriptions = listeners.get(key) ?? new Set<() => void>();
    listeners.set(key, subscriptions);
    subscriptions.add(listener);
    return () => {
      subscriptions.delete(listener);
      if (subscriptions.size === 0) listeners.delete(key);
    };
  }

  return { get, set, subscribe };
}

const StateContext = createContext<ReturnType<typeof createStateStore> | null>(null);
export interface CanvasPageAsset {
  readonly src?: string;
  readonly width?: number;
  readonly height?: number;
  readonly preview?: string;
}

type PageAssets = Readonly<Record<string, string | CanvasPageAsset>>;
const PageAssetsContext = createContext<PageAssets | undefined>(undefined);
const ThemeContext = createContext<CanvasHostTheme | null>(null);
const ActionContext = createContext<ActionHandler>(() => undefined);
const ReplyDraftContext = createContext<((text: string) => void) | undefined>(undefined);
export interface CanvasExternalViewport {
  /** Visible rectangle in the Canvas document's viewport coordinates, or null when fully clipped. */
  getBounds(): { readonly top: number; readonly bottom: number; readonly left: number; readonly right: number } | null;
  subscribe(onChange: () => void): () => void;
  /** Moves the host's scrolling surface by the given offset in CSS pixels. */
  scrollBy(offset: number, behavior: ScrollBehavior): void;
}
const ExternalViewportContext = createContext<CanvasExternalViewport | undefined>(undefined);

export interface CanvasHostProps {
  canvasId: string;
  theme: CanvasHostTheme;
  storage?: StoragePort;
  onAction?: ActionHandler;
  onReplyDraft?: (text: string) => void;
  pageAssets?: PageAssets;
  pageSources?: CanvasPageSources;
  externalViewport?: CanvasExternalViewport;
  className?: string;
  style?: CSSProperties;
  children?: ReactNode;
}

export function CanvasHost({ canvasId, theme, storage, onAction, onReplyDraft, pageAssets, pageSources, externalViewport, className, style, children }: CanvasHostProps) {
  const captureSourceInteraction = pageSources && ((event: SyntheticEvent<HTMLDivElement>) =>
    recordSourceInteraction(event.nativeEvent, event.currentTarget, pageSources));
  const state = useMemo(() => createStateStore(canvasId, storage), [canvasId, storage]);
  const send = useCallback((action: CanvasAction) => { onAction?.(action); }, [onAction]);
  return (
    <ThemeContext.Provider value={theme}>
      <StateContext.Provider value={state}>
        <ActionContext.Provider value={send}>
          <PageAssetsContext.Provider value={pageAssets}>
            <PageSourcesContext.Provider value={pageSources}>
              <ReplyDraftContext.Provider value={onReplyDraft}>
                <div data-canvas-host="" className={className} data-pages-theme={theme.kind} style={{ ...canvasCssVariables(theme), ...style }}
                  onClickCapture={captureSourceInteraction} onKeyDownCapture={captureSourceInteraction}>
                  <ExternalViewportContext.Provider value={externalViewport}>{children}</ExternalViewportContext.Provider>
                </div>
              </ReplyDraftContext.Provider>
            </PageSourcesContext.Provider>
          </PageAssetsContext.Provider>
        </ActionContext.Provider>
      </StateContext.Provider>
    </ThemeContext.Provider>
  );
}

const fallbackThemes = { light: createCanvasTheme({ kind: "light" }), dark: createCanvasTheme({ kind: "dark" }) };
const darkPreference = "(prefers-color-scheme: dark)";

function subscribeToPreference(change: () => void) {
  const media = window.matchMedia(darkPreference);
  media.addEventListener("change", change);
  return () => media.removeEventListener("change", change);
}

function prefersDark() { return typeof window !== "undefined" && window.matchMedia(darkPreference).matches; }
function noSubscription() { return () => undefined; }
function serverPrefersDark() { return false; }

export function useHostTheme(): CanvasHostTheme {
  const theme = useContext(ThemeContext);
  const dark = useSyncExternalStore(theme ? noSubscription : subscribeToPreference, prefersDark, serverPrefersDark);
  return theme ?? fallbackThemes[dark ? "dark" : "light"];
}

export function useCanvasState<T>(key: string, defaultValue: T): [T, SetCanvasState<T>] {
  const host = useContext(StateContext);
  const [fallback] = useState(() => createStateStore());
  const store = host ?? fallback;
  const subscribe = useCallback((change: () => void) => store.subscribe(key, change), [store, key]);
  const value = useSyncExternalStore(subscribe, () => store.get(key, defaultValue), () => defaultValue);
  return [value, useCallback((update) => store.set(key, defaultValue, update), [store, key, defaultValue])];
}

export function useCanvasAction(): ActionHandler {
  return useContext(ActionContext);
}

export function useReplyDraft() {
  return useContext(ReplyDraftContext);
}

export function useExternalViewport() {
  return useContext(ExternalViewportContext);
}

export function usePageAsset(reference?: string): CanvasPageAsset | undefined {
  const assets = useContext(PageAssetsContext);
  if (!reference?.startsWith("asset:") || !assets || !Object.hasOwn(assets, reference)) return undefined;
  const asset = assets[reference];
  return typeof asset === "string" ? { src: asset } : asset;
}
