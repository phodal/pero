import { installPaperFetchObserver } from './paper-fetch-observer.mjs';
import { selectPaperOption } from './paper-research-ui-controls.mjs';
import { exerciseImageOnly, reopenImageOnly, isImageOnlyStudyRejectionConsole } from './paper-image-only-flow.mjs';
import { paperBackendFixture } from './paper-backend-fixture.mjs';
import { chatState, fillPaperChat, closePaperChat, showPaperReport } from './paper-chat-controls.mjs';
import { clickAppShortcut } from './sidebar-controls.mjs';
import { exerciseLocalSearch, exerciseTextSearchLocations } from './paper-search-flow.mjs';
import { exerciseTextImportNavigation } from './paper-import-flow.mjs';
// Real Electron -> Rust Host -> Python App; Agent output is a labelled ACP fixture.
import { expect } from '@playwright/test';
import { electron } from './electron.mjs';
import { mkdtemp, mkdir, readFile, realpath, rm, writeFile } from 'node:fs/promises';
import { dirname, resolve } from 'node:path';
import { tmpdir } from 'node:os';
import { createHash } from 'node:crypto';
import { execFileSync } from 'node:child_process';
import { exercisePdf, reopenPdf, backToLibrary, setPaperAppearance as setAppearance } from './paper-pdf-flow.mjs';

const root = resolve(import.meta.dirname, '../..');
const out = resolve(root, process.env.PERO_PAPER_TEST_OUTPUT || 'test-results/paper-agent');
await mkdir(out, { recursive: true });
await Promise.all(['failure.png', 'failure-chat.json', 'fixture-errors.jsonl'].map(file => rm(resolve(out, file), { force: true })));
const profile = await realpath(await mkdtemp(resolve(tmpdir(), 'pero-paper-e2e-')));
const pdfPath = resolve(profile, 'source.pdf');
const pdfFixture = JSON.parse(execFileSync(process.env.PERO_APP_PYTHON || 'python3', ['-c', `
import runpy,sys,json
from pathlib import Path
from contextlib import closing
import pypdfium2 as pdfium
fixture=runpy.run_path(sys.argv[1])
real=bool(sys.argv[3])
data=Path(sys.argv[3]).read_bytes() if real else fixture['pdf_fixture']()
Path(sys.argv[2]).write_bytes(data)
Path(sys.argv[2]).with_name('image-only.pdf').write_bytes(fixture['image_pdf_fixture']())
with closing(pdfium.PdfDocument(data)) as pdf, closing(pdf[0]) as page, closing(page.get_textpage()) as text:
 quote='Attention Is All You Need' if real else 'Exact original evidence.'
 with closing(text.search(quote)) as search:
  start,count=search.get_next()
 a=text.get_charbox(start); b=text.get_charbox(start+count-1)
 width,height=page.get_size()
 print(json.dumps(dict(realPdf=real,pages=len(pdf),quote=quote,text=text.get_text_range(),selection=dict(x1=(a[0]+1)/width,x2=(b[2]-1)/width,y=(height-(a[1]+a[3])/2)/height))))
`, resolve(root, 'apps/paper-agent/test/test_pdf.py'), pdfPath, process.env.PERO_PAPER_PDF_FILE || ''], { encoding: 'utf8' }));
const capture = resolve(profile, 'fixture-turns.jsonl');
const agents = resolve(profile, 'agents.json');
await writeFile(agents, JSON.stringify([
  ...['pero', 'codex', 'claude', 'copilot', 'grok', 'qoder', 'opencode'].map(id => ({ id, name: id, command: resolve(profile, `unavailable-${id}`) })),
  { id: 'paper-fixture', name: 'Synthetic Paper fixture', command: process.execPath,
  args: [resolve(root, 'tests/fixtures/paper-agent.mjs'), `--capture=${capture}`] }]));
await writeFile(resolve(profile, 'settings.json'), JSON.stringify({ chat_agent: 'paper-fixture',
  ...(process.env.PERO_APP_PYTHON ? { app_python: { apps: { 'paper-agent': dirname(dirname(process.env.PERO_APP_PYTHON)) } } } : {}),
}));
const env = { ...process.env, PERO_DESKTOP_DATA_DIR: resolve(profile, 'desktop'), PERO_LOCALE: 'en',
  PERO_SETTINGS_PATH: resolve(profile, 'settings.json'), PERO_HISTORY_PATH: resolve(profile, 'sessions.jsonl'), PERO_AGENTS_FILE: agents };
