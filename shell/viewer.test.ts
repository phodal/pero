import { test } from 'node:test';
import assert from 'node:assert/strict';
import { HTML_PREVIEW_CSP } from '../apps/scientific-viewer/ui-src/preview-source.ts';
import {
  artifactFileName, researchWorkspaceApps, viewerDesktopReason, viewerDocument, viewerKind,
  viewerOpensInShell, workspaceAppReason,
} from './viewer.ts';

const digest = 'ab'.repeat(32);
const text = (name: string, body: string) => ({
  name, digest, bytes: new TextEncoder().encode(body),
});

test('research workspace apps name Paper, Viewer and Notebook without a parallel catalog', () => {
  const apps = researchWorkspaceApps();
  assert.deepEqual(apps.map(app => app.app), ['paper-agent', 'scientific-viewer', 'notebook']);
  assert.equal(apps[0].title, 'Paper Agent');
  assert.equal(apps[0].status, 'available');
  assert.equal(apps[1].status, 'available');
  assert.equal(apps[2].status, 'desktop');
  assert.match(workspaceAppReason('notebook') ?? '', /app-resources\/notebook/);
  assert.equal(workspaceAppReason('paper-agent'), undefined);
});

test('artifact rows use the file name, not the path', () => {
  assert.equal(artifactFileName('outputs/notes.csv'), 'notes.csv');
  assert.equal(artifactFileName('notes.csv'), 'notes.csv');
  assert.equal(artifactFileName('a/../notes.csv'), 'notes.csv');
});

test('Scientific Viewer inspect owns which published files open in the shell', () => {
  assert.equal(viewerKind('notes.csv'), 'table');
  assert.equal(viewerKind('paper.pdf'), 'pdf');
  assert.equal(viewerKind('plot.png'), 'image');
  assert.equal(viewerKind('demo.ipynb'), 'notebook');
  assert.equal(viewerKind('water.pdb'), 'structure');
  assert.equal(viewerKind('mol.sdf'), 'molecule');
  assert.equal(viewerKind('weights.pkl'), 'opaque');
  assert.equal(viewerOpensInShell('table'), true);
  assert.equal(viewerOpensInShell('pdf'), true);
  assert.equal(viewerOpensInShell('notebook'), true);
  assert.equal(viewerOpensInShell('structure'), false);
  assert.equal(viewerOpensInShell('molecule'), false);
  assert.match(viewerDesktopReason('structure') ?? '', /Mol\*/);
  assert.match(viewerDesktopReason('molecule') ?? '', /RDKit/);
});

test('Viewer html sandbox is the App CSP, not a shell rewrite', () => {
  const html = viewerDocument(text('page.html', '<h1>Hi</h1>'));
  assert.ok(html.includes(HTML_PREVIEW_CSP));
  assert.ok(html.includes('<h1>Hi</h1>'));
  assert.equal(html.includes('script-src'), false);
});

test('text and tables open as escaped source in the Viewer sandbox', () => {
  const csv = viewerDocument(text('notes.csv', 'x,y\n1,2'));
  assert.ok(csv.includes(HTML_PREVIEW_CSP));
  assert.ok(csv.includes('x,y'));
  assert.ok(csv.includes('<pre>'));
  const xss = viewerDocument(text('notes.txt', '<script>alert(1)</script>'));
  assert.ok(xss.includes('&lt;script&gt;'));
  assert.equal(xss.includes('<script>alert(1)</script>'), false);
});

test('ipynb artifacts use Viewer parseNotebook and do not start a kernel', () => {
  const html = viewerDocument(text('demo.ipynb', JSON.stringify({
    nbformat: 4, cells: [{ cell_type: 'markdown', source: ['# Title'] }, { cell_type: 'code', source: 'print(1)' }],
  })));
  assert.ok(html.includes(HTML_PREVIEW_CSP));
  assert.ok(html.includes('markdown'));
  assert.ok(html.includes('# Title'));
  assert.ok(html.includes('print(1)'));
  assert.equal(html.includes('jupyter'), false);
});

test('Desktop-only Viewer kinds and empty files are refused', () => {
  assert.throws(() => viewerDocument(text('water.pdb', 'ATOM')), /Mol\*/);
  assert.throws(() => viewerDocument(text('mol.smi', 'CCO')), /RDKit/);
  assert.throws(() => viewerDocument({ name: 'empty.txt', digest, bytes: new Uint8Array() }), /10 MiB/);
});

test('PDF uses the injected Scientific Viewer PDF.js document', () => {
  assert.throws(() => viewerDocument({ name: 'paper.pdf', digest, bytes: new Uint8Array([1]) }), /PDF.js/);
  const html = viewerDocument({ name: 'paper.pdf', digest, bytes: new Uint8Array([1]) }, false, () => '<pdf/>');
  assert.equal(html, '<pdf/>');
});
