// Composer behavior against the actual Electron/GPUI renderer and a bounded ACP fixture.
import { expect } from '@playwright/test';
import { electron } from './electron.mjs';
import { clickAppShortcut, clickNewChat, setAppearance } from './sidebar-controls.mjs';
import { mkdir, mkdtemp, readFile, realpath, writeFile } from 'node:fs/promises';
import { resolve } from 'node:path';
import { tmpdir } from 'node:os';

const root = resolve(import.meta.dirname, '../..');
const output = resolve(root, 'test-results/composer');
const temp = await mkdtemp(resolve(tmpdir(), 'pero-composer-'));
const workspace = resolve(temp, 'workspace');
const capture = resolve(temp, 'prompts.jsonl');
await mkdir(output, { recursive: true });
await mkdir(resolve(workspace, '.agents/skills/composer-demo'), { recursive: true });
await writeFile(resolve(workspace, 'notes.txt'), 'FROZEN_COMPOSER_CONTEXT_42\n');
await writeFile(resolve(workspace, '.agents/skills/composer-demo/SKILL.md'), '---\nname: composer-demo\ndescription: Composer fixture skill\n---\nCOMPOSER_SKILL_CONTENT_42\n');
await writeFile(resolve(workspace, 'pixel.png'), Buffer.from('iVBORw0KGgoAAAANSUhEUgAAAAEAAAABCAQAAAC1HAwCAAAAC0lEQVR42mP8/x8AAwMCAO+/l3sAAAAASUVORK5CYII=', 'base64'));
const agents = resolve(temp, 'agents.json');
await writeFile(agents, JSON.stringify([
  { id: 'unsupported-fixture', name: 'ACP text fixture', command: process.execPath, args: [resolve(root, 'tests/fixtures/acp-agent.mjs')] },
  { id: 'fixture', name: 'ACP composer fixture', command: process.execPath, args: [resolve(root, 'tests/fixtures/acp-agent.mjs'), '--composer', `--capture=${capture}`] },
]));
await writeFile(resolve(temp, 'settings.json'), JSON.stringify({ chat_agent: 'fixture' }));
const env = { ...process.env, PERO_DESKTOP_DATA_DIR: resolve(temp, 'profile'), PERO_SETTINGS_PATH: resolve(temp, 'settings.json'), PERO_HISTORY_PATH: resolve(temp, 'sessions.jsonl'), PERO_LOCALE: 'en', PERO_AGENTS_FILE: agents };
delete env.ELECTRON_RUN_AS_NODE;
const app = await electron.launch({ args: [...(process.platform === 'darwin' ? ['--use-mock-keychain'] : []), resolve(root, 'clients/electron')], cwd: root, env });
const errors = [];
const modifier = process.env.PERO_COMPOSER_TEST_MODIFIER || (process.platform === 'darwin' ? 'Meta' : 'Control');
try {
  const page = await app.firstWindow();
  page.on('pageerror', error => errors.push(error.message));
  await page.waitForFunction(() => window.peroDiagnostics && JSON.parse(window.peroDiagnostics.snapshot()).connected, undefined, { timeout: 60000 });
  await page.waitForFunction(() => !document.getElementById('loading'));
  const state = () => page.evaluate(() => JSON.parse(window.peroDiagnostics.snapshot()));
  const frame = () => page.evaluate(() => new Promise(resolve => requestAnimationFrame(() => requestAnimationFrame(resolve))));
  const height = () => page.evaluate(() => innerHeight);
  const promptLog = async () => (await readFile(capture, 'utf8')).trim().split('\n').map(line => JSON.parse(line));
  const clickComposer = async name => {
    await frame();
    await expect.poll(async () => {
      const bounds = (await state()).composerBounds[name];
      return !!bounds && bounds.width > 0 && bounds.height > 0;
    }).toBe(true);
    const bounds = (await state()).composerBounds[name];
    await page.mouse.click(bounds.x + bounds.width / 2, bounds.y + bounds.height / 2);
  };
  const input = async text => {
    await clickComposer('input');
    await page.keyboard.press(`${modifier}+a`);
    await page.keyboard.press('Backspace');
    const cdp = await page.context().newCDPSession(page);
    await cdp.send('Input.insertText', { text });
    await cdp.detach();
    await expect.poll(async () => (await state()).composer).toBe(text);
  };
  const choose = async label => {
    await expect.poll(async () => {
      const snapshot = await state();
      return !snapshot.completion.loading && snapshot.completion.items.includes(label);
    }).toBe(true);
    const snapshot = await state();
    const index = snapshot.completion.items.indexOf(label);
    const count = snapshot.completion.items.length;
    for (let i = 0; i < (index - snapshot.completion.selected + count) % count; i++) await page.keyboard.press('ArrowDown');
    await page.keyboard.press('Enter');
  };
  const send = async () => {
    const before = (await state()).chats[0].messages.filter(message => message.role === 'user').length;
    await page.keyboard.press('Enter');
    await expect.poll(async () => (await state()).chats[0].messages.filter(message => message.role === 'user').length).toBe(before + 1);
    await expect.poll(async () => (await state()).chats[0].state, { timeout: 15000 }).toBe('idle');
  };

  await app.evaluate(({ dialog }, path) => { dialog.showOpenDialog = async () => ({ canceled: false, filePaths: [path] }); }, workspace);
  await page.evaluate(() => window.pero.chooseWorkspace());
  await expect.poll(async () => (await state()).workspace).toBe(await realpath(workspace));
  await clickNewChat(page);
  await expect.poll(async () => (await state()).navigation).toBe(0);
  await frame();
  await expect.poll(async () => (await state()).chats.length).toBe(1);
  await frame();
  await expect.poll(async () => (await state()).chats[0].agent).toBe('fixture');
  await expect.poll(async () => (await state()).chats[0].state).toBe('idle');
  await input('@');
  await expect.poll(async () => (await state()).completion.items.slice(0, 2)).toEqual(['Browser Use', 'Computer Use']);
  await frame();
  await page.screenshot({ path: resolve(output, 'capabilities.png') });
  await page.keyboard.press('Escape');
  await expect.poll(async () => (await state()).completion.open).toBe(false);
  await input('@');
  await choose('Browser Use');
  await expect.poll(async () => (await state()).attachments).toEqual(['Browser Use']);
  expect((await state()).chats[0].messages).toHaveLength(0);
  await input('检查 @browser-use');
  await choose('Browser Use');
  await expect.poll(async () => (await state()).composer).toBe('检查 @Browser Use ');
  await send();
  expect(JSON.stringify((await promptLog()).at(-1))).toContain('Use browser_use.');

  await input('/computer');
  await choose('Computer Use');
  await expect.poll(async () => (await state()).attachments).toEqual(['Computer Use']);
  expect((await state()).chats[0].messages.filter(message => message.role === 'user')).toHaveLength(1);
  await page.screenshot({ path: resolve(output, 'computer-use-draft.png') });
  await page.keyboard.press('Enter');
  await expect.poll(async () => (await state()).completion.error).toBe('Enable Computer Use in Settings');
  expect((await state()).attachments).toEqual(['Computer Use']);
  await page.evaluate(() => window.pero.computerCommand({action: 'computer_set', enabled: true}));
  await send();
  expect(JSON.stringify((await promptLog()).at(-1))).toContain('Use computer_use on the selected desktop');

  await input('composer fixture ready');
  await send();
  await expect.poll(async () => (await state()).chats[0].commands?.map(command => command.name)).toContain('compact');
  expect((await state()).chats[0].capabilities.images).toBe(true);
  expect((await state()).chats[0].settings.options.map(option => option.id)).toEqual(['mode', 'effort', 'approval']);
  await page.screenshot({ path: resolve(output, 'controls.png') });
  const emptyHeight = (await state()).composerBounds.input.height;
  await input('First line\n第二行\nThird line');
  await expect.poll(async () => (await state()).composerBounds.input.height).toBeGreaterThan(emptyHeight);
  await page.screenshot({ path: resolve(output, 'multiline-growth.png') });
  await input('');
  await expect.poll(async () => (await state()).composerBounds.input.height).toBe(emptyHeight);

  const setting = async (id, expected, screenshot, previous = 1) => {
    await expect.poll(async () => (await state()).chats[0].pending_setting).toBe(null);
    await frame();
    await clickComposer(id === 'effort' ? 'effort' : 'permissions');
    await frame();
    if (id === 'mode') { await page.keyboard.press('ArrowDown'); await page.keyboard.press('ArrowRight'); }
    if (id === 'approval') { await page.keyboard.press('ArrowUp'); await page.keyboard.press('ArrowRight'); }
    await frame();
    await page.screenshot({ path: resolve(output, screenshot) });
    for (let i = 0; i < previous; i++) await page.keyboard.press('ArrowUp');
    await page.keyboard.press('Enter');
    await expect.poll(async () => (await state()).chats[0].settings.options.find(option => option.id === id)?.current).toBe(expected);
    await expect.poll(async () => (await state()).chats[0].pending_setting).toBe(null);
  };
  await setting('effort', 'high', 'effort-menu.png');
  await setting('effort', 'none', 'thinking-off-menu.png', 4);
  await frame();
  await page.screenshot({ path: resolve(output, 'thinking-off.png'), clip: { x: 260, y: await height() - 130, width: await page.evaluate(() => innerWidth - 260), height: 130 } });
  await setting('effort', 'high', 'effort-menu.png');
  await setting('approval', 'read', 'permission-profile-menu.png');
  await setting('mode', 'minimal', 'mode-menu.png');
  await frame();
  await page.screenshot({ path: resolve(output, 'toolbar.png'), clip: { x: 260, y: await height() - 130, width: await page.evaluate(() => innerWidth - 260), height: 130 } });

  await clickComposer('context');
  await frame();
  await page.screenshot({ path: resolve(output, 'context-types.png') });
  await page.keyboard.press('Escape');

  await input('@file notes');
  await choose('notes.txt');
  await expect.poll(async () => (await state()).attachments).toEqual(['notes.txt']);
  const draft = (await state()).composer;
  await page.keyboard.press(`${modifier}+a`);
  await page.keyboard.press('Backspace');
  await expect.poll(async () => (await state()).attachments).toEqual([]);
  await page.keyboard.press(`${modifier}+z`);
  await expect.poll(async () => (await state()).attachments).toEqual(['notes.txt']);
  expect((await state()).composer).toBe(draft);
  await page.screenshot({ path: resolve(output, 'reference-undo.png') });
  // Freeze proof: changing the file after selection must not alter the sent resource.
  await writeFile(resolve(workspace, 'notes.txt'), 'CHANGED_AFTER_SELECTION\n');
  await page.keyboard.press('End');
  await page.keyboard.type(' inspect the selected context');
  await send();
  const filePrompt = (await promptLog()).at(-1);
  expect(filePrompt.some(block => block.type === 'resource' && block.resource.text.includes('FROZEN_COMPOSER_CONTEXT_42'))).toBe(true);
  expect(JSON.stringify(filePrompt)).not.toContain('CHANGED_AFTER_SELECTION');

  await input('@app');
  await choose('App Use · Data · Data tools');
  await send();
  const appContext = (await promptLog()).at(-1).find(block => block.type === 'text' && block.text.includes('User-selected capability'));
  expect(JSON.parse(appContext.text.split('Target: ')[1])).toEqual({kind:'app_data', app:'data', panel:'main'});

  await input('/com');
  await choose('compact');
  await expect.poll(async () => (await state()).composer).toBe('/compact ');
  expect((await state()).chats[0].state).toBe('idle');
  await send();
  expect((await promptLog()).at(-1)[0].text).toBe('/compact');

  await input('/composer-demo');
  await choose('composer-demo');
  await expect.poll(async () => (await state()).attachments).toEqual(['composer-demo']);
  await page.screenshot({ path: resolve(output, 'skill-reference.png') });
  await send();
  expect(JSON.stringify((await promptLog()).at(-1))).toContain('COMPOSER_SKILL_CONTENT_42');

  await input('@image pixel');
  await choose('pixel.png');
  await expect.poll(async () => (await state()).attachments).toEqual(['pixel.png']);
  await send();
  expect((await promptLog()).at(-1).some(block => block.type === 'image' && block.mimeType === 'image/png')).toBe(true);

  await app.evaluate(({ dialog }, path) => { dialog.showOpenDialog = async () => ({ canceled: false, filePaths: [path] }); }, resolve(workspace, 'notes.txt'));
  await clickComposer('context');
  await expect.poll(async () => (await state()).completion.items).toContain('Browser Use');
  // Footer order is files, image, directory. Up begins at the final enabled item.
  await page.keyboard.press('ArrowUp');
  await page.keyboard.press('ArrowUp');
  await page.keyboard.press('ArrowUp');
  await page.keyboard.press('Enter');
  await expect.poll(async () => (await state()).attachments).toEqual(['notes.txt']);
  await input('');
  await expect.poll(async () => (await state()).attachments).toEqual([]);

  await input('clipboard image');
  await expect.poll(async () => (await state()).composerFocused).toBe(true);
  await page.evaluate(() => {
    const bytes = Uint8Array.from(atob('iVBORw0KGgoAAAANSUhEUgAAAAEAAAABCAQAAAC1HAwCAAAAC0lEQVR42mP8/x8AAwMCAO+/l3sAAAAASUVORK5CYII='), char => char.charCodeAt(0));
    const clipboard = new DataTransfer();
    clipboard.items.add(new File([bytes], 'clipboard.png', { type: 'image/png' }));
    document.dispatchEvent(new ClipboardEvent('paste', { clipboardData: clipboard, bubbles: true, cancelable: true }));
  });
  await expect.poll(async () => (await state()).attachments.length).toBe(1);
  await send();
  expect((await promptLog()).at(-1).some(block => block.type === 'image' && block.mimeType === 'image/png')).toBe(true);

  await input('permission');
  await page.keyboard.press('Enter');
  await expect.poll(async () => (await state()).chats[0].permission !== null).toBe(true);
  await frame();
  await page.screenshot({ path: resolve(output, 'permission.png') });
  const permission = (await state()).permissionBounds.find(item => item.index === 0).bounds;
  await page.mouse.click(permission.x + permission.width / 2, permission.y + permission.height / 2);
  await expect.poll(async () => (await state()).chats[0].state).toBe('idle');
  expect((await state()).chats[0].messages.at(-1).text).toBe('Permission handled: allow');

  await input('permission extended');
  await page.keyboard.press('Enter');
  await expect.poll(async () => (await state()).chats[0].permission?.options.map(option => option.optionId)).toEqual(['reject', 'always', 'allow']);
  await frame();
  await page.screenshot({ path: resolve(output, 'permission-long.png') });
  await setAppearance(page, 'dark');
  await frame();
  await page.screenshot({ path: resolve(output, 'permission-dark.png') });
  await app.evaluate(({ BrowserWindow }) => BrowserWindow.getAllWindows()[0].setSize(1000, 788));
  await page.waitForFunction(() => innerWidth === 1000);
  for (const theme of ['dark', 'light']) {
    await setAppearance(page, theme);
    await frame();
    const snapshot = await state();
    for (const { bounds } of snapshot.permissionBounds) {
      expect(bounds.width).toBeGreaterThan(0);
      expect(bounds.x).toBeGreaterThanOrEqual(0);
      expect(bounds.x + bounds.width).toBeLessThanOrEqual(1000);
      expect(bounds.y + bounds.height).toBeLessThanOrEqual(await height());
    }
    await page.screenshot({ path: resolve(output, `permission-narrow-${theme}.png`) });
  }
  // The first option is a rejection; emphasis must follow kind without changing order.
  const reject = (await state()).permissionBounds.find(item => item.index === 0).bounds;
  await page.mouse.click(reject.x + reject.width / 2, reject.y + reject.height / 2);
  await expect.poll(async () => (await state()).chats[0].state).toBe('idle');
  expect((await state()).chats[0].messages.at(-1).text).toBe('Permission handled: reject');
  await app.evaluate(({ BrowserWindow }) => BrowserWindow.getAllWindows()[0].setSize(1488, 1086));
  await page.waitForFunction(() => innerWidth === 1488);

  await input('permission extended');
  await page.keyboard.press('Enter');
  await expect.poll(async () => (await state()).chats[0].permission !== null).toBe(true);
  await frame();
  const always = (await state()).permissionBounds.find(item => item.index === 1).bounds;
  await page.mouse.click(always.x + always.width / 2, always.y + always.height / 2);
  await expect.poll(async () => (await state()).chats[0].state).toBe('idle');
  expect((await state()).chats[0].messages.at(-1).text).toBe('Permission handled: always');

  await input('@');
  await expect.poll(async () => (await state()).completion.open).toBe(true);
  await page.screenshot({ path: resolve(output, 'mention-types.png') });
  const directoryIndex = (await state()).completion.items.indexOf('Directories');
  expect(directoryIndex).toBeGreaterThan(0);
  for (let i = 0; i < directoryIndex; i++) await page.keyboard.press('ArrowDown');
  await expect.poll(async () => (await state()).completion.selected).toBe(directoryIndex);
  await page.keyboard.press('Tab');
  await expect.poll(async () => (await state()).composer).toBe('@directory ');
  await page.keyboard.press('Escape');
  await expect.poll(async () => (await state()).completion.open).toBe(false);
  await setAppearance(page, 'dark');
  await expect.poll(async () => (await state()).dark).toBe(true);
  await input('/');
  await expect.poll(async () => (await state()).completion.loading).toBe(false);
  await page.screenshot({ path: resolve(output, 'dark-slash.png') });
  await app.evaluate(({ BrowserWindow }) => BrowserWindow.getAllWindows()[0].setSize(1000, 788));
  await page.waitForFunction(() => innerWidth === 1000);
  await frame();
  await page.screenshot({ path: resolve(output, 'narrow.png') });
  await app.evaluate(({ BrowserWindow }) => BrowserWindow.getAllWindows()[0].setSize(1488, 1086));
  await page.waitForFunction(() => innerWidth === 1488);
  await frame();
  await clickNewChat(page);
  await expect.poll(async () => (await state()).chats.length).toBe(2);
  await expect.poll(async () => (await state()).chats[1].state).toBe('idle');
  await frame();
  await clickComposer('agent');
  await page.keyboard.press('ArrowUp');
  await page.keyboard.press('Enter');
  await expect.poll(async () => (await state()).chats[1].agent).toBe('unsupported-fixture');
  await input('text fixture ready');
  await page.keyboard.press('Enter');
  await expect.poll(async () => (await state()).chats[1].state).toBe('idle');
  expect((await state()).chats[1].capabilities.images).toBe(false);
  await input('@image pixel');
  await expect.poll(async () => (await state()).completion.error).toBe('This Agent does not support images.');
  expect((await state()).attachments).toEqual([]);
  await page.screenshot({ path: resolve(output, 'unsupported-image.png') });
  await app.evaluate(({BrowserWindow}) => BrowserWindow.getAllWindows()[0].setSize(1488, 1000));
  await clickAppShortcut(page, 'insights');
  const appFrame = page.frameLocator('iframe[title="Insights" i]');
  await appFrame.locator('body').waitFor({state:'attached'});
  await appFrame.locator('body').evaluate(() => parent.postMessage({type:'pero:app:chat', text:'Review this session.'}, '*'));
  await expect.poll(async () => (await state()).scope?.app).toBe('insights');
  await input('@app');
  await expect.poll(async () => (await state()).completion.items).toContain('App Use · Insights · Current panel');
  expect((await state()).completion.items.filter(label => label.startsWith('App Use')).every(label => label.includes('Insights'))).toBe(true);
  await page.screenshot({path:resolve(output,'app-use-picker.png')});
  await choose('App Use · Insights · Current panel');
  await expect.poll(async () => (await state()).attachments).toEqual(['App Use · Insights · Current panel']);
  expect((await state()).chats[(await state()).activeChat].messages).toHaveLength(0);
  expect(errors).toEqual([]);
  await writeFile(resolve(output, 'result.json'), JSON.stringify({ checks: ['app-data-target', 'scoped-app-use', 'shared-add-menu', 'disabled-target-keeps-draft', 'advertised-controls', 'advertised-thinking-off', 'context-type-menu', 'mention-file', 'reference-delete-undo', 'frozen-resource', 'slash-command', 'slash-skill', 'image-content', 'browser-image-paste', 'native-file-picker', 'permission', 'arrow-tab-completion', 'escape', 'dark', 'narrow', 'unsupported-image'], state: await state(), errors }, null, 2));
  console.log(JSON.stringify({ checks: 'composer parity', errors, output }));
} catch (error) {
  const page = await app.firstWindow();
  console.error({ errors, state: await page.evaluate(() => window.peroDiagnostics?.snapshot()).catch(() => 'unavailable') });
  await page.screenshot({ path: resolve(output, 'failure.png') });
  throw error;
} finally {
  await app.close();
}
