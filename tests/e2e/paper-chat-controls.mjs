import { expect } from '@playwright/test';
export const chatState = page => page.evaluate(() => JSON.parse(window.peroDiagnostics.snapshot()));
export async function focusPaperChat(page) {
  // The floating composer can be centered, narrow, or a tall draft. GPUI's
  // internal focus can remain true even after a click inside the App iframe.
  const point = await page.waitForFunction(() => {
    const state = JSON.parse(window.peroDiagnostics.snapshot());
    const input = state.composerBounds.input;
    const canvas = document.querySelector('canvas:not([role="textbox"])');
    if (!input || ![input.x, input.y, input.width, input.height].every(Number.isFinite)
        || input.width <= 0 || input.height <= 0 || !canvas) return false;
    const x = input.x + input.width / 2;
    const y = input.y + input.height / 2;
    return document.elementFromPoint(x, y) === canvas ? { x, y } : false;
  });
  const { x, y } = await point.jsonValue();
  await point.dispose();
  await page.mouse.click(x, y);
  await expect.poll(() => page.evaluate(() => {
    const state = JSON.parse(window.peroDiagnostics.snapshot());
    return state.composerFocused && document.hasFocus() && document.activeElement?.hasAttribute('data-gpui-input') === true;
  }), { message: 'Paper Chat composer owns Host keyboard focus, not the App iframe' }).toBe(true);
}
export async function fillPaperChat(page, text) {
  const setup = page.getByRole('region', { name: 'App environment', exact: true });
  if (await setup.isVisible()) await setup.getByRole('button', { name: 'Hide', exact: true }).click();
  const title = await page.frameLocator('iframe[title="paper-agent"]').locator('.pa-reader-crumb .pa-reader-title').textContent();
  const reference = `@${title.slice(0, 300)}`;
  await expect.poll(async () => { const s = await chatState(page); return s.appChatOpen && s.composer.includes(reference); }).toBe(true);
  await page.evaluate(() => new Promise(done => requestAnimationFrame(() => requestAnimationFrame(done))));
  await focusPaperChat(page);
  const current = (await chatState(page)).composer;
  const referenceStart = current.indexOf(reference);
  await page.keyboard.press(process.platform === 'darwin' ? 'Meta+ArrowUp' : 'Control+Home');
  if (referenceStart >= 0) {
    for (let i = 0; i < referenceStart; i++) await page.keyboard.press('Shift+ArrowRight');
  } else await page.keyboard.press(process.platform === 'darwin' ? 'Meta+a' : 'Control+a');
  await page.keyboard.insertText(text + (referenceStart >= 0 ? ' ' : ''));
  await page.keyboard.press('Escape');
  await expect.poll(async () => (await chatState(page)).composer).toContain(text);

}
// Observe the real SDK handoff without replacing postMessage or Host commands.
export function observePaperChatLaunch(options, frameOptions) {
  const { parent, origin } = frameOptions ?? options;
  const state = { request: null, results: {} };
  const receive = event => {
    if (event.origin !== origin) return;
    if (parent) {
      if (![...document.querySelectorAll('iframe')].some(frame => {
        if (frame.contentWindow !== event.source) return false;
        const url = new URL(frame.src);
        return `${url.protocol}//${url.host}` === origin;
      })) return;
      if (event.data?.type === 'pero:app:chat' && typeof event.data.id === 'string') state.request = { id: event.data.id, attachments: event.data.options?.attachments };
    } else if (event.source === window.parent && event.data?.type === 'pero:app:chat-result' && typeof event.data.id === 'string') {
      state.results[event.data.id] = event.data;
    }
  };
  window.addEventListener('message', receive);
  window.paperChatLaunch = { ...state, results: state.results, getRequest: () => state.request,
    dispose: () => window.removeEventListener('message', receive) };
}

export async function askPaperChat(frame, page, button) {
  const parentOrigin = await page.evaluate(() => `${location.protocol}//${location.host}`);
  const appOrigin = await frame.locator('body').evaluate(() => `${location.protocol}//${location.host}`);
  await page.evaluate(observePaperChatLaunch, { parent: true, origin: appOrigin });
  await frame.locator('body').evaluate(observePaperChatLaunch, { parent: false, origin: parentOrigin });
  try {
    await button.click();
    let request, result;
    await expect.poll(async () => {
      request = await page.evaluate(() => window.paperChatLaunch.getRequest());
      result = request && await frame.locator('body').evaluate((_element, id) => window.paperChatLaunch.results[id], request.id);
      if (result && !result.ok) throw Error(result.error || 'Paper Ask handoff failed');
      return !!result;
    }, { timeout: 5000, message: 'Paper Ask receives its matching real Host handoff acknowledgement' }).toBe(true);
    expect(result.value.references.length).toBeGreaterThan(0);
    console.info('Paper Ask handoff', JSON.stringify({ requestId: result.id, referenceIds: result.value.references }));
    await expect.poll(async () => {
      const state = await chatState(page);
      return state.appChatOpen && result.value.references.every(id => state.contextPreviewBounds.some(item => item.id === id && item.bounds));
    }, { timeout: 5000, message: 'Paper Ask frozen references are painted in the Host draft' }).toBe(true);
    return { request, referenceIds: result.value.references };
  } finally {
    await page.evaluate(() => { window.paperChatLaunch.dispose(); delete window.paperChatLaunch; });
    await frame.locator('body').evaluate(() => { window.paperChatLaunch.dispose(); delete window.paperChatLaunch; });
  }
}

