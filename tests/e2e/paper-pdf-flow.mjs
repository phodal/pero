import { chatState, askPaperChat, fillPaperChat, closePaperChat, showPaperReport, exitPaperQuestionMode } from './paper-chat-controls.mjs';
import { exercisePdfSearch } from './paper-search-flow.mjs';
import { expect } from '@playwright/test';
import { resolve } from 'node:path';
import { readFile } from 'node:fs/promises';
export async function saveLibraryCopies(frame, title, { tex = false, timeout = 20000 } = {}) {
  const progress = frame.getByRole('region', { name: 'Download', exact: true });
  if (await progress.isVisible()) await progress.getByRole('button', { name: 'Close', exact: true }).click();
  if (!await frame.locator('.pa-library-list').isVisible()) await backToLibrary(frame);
  const row = frame.locator('.pa-library-list > li').filter({ has: frame.getByText(title, { exact: true }) });
  await row.locator('.pero-list-open').click();
  await frame.getByRole('region', { name: 'Paper details', exact: true }).getByRole('button', { name: 'More actions', exact: true }).click();
  await frame.getByRole('menuitem', { name: tex ? 'Download TeX' : 'Download PDF', exact: true }).click();
  await expect(progress.getByText(title, { exact: true })).toBeVisible();
  await expect(progress.getByRole('status').filter({ hasText: /^Downloaded$/ })).toBeVisible({ timeout });
  await expect(frame.getByRole('dialog', { name: 'Save copies', exact: true })).toHaveCount(0);
  return progress;
}

