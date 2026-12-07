// Headed extension and real Relay/Host, with a deterministic paired conversation.
import assert from 'node:assert/strict';
import { spawn } from 'node:child_process';
import { createHash, randomUUID } from 'node:crypto';
import { once } from 'node:events';
import { createServer } from 'node:http';
import { appendFile, cp, mkdir, mkdtemp, rm, writeFile } from 'node:fs/promises';
import { tmpdir } from 'node:os';
import { resolve } from 'node:path';
import { createInterface } from 'node:readline';
import { chromium, expect } from '@playwright/test';
import { WorkbenchBrowserUse } from '../../clients/electron/src/main/browser-use/chrome-relay.ts';
import { projectSourceCommand } from '../../clients/electron/src/main/browser-use/chrome-sidebar.ts';
import { EXTENSION_ID } from '../../packages/chrome-extension/src/protocol.ts';

const root = await mkdtemp(resolve(tmpdir(), 'pero-sidepanel-'));
const settings = resolve(root, 'settings.json');
const project = { id: 'observatory', title: 'Observatory', goal: '', workspace: null };
const otherProject = { ...project, id: 'other-project', title: 'Another Project' };
await writeFile(settings, JSON.stringify({ workbench: { research_projects: [project, otherProject] } }));
await writeFile(resolve(root, 'agents.json'), '[]');
let host, hostExit, hostError = '';
const pending = new Map();
function startHost() {
  host = spawn(process.env.PERO_COLLECTOR_HOST || resolve('target/debug/pero-host'), ['--stdio'], {
    cwd: root,
    env: { ...process.env, PERO_SETTINGS_PATH: settings, PERO_HISTORY_PATH: resolve(root, 'history.jsonl'),
      PERO_APPS_ROOT: resolve(root, 'apps'), PERO_AGENTS_FILE: resolve(root, 'agents.json'),
      PERO_BUILTIN_APPS: '', PERO_REQUIRED_APPS: '' },
    stdio: ['pipe', 'pipe', 'pipe'],
  });
  hostExit = once(host, 'exit');
  host.stderr.on('data', chunk => { hostError += chunk; });
  createInterface({ input: host.stdout }).on('line', line => {
    const event = JSON.parse(line);
    if (event.kind === 'project_sources_result') pending.get(event.request_id)?.(event.data);
  });
}
async function stopHost() {
  if (!host) return;
  host.stdin.end();
  const [code, signal] = await hostExit;
  host = undefined;
  assert.deepEqual([code, signal], [0, null], hostError);
}
async function projectRequest(request, expectOk = true) {
  const request_id = randomUUID();
  const data = await new Promise((resolve, reject) => {
    const timer = setTimeout(() => { pending.delete(request_id); reject(new Error(hostError || 'Project source request timed out')); }, 10000);
    pending.set(request_id, value => { clearTimeout(timer); pending.delete(request_id); resolve(value); });
    host.stdin.write(JSON.stringify({ method: 'project_sources', request_id, request }) + '\n');
  });
  assert.equal(data.ok, expectOk, JSON.stringify(data));
  return expectOk ? data.value : data.error;
}
const output = resolve('test-results/chrome-sidebar');
await mkdir(output, { recursive: true });
const thread = 'acceptance';
let selectedThread = thread;
const chats = new Map([[thread, 'Browser acceptance'], ['second-chat', 'Second chat']]);
const messages = [];
const composer = { text: '', model: 'one', models: [['one','One'],['two','Two']], references: [], items: [] };
let saved, savedProjectRequest, loseProjectReply = true;
const owner = new WorkbenchBrowserUse({ tool: { description: '' } }, async () => selectedThread, root,
  async (_sessionId, request, check) => {
    const source = projectSourceCommand(request);
    if (source) {
      check();
      if (source.kind === 'save') savedProjectRequest = source;
      const value = await projectRequest(source);
      if (source.kind === 'save' && loseProjectReply) {
        loseProjectReply = false;
        owner.relay.revoke(thread);
      }
      return value;
    }
    if (request.kind === 'create') {
      selectedThread = 'new-chat';
      chats.set(selectedThread, 'New chat');
    }
    if (request.kind === 'select') {
      assert(chats.has(request.id));
      selectedThread = request.id;
    }
    if (request.kind === 'edit') {
      assert.equal(composer.text, request.before);
      const bytes = Buffer.from(composer.text);
      composer.text = bytes.subarray(0,request.start).toString() + request.insert + bytes.subarray(request.end).toString();
    }
    if (request.kind === 'model') composer.model = request.id;
    if (request.kind === 'submit') {
      assert.equal(request.text, composer.text);
      messages.push({ role: 'user', text: request.text });
      composer.text = '';
    }
    if (request.kind === 'collect') {
      saved = request;
      return { artifactReceipt: { id: 'reviewed-source' } };
    }
    return { sessionId: selectedThread, title: chats.get(selectedThread) ?? 'Browser acceptance', workspace: root, projectCollector: true, messages, composer,
      sessions: [...chats].map(([id, title]) => ({ id, title })) };
  });