delete env.ELECTRON_RUN_AS_NODE;
delete env.PERO_APPS_ROOT;
const launch = () => electron.launch({ args: [...(process.platform === 'darwin' ? ['--use-mock-keychain'] : []), resolve(root, 'clients/electron')], cwd: root, env });
let app;
const errors = [];
const checks = [];
const payloads = {};
const expectedConsole = [];
const agentTrace = [];
const fixtureTurns = async () => { try { return (await readFile(capture, 'utf8')).trim().split('\n').filter(Boolean).map(JSON.parse); } catch { return []; } };
const observe = page => {
  page.on('pageerror', error => errors.push(error.message));
  page.on('console', message => {
    if (message.type() !== 'error') return;
    const url = message.location().url;
    if (isImageOnlyStudyRejectionConsole(url, message.text())) expectedConsole.push({ kind: 'image-only-study-rejection', url, text: message.text() });
    else if ((/\b(?:400|403|503)\b/.test(message.text()) && /\/(?:api\/(?:reports|discover|pdf|library\/search)|host\/agent)$/.test(url)) ||
        (/\b502\b/.test(message.text()) && /\/api\/paper-thumbnails\/2603\.28053\.png$/.test(url))) expectedConsole.push({ url, text: message.text() });
    else errors.push({ url, text: message.text() });
  });
  page.on('response', response => {
    if (response.url().endsWith('/host/agent')) void response.json().then(value => { agentTrace.push({ operation: response.request().postDataJSON()?.operation, status: value.status, cursor: value.cursor, textLength: value.text?.length }); }).catch(() => {});
    const asset = /^pero-app:\/\/paper-agent\/dist\/index\.(js|css)$/.exec(response.url())?.[1];
    if (asset) void response.body().then(body => { payloads[asset] = createHash('sha256').update(body).digest('hex'); }).catch(error => errors.push(error.message));
  });
};

async function openPaper(page, name = 'paper-agent') {
  await page.waitForFunction(() => window.peroDiagnostics && !document.getElementById('loading'), undefined, { timeout: 60000 });
  await page.evaluate(path => window.pero.sessionCommand({ action: 'workspace', path }), profile);
  await expect.poll(async () => page.evaluate(() => JSON.parse(window.peroDiagnostics.snapshot()).workspace)).toBe(profile);
  await expect.poll(async () => page.evaluate(() => JSON.parse(window.peroDiagnostics.snapshot()).apps?.some(item => item.name === 'paper-agent') ?? false)).toBe(true);
  await page.waitForFunction(() => {
    const canvas = document.querySelector('canvas');
    return canvas?.width === Math.round(innerWidth * devicePixelRatio) && canvas.height === Math.round(innerHeight * devicePixelRatio);
  });
  await clickAppShortcut(page, name);
  await expect.poll(async () => page.evaluate(() => JSON.parse(window.peroDiagnostics.snapshot()).activeApp?.name)).toBe(name);
  const frame = page.frameLocator(`iframe[title="${name}"]`);
  await expect(frame.locator('body')).toBeAttached({ timeout: 20000 });
  if (name === 'paper-agent') await expect(frame.getByRole('button', { name: 'Add papers', exact: true }).first()).toBeVisible({ timeout: 20000 });
  return frame;
}
const library = frame => frame.locator('body').evaluate(async () => (await (await fetch('/api/library')).json()));
const savedCount = async frame => (await library(frame)).reports.length;