// Electron may expose an empty clipboard as one item with no advertised types.
// It carries no bytes to preserve and cannot construct a new ClipboardItem.
export async function savePaperClipboard({ clipboard, ClipboardItem }) {
  globalThis.paperClipboard = await Promise.all((await clipboard.read()).filter(item => item.types.length)
    .map(async item => new ClipboardItem(Object.fromEntries(await Promise.all(item.types.map(async type => [type, await item.getType(type)]))))));
}
// mouse.wheel resolves before Chromium delivers scrolling. A positive saved y
// can already come from zoom anchoring, so it is not a wheel completion signal.
export async function scrollPdfAndRead(page, viewport, readView, deltaY) {
  await viewport.hover();
  let before, target;
  await expect.poll(async () => {
    before = await readView();
    target = await viewport.evaluate((element, { state, deltaY }) => {
      const page = element.querySelector(`[data-page-number="${state.page}"]`);
      if (!page) throw Error('Current PDF page has no rendered geometry');
      const top = Math.max(0, Math.min(element.scrollHeight - element.clientHeight, element.scrollTop + deltaY));
      // EmbedPDF's viewport DOM has padding (viewportGap), but its page
      // visibility coordinates use the unpadded content origin. Read the style,
      // rather than assuming a plugin default or widening the position tolerance.
      const paddingTop = parseFloat(element.ownerDocument.defaultView.getComputedStyle(element).paddingTop) || 0;
      const currentPageY = (element.getBoundingClientRect().top + element.clientTop + paddingTop - page.getBoundingClientRect().top) / state.zoom;
      return { top, currentPageY, pageY: currentPageY + (top - element.scrollTop) / state.zoom };
    }, { state: before, deltaY });
    // Zoom dispatch can precede its RAF DOM scroll. Wait for that alignment
    // before using the native position as the wheel baseline.
    return Math.abs(before.position.y - target.currentPageY);
  }).toBeLessThan(0.05);
  await page.mouse.wheel(0, deltaY);
  await expect.poll(() => viewport.evaluate(element => element.scrollTop)).toBeCloseTo(target.top, 1);
  await expect.poll(async () => (await readView()).position.y).toBeCloseTo(target.pageY, 1);
  const saved = await readView();
  expect(saved.page).toBe(before.page);
  expect(saved.zoom).toBe(before.zoom);
  return saved;
}
export async function setPaperAppearance(page, appearance) {
  await page.evaluate(value => {
    const state = JSON.parse(window.peroDiagnostics.snapshot());
    return window.pero.sessionCommand({ method: 'settings.workbench', preferences: { ...state.preferences, appearance: value } });
  }, appearance);
  await expect.poll(async () => page.evaluate(() => JSON.parse(window.peroDiagnostics.snapshot()).preferences.appearance)).toBe(appearance);
}
export async function backToLibrary(frame) {
  await exitPaperQuestionMode(frame);
  const close = frame.getByRole('button', { name: 'Close research records', exact: true });
  if (await close.isVisible()) await close.click();
  const back = frame.locator('.pa-reading-bar').getByRole('button', { name: 'Back to library', exact: true });
  if (await back.isVisible()) await back.click();
  // Source/import journeys may already be in Library, but on its bundle or
  // import sub-screen. Its own Back returns to the actual papers list.
  const library = frame.locator('.pa-library-screen');
  const libraryBack = library.getByRole('button', { name: 'Back to library', exact: true });
  if (await libraryBack.isVisible()) await libraryBack.click();
  await expect.poll(() => library.getByRole('button', { name: 'Refresh', exact: true }).isVisible(), {
    message: 'Paper Library list is visible after real reader/sub-screen navigation',
  }).toBe(true);
}
export async function pdfAction(frame, name) {
  const viewer = frame.getByRole('region', { name: 'PDF reader', exact: true });
  await viewer.focus(); await viewer.press('Shift+F10');
  // The SDK intentionally portals this menu to the App surface, outside the PDF region.
  const actions = frame.getByRole('menu', { name: 'PDF actions', exact: true });
  await actions.getByRole('menuitem', { name, exact: true }).click();
  await expect(actions).toBeHidden();
}
export async function exercisePdf({ frame, page, app, out, fixture, profile }) {
  const post = (path, body) => frame.locator('body').evaluate(async (_element, { path, body }) => {
    const response = await fetch(path, { method: 'POST', headers: { 'Content-Type': 'application/json' }, body: JSON.stringify(body) });
    const value = await response.json(); if (!response.ok) throw new Error(JSON.stringify(value)); return value;
  }, { path, body });
  await backToLibrary(frame);
  const paper = await post('/api/papers/import', { title: fixture.realPdf ? 'Attention Is All You Need · PDF' : 'Synthetic PDF reading', sourceId: '1706.03762v1',
    url: 'https://arxiv.org/abs/1706.03762v1', fullTextUrl: 'https://arxiv.org/html/1706.03762v1', pdfUrl: 'https://reader.example.org/approved.pdf', authors: [], contentKind: 'full-text', content: fixture.text });
  await frame.getByRole('button', { name: 'Refresh', exact: true }).click();
  const acquisitions = async () => {
    try { return (await readFile(resolve(profile, 'desktop/app-data/paper-agent/reader-approved-attempts.jsonl'), 'utf8')).trim().split('\n').filter(Boolean).map(JSON.parse); }
    catch (error) { if (error.code === 'ENOENT') return []; throw error; }
  };
  await frame.locator('.pa-library-list .pero-list-open').filter({ has: frame.getByText(paper.title, { exact: true }) }).dblclick();
  await app.evaluate(({ BrowserWindow }) => BrowserWindow.getAllWindows()[0].setSize(1000, 800));
  const readerWidth = () => frame.locator('body').evaluate(() => innerWidth);
  await expect.poll(readerWidth).toBeLessThan(1050);
  const earlyAsk = await askPaperChat(frame, page, frame.getByRole('button', { name: 'Ask AI', exact: true }));
  expect(earlyAsk.request.attachments[0].selection).toMatchObject({ paperIds: [paper.id], fullText: true });
  const save = frame.getByRole('region', { name: 'Download', exact: true });
  await expect.poll(async () => (await chatState(page)).appChatOpen).toBe(true);
  await expect(save).not.toBeVisible();
  expect(await acquisitions()).toHaveLength(1);
  const question = frame.locator('.pa-workspace');
  await expect(question).toHaveAttribute('data-question', 'true');
  const narrowWidth = await readerWidth(), draft = (await chatState(page)).composer;
  await app.evaluate(({ BrowserWindow }) => BrowserWindow.getAllWindows()[0].setSize(1440, 900));
  await expect.poll(readerWidth).toBeGreaterThanOrEqual(narrowWidth + 280);
  await frame.locator('body').evaluate(() => new Promise(done => requestAnimationFrame(() => requestAnimationFrame(done))));
  expect((await chatState(page)).appChatOpen).toBe(true);
  expect((await chatState(page)).composer).toBe(draft);
  await expect(question).toHaveAttribute('data-question', 'true');
  // The real Host close must restore Paper's actions without an App Escape.
  await closePaperChat(page);
  await expect(question).not.toHaveAttribute('data-question', 'true');
  await expect(frame.getByRole('button', { name: 'Ask AI', exact: true })).toBeVisible();
  const viewer = frame.getByRole('region', { name: 'PDF reader', exact: true }), nav = frame.locator('.pa-reading-main');
  await expect(viewer).toBeVisible({ timeout: 30000 });
  await expect(frame.getByRole('complementary', { name: 'Ask AI', exact: true })).toHaveCount(0);
  await expect(frame.locator('.pa-library-screen')).not.toBeVisible();
  await expect(frame.getByRole('tab')).toHaveCount(0);
  const first = viewer.locator('[data-page-number="1"]');
  await expect(first.locator('img,canvas').first()).toBeVisible({ timeout: 30000 });
  await expect(first).toHaveAttribute('data-selection-ready', 'true', { timeout: 30000 });
  await app.evaluate(({ BrowserWindow }) => BrowserWindow.getAllWindows()[0].setSize(1440, 900));
  const tools = frame.locator('.pa-reader-tools');
  await expect(tools.getByRole('radio', { name: 'Source', exact: true })).toHaveAttribute('title', paper.url);
  const toolBoxes = await Promise.all(['Read', 'PDF', 'Zoom out', 'Zoom in'].map(name => tools.getByRole(['Read', 'PDF'].includes(name) ? 'radio' : 'button', { name, exact: true }).boundingBox()));
  expect(toolBoxes.every(box => box && Math.abs(box.y - toolBoxes[0].y) <= 4)).toBe(true);
  expect(await frame.locator('.pa-reading-bar .pa-reader-title').evaluate(element => parseFloat(getComputedStyle(element).fontSize))).toBeLessThanOrEqual(16);
  await nav.getByRole('button', { name: 'Fit page', exact: true }).click();
  await expect.poll(async () => { const pageBox = await first.boundingBox(), viewport = await viewer.locator('.pa-pdf-viewport').boundingBox(); return pageBox.height <= viewport.height + 1 && pageBox.width <= viewport.width + 1; }).toBe(true);
  await page.screenshot({ path: resolve(out, 'reading-first-1440.png') });
  const reading = () => frame.locator('body').evaluate(async (_element, id) => (await fetch(`/api/pdf?paperId=${id}`)).json(), paper.id);
  const document = (await reading()).document;
  expect(document.pages).toHaveLength(fixture.pages);
  const storedView = () => frame.locator('body').evaluate((_element, key) => JSON.parse(localStorage.getItem(key)), `pero.paper.pdf-view:${document.id}:${document.fileDigest}`);
  // Real pointer selection. Opening/closing Ask must keep the same PDF image and selection.
  const box = await first.boundingBox(), s = fixture.selection;
  await page.mouse.move(box.x + s.x1 * box.width, box.y + s.y * box.height);
  await page.mouse.down(); await page.mouse.move(box.x + s.x2 * box.width, box.y + s.y * box.height, { steps: 20 }); await page.mouse.up();
  await expect(viewer.getByRole('button', { name: 'Highlight', exact: true })).toBeVisible();
  await first.locator('img,canvas').first().evaluate(element => element.dataset.readingIdentity = 'retained');
  // Selection mounts its toolbar above the viewport. Fit page observes that
  // resize asynchronously; capture the new painted and saved fit, not the
  // previous label while the selection toolbar is already visible.
  const sizes = document.pages.map(({ width, height }) => ({ width, height }));
  const fitBounds = pageNumber => viewer.locator('.pa-pdf-viewport').evaluate((element, { pages, pageNumber }) => {
    const style = getComputedStyle(element);
    const contentWidth = element.clientWidth - parseFloat(style.paddingLeft) - parseFloat(style.paddingRight);
    const contentHeight = element.clientHeight - parseFloat(style.paddingTop) - parseFloat(style.paddingBottom);
    const expected = Math.min(contentWidth / Math.max(...pages.map(page => page.width)),
      contentHeight / Math.max(...pages.map(page => page.height)));
    const rendered = element.querySelector(`[data-page-number="${pageNumber}"]`);
    const painted = (rendered?.getBoundingClientRect().width ?? 0) / pages[pageNumber - 1].width;
    return { expected, painted };
  }, { pages: sizes, pageNumber });
  const waitForFit = (pageNumber, checkSelection = false) => expect.poll(async () => {
    const saved = await storedView(), bounds = await fitBounds(pageNumber);
    return saved?.zoomMode === 'fit-page' && saved.page === pageNumber
      && (!checkSelection || !!saved.selection)
      && Math.abs(saved.zoom - bounds.expected) < 0.002 && Math.abs(saved.zoom - bounds.painted) < 0.002;
  }, { message: 'Persisted Fit page and rendered scale agree with the current viewport' }).toBe(true);
  await waitForFit(1, true);
  const selectedView = await storedView();
  await askPaperChat(frame, page, nav.getByRole('button', { name: 'Ask AI', exact: true }));
  await expect(first.locator('img,canvas').first()).toHaveAttribute('data-reading-identity', 'retained');
  await expect(frame.locator('.pa-workspace')).toHaveAttribute('data-question', 'true');
  await expect(frame.locator('.pa-reading-bar')).toBeVisible();
  await expect(nav.getByRole('button', { name: 'Zoom in', exact: true })).toBeVisible();
  await waitForFit(1, true);
  await closePaperChat(page, frame);
  await expect(first.locator('img,canvas').first()).toHaveAttribute('data-reading-identity', 'retained');
  await expect(viewer.getByRole('button', { name: 'Highlight', exact: true })).toBeVisible();
  await waitForFit(1, true);
  const selectedRange = selectedView.selection;
  await expect.poll(async () => (await storedView())?.selection).toEqual(selectedRange);
  await nav.getByRole('button', { name: 'Zoom in', exact: true }).click();
  const retainedZoom = await nav.getByRole('button', { name: 'Fit page', exact: true }).innerText();
  const viewport = viewer.locator('.pa-pdf-viewport');
  const beforeText = await scrollPdfAndRead(page, viewport, storedView, 60);
  await first.locator('img,canvas').first().evaluate(element => element.dataset.readingIdentity = 'retained');
  await frame.locator('.pa-reader-tools').getByRole('radio', { name: 'Read', exact: true }).click();
  await expect(viewer).toHaveCount(0);
  await expect(frame.locator('.pa-pdf-view-slot')).toHaveAttribute('inert', '');
  await expect(frame.locator('[data-reading-identity="retained"]')).toHaveCount(1);
  await expect(nav.getByRole('spinbutton', { name: 'Page', exact: true })).toHaveCount(0);
  await expect.poll(async () => (await storedView()).mode).toBe('text');
  await frame.locator('.pa-reader-tools').getByRole('radio', { name: 'PDF', exact: true }).click();
  await expect(viewer).toBeVisible();
  await expect(first.locator('[data-reading-identity="retained"]')).toHaveCount(1);
  await expect(nav.getByRole('button', { name: 'Fit page', exact: true })).toHaveText(retainedZoom);
  await expect(viewer.getByRole('button', { name: 'Highlight', exact: true })).toBeVisible();
  await expect.poll(async () => (await storedView()).selection).toEqual(selectedRange);
  expect((await storedView()).page).toBe(beforeText.page);
  expect((await storedView()).position.y).toBeCloseTo(beforeText.position.y, 1);
  const discussedResponse = page.waitForResponse(response => new URL(response.url()).pathname === '/api/contexts' && response.request().method() === 'POST');
  const { request, referenceIds } = await askPaperChat(frame, page, viewer.getByRole('button', { name: 'Discuss selection', exact: true }));
  const contextResponse = await discussedResponse;
  expect(contextResponse.status()).toBe(201);
  const posted = contextResponse.request().postDataJSON();
  const discussed = await contextResponse.json();
  expect(posted.content).toContain(fixture.quote);
  expect(posted).toMatchObject({ paperId: document.paperId, documentId: document.id, fileDigest: document.fileDigest, page: 1 });
  expect(posted.rects.length).toBeGreaterThan(0);
  expect(discussed).toMatchObject({ id: expect.stringMatching(/^[a-f0-9]{64}$/), paperId: document.paperId, documentId: document.id, page: 1,
    anchor: { documentId: document.id, fileDigest: document.fileDigest, page: 1, rects: posted.rects, verification: 'pdf-region' } });
  expect(request.attachments).toEqual([{ type: 'app-object', objectId: 'paper-research-request', revision: expect.any(Number),
    selection: { paperIds: [document.paperId], contextId: discussed.id, fullText: true } }]);
  expect(referenceIds).toHaveLength(1);
  await expect(frame.locator('#paper-question')).toHaveCount(0);
  await closePaperChat(page, frame);
  await page.screenshot({ path: resolve(out, 'pdf-selection-context.png') });
  await viewer.getByRole('button', { name: 'Highlight', exact: true }).click();
  await expect.poll(async () => (await reading()).annotations.length).toBe(1);
  expect((await reading()).annotations[0].quote).toContain(fixture.quote);
  expect((await reading()).annotations[0].anchor.id).toBe(discussed.anchor.id);
  await expect(first.locator('[data-kind="highlight"]').first()).toBeVisible();
  await page.screenshot({ path: resolve(out, 'pdf-highlight.png') });
  await viewer.getByRole('button', { name: 'Close annotations', exact: true }).click();

  const targetPage = fixture.realPdf ? 3 : 2;
  await nav.getByRole('spinbutton', { name: 'Page', exact: true }).fill(String(targetPage));
  const target = viewer.locator(`[data-page-number="${targetPage}"]`);
  await expect(target.locator('img,canvas').first()).toBeVisible();
  await pdfAction(frame, 'Capture area');
  await expect(viewer.getByRole('button', { name: 'Cancel capture', exact: true })).toBeVisible();
  const region = await target.boundingBox();
  await page.mouse.move(region.x + region.width * .15, region.y + region.height * .15);
  await page.mouse.down(); await page.mouse.move(region.x + region.width * .7, region.y + region.height * .45, { steps: 20 }); await page.mouse.up();
  await expect.poll(async () => (await reading()).annotations.length).toBe(2);
  const result = await reading(), figure = result.annotations.find(item => item.kind === 'figure');
  expect(figure.anchor).toMatchObject({ documentId: document.id, fileDigest: document.fileDigest, page: targetPage,
    verification: 'pdf-region' });
  expect(figure.anchor.rects).toHaveLength(1);
  for (const [key, expected] of Object.entries({ x: .15, y: .15, width: .55, height: .30 })) {
    expect(figure.anchor.rects[0][key]).toBeCloseTo(expected, 2);
  }
  await expect(viewer.getByRole('button', { name: 'Cancel capture', exact: true })).toBeHidden();
  const note = viewer.locator(`[data-note-id="${figure.id}"]`), image = note.locator('img');
  await expect(image).toBeVisible(); expect(await image.evaluate(element => element.naturalWidth)).toBeGreaterThan(100);
  await page.screenshot({ path: resolve(out, 'pdf-figure.png') });
  await app.evaluate(savePaperClipboard);
  try {
    await note.getByRole('button', { name: 'Copy image', exact: true }).click();
    await expect(viewer.getByRole('status')).toContainText('Image copied');
    expect(await app.evaluate(({ clipboard }) => clipboard.has('image/png'))).toBe(true);
  } finally { await app.evaluate(async ({ clipboard }) => { if (globalThis.paperClipboard.length) await clipboard.write(globalThis.paperClipboard); else clipboard.clear(); delete globalThis.paperClipboard; }); }
  await nav.getByRole('button', { name: 'Fit page', exact: true }).click();
  await waitForFit(targetPage);
  await note.getByRole('button', { name: 'Add to matrix', exact: true }).click();
  await note.getByRole('textbox', { name: 'Comparison field' }).fill('Method');
  await note.locator('.pa-pdf-matrix-field').getByRole('button', { name: 'Add to matrix', exact: true }).click();
  const cell = frame.locator(`[data-matrix-annotation="${figure.id}"]`);
  await expect(cell).toBeVisible(); await expect(cell.locator('img')).toBeVisible();
  await page.screenshot({ path: resolve(out, 'pdf-matrix.png') });
  const returnToReading = viewer.getByRole('button', { name: 'Return to reading position', exact: true });
  await expect(returnToReading).toHaveCount(0);
  await nav.getByRole('spinbutton', { name: 'Page', exact: true }).fill('1');
  await waitForFit(1);
  await cell.getByRole('button', { name: `Page ${targetPage} ↗`, exact: true }).click();
  await expect(nav.getByRole('spinbutton', { name: 'Page', exact: true })).toHaveValue(String(targetPage));
  const revealed = viewer.locator(`[data-annotation-id="${figure.id}"][data-focused="true"]`);
  await expect(revealed).toBeInViewport();
  const resize = async (width, height) => {
    const before = await viewer.boundingBox();
    await app.evaluate(({ BrowserWindow }, [w, h]) => BrowserWindow.getAllWindows()[0].setSize(w, h), [width, height]);
    await expect.poll(async () => Math.abs((await viewer.boundingBox()).height - before.height)).toBeGreaterThan(100);
  };
  const records = frame.getByRole('button', { name: 'Research record', exact: true });
  if (await records.getAttribute('aria-expanded') !== 'true') await records.click();
  await waitForFit(targetPage);
  const fitBeforeResize = (await storedView()).zoom;
  await resize(1000, 660);
  await waitForFit(targetPage);
  const narrowScale = (await storedView()).zoom;
  expect(narrowScale).toBeLessThan(fitBeforeResize);
  await expect(revealed).toBeInViewport();
  await page.screenshot({ path: resolve(out, 'pdf-fit-narrow.png') });
  await resize(1440, 900);
  await expect.poll(async () => (await storedView()).zoom).toBeGreaterThan(narrowScale);
  await waitForFit(targetPage);
  await expect(revealed).toBeInViewport();
  await returnToReading.click();
  await waitForFit(1);
  await expect(viewer).toBeFocused();
  await expect(returnToReading).toHaveCount(0);
  await expect(revealed).toHaveCount(0);

  await nav.getByRole('button', { name: 'Zoom in', exact: true }).click();
  await expect.poll(async () => (await storedView()).zoomMode).toBeUndefined();
  const origin = await scrollPdfAndRead(page, viewport, storedView, 72);
  expect(origin.page).toBe(1);
  expect(origin.position.y).toBeGreaterThan(20);
  await cell.getByRole('button', { name: `Page ${targetPage} ↗`, exact: true }).click();
  await expect(revealed).toBeInViewport();
  await resize(1000, 660);
  await expect.poll(async () => (await fitBounds(targetPage)).painted).toBeCloseTo(origin.zoom, 2);
  await returnToReading.click();
  await expect.poll(async () => (await storedView()).page).toBe(1);
  await expect.poll(async () => (await storedView()).position.y).toBeCloseTo(origin.position.y, 0);
  expect((await storedView()).zoomMode).toBeUndefined();
  expect((await storedView()).zoom).toBeCloseTo(origin.zoom, 2);
  await expect(viewer).toBeFocused();
  await expect(returnToReading).toHaveCount(0);
  await resize(1440, 900);
  await frame.getByRole('button', { name: 'Close research records', exact: true }).click();
  await nav.getByRole('spinbutton', { name: 'Page', exact: true }).fill(String(targetPage));
  await nav.getByRole('button', { name: 'Fit page', exact: true }).click();
  await setPaperAppearance(page, 'dark');
  await app.evaluate(({ BrowserWindow }) => BrowserWindow.getAllWindows()[0].setSize(1000, 800));
  await expect.poll(async () => frame.locator('html').evaluate(element => element.scrollWidth <= element.clientWidth + 1)).toBe(true);
  await nav.getByRole('button', { name: 'Ask AI', exact: true }).click();
  await expect.poll(async () => (await chatState(page)).appChatOpen).toBe(true);
  await expect(frame.locator('.pa-reading-main')).not.toHaveAttribute('inert', '');
  await page.screenshot({ path: resolve(out, 'pdf-dark-narrow.png') });
  await closePaperChat(page, frame);
  await app.evaluate(({ BrowserWindow }) => BrowserWindow.getAllWindows()[0].setSize(1440, 900));
  await setPaperAppearance(page, 'light');

  // Reopening a previously viewed document must initialize the real viewport
  // before a search/citation can navigate it. A numeric plugin default leaves
  // EmbedPDF's initial gate closed despite a seemingly ready toolbar.
  await nav.getByRole('button', { name: 'Zoom in', exact: true }).click();
  const savedZoom = await nav.getByRole('button', { name: 'Fit page', exact: true }).innerText();
  await backToLibrary(frame);
  await frame.locator('.pa-library-list .pero-list-open').filter({ has: frame.getByText(paper.title, { exact: true }) }).dblclick();
  await expect(nav.getByRole('button', { name: 'Fit page', exact: true })).toHaveText(savedZoom);
  await expect(viewer.locator('img,canvas').first()).toBeVisible();
  await expect.poll(() => viewer.locator('.pa-pdf-viewport').evaluate(element => {
    const box = element.getBoundingClientRect();
    return box.width > 0 && box.height > 0 && element.scrollHeight > 0;
  })).toBe(true);
  await page.screenshot({ path: resolve(out, 'pdf-restored-numeric-zoom.png') });
  await backToLibrary(frame);
  const unavailable = await post('/api/papers/import', { title: 'Synthetic unavailable PDF', sourceId: 'unavailable-pdf', url: 'https://example.invalid/source', pdfUrl: 'https://reader.example.org/retry.pdf', authors: [], contentKind: 'abstract', content: 'Synthetic source remains readable.' });
  await frame.getByRole('button', { name: 'Refresh', exact: true }).click();
  await frame.locator('.pa-library-list .pero-list-open').filter({ has: frame.getByText(unavailable.title, { exact: true }) }).dblclick();
  // Opening metadata cannot initiate acquisition; the old implicit-download
  // error is now an explicit Save action, while its abstract stays readable.
  await frame.locator('.pa-reader-tools').getByRole('radio', { name: 'PDF', exact: true }).click();
  const unavailableSave = frame.getByRole('region', { name: 'Download', exact: true });
  const attempts = async () => {
    try { return (await readFile(resolve(profile, 'desktop/app-data/paper-agent/reader-retry-attempts.jsonl'), 'utf8')).trim().split('\n').map(JSON.parse); }
    catch (error) { if (error.code === 'ENOENT') return []; throw error; }
  };
  const savedLibrary = () => frame.locator('body').evaluate(async () => (await (await fetch('/api/library')).json()));
  await expect(unavailableSave.getByRole('button', { name: 'Retry', exact: true })).toBeVisible({ timeout: 15000 });
  const retry = unavailableSave.getByRole('button', { name: 'Retry', exact: true });
  await expect(retry).toBeEnabled();
  await expect.poll(async () => (await attempts()).length).toBe(1);
  await page.screenshot({ path: resolve(out, 'pdf-download-failure.png') });
  await retry.click();
  await expect(unavailableSave.getByRole('status').filter({ hasText: /^Downloaded$/ })).toBeVisible({ timeout: 30000 });
  const retryBundle = (await savedLibrary()).bundles.find(bundle => bundle.seedUrl === unavailable.pdfUrl);
  const recovered = await post('/api/research/pdf', { operation: 'status', bundleId: retryBundle.id, resourceId: retryBundle.pdfDownloadIds[0] });
  expect(recovered.status).toBe('completed'); expect(recovered.localAvailable).toBe(true);
  expect(recovered.receipt.textPages).toBeGreaterThan(0);
  expect(recovered.receipt.requestUrl).toBe(unavailable.pdfUrl);
  expect(await attempts()).toEqual([{ url: unavailable.pdfUrl }, { url: unavailable.pdfUrl }]);
  // The one-click action has attached these bytes to the original metadata paper.
  await unavailableSave.getByRole('button', { name: 'Close', exact: true }).click();
  expect((await frame.locator('body').evaluate(async (_element, id) => (await (await fetch(`/api/pdf?paperId=${id}`)).json()).document, unavailable.id)).paperId).toBe(unavailable.id);
  await frame.getByRole('radio', { name: 'Read', exact: true }).click();
  await expect(frame.locator('.pa-source-text')).toContainText('Synthetic source remains readable.');
  await expect(frame.locator('.pa-pdf-reading [role="alert"]')).toHaveCount(0);
  await backToLibrary(frame);
  await exercisePdfSearch({ frame, page, out, realPdf: fixture.realPdf, paperTitle: paper.title });
  await viewer.locator('img,canvas').first().evaluate(element => element.dataset.citationIdentity = 'retained');
  await nav.getByRole('button', { name: 'Ask AI', exact: true }).click();
  await fillPaperChat(page, fixture.realPdf ? 'attention mechanism' : 'Second page');
  await page.keyboard.press('Enter');
  await expect.poll(async () => frame.locator('body').evaluate(async () => (await (await fetch('/api/library')).json()).reports.some(report => report.title === 'PDF answer fixture')), { timeout: 30000 }).toBe(true);
  const saved = await frame.locator('body').evaluate(async () => (await (await fetch('/api/library')).json()).reports.find(report => report.title === 'PDF answer fixture'));
  expect(await acquisitions()).toHaveLength(1);
  const turn = await showPaperReport(frame, page, saved.intentId);
  await expect(turn.getByRole('heading', { name: 'PDF answer fixture', exact: true })).toBeVisible({ timeout: 30000 });
  await expect(turn.locator('.pa-citations button').first()).toContainText(/Page [0-9]+/);
  await turn.locator('.pa-report .pa-scientific').getByRole('button', { name: 'Citation evidence 1', exact: true }).click();
  await expect(viewer.locator('[data-citation-region="true"]').first()).toBeVisible();
  await expect(viewer.locator('[data-citation-identity="retained"]')).toHaveCount(1);
  await page.screenshot({ path: resolve(out, 'pdf-answer-citation.png') });
  await frame.getByRole('button', { name: 'Close research records', exact: true }).click();
  // Leave an actual selection for the existing full Desktop restart journey.
  await nav.getByRole('button', { name: 'Fit page', exact: true }).click();
  const reopenPageInput = nav.getByRole('spinbutton', { name: 'Page', exact: true });
  // Filling the already-displayed page does not dispatch a navigation event.
  // Jump away and back so this starts at the page top, not the cited offset.
  await reopenPageInput.fill('2');
  await waitForFit(2);
  await reopenPageInput.fill('1');
  await waitForFit(1);
  await expect(first).toHaveAttribute('data-selection-ready', 'true');
  // The citation toolbar and records drawer can change page geometry even
  // when the PDF text layer is already ready. Hit test the real drag points.
  let reopenBox;
  await expect.poll(async () => {
    reopenBox = await first.boundingBox();
    const box = await viewport.boundingBox();
    if (!reopenBox || !box) return false;
    const y = reopenBox.y + s.y * reopenBox.height;
    return y > box.y && y < box.y + box.height
      && reopenBox.x + s.x1 * reopenBox.width > box.x
      && reopenBox.x + s.x2 * reopenBox.width < box.x + box.width;
  }).toBe(true);
  await page.mouse.move(reopenBox.x + s.x1 * reopenBox.width, reopenBox.y + s.y * reopenBox.height);
  await page.mouse.down(); await page.mouse.move(reopenBox.x + s.x2 * reopenBox.width, reopenBox.y + s.y * reopenBox.height, { steps: 20 }); await page.mouse.up();
  await expect(viewer.getByRole('button', { name: 'Highlight', exact: true })).toBeVisible();
  await expect.poll(async () => (await storedView()).selection).not.toBeNull();
  // Selection remounts the toolbar and Fit page reacts asynchronously. Persist
  // the settled fit, page, and selection that Desktop restart must restore.
  await waitForFit(1, true);
  return { paper, figure, fileDigest: result.document.fileDigest, targetPage, readerState: await storedView() };
}