// Read the actual painted control twice; draft attachments can change Chat height
// after appChatOpen becomes true. Never reconstruct its layout from draft text.
export async function paintedPaperChatControl(id) {
  const read = () => {
    const state = window.peroDiagnostics && JSON.parse(window.peroDiagnostics.snapshot());
    const canvas = document.querySelector('canvas'), bounds = state?.chatDockBounds?.[id];
    if (!state?.appChatOpen || !state.floatingChat || document.getElementById('loading') || !canvas
        || canvas.width !== Math.round(innerWidth * devicePixelRatio) || canvas.height !== Math.round(innerHeight * devicePixelRatio)
        || !bounds || ![bounds.x, bounds.y, bounds.width, bounds.height].every(Number.isFinite)
        || bounds.width <= 0 || bounds.height <= 0) return null;
    return document.elementFromPoint(bounds.x + bounds.width / 2, bounds.y + bounds.height / 2) === canvas ? bounds : null;
  };
  const before = read();
  if (!before) return false;
  await new Promise(resolve => requestAnimationFrame(() => requestAnimationFrame(resolve)));
  const after = read();
  return after && ['x', 'y', 'width', 'height'].every(key => before[key] === after[key]) ? after : false;
}

// Host Chat and the App's distraction-free question view are separate owners.
// Escape in the actual App exits the latter without reopening/remounting its PDF.
export async function exitPaperQuestionMode(frame) {
  const workspace = frame.locator('.pa-workspace');
  if (await workspace.getAttribute('data-question') !== 'true') return;
  const records = frame.getByRole('button', { name: 'Close research records', exact: true });
  if (await records.isVisible()) await records.click();
  // Locator.press calls HTMLElement.focus before sending a page-level key.
  // Body is not focusable: after the Host close click it can leave the actual
  // keyboard target on the Host canvas. Focus an existing native App control,
  // without clicking it (which would change PDF/Read mode or selection).
  const pdf = frame.locator('.pa-reader-tools').getByRole('radio', { name: 'PDF', exact: true });
  const target = await pdf.isVisible() ? pdf : frame.locator('.pa-pdf-inline-toolbar').getByRole('button', { name: 'Back to library', exact: true });
  await target.focus();
  await expect.poll(() => target.evaluate(element => element.ownerDocument.activeElement === element && element.ownerDocument.hasFocus()), {
    message: 'Escape target owns actual App iframe keyboard focus, not the Host canvas',
  }).toBe(true);
  console.info('Paper question Escape focus', await target.evaluate(element => ({ tag: element.tagName, text: element.textContent,
    appDocumentFocused: element.ownerDocument.hasFocus(), targetFocused: element.ownerDocument.activeElement === element })));
  await target.press('Escape');
  await expect.poll(() => workspace.getAttribute('data-question'), {
    message: 'App Escape exits question view without navigating away from the reader',
  }).not.toBe('true');
}

export async function closePaperChat(page, frame) {
  const state = await chatState(page);
  if (state.appChatOpen) {
    expect(state.floatingChat).toBe(true);
    const setup = page.getByRole('region', { name: 'App environment', exact: true });
    if (await setup.isVisible()) await setup.getByRole('button', { name: 'Hide', exact: true }).click();
    if (state.chatDockView === 'SingleRow') {
      let expand;
      await expect.poll(async () => {
        expand = await page.evaluate(paintedPaperChatControl, 'float-chat-expand');
        return !!expand;
      }, { message: 'Compact Paper Chat has a painted expand control' }).toBe(true);
      await page.mouse.click(expand.x + expand.width / 2, expand.y + expand.height / 2);
      await expect.poll(async () => (await chatState(page)).floatingChatExpanded).toBe(true);
    }
    let bounds;
    await expect.poll(async () => {
      bounds = await page.evaluate(paintedPaperChatControl, 'float-chat-close');
      return !!bounds;
    }, { timeout: 5000, message: 'Paper Chat close has a stable painted Host hit target' }).toBe(true);
    console.info('Paper Chat close target', JSON.stringify({ bounds, x: bounds.x + bounds.width / 2, y: bounds.y + bounds.height / 2, hostCanvasHit: true }));
    await page.mouse.click(bounds.x + bounds.width / 2, bounds.y + bounds.height / 2);
    try {
      await expect.poll(async () => (await chatState(page)).appChatOpen).toBe(false);
    } finally {
      const after = await chatState(page);
      console.info('Paper Chat close result', JSON.stringify({ appChatOpen: after.appChatOpen, bounds: after.chatCloseButtonBounds }));
    }
    await expect.poll(async () => (await chatState(page)).chatCloseButtonBounds).toBeNull();
  }
  if (frame) await exitPaperQuestionMode(frame);
}
export async function showPaperReport(frame, page, intentId) {
  await closePaperChat(page, frame);
  const records = frame.getByRole('complementary', { name: 'Research record', exact: true });
  if (!await records.isVisible()) await frame.locator('.pa-reading-bar').getByRole('button', { name: 'Research record', exact: true }).click();
  const row = records.getByRole('navigation', { name: 'Research results', exact: true })
    .locator(`button[data-record-key="turn:${intentId}"]`);
  await row.click();
  await expect(row).toHaveAttribute('aria-pressed', 'true');
  const turn = records.locator(`article[data-turn-id="${intentId}"]`);
  await expect(turn.locator('.pa-report')).toBeVisible();
  return turn;
}
