// Real Electron/GPUI content tabs and retained App frame; Agent replies use ACP fixture data.
import { expect } from '@playwright/test';
import { electron } from './electron.mjs';
import { mkdtemp, mkdir, readFile, rm, writeFile } from 'node:fs/promises';
import { resolve } from 'node:path';
import { tmpdir } from 'node:os';
import { clickAppOpen, clickAppShortcut, pressNewChat, setAppearance } from './sidebar-controls.mjs';

const root = resolve(import.meta.dirname, '../..');
const out = resolve(root, 'test-results/workspace');
const temp = await mkdtemp(resolve(tmpdir(), 'pero-workspace-e2e-'));
const capture = resolve(temp, 'prompts.jsonl');
const agents = resolve(temp, 'agents.json');
await mkdir(out, { recursive: true });
await rm(resolve(out, 'failure.png'), { force: true });
await writeFile(agents, JSON.stringify([{ id: 'fixture', name: 'Workspace ACP fixture',
  command: process.execPath, args: [resolve(root, 'tests/fixtures/acp-agent.mjs'), '--composer', `--capture=${capture}`] }]));
await writeFile(resolve(temp, 'settings.json'), JSON.stringify({ chat_agent: 'fixture' }));
const env = { ...process.env, PERO_DESKTOP_DATA_DIR: resolve(temp, 'desktop'), PERO_LOCALE: 'en',
  PERO_APPS_ROOT: resolve(temp, 'apps'), PERO_SETTINGS_PATH: resolve(temp, 'settings.json'),
  PERO_HISTORY_PATH: resolve(temp, 'sessions.jsonl'), PERO_AGENTS_FILE: agents };
delete env.ELECTRON_RUN_AS_NODE;
const launch = () => electron.launch({ args: [...(process.platform === 'darwin' ? ['--use-mock-keychain'] : []), resolve(root, 'clients/electron')], cwd: root, env });
const modifier = process.platform === 'darwin' ? 'Meta' : 'Control';
const checks = [];
const errors = [];
let app;
let page;
const state = () => page.evaluate(() => JSON.parse(window.peroDiagnostics.snapshot()));
const paint = () => page.evaluate(() => new Promise(done => requestAnimationFrame(() => requestAnimationFrame(done))));
const viewport = () => page.evaluate(() => ({ width: innerWidth, height: innerHeight }));
const screenshot = name => page.screenshot({ path: resolve(out, `${name}.png`) });
const appItem = { kind: 'app', value: { name: 'virtual-cell', panel: 'main' } };
const appStatus = () => page.evaluate(() => window.peroAppUse({ scope: { app: 'virtual-cell', panel: 'main' }, request: { action: 'status' } }));
const clickBounds = async read => {
  await expect.poll(async () => (await read(await state()))?.width ?? 0).toBeGreaterThan(0);
  const bounds = read(await state());
  await page.mouse.click(bounds.x + bounds.width / 2, bounds.y + bounds.height / 2);
};
const clickComposer = () => clickBounds(snapshot => snapshot.composerBounds?.input);
const openChat = () => clickBounds(snapshot => snapshot.chatDockBounds?.['titleband-chat-open']);
// Popup menu entries: new chat, side panel (wide windows), fullscreen, full page.
const chooseDockMenu = async position => {
  await clickBounds(snapshot => snapshot.chatDockBounds?.['chat-dock-menu']);
  for (let step = 0; step < position; step++) await page.keyboard.press('ArrowDown');
  await page.keyboard.press('Enter');
};
const minimizeChat = () => clickBounds(snapshot => snapshot.chatDockBounds?.['float-chat-close']);
const turns = async () => {
  try { return (await readFile(capture, 'utf8')).trim().split('\n').filter(Boolean).map(JSON.parse); }
  catch (error) { if (error.code === 'ENOENT') return []; throw error; }
};

