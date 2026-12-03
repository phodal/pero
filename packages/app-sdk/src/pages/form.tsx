import { useEffect, useRef, useState, type CSSProperties, type ReactNode } from "react";

type ControlProps = { disabled?: boolean; style?: CSSProperties };
type StringControlProps = ControlProps & {
  value?: string;
  onChange?: (value: string) => void;
  placeholder?: string;
};

export type TextInputProps = StringControlProps & {
  type?: "text" | "email" | "password" | "number" | "url" | "search";
};

export function TextInput({ value, onChange, placeholder, disabled, type = "text", style }: TextInputProps) {
  return (
    <input className="pero-canvas-input" type={type} value={value} placeholder={placeholder}
      disabled={disabled} readOnly={value !== undefined && !onChange} style={style}
      onChange={onChange && (event => onChange(event.currentTarget.value))} />
  );
}

export type TextAreaProps = StringControlProps & { rows?: number };

export function TextArea({ value, onChange, placeholder, disabled, rows = 3, style }: TextAreaProps) {
  const explicitSize = style?.blockSize ?? style?.height;
  const fixedHeight = explicitSize != null && explicitSize !== "auto";
  return (
    <textarea className="pero-canvas-input pero-canvas-textarea" value={value} placeholder={placeholder}
      disabled={disabled} readOnly={value !== undefined && !onChange} rows={rows}
      data-fixed-height={fixedHeight || undefined}
      style={{ minBlockSize: fixedHeight ? 0 : Math.max(28, rows * 18 + 8), ...style }}
      onChange={onChange && (event => onChange(event.currentTarget.value))} />
  );
}

type BooleanControlProps = ControlProps & {
  checked?: boolean;
  onChange?: (checked: boolean) => void;
};

export type CheckboxProps = BooleanControlProps & { label?: ReactNode };

export function Checkbox({ checked, onChange, disabled, label, style }: CheckboxProps) {
  const input = <input className="pero-canvas-checkbox" type="checkbox" checked={checked} disabled={disabled}
    readOnly={checked !== undefined && !onChange}
    style={label == null ? style : undefined}
    onChange={event => onChange?.(event.currentTarget.checked)} />;
  if (label == null) return input;
  return (
    <label className="pero-canvas-choice" data-disabled={disabled || undefined} style={style}>
      {input}{label}
    </label>
  );
}

export type ToggleProps = BooleanControlProps & { size?: "sm" | "md" };

export function Toggle({ checked, onChange, disabled, size = "sm", style }: ToggleProps) {
  return (
    <span className="pero-canvas-toggle" data-size={size} data-disabled={disabled || undefined} style={style}>
      <input type="checkbox" role="switch" checked={checked} disabled={disabled}
        readOnly={checked !== undefined && !onChange}
        onChange={event => onChange?.(event.currentTarget.checked)} />
      <span aria-hidden="true" />
    </span>
  );
}

export type SelectOption = { value: string; label: string; disabled?: boolean };
export type SelectProps = StringControlProps & { options?: SelectOption[] };

export function Select({ value, onChange, options = [], placeholder, disabled, style }: SelectProps) {
  return (
    <select className="pero-canvas-select" value={value}
      defaultValue={value === undefined && placeholder ? "" : undefined}
      disabled={disabled} style={style}
      onChange={event => onChange?.(event.currentTarget.value)}>
      {placeholder && <option value="" data-placeholder disabled>{placeholder}</option>}
      {options.map(option => <option key={option.value} value={option.value} disabled={option.disabled}>{option.label}</option>)}
    </select>
  );
}

export type IconButtonProps = ControlProps & {
  children: ReactNode;
  onClick?: () => void;
  title?: string;
  variant?: "default" | "circle";
  size?: "sm" | "md";
};

export function IconButton({ children, onClick, disabled, title, variant = "default", size = "md", style }: IconButtonProps) {
  const button = useRef<HTMLButtonElement>(null);
  const tooltip = useRef<HTMLSpanElement>(null);
  const [visible, setVisible] = useState(false);

  useEffect(() => {
    if (!visible || !title) return;
    const anchor = button.current;
    const bubble = tooltip.current;
    const document = anchor?.ownerDocument;
    const view = document?.defaultView;
    if (!anchor || !bubble || !document || !view) return;
    const topLayer = typeof bubble.showPopover === "function";
    if (topLayer) bubble.showPopover();

    const margin = 8;
    let anchorVisible = true;
    const place = () => {
      if (!anchorVisible) {
        bubble.removeAttribute("data-visible");
        return;
      }
      const rect = anchor.getBoundingClientRect();
      const box = bubble.getBoundingClientRect();
      const left = Math.max(margin, Math.min(rect.left, document.documentElement.clientWidth - box.width - margin));
      const below = rect.bottom + 4;
      const top = below + box.height <= document.documentElement.clientHeight - margin
        ? below : Math.max(margin, rect.top - box.height - 4);
      bubble.style.left = `${left}px`;
      bubble.style.top = `${top}px`;
      bubble.setAttribute("data-visible", "");
    };
    place();
    const Observer = view.IntersectionObserver;
    const observer = Observer && new Observer(([entry]) => {
      anchorVisible = entry.isIntersecting;
      place();
    });
    observer?.observe(anchor);
    view.addEventListener("resize", place);
    view.addEventListener("scroll", place, true);
    return () => {
      observer?.disconnect();
      view.removeEventListener("resize", place);
      view.removeEventListener("scroll", place, true);
      bubble.removeAttribute("data-visible");
      if (topLayer && bubble.isConnected && bubble.matches(":popover-open")) bubble.hidePopover();
    };
  }, [visible, title]);

  return (
    <span className="pero-canvas-icon-wrap" onPointerEnter={() => setVisible(true)}
      onPointerLeave={() => { if (document.activeElement !== button.current) setVisible(false); }}>
      <button ref={button} className="pero-canvas-icon" type="button" aria-label={title} aria-disabled={disabled || undefined}
        data-variant={variant} data-size={size} style={style}
        onFocus={() => setVisible(true)} onBlur={event => { if (!event.currentTarget.matches(":hover")) setVisible(false); }}
        onKeyDown={event => { if (event.key === "Escape") setVisible(false); }}
        onClick={() => { if (!disabled) onClick?.(); }}>
        {children}
      </button>
      {title && <span ref={tooltip} className="pero-canvas-tooltip" role="tooltip" popover="manual">{title}</span>}
    </span>
  );
}
