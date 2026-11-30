import { inspect, MAX_FILE } from '../apps/scientific-viewer/ui-src/files.ts';
import { parseNotebook } from '../apps/scientific-viewer/ui-src/notebook.ts';
import { HTML_PREVIEW_CSP, htmlPreviewDocument, sourceText } from '../apps/scientific-viewer/ui-src/preview-source.ts';

export type WorkspaceApp = {
  app: 'paper-agent' | 'scientific-viewer' | 'notebook';
  title: string;
  status: 'available' | 'desktop';
};

export type ViewerKind = ReturnType<typeof inspect>;
export type ViewerSource = { name: string; bytes: Uint8Array; digest: string; mediaType?: string };

const desktopKinds = new Set<ViewerKind>(['structure', 'molecule', 'mesh', 'sequence', 'opaque']);

export function researchWorkspaceApps(): readonly WorkspaceApp[] {
  return [
    { app: 'paper-agent', title: 'Paper Agent', status: 'available' },
    { app: 'scientific-viewer', title: 'Scientific Viewer', status: 'available' },
    { app: 'notebook', title: 'Notebook', status: 'desktop' },
  ];
}

export function workspaceAppReason(app: WorkspaceApp['app']) {
  if (app === 'notebook') {
    return 'Notebook revisions stay in the Host App. The control plane has no app-resources/notebook route.';
  }
}

export function artifactFileName(path: string) {
  const parts = path.replaceAll('\\', '/').split('/').filter(part => part && part !== '.' && part !== '..');
  return parts.at(-1) || path;
}

export function viewerKind(name: string, mediaType = ''): ViewerKind {
  return inspect(name, mediaType);
}

export function viewerOpensInShell(kind: ViewerKind) {
  return !desktopKinds.has(kind);
}

export function viewerDesktopReason(kind: ViewerKind) {
  switch (kind) {
    case 'structure': return 'Molecular structures use Mol* in Scientific Viewer on Desktop.';
    case 'molecule': return 'Molecule records use the RDKit Python backend in Scientific Viewer on Desktop.';
    case 'mesh': return 'Meshes open in Scientific Viewer on Desktop.';
    case 'sequence': return 'GenBank sequences open in Scientific Viewer on Desktop.';
    case 'opaque': return 'This format has no Scientific Viewer preview.';
  }
}

function escapeHtml(value: string) {
  return value.replace(/[&<>"']/g, ch => ({ '&': '&amp;', '<': '&lt;', '>': '&gt;', '"': '&quot;', "'": '&#39;' }[ch]!));
}

function base64(bytes: Uint8Array) {
  const parts: string[] = [];
  for (let offset = 0; offset < bytes.length; offset += 8190) {
    parts.push(btoa(String.fromCharCode(...bytes.subarray(offset, offset + 8190))));
  }
  return parts.join('');
}

function imageType(name: string, mediaType = '') {
  const mime = mediaType.split(';', 1)[0].toLowerCase();
  if (mime.startsWith('image/')) return mime;
  return ({ png: 'image/png', jpg: 'image/jpeg', jpeg: 'image/jpeg', gif: 'image/gif', webp: 'image/webp', svg: 'image/svg+xml' } as Record<string, string>)
    [name.split('.').at(-1)?.toLowerCase() ?? ''] ?? 'application/octet-stream';
}

function imageDocument(source: ViewerSource) {
  const type = imageType(source.name, source.mediaType);
  return `<!doctype html><meta charset="utf-8"><meta http-equiv="Content-Security-Policy" content="${HTML_PREVIEW_CSP}">
    <meta name="viewport" content="width=device-width,initial-scale=1"><title>${escapeHtml(source.name)}</title>
    <style>html{color-scheme:light dark}body{margin:0;background:Canvas}img{display:block;max-width:100%;height:auto;margin:0 auto}</style>
    <img alt="${escapeHtml(source.name)}" src="data:${type};base64,${base64(source.bytes)}">`;
}

function notebookDocument(bytes: Uint8Array) {
  const notebook = parseNotebook(bytes);
  const cells = notebook.cells.map(cell => {
    const source = Array.isArray(cell.source) ? cell.source.join('') : cell.source ?? '';
    return `<section><h2>${escapeHtml(cell.cell_type)}</h2><pre>${escapeHtml(source)}</pre></section>`;
  }).join('');
  return htmlPreviewDocument(cells || '<p>This notebook has no cells.</p>', 'light dark');
}

export function viewerDocument(
  source: ViewerSource, bottomControls = false,
  pdfDocument?: (bytes: Uint8Array, bottomControls?: boolean) => string,
) {
  if (!source.bytes.length || source.bytes.length > MAX_FILE) throw new Error('Choose a nonempty file up to 10 MiB');
  const kind = inspect(source.name, source.mediaType);
  const blocked = viewerDesktopReason(kind);
  if (blocked) throw new Error(blocked);
  if (kind === 'pdf') {
    if (!pdfDocument) throw new Error('PDF preview requires Scientific Viewer PDF.js');
    return pdfDocument(source.bytes, bottomControls);
  }
  if (kind === 'image') return imageDocument(source);
  if (kind === 'notebook') return notebookDocument(source.bytes);
  const preview = { id: source.digest, name: source.name, mediaType: source.mediaType ?? '', sha256: source.digest, bytes: source.bytes };
  if (kind === 'html') return htmlPreviewDocument(sourceText(preview), 'light dark');
  return htmlPreviewDocument(`<pre>${escapeHtml(sourceText(preview))}</pre>`, 'light dark');
}
