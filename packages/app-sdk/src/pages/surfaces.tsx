import { createContext, useContext, useId, useState, type CSSProperties, type ReactNode } from "react";

export type CardVariant = "default" | "borderless";
export type CardSize = "base" | "lg";
export type CardProps = {
  children?: ReactNode;
  variant?: CardVariant;
  size?: CardSize;
  stickyHeader?: boolean;
  collapsible?: boolean;
  defaultOpen?: boolean;
  open?: boolean;
  onOpenChange?: (open: boolean) => void;
  style?: CSSProperties;
};

type CardState = { open: boolean; toggle: () => void };
const Disclosure = createContext<CardState | null>(null);

export function Card({ children, variant = "default", size = "base", stickyHeader, collapsible, defaultOpen = true,
  open, onOpenChange, style }: CardProps) {
  const [localOpen, setLocalOpen] = useState(defaultOpen);
  const visible = open ?? localOpen;

  function toggle() {
    const next = !visible;
    if (open === undefined) setLocalOpen(next);
    onOpenChange?.(next);
  }

  return (
    <div className="pero-canvas-card" data-variant={variant} data-size={size} data-sticky={stickyHeader || undefined} style={style}>
      <Disclosure.Provider value={collapsible ? { open: visible, toggle } : null}>{children}</Disclosure.Provider>
    </div>
  );
}

export type CardBodyProps = { children?: ReactNode; style?: CSSProperties };
export type CardHeaderProps = CardBodyProps & { trailing?: ReactNode };

export function CardHeader({ children, trailing, style }: CardHeaderProps) {
  const state = useContext(Disclosure);
  return (
    <div className="pero-canvas-card-header" data-disclosure={state !== null || undefined}
      data-collapsed={state?.open === false || undefined} style={style}>
      {state
        ? <button className="pero-canvas-disclosure" type="button" aria-expanded={state.open} onClick={state.toggle}>
          <span className="pero-canvas-chevron" aria-hidden="true" />{children}
        </button>
        : <span>{children}</span>}
      {trailing != null && <div className="pero-canvas-card-header-trailing">{trailing}</div>}
    </div>
  );
}

export function CardBody({ children, style }: CardBodyProps) {
  const state = useContext(Disclosure);
  return state?.open === false ? null : <div className="pero-canvas-card-body" style={style}>{children}</div>;
}

export type CollapsibleSectionProps = {
  title: string;
  leading?: ReactNode;
  count?: number;
  trailing?: ReactNode;
  children?: ReactNode;
  defaultOpen?: boolean;
  style?: CSSProperties;
};

export function CollapsibleSection({ title, leading, count, trailing, children, defaultOpen, style }: CollapsibleSectionProps) {
  const [open, setOpen] = useState(defaultOpen ?? false);
  const bodyId = useId();
  return (
    <div className="pero-canvas-section" style={style}>
      <div className="pero-canvas-section-header">
        <button className="pero-canvas-disclosure" type="button" aria-expanded={open} aria-controls={bodyId}
          onClick={() => setOpen(current => !current)}>
          <span className="pero-canvas-section-chevron" aria-hidden="true"><span className="pero-canvas-chevron" /></span>
          {leading != null && <span className="pero-canvas-section-leading">{leading}</span>}
          <span className="pero-canvas-disclosure-title" title={title}>{title}</span>
          {count !== undefined && <span className="pero-canvas-section-count">{count}</span>}
        </button>
        {trailing != null && <div className="pero-canvas-section-trailing">{trailing}</div>}
      </div>
      <div className="pero-canvas-section-body" id={bodyId} hidden={!open}>{children}</div>
    </div>
  );
}
