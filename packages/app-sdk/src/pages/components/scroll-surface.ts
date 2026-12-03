import type { CanvasExternalViewport } from "../host.js";

type Bounds = { top: number; bottom: number; left: number; right: number };
type ScrollTarget = { element: HTMLElement; top: number };
type ScrollSurface = {
  view: NonNullable<Document["defaultView"]>;
  bounds: Bounds;
  page: HTMLElement;
  headingScope: HTMLElement;
  distance: number;
  scrollToTop(behavior: ScrollBehavior): void;
  views: Window[];
  observed: Set<HTMLElement>;
};
const scrollable = /^(auto|scroll|overlay)$/;
const clipping = /^(auto|scroll|overlay|hidden|clip)$/;

function clientBounds(element: HTMLElement): Bounds {
  const rect = element.getBoundingClientRect();
  const left = rect.left + element.clientLeft;
  const top = rect.top + element.clientTop;
  return { left, top, right: left + element.clientWidth, bottom: top + element.clientHeight };
}

function visibleWindow(view: Window): Bounds {
  const viewport = view.visualViewport;
  const left = viewport?.offsetLeft ?? 0;
  const top = viewport?.offsetTop ?? 0;
  return {
    left, top,
    right: left + (viewport?.width ?? view.document.documentElement.clientWidth),
    bottom: top + (viewport?.height ?? view.document.documentElement.clientHeight),
  };
}

function intersect(bounds: Bounds, clip: Bounds, x = 0, y = 0, clipX = true, clipY = true) {
  if (clipX) {
    bounds.left = Math.max(bounds.left, clip.left - x);
    bounds.right = Math.min(bounds.right, clip.right - x);
  }
  if (clipY) {
    bounds.top = Math.max(bounds.top, clip.top - y);
    bounds.bottom = Math.min(bounds.bottom, clip.bottom - y);
  }
}

export function readSurface(anchor: HTMLElement, external?: CanvasExternalViewport): ScrollSurface | undefined {
  const doc = anchor.ownerDocument;
  const view = doc.defaultView;
  if (!view) return undefined;
  const root = (doc.scrollingElement ?? doc.documentElement) as HTMLElement;
  const page = anchor.closest<HTMLElement>(".pero-page, [data-canvas-host]") ?? anchor.parentElement ?? root;
  const bounds = visibleWindow(view);
  const views: Window[] = [];
  const observed = new Set<HTMLElement>([page]);
  let target: ScrollTarget | undefined;
  let x = 0;
  let y = 0;

  // Translate each reachable frame's clipping rectangle into the anchor's viewport.
  for (let current: HTMLElement | null = anchor; current;) {
    const containerDocument = current.ownerDocument;
    const containerView = containerDocument.defaultView;
    if (!containerView) break;
    views.push(containerView);
    const scrolling = (containerDocument.scrollingElement ?? containerDocument.documentElement) as HTMLElement;
    observed.add(scrolling);
    intersect(bounds, visibleWindow(containerView), x, y);
    for (let element = current.parentElement; element && element !== containerDocument.documentElement; element = element.parentElement) {
      if (element === scrolling) continue;
      const style = containerView.getComputedStyle(element);
      const clipX = clipping.test(style.overflowX);
      const clipY = clipping.test(style.overflowY);
      if (!clipX && !clipY) continue;
      observed.add(element);
      const clip = clientBounds(element);
      intersect(bounds, clip, x, y, clipX, clipY);
      if (!target && scrollable.test(style.overflowY) && element.scrollHeight > element.clientHeight + 1) {
        target = { element, top: clip.top - y };
      }
    }
    if (!target && scrolling.scrollHeight > containerDocument.documentElement.clientHeight + 1) {
      const overflow = containerView.getComputedStyle(scrolling).overflowY;
      if (overflow === "visible" || scrollable.test(overflow)) target = { element: scrolling, top: -y };
    }
    const frame = containerView.frameElement as HTMLElement | null;
    if (!frame) break;
    observed.add(frame);
    const frameBox = clientBounds(frame);
    x += frameBox.left;
    y += frameBox.top;
    current = frame;
  }

  const externalBounds = external?.getBounds();
  if (externalBounds) intersect(bounds, externalBounds);
  if (externalBounds === null) bounds.bottom = bounds.top;

  const pageTop = page.getBoundingClientRect().top;
  if (!target && external && externalBounds) {
    const distance = bounds.top - pageTop;
    return { view, bounds, page, headingScope: page, distance, views, observed,
      scrollToTop: behavior => external.scrollBy(-distance, behavior) };
  }
  const scroll = target?.element ?? root;
  const pageInside = scroll.ownerDocument !== doc || scroll.contains(page);
  const top = pageInside ? Math.max(0, scroll.scrollTop + pageTop - (target?.top ?? 0)) : 0;
  return { view, bounds, page, headingScope: pageInside ? page : scroll, distance: scroll.scrollTop - top, views, observed,
    scrollToTop: behavior => scroll.scrollTo({ top, behavior }) };
}

export function observeSurface(anchor: HTMLElement, external: CanvasExternalViewport | undefined, update: (surface: ScrollSurface) => void) {
  const initial = readSurface(anchor, external);
  if (!initial) return;
  const { view, views, observed } = initial;
  let animation: number | undefined;

  function measure() {
    animation = undefined;
    const surface = readSurface(anchor, external);
    if (surface) update(surface);
  }
  function schedule() {
    animation ??= view.requestAnimationFrame(measure);
  }

  update(initial);
  for (const window of views) {
    window.addEventListener("scroll", schedule, { capture: true, passive: true });
    window.addEventListener("resize", schedule, { passive: true });
    window.visualViewport?.addEventListener("scroll", schedule, { passive: true });
    window.visualViewport?.addEventListener("resize", schedule, { passive: true });
  }
  const unobserve = external?.subscribe(schedule);
  const observer = typeof view.ResizeObserver === "undefined" ? undefined : new view.ResizeObserver(schedule);
  for (const element of observed) observer?.observe(element);

  return () => {
    if (animation !== undefined) view.cancelAnimationFrame(animation);
    observer?.disconnect();
    unobserve?.();
    for (const window of views) {
      window.removeEventListener("scroll", schedule, true);
      window.removeEventListener("resize", schedule);
      window.visualViewport?.removeEventListener("scroll", schedule);
      window.visualViewport?.removeEventListener("resize", schedule);
    }
  };
}