const site = createServer((_req, res) => {
  res.setHeader('Content-Type', 'text/html');
  res.end('<title>Collector fixture</title><main>Amber observatory <input value="private field"></main>');
});
owner.relay.attach(site);
await new Promise(resolve => site.listen(0, '127.0.0.1', resolve));
const extension = resolve(root, 'unpacked-extension');
const origin = 'chrome-extension://' + EXTENSION_ID;
let chrome;
try {
  await cp(resolve('target/chrome-extension'), extension, { recursive: true });
  await appendFile(resolve(extension, 'service-worker.js'), '\nglobalThis.testSaveFromMenu = saveFromMenu;\n');
  startHost();
  const executable = process.env.PERO_CHROME_EXECUTABLE;
  chrome = await chromium.launchPersistentContext(root, { executablePath: executable || chromium.executablePath(), headless: false,
    ignoreDefaultArgs: executable ? ['--disable-extensions'] : undefined,
    args: executable ? ['--enable-unsafe-extension-debugging']
      : ['--load-extension=' + extension, '--disable-extensions-except=' + extension] });
  if (executable) {
    const devtools = await chrome.browser().newBrowserCDPSession();
    const { id } = await devtools.send('Extensions.loadUnpacked', { path: extension });
    assert.equal(id, EXTENSION_ID);
    const { product } = await devtools.send('Browser.getVersion');
    console.log(product);
    await devtools.detach();
  }
  const target = chrome.pages()[0];
  const url = 'http://127.0.0.1:' + site.address().port + '/';
  await target.goto(url);
  const panel = await chrome.newPage();
  await panel.goto(origin + '/sidepanel.html');
  await panel.getByRole('textbox', { name: 'Message Pero' }).fill('Chrome sidebar message');
  await expect(panel.getByRole('button', { name: 'Send message' })).toBeDisabled();
  await panel.reload();
  await expect(panel.getByRole('textbox', { name: 'Message Pero' })).toHaveValue('Chrome sidebar message');
  const tabsBeforePairing = chrome.pages().length;
  const rejectedPairing = await chrome.newPage();
  await rejectedPairing.goto(origin + '/relay.html#' + new URLSearchParams({ pair: '{invalid', close: '1' }));
  await expect(rejectedPairing.getByRole('alert')).toBeVisible();
  await expect(rejectedPairing.getByRole('button', { name: 'Open Pero sidebar' })).toBeVisible();
  await expect(rejectedPairing.getByRole('button', { name: 'Pair with Pero' })).toBeHidden();
  assert.equal(chrome.pages().length, tabsBeforePairing + 1, 'A failed pairing should leave its error visible');
  await rejectedPairing.close();
  const review = await chrome.newPage();
  const pairing = await owner.relay.pairing('Browser acceptance');
  const handedOff = review.waitForEvent('close');
  await review.goto(origin + '/relay.html#' + new URLSearchParams({ pair: pairing, close: '1' }), { waitUntil: 'commit' });
  await handedOff;
  assert.equal(chrome.pages().length, tabsBeforePairing, 'The Native pairing tab should close after connection');
  assert.equal(owner.relay.status(thread).state, 'connected');
  const worker = chrome.serviceWorkers()[0] ?? await chrome.waitForEvent('serviceworker');
  await expect(panel.getByRole('textbox', { name: 'Message Pero' })).toHaveValue('Chrome sidebar message');
  await panel.getByLabel('Model', {exact:true}).selectOption('two');
  await expect.poll(() => composer.model).toBe('two');
  await panel.getByRole('button', { name: 'Send message' }).click();
  await expect(panel.locator('.bubble')).toContainText('Chrome sidebar message');
  await panel.setViewportSize({ width: 420, height: 760 });
  await target.bringToFront();
  await panel.getByRole('button', { name: 'Tab screenshot', exact: true }).evaluate(button => button.click());
  const removeScreenshot = panel.getByRole('button', { name: 'Remove Tab screenshot.png' });
  await expect(removeScreenshot).toBeVisible();
  await panel.screenshot({ path: resolve(output, 'testing-chat.png') });
  await removeScreenshot.click();
  await expect(panel.getByRole('button', { name: 'Send message' })).toBeDisabled();
  await panel.getByRole('button', { name: 'More' }).click();
  await panel.getByRole('menuitem', { name: 'Collector' }).click();
  await expect(panel.locator('#collector-capture')).toBeEnabled();
  await target.bringToFront();
  await panel.locator('#collector-capture').evaluate(button => button.click());
  await expect(panel.locator('#collector-content')).toHaveValue('Amber observatory');
  await panel.locator('#collector-reason').fill('Review destination');
  await panel.locator('#collector-save').click();
  await expect(panel.locator('#collector-receipt')).toContainText('reviewed-source');
  await panel.screenshot({ path: resolve(output, 'testing-collector.png') });
  assert.equal(saved.url, url);
  assert.equal(saved.reason, 'Review destination');
  assert.equal(saved.content, 'Amber observatory');

  await panel.locator('#collector-another').click();
  await target.evaluate(() => {
    const aside = document.createElement('aside');
    aside.textContent = 'Page-only note';
    document.querySelector('main').append(aside);
  });
  const sourceTab = await worker.evaluate(async targetUrl => (await chrome.tabs.query({ url: targetUrl }))[0].id, url);
  await target.bringToFront();
  await panel.goto('about:blank');
  await panel.goto(origin + `/collector.html#tab=${sourceTab}&scope=page`);
  await expect(panel.locator('#collector-capture-scope')).toHaveValue('page');
  await expect(panel.locator('#collector-content')).toHaveValue(/Page-only note/);
  await expect(panel.locator('#collector-capture')).toBeEnabled();
  await target.locator('main').evaluate(main => {
    const range = document.createRange();
    range.selectNodeContents(main.firstChild);
    getSelection().removeAllRanges();
    getSelection().addRange(range);
  });
  assert.equal((await target.evaluate(() => getSelection().toString())).trim(), 'Amber observatory');
  await target.bringToFront();
  await panel.goto('about:blank');
  await panel.goto(origin + `/collector.html#tab=${sourceTab}&scope=selection`);
  await expect(panel.locator('#collector-capture-scope')).toHaveValue('selection');
  await expect(panel.locator('#collector-editor')).toBeVisible();
  await expect(panel.locator('#collector-content')).toHaveValue('Amber observatory');
  await panel.getByLabel('Save to').selectOption(project.id);
  await panel.locator('#collector-title').fill('Observatory 摘录');
  await panel.locator('#collector-content').fill('Amber observatory 🌱');
  await panel.locator('#collector-reason').fill('Record the observation');
  await panel.locator('#collector-question').fill('Which source supports it?');
  const exported = await panel.locator('#collector-final-preview').textContent();
  await panel.locator('#collector-save').click();
  await expect(panel.getByRole('heading', { name: 'Unconfirmed Project save' })).toBeVisible();
  await expect(panel.locator('#collector-capture')).toBeDisabled();
  await expect(panel.locator('#collector-editor')).toBeHidden();
  await panel.screenshot({ path: resolve(output, 'pending-project-collector.png') });
  assert.equal(savedProjectRequest.projectId, project.id);
  const { id } = savedProjectRequest.source;
  const { sources: [receipt] } = await projectRequest({ kind: 'list', projectId: project.id });
  assert.equal(receipt.id, id);
  assert.equal(receipt.scope, 'selection');
  assert.equal(receipt.url, url);
  assert.equal(receipt.sha256, createHash('sha256').update(exported).digest('hex'));
  await target.goto(url + '?later');
  await panel.reload();
  await expect(panel.getByRole('heading', { name: 'Unconfirmed Project save' })).toBeVisible();
  selectedThread = 'another-conversation';
  const wrong = await chrome.newPage();
  await wrong.goto(origin + '/relay.html#' + new URLSearchParams({ pair: await owner.relay.pairing('Another session') }));
  await expect(wrong.locator('#status')).toContainText('Connected');
  await panel.getByRole('button', { name: 'Recover save' }).click();
  await expect(panel.getByRole('alert')).toContainText('Pair the original conversation');
  await expect(panel.getByRole('heading', { name: 'Unconfirmed Project save' })).toBeVisible();
  selectedThread = thread;
  await stopHost();
  startHost();
  const recovery = await chrome.newPage();
  await recovery.goto(origin + '/relay.html#' + new URLSearchParams({ pair: await owner.relay.pairing('Recovered session') }));
  await expect(recovery.locator('#status')).toContainText('Connected');
  await panel.getByRole('button', { name: 'Recover save' }).click();
  await expect(panel.locator('#collector-receipt')).toContainText('Saved to Project · Observatory');
  await expect(panel.getByRole('heading', { name: 'Unconfirmed Project save' })).toBeHidden();
  await panel.screenshot({ path: resolve(output, 'testing-project-collector.png') });
  assert.deepEqual(await projectRequest({ kind: 'list', projectId: project.id }), { sources: [receipt] });
  await panel.reload();
  await expect(panel.locator('#collector-capture')).toBeEnabled();
  await expect(panel.getByRole('heading', { name: 'Unconfirmed Project save' })).toBeHidden();
  assert.deepEqual((await projectRequest(savedProjectRequest)).sourceReceipt, receipt);
  assert.match(await projectRequest({ ...savedProjectRequest, source: { ...savedProjectRequest.source, content: 'Different text' } }, false), /different content/);
  assert.deepEqual(await projectRequest({ kind: 'list', projectId: otherProject.id }), { sources: [] });
  await projectRequest({ kind: 'read', projectId: otherProject.id, id }, false);
  await projectRequest({ ...savedProjectRequest, projectId: '../unavailable-project' }, false);
  await projectRequest({ ...savedProjectRequest, source: { ...savedProjectRequest.source, id: randomUUID(), content: '研'.repeat(5600) } }, false);
  const { source } = await projectRequest({ kind: 'read', projectId: project.id, id });
  assert.deepEqual(source.source, savedProjectRequest.source);
  assert.equal(source.sha256, receipt.sha256);
  const earlierDefault = JSON.stringify([project.id, null, null]);
  const defaultKey = JSON.stringify([otherProject.id, null, null]);
  const toolbarURL = origin + '/toolbar.html';
  assert.equal(await worker.evaluate(() => chrome.action.getPopup({})), toolbarURL);
  await target.bringToFront();
  const devtools = await chrome.newCDPSession(target);
  await worker.evaluate(() => chrome.action.openPopup());
  let popup;
  await expect.poll(async () => {
    const { targetInfos } = await devtools.send('Target.getTargets');
    popup = targetInfos.find(target => target.url === toolbarURL);
    return !!popup;
  }).toBe(true);
  await devtools.send('Target.closeTarget', { targetId: popup.targetId });
  await devtools.detach();

  // Keep a toolbar document open for disconnect and recovery transitions.
  const toolbar = await chrome.newPage();
  await toolbar.addInitScript(sourceId => {
    if (!location.pathname.endsWith('/toolbar.html')) return;
    chrome.tabs.query = async () => [await chrome.tabs.get(sourceId)];
  }, sourceTab);
  await toolbar.goto(toolbarURL);
  await toolbar.setViewportSize({ width: 320, height: 190 });
  const picker = toolbar.getByLabel('Default Project');
  await expect(toolbar.getByRole('button', { name: 'Save page' })).toBeDisabled();
  await picker.selectOption(earlierDefault);
  await picker.selectOption(defaultKey);
  await toolbar.reload();
  await expect(picker).toHaveValue(defaultKey);
  await toolbar.screenshot({ path: resolve(output, 'bookmark-toolbar.png') });

  async function menuClick(fields) {
    await worker.evaluate(async ({ sourceTab, fields }) => {
      await chrome.contextMenus.update('save-to-pero', {});
      const tab = await chrome.tabs.get(sourceTab);
      await globalThis.testSaveFromMenu({ menuItemId: 'save-to-pero', pageUrl: tab.url, ...fields }, tab);
    }, { sourceTab, fields });
  }
  const linkedUrl = url + 'issue/308#details';
  const tabsBefore = chrome.pages().length;
  await menuClick({ linkUrl: linkedUrl });
  assert.equal(await worker.evaluate(tabId => chrome.action.getBadgeText({ tabId }), sourceTab), '✓');
  assert.equal(chrome.pages().length, tabsBefore, 'Quick save should leave the browser window undisturbed');
  const [bookmark] = (await projectRequest({ kind: 'list', projectId: otherProject.id })).sources;
  assert.equal(bookmark.url, linkedUrl);
  assert.equal(bookmark.scope, 'bookmark');

  await toolbar.getByRole('button', { name: 'Save page' }).click();
  await expect(toolbar.getByRole('status')).toHaveText('Saved to Another Project');
  await expect.poll(async () => (await projectRequest({ kind: 'list', projectId: otherProject.id })).sources.length).toBe(2);
  owner.relay.revoke(thread);
  await expect(toolbar.getByRole('alert')).toContainText('Pair Chrome');
  const tabsOffline = chrome.pages().length;
  await menuClick({ selectionText: 'Amber observatory 🌱' });
  assert.equal(chrome.pages().length, tabsOffline);
  assert.equal(await worker.evaluate(tabId => chrome.action.getBadgeText({ tabId }), sourceTab), '!');
  assert.equal((await projectRequest({ kind: 'list', projectId: otherProject.id })).sources.length, 2);
  await toolbar.reload();
  await expect(toolbar.getByRole('status')).toHaveText('Collector fixture');
  await toolbar.screenshot({ path: resolve(output, 'bookmark-toolbar-disconnected.png') });

  const reconnected = await chrome.newPage();
  await reconnected.goto(origin + '/relay.html#' + new URLSearchParams({ pair: await owner.relay.pairing('Reconnected session') }));
  await expect(reconnected.locator('#status')).toContainText('Connected');
  await expect(picker).toHaveValue(defaultKey);
  await toolbar.getByRole('button', { name: 'Save selection' }).click();
  await expect(toolbar.getByRole('status')).toHaveText('Saved to Another Project');
  const selection = (await projectRequest({ kind: 'list', projectId: otherProject.id })).sources.find(
    source => source.scope === 'selection');
  const savedSelection = await projectRequest({ kind: 'read', projectId: otherProject.id, id: selection.id });
  assert.equal(savedSelection.source.source.content, 'Amber observatory 🌱');
  assert.equal(savedSelection.source.source.url, url + '?later');
  assert.deepEqual(await projectRequest({ kind: 'list', projectId: project.id }), { sources: [receipt] });
  // The toolbar may still show A after another extension page has replaced the pending save with B.
  const pendingSave = title => ({
    sessionId: thread, quickTabId: sourceTab,
    request: { kind: 'collect', url, title, content: '', reason: '', question: '',
      project: { id: otherProject.id, captureId: randomUUID(), scope: 'bookmark', truncated: false, capturedAt: Date.now() } },
  });
  const pendingA = pendingSave('Old pending save');
  const pendingB = pendingSave('New pending save');
  const replacePending = pending => worker.evaluate(pendingProjectSourceSave =>
    chrome.storage.session.set({ pendingProjectSourceSave }), pending);
  for (const button of ['Recover save', 'Discard pending save']) {
    await replacePending(pendingA);
    await toolbar.reload();
    await expect(toolbar.getByRole('status')).toHaveText('Unconfirmed save · Old pending save');
    await replacePending(pendingB);
    await toolbar.getByRole('button', { name: button }).click();
    await expect(toolbar.getByRole('alert')).toContainText('The pending save changed.');
    await expect(toolbar.getByRole('status')).toHaveText('Unconfirmed save · New pending save');
    assert.equal(await worker.evaluate(async () =>
      (await chrome.storage.session.get('pendingProjectSourceSave')).pendingProjectSourceSave.request.project.captureId),
    pendingB.request.project.captureId);
  }
  assert.equal((await projectRequest({ kind: 'list', projectId: otherProject.id })).sources.length, 3);
  await toolbar.getByRole('button', { name: 'Discard pending save' }).click();
  await expect(toolbar.getByRole('button', { name: 'Save page' })).toBeEnabled();
  await toolbar.getByRole('button', { name: 'Open chat' }).click();
  await expect.poll(() => worker.evaluate(async () =>
    (await chrome.runtime.getContexts({ contextTypes: ['SIDE_PANEL'] })).length)).toBe(1);
  const browserTabs = () => worker.evaluate(async () => (await chrome.tabs.query({})).length);
  const browserWindows = () => worker.evaluate(async () => (await chrome.windows.getAll()).length);
  const chat = await chrome.newPage();
  await chat.goto(origin + '/sidepanel.html');
  const tabsBeforeSwitch = await browserTabs();
  const windowsBeforeSwitch = await browserWindows();
  await expect(chat.locator('#session-label')).toHaveText('Browser acceptance');
  await chat.getByRole('button', { name: 'Start a new chat' }).click();
  await expect(chat.locator('#session-label')).toHaveText('New chat');
  await expect.poll(() => owner.relay.status('new-chat').state).toBe('connected');
  assert.equal(owner.relay.paired(thread), false);
  await chat.getByRole('button', { name: 'Conversation history' }).click();
  await chat.getByRole('option', { name: 'Second chat' }).click();
  await expect(chat.locator('#session-label')).toHaveText('Second chat');
  await expect.poll(() => owner.relay.status('second-chat').state).toBe('connected');
  assert.equal(owner.relay.paired('new-chat'), false);
  assert.equal(await browserTabs(), tabsBeforeSwitch);
  assert.equal(await browserWindows(), windowsBeforeSwitch);

  await chat.setViewportSize({ width: 345, height: 670 });
  await chat.getByRole('button', { name: 'More' }).click();
  await chat.getByRole('menuitem', { name: 'Browser connection' }).click();
  await expect(chat.locator('#relay-status')).toContainText('Connected');
  await chat.getByRole('button', { name: 'Disconnect Chrome' }).click();
  await expect(chat.locator('#relay-status')).toHaveText('Disconnected');
  await expect.poll(() => owner.relay.status('second-chat').state).toBe('disconnected');
  await chat.screenshot({ path: resolve(output, 'sidebar-pairing.png') });
  const manualCode = await owner.relay.pairing('Second chat');
  await chat.getByLabel('Pairing code').fill(manualCode);
  await chat.getByRole('button', { name: 'Pair with Pero' }).click();
  await expect(chat.locator('#relay-status')).toContainText('Connected · Second chat');
  await expect(chat.locator('#session-label')).toHaveText('Second chat');
  await chat.screenshot({ path: resolve(output, 'sidebar-connection.png') });
  assert.equal(await browserTabs(), tabsBeforeSwitch);
  assert.equal(await browserWindows(), windowsBeforeSwitch);
  console.log('Verified sidebar chat handoffs, pairing and disconnect without extra tabs, plus Native pairing tab closure and project bookmark recovery.');
} finally {
  owner.relay.close();
  await chrome?.close();
  site.close();
  await stopHost();
  await rm(root, { recursive: true, force: true });
}