try {
  app = await launch();
  let page = await app.firstWindow();
  await page.addInitScript(installPaperFetchObserver);
  await expect(page.locator('iframe[title="paper-agent"]')).toHaveCount(0);
  observe(page);
  // Change only the disposable installed package: keep the real Python transport,
  // adapter and store while replacing the external HTTP seam with synthetic data.
  await page.waitForFunction(() => window.peroDiagnostics && JSON.parse(window.peroDiagnostics.snapshot()).apps?.some(item => item.name === 'paper-agent'));
  const installedBackend = resolve(profile, 'desktop/apps/paper-agent/backend');
  await writeFile(resolve(installedBackend, 'discovery_fixture.py'), await readFile(resolve(root, 'tests/fixtures/paper-discovery.py')));
  await writeFile(resolve(installedBackend, 'reader_download_fixture.py'), await readFile(resolve(root, 'tests/fixtures/paper-reader-download.py')));
  const serverPath = resolve(installedBackend, 'server.py');
  await writeFile(serverPath, paperBackendFixture(await readFile(serverPath, 'utf8'), pdfPath));
  let frame = await openPaper(page);
  if (process.env.PERO_PAPER_PDF_ONLY !== '1') {
    await expect(frame.getByText('Add a paper to start reading', { exact: true })).toBeVisible();
    expect(await fixtureTurns()).toHaveLength(0);
    await page.screenshot({ path: resolve(out, 'empty.png') });
    // Synthetic content is explicit test input, imported through the real UI.
    const sample = await frame.locator('body').evaluate(async () => (await fetch('/api/example')).json());
    await frame.getByRole('button', { name: 'Add papers', exact: true }).click();
    await expect(frame.getByRole('button', { name: 'Sort', exact: true })).toHaveAttribute('data-value', 'recency');
    expect(await frame.locator('.pero-ui-page-header').evaluate(element => element.getBoundingClientRect().height)).toBeLessThanOrEqual(56);
    await page.screenshot({ path: resolve(out, 'import-search-light.png') });
    await selectPaperOption(frame, 'Literature source', 'OpenAlex', 'openalex');
    await frame.getByLabel('Keywords, paper ID or URL', { exact: true }).fill('attention');
    await frame.getByLabel('Keywords, paper ID or URL', { exact: true }).press('Enter');
    await expect(frame.locator('.pa-search-results>li').first()).toBeVisible();
    const searchResult = frame.locator('.pa-search-results>li').first();
    await expect(searchResult).toContainText('2026-01-01');
    await expect(searchResult).toContainText('2 citations (OpenAlex)');
    await expect(searchResult.getByRole('link', { name: 'Original', exact: true })).toHaveAttribute('href', 'https://doi.org/10.1234/W1');
    // Hold only the external fetch seam; observe actual busy/error/retry controls.
    await frame.locator('body').evaluate(() => {
      window.paperFetch = window.paperNativeFetch;
      window.paperFetchObserver = (path, options) => path === '/api/papers'
        ? new Promise(resolve => { window.finishPaperAdd = () => resolve(new Response(JSON.stringify({ detail: 'Synthetic source unavailable. Retry or open the original.' }), { status: 400, headers: { 'Content-Type': 'application/json' } })); })
        : window.paperFetch(path, options);
    });
    try {
      await searchResult.getByRole('button', { name: 'Add', exact: true }).click();
      await expect(searchResult.getByRole('status')).toHaveText('Reading paper…');
      await expect(searchResult.getByRole('button', { name: 'Reading paper…', exact: true })).toBeDisabled();
      await frame.locator('body').evaluate(() => window.finishPaperAdd());
      await expect(searchResult.getByRole('alert')).toContainText('Synthetic source unavailable');
      await expect(searchResult.getByRole('link', { name: 'Original', exact: true })).toBeVisible();
      await searchResult.getByRole('button', { name: 'Retry', exact: true }).click();
      await expect(searchResult.getByRole('status')).toHaveText('Reading paper…');
      await expect(searchResult.getByRole('alert')).toHaveCount(0);
      await frame.locator('body').evaluate(() => window.finishPaperAdd());
      await expect(searchResult.getByRole('button', { name: 'Retry', exact: true })).toBeEnabled();
      await page.screenshot({ path: resolve(out, 'import-inline-error.png') });
    } finally { await frame.locator('body').evaluate(() => { delete window.paperFetchObserver; delete window.paperFetch; delete window.finishPaperAdd; }); }

    await selectPaperOption(frame, 'Sort', 'Most cited', 'popular');
    const searchReply = page.waitForResponse(response => response.url().endsWith('/api/search') && response.request().method() === 'POST');
    await frame.getByRole('button', { name: 'Search papers', exact: true }).click();
    expect((await searchReply).request().postDataJSON().priority).toBe('popular');
    await expect(frame.getByText('Sort returned results by OpenAlex citations; results without citation data follow.', { exact: true })).toBeVisible();
    await page.screenshot({ path: resolve(out, 'search-results-light.png') });
    await selectPaperOption(frame, 'Literature source', 'Hugging Face', 'huggingface');
    await frame.getByRole('button', { name: 'Search papers', exact: true }).click();
    const hfResult = frame.locator('.pa-search-results>li').filter({ hasText: 'Synthetic AI paper' });
    await expect(hfResult).toBeVisible();
    await expect(hfResult).toContainText('2026-03-30');
    await expect(hfResult).toContainText('17 likes (Hugging Face)');
    await expect(hfResult).toContainText('42 stars (GitHub)');
    await expect(hfResult.getByRole('link', { name: 'Hugging Face', exact: true })).toHaveAttribute('href', 'https://huggingface.co/papers/2603.28052');
    await expect(hfResult.getByRole('link', { name: 'GitHub', exact: true })).toHaveAttribute('href', 'https://github.com/example/research');
    await expect(hfResult.getByRole('link', { name: 'Project', exact: true })).toHaveAttribute('href', 'https://example.org/research');
    await expect.poll(() => hfResult.locator('img').evaluate(image => image.naturalWidth)).toBe(160);
    const missingThumbnail = frame.locator('.pa-search-results>li').filter({ hasText: 'Synthetic missing thumbnail' });
    await expect(missingThumbnail.locator('img')).toBeHidden();
    await expect(missingThumbnail.getByRole('link', { name: 'View image', exact: true })).toBeVisible();
    await page.screenshot({ path: resolve(out, 'search-huggingface-light.png') });
    const searchWindowSize = await app.evaluate(({ BrowserWindow }) => BrowserWindow.getAllWindows()[0].getSize());
    await setAppearance(page, 'dark');
    await app.evaluate(({ BrowserWindow }) => BrowserWindow.getAllWindows()[0].setSize(1000, 800));
    await expect.poll(async () => frame.locator('html').evaluate(element => element.scrollWidth <= element.clientWidth + 1)).toBe(true);
    await page.screenshot({ path: resolve(out, 'search-huggingface-dark-narrow.png') });
    await setAppearance(page, 'light');
    await app.evaluate(({ BrowserWindow }, size) => BrowserWindow.getAllWindows()[0].setSize(...size), searchWindowSize);
    checks.push('search renders source-backed publication, citations, HF likes, project links and same-origin thumbnail; sorting and narrow dark layout work');
    await frame.getByRole('tab', { name: 'Search', exact: true }).focus();
    await frame.getByRole('tab', { name: 'Search', exact: true }).press('ArrowRight');
    await expect(frame.getByRole('tab', { name: 'PDF', exact: true })).toHaveAttribute('aria-selected', 'true');
    await expect(frame.getByRole('button', { name: 'Import PDF', exact: true })).toBeVisible();
    await page.screenshot({ path: resolve(out, 'import-pdf-light.png') });
    await setAppearance(page, 'dark');
    await expect.poll(async () => frame.locator('html').evaluate(element => element.style.colorScheme)).toBe('dark');
    await page.screenshot({ path: resolve(out, 'import-pdf-dark.png') });
    await setAppearance(page, 'light');
    const preferences = await page.evaluate(() => JSON.parse(window.peroDiagnostics.snapshot()).preferences);
    const windowSize = await app.evaluate(({ BrowserWindow }) => BrowserWindow.getAllWindows()[0].getSize());
    await page.evaluate(preferences => window.pero.sessionCommand({ method: 'settings.workbench', preferences: { ...preferences, accent: 'blue', typography: { ui_size: 24, chat_size: null, code_size: null } } }), preferences);
    await app.evaluate(({ Menu, BrowserWindow }) => { Menu.getApplicationMenu().getMenuItemById('locale-zh-CN').click(); BrowserWindow.getAllWindows()[0].setSize(1000, 800); });
    await expect(frame.getByRole('button', { name: '导入 PDF', exact: true })).toBeVisible();
    await expect.poll(async () => frame.getByRole('button', { name: '导入 PDF', exact: true }).evaluate(element => getComputedStyle(element).fontSize)).toBe('24px');
    await expect.poll(async () => frame.locator('html').evaluate(element => element.scrollWidth <= element.clientWidth + 1)).toBe(true);
    await page.screenshot({ path: resolve(out, 'import-pdf-zh-large-narrow.png') });
    await frame.getByRole('tab', { name: '检索', exact: true }).click();
    await frame.locator('.pa-library-screen').evaluate(element => element.scrollTop = 0);
    await page.screenshot({ path: resolve(out, 'import-search-zh-large-narrow.png') });
    await page.evaluate(preferences => window.pero.sessionCommand({ method: 'settings.workbench', preferences }), preferences);
    await expect.poll(async () => frame.getByRole('button', { name: '搜索文献', exact: true }).evaluate(element => getComputedStyle(element).fontSize)).toBe('14px');
    await frame.locator('.pa-library-screen').evaluate(element => element.scrollTop = 0);
    await page.screenshot({ path: resolve(out, 'import-search-zh.png') });
    await app.evaluate(({ Menu, BrowserWindow }, size) => { Menu.getApplicationMenu().getMenuItemById('locale-en').click(); BrowserWindow.getAllWindows()[0].setSize(...size); }, windowSize);
    await expect(frame.getByRole('tab', { name: 'Import text', exact: true })).toBeVisible();
    await frame.getByRole('tab', { name: 'Import text', exact: true }).click();
    const fileChoice = page.waitForEvent('filechooser');
    await frame.getByRole('button', { name: 'Read text file', exact: true }).focus();
    await frame.getByRole('button', { name: 'Read text file', exact: true }).press('Enter');
    const chooser = await fileChoice;
    await chooser.setFiles({ name: 'source.md', mimeType: 'text/markdown', buffer: Buffer.from('First source text') });
    await expect(frame.getByLabel('Source text or abstract', { exact: true })).toHaveValue('First source text');
    await frame.getByLabel('Read text file', { exact: true }).setInputFiles({ name: 'source.md', mimeType: 'text/markdown', buffer: Buffer.from(sample.content) });
    await expect(frame.getByLabel('Source text or abstract', { exact: true })).toHaveValue(sample.content);
    await expect(frame.locator('.pero-ui-file-name').filter({ hasText: 'source.md' })).toBeVisible();
    checks.push('shared import tabs use arrow keys; translated file picker opens from keyboard and reselects the same filename');
    checks.push('public search submits with Enter; shared controls inherit Host theme, accent and 24px UI text in a narrow Chinese window');
    await frame.getByLabel('Paper title', { exact: true }).fill(sample.title);
    await frame.getByLabel('Original URL (HTTPS)', { exact: true }).fill(sample.url);
    await frame.getByLabel('Source text or abstract', { exact: true }).fill(sample.content);
    await frame.getByRole('button', { name: 'Save source snapshot', exact: true }).click();
    await expect(frame.getByRole('heading', { name: sample.title, exact: true })).toBeVisible();
    const paper = await frame.locator('body').evaluate(async () => { const library = await (await fetch('/api/library')).json(); return (await fetch(`/api/papers/${library.papers[0].id}`)).json(); });
    await expect(frame.getByRole('heading', { name: paper.title, exact: true })).toBeVisible();
    await expect(frame.locator('.pa-conversation')).toHaveCount(0);
    await expect(frame.locator('.pa-library-screen')).not.toBeVisible();
    expect(await frame.locator('body').evaluate(() => typeof window.pero)).toBe('undefined');
    expect(await fixtureTurns()).toHaveLength(0);
    await page.screenshot({ path: resolve(out, 'source.png') });
    checks.push('reading opens without Agent, permanent navigation, synthetic UI actions or implicit execution; installed Python backend and immutable source');
    await backToLibrary(frame);
    await exerciseLocalSearch({ frame, page, app, out });
    checks.push('local indexed search, digest, empty/error recovery and source opening from the library');

    await frame.locator('.pa-library-list>li .pero-list-open').first().click();
    await frame.getByRole('region', { name: 'Paper details', exact: true }).getByRole('button', { name: 'Discover', exact: true }).click();
    await expect(frame.getByRole('heading', { name: 'Confirm seed paper', exact: true })).toBeVisible();
    await frame.getByRole('button', { name: 'Use this match', exact: true }).click();
    const discovered = frame.locator('.pa-discovery [data-work-id="W2"]');
    await discovered.getByRole('button', { name: 'Save', exact: true }).click();
    await expect(discovered.getByRole('button', { name: 'Saved', exact: true })).toBeVisible();
    const metadataOnly = frame.locator('.pa-discovery [data-work-id="W4"]');
    await metadataOnly.getByRole('button', { name: 'Save', exact: true }).click();
    await expect(metadataOnly.getByRole('button', { name: 'Compare', exact: true })).toBeDisabled();
    expect((await library(frame)).papers).toHaveLength(1);
    await frame.getByRole('radio', { name: 'Citing papers', exact: true }).click();
    await expect(frame.getByRole('alert')).toContainText('429');
    await frame.getByRole('button', { name: 'Retry', exact: true }).click();
    await expect(frame.getByText('No papers found', { exact: true })).toBeVisible();
    await frame.getByRole('radio', { name: 'References', exact: true }).click();
    await expect(frame.locator('.pa-discovery-results>li')).toHaveCount(12);
    await frame.getByRole('button', { name: 'Next page', exact: true }).click();
    await expect(frame.locator('.pa-discovery-results>li')).toHaveCount(1);
    await frame.getByRole('radio', { name: 'Related papers', exact: true }).click();
    await page.screenshot({ path: resolve(out, 'discovery-browse.png') });
    await discovered.getByRole('button', { name: 'Compare', exact: true }).click();
    await expect(frame.getByRole('table')).toContainText('Abstract');
    await expect(frame.getByRole('table')).toContainText('No PDF');
    await expect(frame.getByRole('button', { name: 'Compare using PDFs', exact: true })).toBeDisabled();
    await page.screenshot({ path: resolve(out, 'comparison-evidence.png') });
    await frame.getByRole('button', { name: 'Compare using saved text', exact: true }).click();
    await expect.poll(async () => (await chatState(page)).composer).toContain('Compare the selected papers');
    await expect.poll(async () => (await chatState(page)).attachments.length).toBe(1);
    await expect(frame.locator('#paper-question')).toHaveCount(0);
    expect(await fixtureTurns()).toHaveLength(0);
    checks.push('comparison opens the shared Host draft with frozen source references and never auto-sends');
    await fillPaperChat(page, 'What does this synthetic source establish?');
    await expect.poll(async () => (await chatState(page)).attachments.length).toBeGreaterThan(0);
    await page.keyboard.press('Enter');
    await expect.poll(() => savedCount(frame), { timeout: 30000 }).toBe(1);
    await expect.poll(async () => { const s = await chatState(page); return s.chats[s.activeChat].state; }).toBe('idle');
    const firstReport = (await library(frame)).reports[0];
    await closePaperChat(page);
    await frame.getByRole('button', { name: 'Research results', exact: true }).click();
    await frame.getByRole('searchbox', { name: 'Search questions, reports, or papers' }).fill(firstReport.title);
    await frame.getByRole('combobox', { name: 'Research status' }).selectOption('reportSaved');
    const results = frame.locator('.pa-results');
    const row = results.locator(`button[data-record-key="turn:${firstReport.intentId}"]`);
    await row.click();
    await expect(row).toHaveAttribute('aria-pressed', 'true');
    const result = results.locator(`[data-turn-id="${firstReport.intentId}"]`);
    await expect(result.getByRole('heading', { name: firstReport.title, exact: true })).toBeVisible();
    await page.screenshot({ path: resolve(out, 'research-results.png') });
    await result.getByRole('button', { name: 'Scope Citation evidence 1', exact: true }).click();
    const evidence = frame.getByRole('complementary', { name: 'Citation evidence', exact: true });
    await expect(evidence.locator('mark')).toBeVisible();
    await evidence.getByRole('button', { name: 'Read source', exact: true }).click();
    const sourceTitle = await frame.locator('.pa-reader-crumb .pa-reader-title').textContent();
    await frame.locator('.pa-reading-bar').getByRole('button', { name: 'Research results', exact: true }).click();
    await expect(frame.getByRole('searchbox', { name: 'Search questions, reports, or papers' })).toHaveValue(firstReport.title);
    await frame.getByRole('button', { name: /^Library/ }).first().click();
    await frame.locator('.pa-library-list .pero-list-open').filter({ hasText: sourceTitle }).dblclick();
    checks.push('unified results find a saved comparison by report title and open the cited source');
    const turn = await showPaperReport(frame, page, firstReport.intentId);
    await expect(turn.locator('.pa-scientific table')).toBeVisible();
    await expect(turn.locator('.pa-scientific math[display="block"]')).toBeVisible();
    await expect(turn.locator('.pa-scientific code .hljs-built_in')).toContainText('print');
    await expect(turn.locator('.pa-matrix td[data-status="missing"]').first()).toContainText('Not provided');
    await frame.getByRole('button', { name: 'Scope Citation evidence 1', exact: true }).click();
    await expect(frame.getByRole('complementary', { name: 'Citation evidence', exact: true }).locator('mark')).toBeVisible();
    await frame.getByRole('complementary', { name: 'Citation evidence', exact: true }).getByRole('button', { name: 'Close', exact: true }).press('Escape');
    await expect(frame.getByRole('button', { name: 'Scope Citation evidence 1', exact: true })).toBeFocused();
    await page.screenshot({ path: resolve(out, 'scientific-matrix.png') });
    checks.push('shared Chat calls declared prepare/submit tools; records render GFM, math, code, exact citations and focus restoration');
    await turn.getByRole('button', { name: 'Continue from here', exact: true }).click();
    await fillPaperChat(page, 'paper-fixture-invalid: reject invented evidence');
    await page.keyboard.press('Enter');
    await expect.poll(async () => { const s = await chatState(page); return s.chats[s.activeChat].state; }).toBe('idle');
    expect(await savedCount(frame)).toBe(1);
    await expect(frame.locator('#paper-question')).toHaveCount(0);
    checks.push('invalid quotation is rejected by Paper through the shared MCP tool; no duplicate report parser or composer');
    await closePaperChat(page, frame);
    await frame.locator('.pa-reading-bar').getByRole('button', { name: 'Research record', exact: true }).click();
    // Opening Chat closed the records drawer; reopen the selected saved answer.
    const exportTurn = await showPaperReport(frame, page, firstReport.intentId);
    await exportTurn.locator('.pa-answer-actions>summary').click();
    for (const [label, filename] of [['Export Markdown','research.md'],['Export JSON','research.json']]) {
      const destination=resolve(out,filename); await rm(destination,{force:true});
      await app.evaluate(({session},path)=>session.defaultSession.once('will-download',(_event,item)=>item.setSavePath(path)),destination);
      await frame.getByRole('button',{name:label,exact:true}).click();
      await expect.poll(async()=>{try{return(await readFile(destination,'utf8')).length;}catch{return 0;}}).toBeGreaterThan(100);
    }
    expect(await readFile(resolve(out,'research.md'),'utf8')).toContain('Acceptance: unverified');
    await page.emulateMedia({media:'print'});
    await expect(exportTurn.locator('.pa-print-appendix')).toBeVisible();
    await page.emulateMedia({media:'screen'});
    checks.push('persisted report exports retain source versions and unverified acceptance');
    await frame.locator('.pa-reading-bar').getByRole('button', { name: 'Ask AI', exact: true }).click();
    await fillPaperChat(page, 'paper-fixture-wait: cancellation acceptance');
    await page.keyboard.press('Enter');
    await expect.poll(async () => { const s = await chatState(page); return s.chats[s.activeChat].state; }).toBe('running');
    const bounds = (await chatState(page)).stopButtonBounds;
    await page.mouse.click(bounds.x + bounds.width / 2, bounds.y + bounds.height / 2);
    await expect.poll(async () => { const s = await chatState(page); return s.chats[s.activeChat].state; }).toBe('idle');
    expect(await savedCount(frame)).toBe(1);
    await closePaperChat(page, frame);
    await frame.locator('.pa-reading-bar').getByRole('button', { name: 'Research record', exact: true }).click();
    checks.push('cancellation uses the shared Host Chat stop control');
    await setAppearance(page,'dark');
    await app.evaluate(({Menu})=>Menu.getApplicationMenu().getMenuItemById('locale-zh-CN').click());
    await expect(frame.getByRole('button',{name:'关闭研究记录',exact:true})).toBeVisible();
    await app.evaluate(({BrowserWindow})=>BrowserWindow.getAllWindows()[0].setSize(1000,800));
    await expect.poll(async()=>frame.locator('html').evaluate(element=>element.scrollWidth<=element.clientWidth+1)).toBe(true);
    await page.screenshot({path:resolve(out,'dark-zh-narrow.png')});
    await app.evaluate(({Menu,BrowserWindow})=>{Menu.getApplicationMenu().getMenuItemById('locale-en').click();BrowserWindow.getAllWindows()[0].setSize(1440,900);});
    await setAppearance(page,'light');
    checks.push('dark theme, Chinese locale and narrow Agent overlay');
  }
  const savedImageOnly = await exerciseImageOnly({frame,page,profile,out});
  const savedPdf = await exercisePdf({frame,page,app,out,fixture:pdfFixture,profile});
  checks.push('resizing keeps an open Host Chat draft and Paper question mode; the real Host close restores reading actions without Escape');
  checks.push('reading-only default at 1440x900, retained viewer/zoom/selection across Ask, selected-text question context');
  checks.push('same-PDF matrix citation returns to the original page and within-page offset after resize, without changing Fit or fixed zoom');
  checks.push('PDF pointer highlight, contextual crop, native image copy, inline manual matrix, source navigation and PDF failure recovery');
  checks.push('full-text retrieval -> Host ACP answer -> exact PDF quotation highlight');
  await backToLibrary(frame);
  await exerciseTextImportNavigation({ frame, page, out });
  checks.push('text import opens the saved original from search preview and preserves navigation during save/refresh');
  const savedTextSearch = await exerciseTextSearchLocations({ frame, page, out });
  const beforeRestart=(await fixtureTurns()).length;
  await app.close();app=await launch();page=await app.firstWindow();
  await page.addInitScript(installPaperFetchObserver);
  await expect(page.locator('iframe[title="paper-agent"]')).toHaveCount(0);
  observe(page);
  // The restart window exists before its Host/renderer are ready. The
  // desktop menu rejects locale changes until that startup handshake.
  await page.waitForFunction(() => window.peroDiagnostics && !document.getElementById('loading'), undefined, { timeout: 60000 });
  await app.evaluate(({Menu,BrowserWindow})=>{Menu.getApplicationMenu().getMenuItemById('locale-en').click();BrowserWindow.getAllWindows()[0].setSize(1440,900);});
  frame=await openPaper(page);
  await exerciseTextSearchLocations({ frame, page, out, saved: savedTextSearch });
  checks.push('local text-search highlights preserve exact Unicode passages and source lines before and after restart');
  await reopenPdf({frame,page,saved:savedPdf});
  const state=await library(frame),pdfIntent=state.reports.find(report=>report.title==='PDF answer fixture').intentId;
  const reopenedTurn = await showPaperReport(frame, page, pdfIntent);
  await expect(reopenedTurn.getByRole('heading',{name:'PDF answer fixture',exact:true})).toBeVisible();
  await reopenedTurn.locator('.pa-scientific').getByRole('button',{name:'Citation evidence 1',exact:true}).click();
  await expect(frame.locator('[data-citation-region="true"]').first()).toBeVisible();
  expect((await fixtureTurns()).length).toBe(beforeRestart);
  checks.push('research records, reports, PDF bytes, annotations, matrices and exact citations survive Desktop restart without Agent replay');
  await page.screenshot({path:resolve(out,'conversation-reopened.png')});
  await reopenImageOnly({frame,page,profile,out,saved:savedImageOnly});
  checks.push('Raster-only PDF saved and rendered after restart; zero PDF text, metadata rejected as full text, PDF copy reused under the original Library entry');
  // Virtual Cell now legitimately has its own Agent grant. Automations uses
  // a different Host capability and cannot call the Agent route.
  const other=await openPaper(page, 'automations');
  const denied=await other.locator('body').evaluate(async()=>{const response=await fetch('/host/agent',{method:'POST',headers:{'Content-Type':'application/json'},body:JSON.stringify({operation:'info'})});return{status:response.status,text:await response.text()};});
  expect(denied.status).toBeGreaterThanOrEqual(400);expect(denied.text).toMatch(/permission|grant|Agent|agent/i);
  checks.push('real Host Agent grant boundary remains enforced');
  await expect.poll(() => Object.keys(payloads).length).toBe(2);
  for (const extension of ['js', 'css']) expect(payloads[extension]).toBe(createHash('sha256').update(await readFile(resolve(root, `apps/paper-agent/dist/index.${extension}`))).digest('hex'));
  expect(expectedConsole.filter(item => item.kind === 'image-only-study-rejection')).toHaveLength(1);
  expect(errors).toEqual([]);
  await writeFile(resolve(out, 'result.json'), JSON.stringify({ fixtureOnly: !pdfFixture.realPdf, realPdf: pdfFixture.realPdf, realModel: false, payloads, checks, errors, expectedConsole }, null, 2));
  console.log(JSON.stringify({ fixtureOnly: !pdfFixture.realPdf, realPdf: pdfFixture.realPdf, realModel: false, payloads, checks, errors, expectedConsole }));
} catch (error) {
  if (app) {
    const page = await app.firstWindow();
    await page.screenshot({ path: resolve(out, 'failure.png') }).catch(() => {});
    await writeFile(resolve(out, 'failure-chat.json'), await page.evaluate(() => window.peroDiagnostics?.snapshot() ?? '{}').catch(() => '{}'));
    await writeFile(resolve(out, 'fixture-errors.jsonl'), await readFile(capture + '.errors.jsonl', 'utf8').catch(() => ''));
    console.error('Paper Agent failure state', { errors, agentTrace: agentTrace.slice(-8), fixtureTurns: await fixtureTurns(), state: await page.evaluate(() => {
      const value = JSON.parse(window.peroDiagnostics?.snapshot() ?? '{}');
      return { navigation: value.navigation, activeApp: value.activeApp, appError: value.appError,
        chats: value.chats?.map(chat => ({ id: chat.id, state: chat.state, agent: chat.agent })) };
    }).catch(() => 'unavailable') });
  }
  throw error;
} finally {
  if (app) await app.close();
  await rm(profile, { recursive: true, force: true });
}
