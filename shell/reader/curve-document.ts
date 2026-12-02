import { t } from 'nsh/i18n';
import theme from '../../web/src/theme.generated.json';
import { script, styles } from './curve.generated';

export function pybammDocument(bytes: Uint8Array) {
  const text = new TextDecoder('utf-8', { fatal: true }).decode(bytes);
  const source = JSON.stringify(text).replaceAll('<', '\\u003c');
  const labels = {
    title: t('curve_title'), time: t('curve_time'), voltage: t('curve_voltage'),
    table: t('curve_table', { count: '{count}' }), empty: t('curve_empty'), original: t('curve_original'),
  };
  return `<!doctype html><html lang="${t('document_language')}"><meta charset="utf-8">
    <meta name="viewport" content="width=device-width,initial-scale=1">
    <meta http-equiv="Content-Security-Policy" content="default-src 'none'; script-src 'unsafe-inline'; style-src 'unsafe-inline'; form-action 'none'; base-uri 'none'">
    <title>${labels.title}</title><style>${styles}
      :root { color-scheme:light dark; --pero-surface:${theme.light.surface}; --pero-text:${theme.light.text};
        --pero-text-muted:${theme.light['text-muted']}; --pero-border:${theme.light.border};
        --pero-input-border:${theme.light['input-border']}; --pero-action:${theme.light.action}; }
      @media (prefers-color-scheme:dark) { :root { --pero-surface:${theme.dark.surface}; --pero-text:${theme.dark.text};
        --pero-text-muted:${theme.dark['text-muted']}; --pero-border:${theme.dark.border};
        --pero-input-border:${theme.dark['input-border']}; --pero-action:${theme.dark.action}; } }
      body { margin:0 auto; max-width:58rem; padding:12px 14px; color:var(--pero-text); background:var(--pero-surface); font:16px/1.5 system-ui; }
      header { display:flex; gap:8px 16px; align-items:baseline; flex-wrap:wrap; }
      h1 { margin:0; font-size:1.2rem; } header span { color:var(--pero-text-muted); }
      details { border-top:1px solid var(--pero-border); }
      summary { min-height:44px; align-content:center; cursor:pointer; }
      table { width:100%; border-collapse:collapse; font-variant-numeric:tabular-nums; }
      th,td { padding:4px 0; text-align:left; border-bottom:1px solid var(--pero-border); }
      pre { white-space:pre-wrap; overflow-wrap:anywhere; font-size:.85rem; }
    </style><main></main>
    <script type="application/json" id="labels">${JSON.stringify(labels).replaceAll('<', '\\u003c')}</script>
    <script type="application/json" id="source">${source}</script><script>${script}</script></html>`;
}
