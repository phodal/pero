import { useId, useLayoutEffect, useRef, useState, type JSX } from "react";
import { Button } from "./controls.js";
import { Properties } from "./lists.js";

export type ConfirmIntent = "neutral" | "primary" | "warning" | "destructive";
export type ConfirmPresentation = "inline" | "dialog";
export type ConfirmStatus = "working" | "done" | "failed";
export interface ConfirmDetail { label: string; value: string }
export interface ConfirmSecondary { label: string; onSelect: () => void | Promise<unknown> }
export interface ConfirmDontAskAgain { checked: boolean; onChange: (checked: boolean) => void; label?: string }
export interface ConfirmProps {
  open: boolean;
  onClose: () => void;
  title: string;
  description?: string;
  details?: readonly ConfirmDetail[];
  intent?: ConfirmIntent;
  confirmLabel: string;
  cancelLabel?: string;
  secondary?: ConfirmSecondary;
  dontAskAgain?: ConfirmDontAskAgain;
  onConfirm: () => void | Promise<unknown>;
  failedText?: string;
  presentation?: ConfirmPresentation;
}

const defaultFailure = "The action failed. Try again.";

function useConfirmationAction() {
  const [result, setResult] = useState<"ready" | "working" | "failed">("ready");
  const pending = useRef(false);
  const mounted = useRef(false);

  useLayoutEffect(() => {
    mounted.current = true;
    return () => { mounted.current = false; };
  }, []);

  function run(action: () => void | Promise<unknown>, onSuccess?: () => void) {
    if (pending.current) return;
    pending.current = true;
    setResult("working");
    void Promise.resolve().then(action).then(() => {
      pending.current = false;
      if (!mounted.current) return;
      setResult("ready");
      onSuccess?.();
    }, () => {
      pending.current = false;
      if (mounted.current) setResult("failed");
    });
  }

  return { result, run };
}

function ConfirmationForm({ title, description, details, intent = "primary", confirmLabel, cancelLabel = "Cancel",
  secondary, dontAskAgain, onClose, onConfirm, failedText = defaultFailure, presentation = "inline" }: ConfirmProps) {
  const actions = useRef<HTMLDivElement>(null);
  const dialog = useRef<HTMLDialogElement>(null);
  const lastAction = useRef<HTMLElement | null>(null);
  const titleId = useId();
  const descriptionId = useId();
  const { result, run } = useConfirmationAction();
  const [remember, setRemember] = useState(dontAskAgain?.checked ?? false);
  const canRemember = intent !== "destructive" && dontAskAgain !== undefined;
  const working = result === "working";

  useLayoutEffect(() => {
    const controls = actions.current;
    if (!controls) return;
    const previous = controls.ownerDocument.activeElement;
    const windowDialog = dialog.current;
    if (windowDialog && !windowDialog.open) windowDialog.showModal();
    const buttons = controls.querySelectorAll<HTMLButtonElement>("button");
    buttons.item(intent === "primary" ? 0 : buttons.length - 1)?.focus({ preventScroll: true });
    return () => {
      if (windowDialog?.open) windowDialog.close();
      const current = controls.ownerDocument.activeElement;
      if (previous instanceof HTMLElement && previous.isConnected && !previous.closest("[hidden]") &&
          (current === controls.ownerDocument.body || controls.contains(current))) {
        previous.focus({ preventScroll: true });
      }
    };
  }, [intent, presentation]);

  useLayoutEffect(() => {
    if (result === "failed") {
      (lastAction.current ?? actions.current?.querySelector<HTMLButtonElement>("button"))?.focus({ preventScroll: true });
    }
  }, [result]);

  function submit(action: ConfirmProps["onConfirm"], confirm = false) {
    const active = actions.current?.ownerDocument.activeElement;
    lastAction.current = active instanceof HTMLElement && actions.current?.contains(active) ? active : null;
    run(action, () => {
      if (confirm && canRemember && remember && !dontAskAgain?.checked) dontAskAgain?.onChange(true);
      onClose();
    });
  }

  const body = <div className="pero-page-flow" aria-busy={working || undefined}>
    <strong id={titleId} className="pero-page-confirm-title">
      {intent === "warning" && <span aria-hidden="true">!</span>}{title}
    </strong>
    {description && <p id={descriptionId}>{description}</p>}
    {details && <Properties items={details} />}
    {canRemember && <label className="pero-page-boolean">
      <input type="checkbox" checked={remember} disabled={working}
        onChange={event => setRemember(event.currentTarget.checked)} />{dontAskAgain.label ?? "Don't ask again"}
    </label>}
    {result === "failed" && <p role="alert">{failedText}</p>}
    <div ref={actions} className="pero-page-actions pero-page-confirm-actions">
      <Button label={confirmLabel} variant={intent === "neutral" ? "quiet" : "primary"} disabled={working} onClick={() => submit(onConfirm, true)} />
      {secondary && <Button label={secondary.label} variant="quiet" disabled={working} onClick={() => submit(secondary.onSelect)} />}
      <Button label={cancelLabel} variant="quiet" disabled={working} onClick={onClose} />
    </div>
  </div>;
  if (presentation === "inline") return <div className="pero-page-panel pero-page-confirm" data-intent={intent}
    role="group" aria-labelledby={titleId} aria-describedby={description ? descriptionId : undefined}
    onKeyDown={event => {
      if (event.key !== "Escape") return;
      event.stopPropagation();
      if (!working) onClose();
    }}>{body}</div>;
  return <dialog ref={dialog} className="pero-page-dialog pero-page-confirm" data-intent={intent}
    aria-labelledby={titleId} aria-describedby={description ? descriptionId : undefined}
    onCancel={event => { event.preventDefault(); if (!working) onClose(); }}
    onClick={event => {
      if (working || event.target !== event.currentTarget) return;
      const bounds = event.currentTarget.getBoundingClientRect();
      if (event.clientX < bounds.left || event.clientX > bounds.right || event.clientY < bounds.top || event.clientY > bounds.bottom) onClose();
    }}>{body}</dialog>;
}

