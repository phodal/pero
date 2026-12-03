import { colorRoles } from '../../../pero-design/src/tokens.generated';
import themes from '../../../../clients/web/src/theme.generated.json';

export type AppearanceSnapshot = {
  dark: boolean;
  accent: 'teal' | 'blue' | 'neutral';
  typography: { ui: number; chat: number; code: number };
  palette: typeof themes.light;
};

/** Validate once when a snapshot crosses an iframe boundary. */
export function readAppearance(value: unknown): AppearanceSnapshot | undefined {
  if (!value || typeof value !== 'object') return;
  const candidate = value as AppearanceSnapshot;
  if (typeof candidate.dark !== 'boolean' || !['teal','blue','neutral'].includes(candidate.accent)) return;
  if (!candidate.typography || !['ui','chat','code'].every(key => {
    const size = candidate.typography[key as keyof AppearanceSnapshot['typography']];
    return Number.isInteger(size) && size >= 12 && size <= 24;
  })) return;
  if (!candidate.palette || typeof candidate.palette !== 'object') return;
  const defaults = candidate.dark ? themes.dark : themes.light;
  const palette = { ...candidate.palette };
  for (const key of Object.keys(defaults) as (keyof typeof defaults)[]) {
    // Older desktops predate the categorical chart roles.
    if (!(key in palette) && key.startsWith('chart-')) palette[key] = defaults[key];
    if (!/^#[0-9a-f]{6}$/i.test(palette[key])) return;
  }
  return { ...candidate, palette };
}

/** Project the resolved Rust appearance; web surfaces do not resolve accents. */
export function applyAppearance(appearance: AppearanceSnapshot, element: HTMLElement = document.documentElement) {
  for (const [key,value] of Object.entries(appearance.palette)) element.style.setProperty(`--pero-${key}`,value);
  element.style.colorScheme = appearance.dark ? 'dark' : 'light';
  element.style.setProperty('--pero-font-ui', `${appearance.typography.ui}px`);
  element.style.setProperty('--pero-font-chat', `${appearance.typography.chat}px`);
  element.style.setProperty('--pero-font-code', `${appearance.typography.code}px`);
  element.style.setProperty('--pero-font-caption', `${Math.max(12,appearance.typography.ui*12/14)}px`);
  element.style.setProperty('--pero-font-scale', String(appearance.typography.ui/14));
  element.style.fontSize = `${appearance.typography.ui}px`;
  element.style.setProperty('--pero-role-list', appearance.dark ? colorRoles.list.dark : colorRoles.list.light);
  element.style.setProperty('--pero-text-secondary', appearance.palette['text-muted']);
  element.style.setProperty('--pero-border-subtle', appearance.palette.border);
}
