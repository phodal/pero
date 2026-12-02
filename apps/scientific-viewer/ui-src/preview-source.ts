/** One immutable source, independent of its App or conversation storage owner. */
export type PreviewSource = Readonly<{
  id: string;
  name: string;
  mediaType: string;
  sha256: string;
  bytes: Uint8Array;
}>;

export type PreviewKind = 'mesh' | 'image' | 'code' | 'markdown' | 'table' | 'pdf' | 'html' | 'notebook' | 'sequence' | 'text' | 'opaque';

/** Opaque HTML sandbox: no scripts, parent access, or external requests. */
export const HTML_PREVIEW_CSP = "default-src 'none'; img-src data:; style-src 'unsafe-inline'; font-src data:; form-action 'none'; base-uri 'none'";

export function htmlPreviewDocument(text: string, colorScheme: 'light' | 'dark' | 'light dark' = 'light dark') {
  const scheme = colorScheme === 'dark' ? 'dark' : colorScheme === 'light' ? 'light' : 'light dark';
  return `<!doctype html><meta http-equiv="Content-Security-Policy" content="${HTML_PREVIEW_CSP}">
    <meta name="viewport" content="width=device-width,initial-scale=1"><meta name="color-scheme" content="${scheme}">
    <style>html{color-scheme:${scheme}}body{margin:20px;font:16px/1.6 system-ui;overflow-wrap:anywhere}img,svg,table{max-width:100%}pre{overflow:auto;font-size:1rem}table{border-collapse:collapse}td,th{padding:4px 8px;border-bottom:.5px solid #8885}</style>${text}`;
}

export function previewKind(source: Pick<PreviewSource, 'name' | 'mediaType'>): PreviewKind {
  const mime = source.mediaType.split(';', 1)[0].toLowerCase();
  const extension = source.name.split('.').at(-1)?.toLowerCase() ?? '';
  if (['gb', 'gbk', 'genbank'].includes(extension)) return 'sequence';
  if (mime === 'model/gltf-binary' || extension === 'glb') return 'mesh';
  if (mime.startsWith('image/') || ['png', 'jpg', 'jpeg', 'gif', 'webp', 'svg'].includes(extension)) return 'image';
  if (mime === 'application/pdf' || extension === 'pdf') return 'pdf';
  if (mime === 'application/x-ipynb+json' || extension === 'ipynb') return 'notebook';
  if (mime === 'text/html' || ['html', 'htm'].includes(extension)) return 'html';
  if (mime === 'text/markdown' || ['md', 'markdown'].includes(extension)) return 'markdown';
  if (['text/csv', 'text/tab-separated-values'].includes(mime) || ['csv', 'tsv'].includes(extension)) return 'table';
  if (['json', 'jsonl', 'ndjson', 'py', 'rs', 'go', 'js', 'mjs', 'cjs', 'ts', 'tsx', 'jsx', 'java', 'c', 'h', 'cpp', 'r', 'jl', 'sql', 'sh', 'bash', 'css', 'yaml', 'yml', 'toml', 'xml'].includes(extension) || mime === 'application/json') return 'code';
  if (mime.startsWith('text/') || ['txt', 'log'].includes(extension)) return 'text';
  return 'opaque';
}

export function sourceText(source: PreviewSource): string {
  return new TextDecoder('utf-8', { fatal: true }).decode(source.bytes);
}