export function Confirm(props: ConfirmProps): JSX.Element | null {
  return props.open ? <ConfirmationForm {...props} /> : null;
}

export interface ConfirmButtonProps {
  label: string;
  title?: string;
  description?: string;
  details?: readonly ConfirmDetail[];
  intent?: ConfirmIntent;
  confirmLabel?: string;
  cancelLabel?: string;
  secondary?: ConfirmSecondary;
  dontAskAgain?: ConfirmDontAskAgain;
  onConfirm: () => void | Promise<unknown>;
  status?: ConfirmStatus;
  doneText?: string;
  failedText?: string;
  presentation?: ConfirmPresentation;
}

export function ConfirmButton({ label, title = `${label}?`, confirmLabel = label, status, doneText,
  failedText = defaultFailure, dontAskAgain, intent = "primary", onConfirm, presentation = "inline",
  ...confirmation }: ConfirmButtonProps): JSX.Element | null {
  const [open, setOpen] = useState(false);
  const trigger = useRef<HTMLDivElement>(null);
  const restore = useRef(false);
  const { result, run } = useConfirmationAction();
  const working = status === "working" || result === "working";
  const failed = status === "failed" || result === "failed";

  useLayoutEffect(() => {
    if (open || !restore.current) return;
    restore.current = false;
    const group = trigger.current;
    (group?.querySelector<HTMLButtonElement>("button:enabled") ?? group)?.focus({ preventScroll: true });
  }, [open]);

  if (!label) return null;

  function close() {
    restore.current = true;
    setOpen(false);
  }

  function activate() {
    if (intent !== "destructive" && dontAskAgain?.checked) run(onConfirm);
    else setOpen(true);
  }

  return <div className="pero-page-confirm-trigger" ref={trigger} tabIndex={-1}>
    {(!open || presentation === "dialog") && (
      status === "done" && !working ? <small role="status">{doneText ?? "Done"}</small> :
        failed && !working ? <>
          <small role="alert">{failedText}</small>
          <Button label="Try again" onClick={() => intent === "destructive" ? setOpen(true) : run(onConfirm)} />
        </> : <div aria-busy={working || undefined}>
          <Button label={label} disabled={working || open} onClick={activate} />
        </div>
    )}
    <Confirm {...confirmation} open={open} onClose={close} title={title} confirmLabel={confirmLabel} failedText={failedText}
      dontAskAgain={dontAskAgain} intent={intent} onConfirm={onConfirm} presentation={presentation} />
  </div>;
}
