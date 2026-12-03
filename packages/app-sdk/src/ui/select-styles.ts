// Upstream attribution and license: packages/app-sdk/NOTICE.md.
import { ensureDesignTokens } from '../tokens/ensure-tokens.ts';
import { selectStyles } from './styles/embedded.generated.ts';

export { selectStyles };

export function ensureSelectStyles(doc: Document): void {
  ensureDesignTokens(doc);
  if (doc.getElementById('pero-select-styles')) return;
  const style = doc.createElement('style');
  style.id = 'pero-select-styles';
  style.textContent = selectStyles;
  doc.head.append(style);
}
