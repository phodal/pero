import React from 'react';
import { useAppContext } from '../app/index';
import { EnvironmentManager } from './workspace';
import { EnvironmentInspectorAction } from './inspection';
import type { ScientificMethod } from './view.ts';
import './styles/index.css';

export type { ScientificMethod } from './view.ts';
/** Managed local environments; preparation and binding remain Host-owned. */
export function EnvironmentBrowser() {
  const { locale } = useAppContext();
  return <EnvironmentManager locale={locale} />;
}

/** Task-scoped observation never changes the selected scientific runtime. */
export function EnvironmentInspector({ targets }: { targets: readonly ScientificMethod[] }) {
  const { locale } = useAppContext();
  return <EnvironmentInspectorAction targets={targets} locale={locale} />;
}
