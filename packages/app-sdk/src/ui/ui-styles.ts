// Upstream attribution and license: packages/app-sdk/NOTICE.md.
import { ensureDesignTokens } from '../tokens/ensure-tokens.ts';
import { uiStyles } from "./styles/embedded.generated.ts";

/** Exported for isolated renderers whose CSP requires external stylesheets. */
export { uiStyles };

/** Same-document Apps share one style element, scoped to Pero controls. */
export function ensureUiStyles(doc: Document) {
  ensureDesignTokens(doc);
  if (doc.getElementById('pero-app-ui-styles')) return;
  const style = doc.createElement('style');
  style.id = 'pero-app-ui-styles';
  style.textContent = uiStyles;
  doc.head.append(style);
}
