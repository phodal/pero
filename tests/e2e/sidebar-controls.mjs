// Shared gestures for Workbench controls and shortcuts.
import { expect } from '@playwright/test';
const state = page => page.evaluate(() => JSON.parse(window.peroDiagnostics.snapshot()));
// Bounds come from the actual GPUI paint, so title bars and reordered rows do
// not change the pointer target. Callers still assert the resulting UI state.
async function clickBounds(page, select) {
  let bounds;
  await expect.poll(async () => {
    bounds = select(await state(page));
    return !!bounds && [bounds.x, bounds.y, bounds.width, bounds.height].every(Number.isFinite)
      && bounds.width > 0 && bounds.height > 0;
  }).toBe(true);
  await page.mouse.click(bounds.x + bounds.width / 2, bounds.y + bounds.height / 2);
}
/** Dock via the painted overlay controls so the App can receive pointer input. */
export async function dockWorkbenchChat(page) {
  await expect.poll(async () => (await state(page)).chatPlacement).toBe('Overlay');
  if (!(await state(page)).floatingChatExpanded) {
    await clickBounds(page, snapshot => snapshot.chatDockBounds?.['float-chat-expand']);
    await expect.poll(async () => (await state(page)).floatingChatExpanded).toBe(true);
  }
  await clickBounds(page, snapshot => snapshot.chatDockBounds?.['float-chat-dock']);
  await expect.poll(async () => (await state(page)).chatPlacement).toBe('Dock');
}

export async function closeWorkbenchDock(page) {
  await clickBounds(page, snapshot => snapshot.chatDockBounds?.['titleband-chat-close']);
  await expect.poll(async () => (await state(page)).appChatOpen).toBe(false);
}

export async function focusWorkbenchComposer(page) {
  await clickBounds(page, snapshot => snapshot.composerBounds?.input);
  await expect.poll(async () => (await state(page)).composerFocused).toBe(true);
}

export async function pressNewChat(page) {
  // Bring keyboard focus back to the Workbench canvas from retained App frames.
  await clickAppShortcut(page, 'sessions');
  await page.keyboard.press(process.platform === 'darwin' ? 'Meta+n' : 'Control+n');
}
// Keep the existing test entry point for suites that used the sidebar button.
export { pressNewChat as clickNewChat };

export async function clickSessionSearch(page) {
  await clickBounds(page, snapshot => snapshot.sessionSearchButtonBounds);
}
export async function clickSessionRow(page, sessionId) {
  if (!(await state(page)).sessionRowBounds?.[sessionId]) await clickAppShortcut(page, 'sessions');
  await clickBounds(page, snapshot => snapshot.sessionRowBounds?.[sessionId]);
}
export async function clickAppOpen(page, appName) {
  await clickBounds(page, snapshot => snapshot.appOpenButtonBounds?.[appName]);
}
export async function openCatalogApp(page, appName) {
  await clickAppShortcut(page, 'apps');
  await clickAppOpen(page, appName);
}
export async function clickAppShortcut(page, appName) {
  await clickBounds(page, snapshot => snapshot.sidebarButtonBounds?.[appName]);
}
export async function openSettings(page, beforeClick) {
  await page.waitForFunction(() => {
    const canvas=document.querySelector('canvas');
    const bounds=window.peroDiagnostics && JSON.parse(window.peroDiagnostics.snapshot()).settingsButtonBounds;
    // Host connected is earlier than bootstrap's final apps_list and removal
    // of the full-window loading screen. Wait for an actual pointer target.
    return !document.getElementById('loading') && canvas?.width===Math.round(innerWidth*devicePixelRatio)
      && canvas.height===Math.round(innerHeight*devicePixelRatio) && bounds?.width>0 && bounds.height>0
      && document.elementFromPoint(bounds.x+bounds.width/2,bounds.y+bounds.height/2)===canvas;
  });
  await page.evaluate(()=>new Promise(resolve=>requestAnimationFrame(()=>requestAnimationFrame(resolve))));
  if (beforeClick) await beforeClick(await page.evaluate(()=>({ loading:!!document.getElementById('loading'), snapshot:JSON.parse(window.peroDiagnostics.snapshot()) })));
  await clickBounds(page, snapshot => snapshot.settingsButtonBounds);
  await expect.poll(async () => (await state(page)).settingsMenuOpen).toBe(true);
}
export async function setAppearance(page, appearance) {
  await openSettings(page);
  // Start at the last action. Account and the host label sit above appearance.
  for (let i = 0; i < 3; i++) await page.keyboard.press('ArrowUp');
  await page.keyboard.press('ArrowRight');
  for (let i = 0; i < ['light', 'dark', 'system'].indexOf(appearance); i++) await page.keyboard.press('ArrowDown');
  await page.keyboard.press('Enter');
  let applied;
  await expect.poll(async () => {
    applied = await state(page);
    return { preference: applied.preferences.appearance,
      resolved: applied.dark === applied.appearance.dark
        && (appearance === 'system' || applied.dark === (appearance === 'dark')) };
  }).toEqual({ preference: appearance, resolved: true });
  return applied;
}
export async function setSidebarLocale(page, locale) {
  await openSettings(page);
  for (let i = 0; i < 2; i++) await page.keyboard.press('ArrowUp');
  await page.keyboard.press('ArrowRight');
  if (locale === 'en') await page.keyboard.press('ArrowDown');
  await page.keyboard.press('Enter');
  await expect.poll(async () => (await state(page)).locale).toBe(locale);
}
