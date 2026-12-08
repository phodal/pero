import assert from 'node:assert/strict';
import test from 'node:test';
import { resolve } from 'node:path';
import { createUiRuntime } from '../../../packages/app-sdk/test/ui-test-runtime.mjs';

async function fixture(t) {
  const resolveDir = resolve(import.meta.dirname, '../ui-src');
  const env = await createUiRuntime(t, { resolveDir, contents: `
    export { PaperInspector } from './paper-inspector';
    export { messages } from './i18n';
    export { AppApiProvider, appSurface } from '@pero/app-sdk';
  ` });
  const translate = key => env.ui.messages[key]?.en ?? key;
  const mount = (paper, api, extra = {}) => env.render(env.React.createElement(env.ui.AppApiProvider, {
    appName: 'paper-agent', locale: 'en', allowedApiPaths: ['/api'], surface: env.ui.appSurface, allowedEvents: [],
    subscribeFn: () => () => {}, navigateFn() {}, notifyFn() {},
  }, env.React.createElement(env.ui.PaperInspector, {
    api, paper, shelf: { [paper.id]: 'reading' }, library: { intents: [], studies: [], discoveries: [], favorites: [] },
    locked: false, t: translate,
    onStatus() {}, onRead() {}, onRecords() {}, onDiscover() {}, onDownload() {},
    ...extra,
  })));
  return { ...env, t: translate, mount };
}

const paper = {
  id: 'p1', title: 'Language Models Need Sleep: Learning to Self-Modify and Consolidate Memories',
  source: 'alphaxiv', sourceId: 'a1', authors: ['Behrouz, Ali', 'Hashemi, Farnoosh', 'Other'], url: 'https://example.test/paper',
  contentKind: 'full-text', fetchedAt: '2026-11-04T00:00:00Z', contentDigest: 'digest', content: 'This paper proposes a sleep-inspired framework for self-modification.',
  arxivUrl: 'https://arxiv.org/abs/1', pdfUrl: 'https://example.test/a.pdf', hasSavedText: true,
};

test('Paper inspector shows overview hierarchy and honest brief unavailable state', async t => {
  const f = await fixture(t);
  const asks = [];
  await f.mount(paper, {
    get: async path => {
      if (path.startsWith('/api/papers/')) return paper;
      if (path.startsWith('/api/pdf')) return { document: null, annotations: [] };
      throw new Error(`unexpected ${path}`);
    },
    post() {},
  }, { onAsk: (selected, message) => asks.push({ id: selected.id, message }) });
  const root = document.querySelector('.pa-paper-inspector');
  assert.ok(root);
  assert.match(root.textContent, /Paper details/i);
  assert.match(root.textContent, /Language Models Need Sleep/);
  assert.match(root.textContent, /Open Reader|Continue reading/);
  assert.match(root.textContent, /Overview/);
  assert.match(root.textContent, /Notes/);
  assert.match(root.textContent, /Related/);
  assert.match(root.textContent, /Workspace/);
  assert.match(root.textContent, /Ask Paper/);
  const overviewPanelId = document.querySelector('.pero-ui-tabs-trigger[aria-controls*="overview"]')?.getAttribute('aria-controls');
  const workspacePanelId = document.querySelector('.pero-ui-tabs-trigger[aria-controls*="workspace"]')?.getAttribute('aria-controls');
  assert.ok(overviewPanelId);
  assert.ok(workspacePanelId);
  assert.equal(document.querySelector('.pa-inspector-brief')?.closest(`#${overviewPanelId}`) != null, false);
  assert.equal(document.querySelector('.pa-inspector-brief')?.closest(`#${workspacePanelId}`) != null, true);
  assert.match(document.querySelector('.pa-inspector-brief')?.textContent ?? '', /AI Research Brief/);
  assert.match(document.querySelector('.pa-inspector-brief')?.textContent ?? '', /Unavailable/);
  assert.equal(document.querySelectorAll('dl.pa-paper-inspector').length, 0);
  const ask = document.querySelector('.pa-inspector-ask-form input');
  assert.ok(ask);
  await f.React.act(async () => {
    Object.getOwnPropertyDescriptor(f.dom.window.HTMLInputElement.prototype, 'value').set.call(ask, 'What is the method?');
    ask.dispatchEvent(new f.dom.window.Event('input', { bubbles: true }));
  });
  await f.React.act(async () => document.querySelector('.pa-inspector-ask-form').dispatchEvent(new f.dom.window.Event('submit', { bubbles: true, cancelable: true })));
  assert.deepEqual(asks, [{ id: 'p1', message: 'What is the method?' }]);
});