export async function reopenPdf({ frame, saved, page }) {
  await frame.locator('.pa-library-list .pero-list-open').filter({ has: frame.getByText(saved.paper.title, { exact: true }) }).dblclick();
  const viewer = frame.getByRole('region', { name: 'PDF reader', exact: true });
  try {
    await expect(viewer.getByRole('button', { name: 'Highlight', exact: true })).toBeVisible();
  } catch (error) {
    // Distinguish persistence loss from a restored selection whose toolbar missed
    // its notification. Capture before any retry or navigation changes the state.
    const detail = await viewer.evaluate((element, key) => ({
      persisted: localStorage.getItem(key),
      selectionToolbar: element.querySelector('.pa-pdf-selection')?.outerHTML ?? null,
      selectionReady: [...element.querySelectorAll('[data-selection-ready]')].map(node => ({ page: node.getAttribute('data-page-number'), ready: node.getAttribute('data-selection-ready') })),
      html: element.outerHTML,
    }), `pero.paper.pdf-view:${saved.readerState.documentId}:${saved.fileDigest}`);
    console.error('PDF restart selection failure', JSON.stringify({ expected: saved.readerState, ...detail }));
    throw error;
  }
  await expect(frame.locator('.pa-reader-tools').getByRole('spinbutton', { name: 'Page', exact: true })).toHaveValue(String(saved.readerState.page));
  const viewKey = `pero.paper.pdf-view:${saved.readerState.documentId}:${saved.fileDigest}`;
  const opened = await frame.locator('body').evaluate(async (_element, id) => (await fetch(`/api/pdf?paperId=${id}`)).json(), saved.paper.id);
  const sizes = opened.document.pages.map(({ width, height }) => ({ width, height }));
  // Fit page boots at the plugin default, then refits the restored viewport.
  // The saved percentage is the pre-restart fit; restore must keep Fit page
  // intent, page, and selection, then match the current painted scale.
  await expect.poll(async () => {
    const restored = await frame.locator('body').evaluate((_element, key) => JSON.parse(localStorage.getItem(key)), viewKey);
    const label = await frame.locator('.pa-reader-tools').getByRole('button', { name: 'Fit page', exact: true }).innerText();
    const bounds = await viewer.locator('.pa-pdf-viewport').evaluate((element, { pages, pageNumber }) => {
      const style = getComputedStyle(element);
      const contentWidth = element.clientWidth - parseFloat(style.paddingLeft) - parseFloat(style.paddingRight);
      const contentHeight = element.clientHeight - parseFloat(style.paddingTop) - parseFloat(style.paddingBottom);
      const expected = Math.min(contentWidth / Math.max(...pages.map(page => page.width)),
        contentHeight / Math.max(...pages.map(page => page.height)));
      const rendered = element.querySelector(`[data-page-number="${pageNumber}"]`);
      const painted = (rendered?.getBoundingClientRect().width ?? 0) / pages[pageNumber - 1].width;
      return { expected, painted };
    }, { pages: sizes, pageNumber: saved.readerState.page });
    return restored?.zoomMode === 'fit-page' && restored.page === saved.readerState.page
      && JSON.stringify(restored.selection) === JSON.stringify(saved.readerState.selection)
      && Math.abs(restored.zoom - bounds.expected) < 0.002 && Math.abs(restored.zoom - bounds.painted) < 0.002
      && label === `${Math.round(bounds.painted * 100)}%`;
  }).toBe(true);
  expect(saved.readerState.zoomMode).toBe('fit-page');
  const restored = await frame.locator('body').evaluate((_element, key) => JSON.parse(localStorage.getItem(key)), viewKey);
  expect(restored.zoomMode).toBe('fit-page');
  expect(restored.page).toBe(saved.readerState.page);
  expect(restored.selection).toEqual(saved.readerState.selection);
  await askPaperChat(frame, page, frame.getByRole('button', { name: 'Ask AI', exact: true }));
  await closePaperChat(page, frame);
  await frame.locator('.pa-reading-bar').getByRole('button', { name: 'Research record', exact: true }).click();
  const matrix = frame.locator('.pa-output-matrix').getByRole('button', { name: 'Evidence matrix', exact: true });
  if (await matrix.getAttribute('aria-expanded') !== 'true') await matrix.click();
  await expect(matrix).toHaveAttribute('aria-expanded', 'true');
  const cell = frame.locator(`[data-matrix-annotation="${saved.figure.id}"]`);
  await expect(cell).toBeVisible();
  await cell.getByRole('button', { name: `Page ${saved.targetPage} ↗`, exact: true }).click();
  await expect(frame.locator('.pa-reader-tools').getByRole('spinbutton', { name: 'Page', exact: true })).toHaveValue(String(saved.targetPage));
  await expect(frame.locator(`[data-annotation-id="${saved.figure.id}"]`)).toBeVisible();
  const reading = await frame.locator('body').evaluate(async (_element, id) => (await fetch(`/api/pdf?paperId=${id}`)).json(), saved.paper.id);
  expect(reading.document.fileDigest).toBe(saved.fileDigest); expect(reading.annotations).toHaveLength(2);
}