async function ready() {
  page = await app.firstWindow();
  page.on('pageerror', error => errors.push(error.message));
  page.on('console', message => { if (message.type() === 'error') errors.push(message.text()); });
  await page.waitForFunction(() => window.peroDiagnostics && JSON.parse(window.peroDiagnostics.snapshot()).connected && !document.getElementById('loading'), undefined, { timeout: 60000 });
  await app.evaluate(({ BrowserWindow }) => BrowserWindow.getAllWindows()[0].setSize(1488, 1086));
  await page.waitForFunction(() => {
    const canvas = document.querySelector('canvas');
    return canvas?.width === Math.round(innerWidth * devicePixelRatio) && canvas.height === Math.round(innerHeight * devicePixelRatio);
  });
  await expect.poll(async () => (await state()).agents?.some(agent => agent.id === 'fixture')).toBe(true);
  await paint();
}

async function input(text) {
  const { width, height } = await viewport();
  await page.mouse.click(Math.min(950, width - 180), height - 55);
  await page.keyboard.press(`${modifier}+a`);
  await page.keyboard.press('Backspace');
  const cdp = await page.context().newCDPSession(page);
  await cdp.send('Input.insertText', { text });
  await cdp.detach();
  await expect.poll(async () => (await state()).composer).toBe(text);
}

async function openAppFromCatalog() {
  await expect.poll(async () => (await state()).apps?.some(item => item.name === 'virtual-cell')).toBe(true);
  await expect.poll(async () => (await state()).appsLoading).toBe(false);
  await paint();
  await clickAppOpen(page, 'virtual-cell');
  await expect.poll(async () => (await state()).activeContent).toEqual(appItem);
  const frame = page.frameLocator('iframe[title="virtual-cell"]');
  await expect(frame.getByRole('tab', { name: 'Reactions & simulation', exact: true })).toBeVisible({ timeout: 20000 });
  return frame;
}