test('Paper inspector renders abstract Markdown and clamps a long preview', async t => {
  const f = await fixture(t);
  const body = [
    '## Core judgment',
    '',
    'Pero finished the first stage of the research platform.',
    '',
    '- latest release: v0.1.3',
    '- open issues: 10',
    '',
    '| Change | Status |',
    '| --- | --- |',
    '| Reader | shipped |',
    '',
    'Later section that stays in the document when expanded.',
  ].join('\n');
  const markdown = { ...paper, title: 'Weekly brief', content: `# Weekly brief\n\n${body}${' Extra detail.'.repeat(40)}` };
  await f.mount(markdown, {
    get: async path => {
      if (path.startsWith('/api/papers/')) return markdown;
      if (path.startsWith('/api/pdf')) return { document: null, annotations: [] };
      throw new Error(`unexpected ${path}`);
    },
    post() {},
  });
  const preview = document.querySelector('.pa-inspector-abstract-body');
  assert.ok(preview?.classList.contains('is-clamped'));
  assert.equal(preview.querySelector('h1'), null);
  assert.equal(preview.querySelector('h2')?.textContent, 'Core judgment');
  assert.match(preview.querySelector('li')?.textContent ?? '', /v0\.1\.3/);
  assert.equal(preview.querySelector('td')?.textContent, 'Reader');
  assert.doesNotMatch(preview.textContent, /# Weekly brief/);
  assert.doesNotMatch(preview.textContent, /## Core/);
  await f.click([...document.querySelectorAll('button')].find(node => node.textContent === 'Expand'));
  assert.equal(document.querySelector('.pa-inspector-abstract-body')?.classList.contains('is-clamped'), false);
  assert.match(document.querySelector('.pa-inspector-abstract-body')?.textContent ?? '', /Later section/);
});

test('Paper inspector notes tab reports missing PDF honestly', async t => {
  const f = await fixture(t);
  await f.mount(paper, {
    get: async path => {
      if (path.startsWith('/api/papers/')) return paper;
      if (path.startsWith('/api/pdf')) return { document: null, annotations: [] };
      throw new Error(`unexpected ${path}`);
    },
    post() {},
  });
  await f.click([...document.querySelectorAll('button')].find(node => node.textContent === 'Notes'));
  assert.match(document.querySelector('.pa-inspector-notes').textContent, /saved PDF/i);
  // Ask stays on Overview. The research brief and workspace status share the Workspace tab.
  const overviewPanelId = document.querySelector('.pero-ui-tabs-trigger[aria-controls*="overview"]')?.getAttribute('aria-controls');
  const workspacePanelId = document.querySelector('.pero-ui-tabs-trigger[aria-controls*="workspace"]')?.getAttribute('aria-controls');
  assert.ok(overviewPanelId);
  assert.ok(workspacePanelId);
  assert.equal(document.querySelector('.pa-inspector-ask')?.closest(`#${overviewPanelId}`) != null, true);
  assert.equal(document.querySelector('.pa-inspector-brief')?.closest(`#${workspacePanelId}`) != null, true);
  assert.equal(document.querySelector('[id^="paper-context-"]')?.closest(`#${workspacePanelId}`) != null, true);
});

test('Paper inspector workspace tab shows reading status and linked project', async t => {
  const f = await fixture(t);
  await f.mount(paper, {
    get: async path => {
      if (path.startsWith('/api/papers/')) return paper;
      if (path.startsWith('/api/pdf')) return { document: null, annotations: [] };
      throw new Error(`unexpected ${path}`);
    },
    post() {},
  });
  const workspaceButton = [...document.querySelectorAll('button')].find(node => node.textContent === 'Workspace');
  // Radix selects a tab on mousedown, not click.
  await f.React.act(async () => workspaceButton?.dispatchEvent(new f.dom.window.MouseEvent('mousedown', { bubbles: true, button: 0 })));
  assert.equal(workspaceButton?.getAttribute('data-state'), 'active');
  const panel = document.querySelector('.pa-inspector-workspace');
  assert.match(panel?.textContent ?? '', /AI Research Brief/);
  assert.match(panel?.textContent ?? '', /Reading status|Linked project/i);
  assert.equal(Boolean(panel?.closest('[hidden]')), false);
});
