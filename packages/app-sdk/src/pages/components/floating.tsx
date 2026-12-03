import { useLayoutEffect, useRef, useState, type JSX, type ReactNode } from "react";
import { useExternalViewport } from "../host.js";
import { observeSurface, readSurface } from "./scroll-surface.js";
import { Button } from "./controls.js";

export type FloatingEdge = "top" | "bottom";
export type FloatingAlign = "start" | "center" | "end";
export interface FloatingProps { edge?: FloatingEdge; align?: FloatingAlign; bar?: boolean; children?: ReactNode }

type Placement = { left: number; top: number; width: number };
const gutter = 12;

export function Floating({ edge = "bottom", align = "end", bar, children }: FloatingProps): JSX.Element {
  const external = useExternalViewport();
  const anchor = useRef<HTMLDivElement>(null);
  const [placement, setPlacement] = useState<Placement>();
  useLayoutEffect(() => {
    const element = anchor.current;
    if (!element) return;
    return observeSurface(element, external, ({ bounds, page }) => {
      const pageBox = page.getBoundingClientRect();
      const origin = element.getBoundingClientRect();
      const left = Math.max(bounds.left, pageBox.left) + gutter;
      const right = Math.min(bounds.right, pageBox.right) - gutter;
      const top = Math.max(bounds.top, pageBox.top) + gutter;
      const bottom = Math.min(bounds.bottom, pageBox.bottom) - gutter;
      if (right <= left || bottom <= top) {
        setPlacement(undefined);
        return;
      }
      const next = { left: left - origin.left, top: (edge === "top" ? top : bottom) - origin.top, width: right - left };
      setPlacement(prior =>
        prior?.left === next.left && prior.top === next.top && prior.width === next.width ? prior : next);
    });
  }, [edge, external]);

  return <div className="pero-page-floating-anchor" ref={anchor}>
    {placement && <div className="pero-page-floating" style={placement} data-edge={edge} data-align={align}>
      <div className="pero-page-floating-content" data-bar={bar || undefined}>{children}</div>
    </div>}
  </div>;
}

export interface BackToTopProps { label?: string }
const returnThreshold = 500;

export function BackToTop({ label = "Back to top" }: BackToTopProps): JSX.Element | null {
  const external = useExternalViewport();
  const anchor = useRef<HTMLSpanElement>(null);
  const [visible, setVisible] = useState(false);
  useLayoutEffect(() => {
    if (!anchor.current) return;
    return observeSurface(anchor.current, external, ({ distance, bounds }) => {
      const threshold = Math.min(returnThreshold, (bounds.bottom - bounds.top) * 0.8);
      setVisible(threshold > 0 && distance >= threshold);
    });
  }, [label, external]);
  if (!label) return null;

  function goToTop() {
    const surface = anchor.current && readSurface(anchor.current, external);
    if (!surface) return;
    const { view, headingScope } = surface;
    const heading = headingScope.querySelector<HTMLElement>("h1, h2");
    if (heading) {
      if (!heading.hasAttribute("tabindex")) heading.tabIndex = -1;
      heading.focus({ preventScroll: true });
    }
    const behavior = view.matchMedia("(prefers-reduced-motion: reduce)").matches ? "auto" : "smooth";
    surface.scrollToTop(behavior);
  }

  return <span ref={anchor} hidden={!visible}><Button label={label} onClick={goToTop} /></span>;
}