try {
  app = await launch();
  await ready();
  await setAppearance(page, 'light');
  await pressNewChat(page);
  await expect.poll(async () => (await state()).navigation).toBe(0);
  await expect.poll(async () => (await state()).chats.length).toBe(1);
  await paint();
  const { width, height } = await viewport();
  await expect.poll(async () => (await state()).chats[0].agent).toBe('fixture');
  // Establish a real Host-owned fixture session before testing that closing its
  // content tab leaves both the session and its unsent draft available.
  await input('Workspace fixture session');
  await page.keyboard.press('Enter');
  await expect.poll(async () => (await state()).chats[0].state, { timeout: 15000 }).toBe('idle');
  await expect.poll(async () => (await turns()).length).toBe(1);
  const original = (await state()).chats[0];
  const conversationItem = { kind: 'conversation', value: original.id };
  const draft = 'Keep this unsent workspace draft while reviewing the App.';
  await input(draft);
  await expect.poll(async () => (await state()).contentTabs).toEqual([conversationItem]);
  await screenshot('conversation-light');

  await clickAppShortcut(page, 'apps');
  await expect.poll(async () => (await state()).navigation).toBe(7);
  let frame = await openAppFromCatalog();
  await expect.poll(async () => (await state()).contentTabs).toEqual([conversationItem, appItem]);
  await frame.getByRole('tab', { name: 'Reactions & simulation', exact: true }).click();
  await frame.getByLabel('Duration (s)', { exact: true }).fill('12');
  const frameUrl = await page.locator('iframe[title="virtual-cell"]').getAttribute('src');
  const appDraft = 'Review this reaction.';
  // This is the existing App SDK compose transport from the managed App origin.
  await frame.locator('body').evaluate((_element, text) => parent.postMessage({ type: 'pero:app:chat', text }, '*'), appDraft);
  await expect.poll(async () => (await state()).appChatOpen).toBe(true);
  await expect.poll(async () => (await state()).composer).toBe(appDraft);
  await expect.poll(async () => (await state()).scope).toEqual({ app: 'virtual-cell', panel: 'main' });
  expect((await state()).chats.find(chat => chat.scope?.app === 'virtual-cell').messages).toHaveLength(0);
  expect(await turns()).toHaveLength(1);
  await expect.poll(async () => (await state()).floatingChat).toBe(true);
  await expect.poll(async () => (await state()).floatingChatExpanded).toBe(false);
  await expect.poll(() => page.locator('iframe[title="virtual-cell"]').getAttribute('data-pero-chat-covered')).toBe('true');
  await screenshot('floating-light');
  // A soft-wrapped draft needs more room even when it has no newline.
  await clickComposer();
  await expect.poll(async () => (await state()).composerFocused).toBe(true);
  const longDraft = 'Review the selected reaction parameters and explain how each input changes the simulated concentration curves over time.';
  await page.keyboard.press(`${modifier}+a`);
  await page.keyboard.insertText(longDraft);
  await expect.poll(async () => (await state()).composer).toBe(longDraft);
  await expect.poll(async () => (await state()).floatingChatExpanded).toBe(true);
  await page.keyboard.press(`${modifier}+a`);
  await page.keyboard.press('Backspace');
  await expect.poll(async () => (await state()).composer).toBe('');
  await minimizeChat();
  await expect.poll(async () => (await state()).appChatOpen).toBe(false);
  await openChat();
  await expect.poll(async () => (await state()).floatingChat && !(await state()).floatingChatExpanded).toBe(true);
  // The context menu needs space; opening it must retain the menu as Chat expands.
  await clickBounds(snapshot => snapshot.composerBounds?.context);
  await expect.poll(async () => (await state()).floatingChatExpanded).toBe(true);
  await screenshot('floating-context-menu');
  await page.keyboard.press('Escape');
  await minimizeChat();
  await expect.poll(async () => (await state()).appChatOpen).toBe(false);
  await openChat();
  await expect.poll(async () => (await state()).floatingChat && !(await state()).floatingChatExpanded).toBe(true);
  // A draft that fits at full width must also expand if a window resize wraps it.
  await clickComposer();
  await expect.poll(async () => (await state()).composerFocused).toBe(true);
  const resizeDraft = 'Review this reaction and explain the simulation';
  await page.keyboard.insertText(resizeDraft);
  await expect.poll(async () => (await state()).composer).toBe(resizeDraft);
  await expect.poll(async () => (await state()).floatingChatExpanded).toBe(false);
  // Desktop normally enforces a 1000px minimum; lower it in this test to
  // exercise the responsive layout shared with narrower browser windows.
  await app.evaluate(({ BrowserWindow }) => {
    const window = BrowserWindow.getAllWindows()[0];
    window.setMinimumSize(600, 680);
    window.setSize(700, 788);
  });
  await expect.poll(() => page.evaluate(() => innerWidth)).toBe(700);
  await expect.poll(async () => (await state()).floatingChatExpanded).toBe(true);
  expect((await state()).composer).toBe(resizeDraft);
  await app.evaluate(({ BrowserWindow }) => BrowserWindow.getAllWindows()[0].setSize(1488, 1086));
  await expect.poll(() => page.evaluate(() => innerWidth)).toBe(1488);
  await page.keyboard.press(`${modifier}+a`);
  await page.keyboard.press('Backspace');
  await expect.poll(async () => (await state()).composer).toBe('');
  await minimizeChat();
  await expect.poll(async () => (await state()).appChatOpen).toBe(false);
  await openChat();
  await expect.poll(async () => (await state()).floatingChat && !(await state()).floatingChatExpanded).toBe(true);
  await expect.poll(async () => (await appStatus()).value?.capturable).toBe(false);
  checks.push('App compose opens the compact floating chat and fills a scoped draft without sending a prompt');
  await clickComposer();
  await expect.poll(async () => (await state()).composerFocused).toBe(true);
  await page.keyboard.press(`${modifier}+a`);
  await page.keyboard.insertText('Floating fixture question');
  await expect.poll(async () => (await state()).composer).toBe('Floating fixture question');
  await page.keyboard.press('Enter');
  await expect.poll(async () => (await state()).floatingChatExpanded).toBe(true);
  await expect.poll(async () => (await turns()).length).toBe(2);
  await expect.poll(async () => (await state()).chats.find(chat => chat.scope?.app === 'virtual-cell')?.state).toBe('idle');
  await screenshot('floating-sent');
  // Minimize the popup and reopen it through the persistent App toolbar; a started conversation returns as the popup.
  await minimizeChat();
  await expect.poll(async () => (await state()).appChatOpen).toBe(false);
  await expect.poll(() => page.locator('iframe[title="virtual-cell"]').getAttribute('data-pero-chat-covered')).toBe('false');
  await expect.poll(async () => (await appStatus()).value?.capturable).toBe(true);
  await expect.poll(async () => (await appStatus()).value?.operable).toBe(true);
  await openChat();
  await expect.poll(async () => (await state()).chatDockView).toBe('Popup');
  await expect.poll(async () => (await state()).floatingChatExpanded).toBe(true);
  await expect.poll(() => page.locator('iframe[title="virtual-cell"]').getAttribute('data-pero-chat-covered')).toBe('true');
  await screenshot('floating-popup');
  // Fullscreen replaces the App; Esc returns to the popup.
  await chooseDockMenu(4);
  await expect.poll(async () => (await state()).chatPlacement).toBe('Fullscreen');
  await screenshot('floating-fullscreen');
  await clickComposer();
  await page.keyboard.press('Escape');
  await expect.poll(async () => (await state()).chatDockView).toBe('Popup');
  await expect.poll(async () => (await state()).chatPlacement).toBe('Overlay');
  await setAppearance(page, 'dark');
  await expect.poll(async () => (await state()).dark).toBe(true);
  await screenshot('floating-dark');
  await app.evaluate(({ BrowserWindow }) => BrowserWindow.getAllWindows()[0].setSize(1000, 788));
  await expect.poll(() => page.evaluate(() => innerWidth)).toBe(1000);
  await expect(page.locator('iframe[title="virtual-cell"]')).toBeVisible();
  await expect.poll(async () => (await state()).floatingChat).toBe(true);
  await screenshot('floating-narrow');
  if (process.env.PERO_TEST_HEADED === '1') {
    const result = await frame.locator('body').evaluate(() => new Promise((resolve, reject) => {
      const id = crypto.randomUUID();
      const timer = setTimeout(() => reject(new Error('App capture timed out')), 30000);
      window.addEventListener('message', function receive(event) {
        if (event.source !== parent || event.data?.type !== 'pero:app:chat-result' || event.data.id !== id) return;
        clearTimeout(timer); window.removeEventListener('message', receive);
        event.data.ok ? resolve(event.data.value) : reject(new Error(event.data.error));
      });
      parent.postMessage({type:'pero:app:chat', id, options:{capture:true}}, '*');
    }));
    expect(result.references).toHaveLength(2);
    await expect.poll(() => page.locator('iframe[title="virtual-cell"]').getAttribute('data-pero-chat-covered')).toBe('true');
    checks.push('visible native App capture temporarily clears and restores floating Chat');
  }
  checks.push('floating composer input', 'submit and soft-wrapped draft expand transcript', 'resizing a draft expands the transcript', 'context menu survives expansion', 'minimize restores App Use visibility and reopens compact', 'a started conversation reopens as the popup and leaves fullscreen with Esc', 'light/dark and narrow retain App');
  expect(errors).toEqual([]);
  console.log(JSON.stringify({checks, errors}));
} catch (error) { await page?.screenshot({path:resolve(out,'floating-failure.png')}); throw error; }
finally { await app?.close(); await rm(temp, { recursive: true, force: true }); }
