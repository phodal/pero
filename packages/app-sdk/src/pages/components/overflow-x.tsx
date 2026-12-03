import { useLayoutEffect, useRef, useState, type ReactNode } from "react";

export function OverflowX({ children, label, role = "group", className, onWidthChange }: {
  children: ReactNode; label: string; role?: "group" | "region"; className?: string;
  onWidthChange?: (width: number) => void;
}) {
  const viewport = useRef<HTMLDivElement>(null);
  const [edges, setEdges] = useState({ start: false, end: false });
  function measure() {
    const element = viewport.current;
    if (!element) return;
    const max = element.scrollWidth - element.clientWidth;
    const position = element.matches(":dir(rtl)") ? -element.scrollLeft : element.scrollLeft;
    const start = max > 1 && position > 1;
    const end = max > 1 && position < max - 1;
    setEdges(current => current.start === start && current.end === end ? current : { start, end });
  }
  useLayoutEffect(() => {
    const element = viewport.current;
    if (!element) return;
    const resize = () => {
      onWidthChange?.(element.clientWidth);
      measure();
    };
    resize();
    if (typeof ResizeObserver === "undefined") return;
    const observer = new ResizeObserver(resize);
    observer.observe(element);
    if (element.firstElementChild) observer.observe(element.firstElementChild);
    return () => observer.disconnect();
  }, [onWidthChange]);
  return <div className="pero-page-overflow-x-frame" data-scroll-start={edges.start || undefined} data-scroll-end={edges.end || undefined}>
    <div className={["pero-page-overflow-x", className].filter(Boolean).join(" ")} ref={viewport} onScroll={measure}
      tabIndex={edges.start || edges.end ? 0 : undefined} role={role} aria-label={label}>
      {children}
    </div>
  </div>;
}
