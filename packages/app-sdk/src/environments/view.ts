import React from 'react';
import { createRoot } from 'react-dom/client';
import { EnvironmentChecks, EnvironmentInspectorAction } from './inspection';

export type ScientificMethod = 'paper-agent.pcgym' | 'control-lab.python-control' | 'control-lab.ngspice' | 'lcms2yield.inference' | 'virtual-cell.comparison';

export interface EnvironmentViewOptions {
  targets?: readonly ScientificMethod[];
  locale?: string;
  selected?: ScientificMethod;
  single?: boolean;
  autoInspect?: boolean;
}

/** Compatibility mounts share the same production composition and session lifetime. */
export function mountEnvironmentView(root: HTMLElement, options: EnvironmentViewOptions = {}): { setLocale(locale: string): void; dispose(): void } {
  const mounted = createRoot(root);
  let locale = options.locale || 'en';
  const render = () => mounted.render(React.createElement(EnvironmentChecks, { ...options, locale }));
  render();
  return { setLocale(value) { locale = value; render(); }, dispose() { mounted.unmount(); } };
}
export function mountEnvironmentInspector(root: HTMLElement, options: EnvironmentViewOptions = {}): { dispose(): void } {
  const mounted = createRoot(root);
  mounted.render(React.createElement(EnvironmentInspectorAction, options));
  return { dispose() { mounted.unmount(); } };
}
