import { NotebookInspector } from './notebook-inspector.ts';
import { BrowserDeveloperMode } from './browser-use/diagnostics.ts';
import type { ShortcutMenu } from '../../../../protocol/generated/shortcuts';
import { embeddedShortcut } from './shortcuts';
import { HarnessPreferences } from './harness-settings';
import {ConversationContentRead} from '../../../../packages/content-source/index.ts';
import { app, BrowserWindow, ipcMain, Menu, protocol, nativeTheme, net, dialog, shell, globalShortcut, safeStorage, clipboard } from 'electron';
import { spawn, type ChildProcessWithoutNullStreams } from 'node:child_process';
import { createInterface } from 'node:readline';
import { existsSync, mkdirSync, readFileSync, realpathSync, statSync } from 'node:fs';
import { createHash, randomUUID } from 'node:crypto';
import { resolve, sep, delimiter, dirname, basename } from 'node:path';
import { pathToFileURL } from 'node:url';
import { normalizeLocale, translate, type Locale, type MessageKey } from '../../../../resources/locales';
import { RemoteAdapter, RemoteRequestError, type StoredRemoteConnection } from './remote';
import { DesktopApps } from './apps';
import { confirmDoclingSetup } from './docling-runtime-dialog.ts';
import { confirmReproduction } from './reproduction-approval.ts';
import {WebPages} from './web-pages';
import {BrowserUse} from './browser-use/browser-use.ts';
import { cloudBrowserRequest } from './browser-use/cloud-use.ts';
import { WorkbenchBrowserUse } from './browser-use/chrome-relay.ts';
import { BrowserSiteToolsMode } from './browser-use/site-tool-session.ts';
import {McpHost} from './mcp-host.ts';
import {McpSessionRpc} from './mcp-session-rpc.ts';
import {McpSessionPanels} from './mcp-session-panels.ts';
import {z} from 'zod';
import { DesktopContributions } from './contributions';
import { LocalExecutionController } from './local-execution';
import { DesktopAppUse } from './app-use-mcp';
import { ConversationRepl } from './repl/repl.ts';
import { startJavaScriptRepl } from './repl/javascript.ts';
import { HostArtifactDelivery } from './artifact-delivery.ts';
import { DesktopComputer } from './computer';
import { computerPermissions } from './computer-electron';
import { LinuxDesktopWindow, linuxDesktopSurface } from './linux-desktop-window.ts';
import { openSshHost, readSshHostProfile } from './ssh-host.ts';
import { backgroundTest, testWindowOptions } from './test-display';
import { prepareWorkbenchHome } from './home.ts';
import { bindAppFrameEditing } from './frame-editing.ts';
import { HostConnectors } from '../../../../packages/connectors/src/host.mjs';
import { ConnectorSecretStore } from './connector-secrets.ts';
import { ConnectorMcp } from '../../../../packages/connectors/src/mcp.ts';

// Register before ready so macOS cannot deliver the callback before the listener.
// pero://connect/ completes sign-in; pero://tasks/<id> opens a Cloud task from the task square.
const deepLink = (value: string) => value.startsWith('pero://connect/') || value.startsWith('pero://tasks/');
let pendingDeepLink: string | undefined;
let acceptDeepLink: ((url: string) => void) | undefined;
app.on('open-url', (event, url) => {
  event.preventDefault();
  if (!deepLink(url)) return;
  if (acceptDeepLink) acceptDeepLink(url); else pendingDeepLink = url;
});
// Development profiles are independent; packaged launches share one app instance.
app.on('second-instance', (_event, argv) => {
  const url = argv.find(deepLink);
  if (url && acceptDeepLink) acceptDeepLink(url);
});
protocol.registerSchemesAsPrivileged(['pero', 'pero-app', 'pero-html'].map(scheme => ({ scheme, privileges: { standard: true, secure: true, supportFetchAPI: true } })));
const sshProfilePath = process.env.PERO_REMOTE_HOST_PROFILE;
if (sshProfilePath && !process.env.PERO_DESKTOP_DATA_DIR) {
  const profileId = createHash('sha256').update(sshProfilePath).digest('hex').slice(0, 24);
  process.env.PERO_DESKTOP_DATA_DIR = resolve(app.getPath('userData'), 'remote-hosts', profileId);
}
if (process.env.PERO_DESKTOP_DATA_DIR) {
  mkdirSync(process.env.PERO_DESKTOP_DATA_DIR, { recursive: true });
  app.setPath('userData', process.env.PERO_DESKTOP_DATA_DIR);
}
if (app.isPackaged && !app.requestSingleInstanceLock()) app.quit();
const distributionRoot = resolve(__dirname, '../..');
const fromSource = basename(resolve(__dirname, '..')) === 'electron';
const root = fromSource ? resolve(distributionRoot, '..') : distributionRoot;
let window: BrowserWindow;
let closeWorkspaceForQuit: (() => Promise<void>) | undefined;
let host: ChildProcessWithoutNullStreams;
let ready = false;
let appUse: DesktopAppUse | undefined;
let browserUse: BrowserUse | undefined;
let webPages:WebPages|undefined;
let mcpHost:McpHost|undefined;
let mcpReady:Promise<void>|undefined;
let mcpSessions:McpSessionPanels|undefined;
let connectorMcp: ConnectorMcp | undefined;
const mcpRequests=new Map<string,{request_id:string;thread:string|undefined;mode:'session'|'standalone';call?:{server:string;generation:number;tool_call:string}}>();
const mcpSessionScope=z.object({thread_id:z.string().min(1),incarnation:z.number().int().nonnegative(),revision:z.number().int().nonnegative()}).strict();
const mcpOriginalCall=z.object({server:z.string().min(1),generation:z.number().int().nonnegative(),tool_call:z.string().min(1)});
const mcpRpc=new McpSessionRpc(request=>{
  if(!ready||!host?.stdin.writable)throw new Error('The local runtime is unavailable');
  host.stdin.write(JSON.stringify(request)+'\n');
});
let computer: DesktopComputer | undefined;
let linuxDesktop: LinuxDesktopWindow | undefined;
let sshProfile: ReturnType<typeof readSshHostProfile> | undefined;
let locale: Locale = 'en';
const t = (key: MessageKey) => translate(locale, key);
let localExecution: LocalExecutionController | undefined;
const send = (event: object) => {
  if ((event as {kind?: string}).kind === 'remote_state') localExecution?.sync();
  if ((event as {kind?: string}).kind === 'computer_state') linuxDesktop?.publish();
  if (window && !window.isDestroyed()) window.webContents.send('pero:event', event);
};
const artifactDelivery = new HostArtifactDelivery(request => {
  if (!ready || !host?.stdin.writable) throw new Error('The local runtime is unavailable');
  host.stdin.write(JSON.stringify(request) + '\n');
});
const apps = new DesktopApps(request => {
  if (!ready || !host?.stdin.writable) throw new Error('The local runtime is unavailable');
  host.stdin.write(JSON.stringify(request) + '\n');
}, send, async () => {
  const selected = await dialog.showOpenDialog(window, { properties: ['openDirectory'] });
  return selected.canceled ? undefined : selected.filePaths[0];
},async(name,token)=>{if(!appUse)throw new Error('App input unavailable');return appUse.input(name,token);},
sessionId => appUse?.authority.command({ action: 'cancel', thread_id: sessionId }),
(summary, signal) => confirmReproduction(window, summary, signal),
(summary, signal, operation) => confirmDoclingSetup(window, summary, signal, operation),
(summary, signal, scope) => confirmReproduction(window, summary, signal, scope === 'project' ? 'project' : true));
apps.artifactSnapshot = artifactDelivery.resolveSnapshot;
let harness: HarnessPreferences;
let runtimeSettingsPath = '';
const preferenceWrites = new Map<string, { resolve(): void; reject(error: Error): void; timer: ReturnType<typeof setTimeout> }>();
async function savePreference(method: 'settings.remote' | 'settings.computer' | 'settings.computer.application' | 'settings.harness', fields: object): Promise<void> {
  for (let i = 0; i < 100 && !ready; i++) await new Promise(resolveWait => setTimeout(resolveWait, 20));
  if (!ready || !host?.stdin.writable) throw new Error('The local runtime is unavailable. Reopen Desktop and reconnect.');
  const id = `settings-${randomUUID()}`;
  return new Promise((resolveWrite, rejectWrite) => {
    const timer = setTimeout(() => { preferenceWrites.delete(id); rejectWrite(new Error('Saving the connection timed out. Retry after checking the local runtime.')); }, 5000);
    preferenceWrites.set(id, { resolve: resolveWrite, reject: rejectWrite, timer });
    host.stdin.write(JSON.stringify({ method, id, ...fields }) + '\n', error => {
      if (!error) return;
      clearTimeout(timer); preferenceWrites.delete(id);
      rejectWrite(new Error('The local runtime could not save the connection. Retry connecting.'));
    });
  });
}
function rejectPreferenceWrites() {
  for (const pending of preferenceWrites.values()) {
    clearTimeout(pending.timer); pending.reject(new Error('The local runtime stopped before saving the connection. Reopen Desktop and retry.'));
  }
  preferenceWrites.clear();
}
const remote = new RemoteAdapter(send, {
  load: () => {
    if (!runtimeSettingsPath) return undefined;
    try {
      if (statSync(runtimeSettingsPath).size > 64 * 1024) throw new Error('Runtime settings exceed limit');
      const value = JSON.parse(readFileSync(runtimeSettingsPath, 'utf8'));
      if (!value || typeof value !== 'object' || Array.isArray(value)) throw new Error('Invalid runtime settings');
      return Object.hasOwn(value, 'remote_connection') ? value.remote_connection : undefined;
    } catch (error) { if ((error as NodeJS.ErrnoException).code === 'ENOENT') return undefined; throw error; }
  },
  save: connection => savePreference('settings.remote', {connection}),
});
const contributions = new DesktopContributions(send, {
  request: (path, method, body) => remote.contributionRequest(path, method, body),
  identity: () => remote.contributionIdentity,
  host: request => {
    if (!ready || !host?.stdin.writable) throw new Error('The local runtime is unavailable. Reopen Desktop.');
    host.stdin.write(JSON.stringify(request) + '\n');
  },
  chooseParent: async () => {
    const selected = await dialog.showOpenDialog(window, { title: t('contribution.choose_parent'), properties: ['openDirectory', 'createDirectory'] });
    return selected.canceled ? undefined : selected.filePaths[0];
  },
});
const event = (kind: string, message_key: MessageKey) => ({ version: 1, kind, request_id: null, text: '', message_key });
const changeLocale = (value: string) => {
  if (!ready || !['en', 'zh-CN'].includes(value)) throw new Error('Invalid locale');
  host.stdin.write(JSON.stringify({ method: 'settings.locale', locale: value }) + '\n');
};
let shortcutMenu: ShortcutMenu = {entries:[]};
async function allowBrowserUse() {
  const browser = browserUse;
  try {
    const tab = webPages?.focusedBrowserTab(t('browser_use.authorized'));
    const candidate = tab && browser?.candidate(tab);
    const thread = await appUse?.authority.selectedOrdinaryConversation();
    if (!browser || !tab || !candidate || !thread) throw new Error(t('browser_use.select_tab_and_chat'));
    const answer = await dialog.showMessageBox(window, {
      type: 'question', message: t('browser_use.allow_tab'),
      detail: [candidate.origin, candidate.title, '', t('browser_use.grant_detail'),
        ...(sshProfile ? [t('browser_use.ssh_grant_detail'), sshProfile.host] : [])].join('\n'),
      buttons: [t('browser_use.deny'), t('browser_use.allow')], defaultId: 0, cancelId: 0,
    });
    if (answer.response !== 1) return;
    if (webPages?.focusedBrowserTab()?.contents !== tab.contents ||
        await appUse?.authority.selectedOrdinaryConversation() !== thread) throw new Error(t('browser_use.select_tab_and_chat'));
    browser.allow(thread, tab, candidate.origin);
  } catch (error) {
    if (!window.isDestroyed()) await dialog.showMessageBox(window, {
      type: 'info', message: t('browser_use.unavailable'), detail: error instanceof Error ? error.message : String(error),
    });
  }
}
async function shareBrowserWithCloudRun(engine: 'embedded' | 'chrome') {
  try {
    const browser = browserUse, files = appUse?.inputs;
    const tab = engine === 'embedded' ? webPages?.focusedBrowserTab(t('browser_use.cloud_active')) : undefined;
    const page = tab && browser?.candidate(tab);
    const chrome = appUse?.browser?.relay;
    const chromeTab = engine === 'chrome' ? await chrome?.activeTabForCloud() : undefined;
    const target = page ?? chromeTab;
    const run = remote.browserRun();
    if (!run || !files || !target) throw new Error(t(engine === 'chrome' ? 'browser_use.cloud_select_chrome' : 'browser_use.cloud_select'));
    const capability = await remote.browserShareReady(run);
    if (!capability) throw new Error(t('browser_use.cloud_not_ready'));
    const answer = await dialog.showMessageBox(window, {
      type: 'question', message: t('browser_use.cloud_confirm'),
      detail: [run.title, run.url, target.title, target.origin, '', t('browser_use.cloud_detail'),
        ...(capability.screenshots ? [t('browser_use.cloud_screenshots')] : [])].join('\n'),
      buttons: [t('browser_use.deny'), t('browser_use.allow')], defaultId: 0, cancelId: 0,
    });
    if (answer.response !== 1) return;
    const share = `cloud:${run.runId}:${randomUUID()}`;
    if (chromeTab && chrome) {
      const prepared = await chrome.prepareCloudShare(chromeTab, share, capability.screenshots, files);
      if (!prepared) throw new Error(t('browser_use.cloud_tab_changed'));
      await remote.shareBrowser(run, prepared.grant, prepared.call);
    } else if (browser && tab && page) {
      const attachment = await remote.shareBrowser(run, () => {
        if (webPages?.focusedBrowserTab()?.contents !== tab.contents) throw new Error(t('browser_use.cloud_select'));
        return browser.allow(share, tab, page.origin, capability.screenshots);
      }, (input, signal) => browser.call(share, cloudBrowserRequest(input, tab.id, capability.screenshots), signal, files));
      void attachment.closed.then(() => browser.revoke(share));
    }
  } catch (error) {
    if (!window.isDestroyed()) await dialog.showMessageBox(window, {
      type: 'info', message: t('browser_use.unavailable'), detail: error instanceof Error ? error.message : String(error),
    });
  }
}
async function pairChrome() {
  try {
    if (!appUse?.browser) throw new Error(t('browser_use.unavailable'));
    const label = sshProfile ? `SSH · ${sshProfile.host}` : t('browser_use.chrome_selected_chat');
    if (sshProfile) {
      const thread = await appUse.authority.selectedOrdinaryConversation();
      if (!thread) throw new Error(t('browser_use.select_tab_and_chat'));
      const answer = await dialog.showMessageBox(window, {
        type: 'question', message: t('browser_use.ssh_pair_chrome'),
        detail: [sshProfile.host, '', t('browser_use.ssh_pair_detail')].join('\n'),
        buttons: [t('browser_use.deny'), t('browser_use.allow')], defaultId: 0, cancelId: 0, noLink: true,
      });
      if (answer.response !== 1) return;
      clipboard.writeText(await appUse.browser.relay.pairing(label, thread));
    } else {
      clipboard.writeText(await appUse.browser.relay.pairing(label));
    }
    await dialog.showMessageBox(window, { type: 'info', message: t('browser_use.chrome_copied') });
  } catch (error) {
    if (!window.isDestroyed()) await dialog.showMessageBox(window, {
      type: 'info', message: t('browser_use.unavailable'), detail: error instanceof Error ? error.message : String(error),
    });
  }
}
async function showChromeConnection() {
  const thread = await appUse?.authority.selectedOrdinaryConversation();
  if (!appUse?.browser || !thread) return;
  const state = appUse.browser.relay.status(thread);
  if (!window.isDestroyed()) await dialog.showMessageBox(window, {
    type: 'info', message: t(`browser_use.chrome_status_${state.state}`),
    detail: 'message' in state ? state.message : undefined,
  });
}
async function manageChromeSites() {
  const relay = appUse?.browser?.relay;
  const access = relay?.siteAccess;
  if (!relay || !access || window.isDestroyed()) return;
  const rules = Object.entries(await access.rules()).sort(([left], [right]) => left.localeCompare(right));
  const { response } = await dialog.showMessageBox(window, {
    type: 'info', message: t('browser_use.site_settings'),
    detail: rules.length ? rules.map(([origin, rule]) => `${origin} · ${t(`browser_use.site_rule_${rule}`)}`).join('\n')
      : t('browser_use.site_empty'),
    buttons: [t('remote.close_form'), ...(rules.length ? [t('browser_use.site_clear')] : [])],
    defaultId: 0, cancelId: 0,
  });
  if (response === 1) {
    relay.revoke();
    await access.clear();
  }
}
const browserDeveloperMode = new BrowserDeveloperMode(async (thread, origin) => {
  if (window.isDestroyed() || await appUse?.authority.selectedOrdinaryConversation() !== thread) return false;
  const { response } = await dialog.showMessageBox(window, {
    type: 'warning', message: t('browser_use.diagnostic_prompt'),
    detail: [origin, t('browser_use.diagnostic_detail')].join('\n\n'),
    buttons: [t('browser_use.deny'), t('browser_use.allow')],
    defaultId: 0, cancelId: 0, noLink: true,
  });
  return response === 1;
});
const browserSiteTools = new BrowserSiteToolsMode(async (thread, origin, review) => {
  if (window.isDestroyed() || await appUse?.authority.selectedOrdinaryConversation() !== thread) return false;
  const discovery = review.kind === 'discover';
  const { response } = await dialog.showMessageBox(window, {
    type: 'warning', message: t(discovery ? 'browser_use.site_discovery_prompt' : 'browser_use.site_tool_prompt'),
    detail: (discovery
      ? [origin, t('browser_use.site_discovery_detail'), review.fromOrigins.join('\n')]
      : [origin, review.tool.origin !== origin && review.tool.origin, review.tool.frameUrl, review.tool.name,
        t('browser_use.site_tool_detail'), JSON.stringify(review.input, null, 2)]).filter(Boolean).join('\n\n'),
    buttons: [t('browser_use.deny'), t('browser_use.allow')],
    defaultId: 0, cancelId: 0, noLink: true,
  });
  return response === 1;
});
function updateMenus() {
  Menu.setApplicationMenu(Menu.buildFromTemplate([
    { label: 'Pero', submenu: [{ role: 'about', label: t('menu.about') }, { type: 'separator' }, { role: 'quit', label: t('menu.quit') }] },
    { label: t('menu.edit'), submenu: [
      { role: 'undo', label: t('menu.undo') }, { role: 'redo', label: t('menu.redo') }, { type: 'separator' },
      { role: 'cut', label: t('menu.cut') }, { role: 'copy', label: t('menu.copy') },
      { role: 'paste', label: t('menu.paste') }, { role: 'selectAll', label: t('menu.select_all') },
    ] },
    { label: t('menu.workbench'), submenu: [
      ...shortcutMenu.entries.map(entry => ({
        id: ({open_web:'open-url',remote_tasks:'remote-tasks'} as Partial<Record<string,string>>)[entry.command] ?? entry.command,
        label: t(entry.label_key as Parameters<typeof t>[0]), accelerator: entry.accelerators[0],
        registerAccelerator: false,
        click: () => send({version:1,kind:'shortcut_command',request_id:null,text:'',data:entry.command}),
      })),
      { id: 'browser-use-allow', label: t('browser_use.menu_allow'), click: () => { void allowBrowserUse(); } },
      ...(appUse?.browser ? [
        { id: 'browser-use-pair-chrome', label: t('browser_use.chrome_pair'), click: () => { void pairChrome(); } },
        { id: 'browser-use-chrome-status', label: t('browser_use.chrome_status'), click: () => { void showChromeConnection(); } },
        { id: 'browser-use-chrome-sites', label: t('browser_use.site_settings'), click: () => {
          void manageChromeSites().catch(error => dialog.showErrorBox(t('browser_use.unavailable'), String(error)));
        } },
        { id: 'browser-use-stop-chrome', label: t('browser_use.chrome_stop'), click: () => appUse?.browser?.relay.revoke() },
      ] : []),
      { id: 'browser-use-revoke', label: t('browser_use.menu_revoke'), click: () => browserUse?.revoke() },
      ...(!sshProfile ? [{
        id: 'browser-use-developer-mode', label: t('browser_use.developer_mode'), type: 'checkbox' as const,
        checked: browserDeveloperMode.enabled, click: ({ checked }: { checked: boolean }) => browserDeveloperMode.set(checked),
      }, {
        id: 'browser-use-site-tools', label: t('browser_use.site_tools'), type: 'checkbox' as const,
        checked: browserSiteTools.enabled, click: ({ checked }: { checked: boolean }) => browserSiteTools.set(checked),
      }] : []),
      ...(!sshProfile ? [
        { id: 'browser-use-cloud-share', label: t('browser_use.cloud_share'), click: () => { void shareBrowserWithCloudRun('embedded'); } },
        { id: 'browser-use-cloud-chrome', label: t('browser_use.cloud_chrome'), click: () => { void shareBrowserWithCloudRun('chrome'); } },
        { id: 'browser-use-cloud-stop', label: t('browser_use.cloud_stop'), click: () => remote.stopBrowserShare() },
      ] : []),
      ...(linuxDesktop ? [{ id: 'linux-desktop', label: t('linux_desktop.title'), click: () => {
        void linuxDesktop?.open().catch(error => dialog.showErrorBox(t('linux_desktop.title'), String(error)));
      } }] : []),
      ...(process.platform !== 'win32' ? [{ id: 'ssh-workbench', label: t('linux_desktop.ssh_workbench'), click: () => {
        void dialog.showOpenDialog(window, { properties: ['openFile'], filters: [{ name: 'Pero SSH profile', extensions: ['json'] }] }).then(async ({ filePaths }) => {
          const profile = filePaths[0];
          if (!profile) return;
          const destination = readSshHostProfile(profile);
          const approved = await dialog.showMessageBox(window, { type: 'question', message: t('linux_desktop.ssh_confirm'),
            detail: [destination.host, destination.workspace, destination.executable, destination.desktop].filter(Boolean).join('\n'),
            buttons: [t('linux_desktop.cancel'), t('linux_desktop.connect')], defaultId: 0, cancelId: 0, noLink: true });
          if (approved.response !== 1) return;
          const env: NodeJS.ProcessEnv = { ...process.env, PERO_REMOTE_HOST_PROFILE: profile };
          delete env.PERO_DESKTOP_DATA_DIR;
          const workbench = spawn(process.execPath, app.isPackaged ? [] : [resolve(root, 'clients/electron')], { detached: true, stdio: 'ignore', env });
          workbench.on('error', error => dialog.showErrorBox(t('linux_desktop.ssh_workbench'), String(error)));
          workbench.unref();
        }).catch(error => dialog.showErrorBox(t('linux_desktop.ssh_workbench'), String(error)));
      } }] : []),
      {id:'session-mcp',label:t('mcp.session_sources'),click:()=>send({version:1,kind:'mcp_choose',request_id:null,text:'',data:{mode:'session'}})},
      {id:'standalone-mcp',label:t('mcp.standalone_sources'),click:()=>send({version:1,kind:'mcp_choose',request_id:null,text:'',data:{mode:'standalone'}})},
      { id: 'automation-operations', label: t('automation.operations'), click: () => send({version:1,kind:'automation_operations_open',request_id:null,text:''}) },
      { id: 'connection-message', label: t('menu.connection'), click: () => send(event('notice', 'notice.desktop')) },
      { role: 'reload', label: t('menu.reload') }, { role: 'toggleDevTools', label: t('menu.developer_tools') },
    ] },
    { label: t('menu.language'), submenu: [
      { id: 'locale-zh-CN', label: '简体中文', type: 'radio', checked: locale === 'zh-CN', click: () => changeLocale('zh-CN') },
      { id: 'locale-en', label: 'English', type: 'radio', checked: locale === 'en', click: () => changeLocale('en') },
    ] },
  ]));
  if (window && !window.isDestroyed()) window.setTitle(sshProfile ? `${t('window.title')} · ${sshProfile.host}` : t('window.title'));
}

app.whenReady().then(async () => {
  if (sshProfilePath) sshProfile = readSshHostProfile(sshProfilePath);
  locale = normalizeLocale(process.env.PERO_LOCALE || app.getLocale());
  if (app.isPackaged) app.setAsDefaultProtocolClient('pero');
  else if (process.platform === 'win32' && process.argv[1]) app.setAsDefaultProtocolClient('pero', process.execPath, [resolve(process.argv[1])]);
  protocol.handle('pero', (request) => {
    const url = new URL(request.url);
    const directory = resolve(root, fromSource ? 'clients/web/dist' : 'web/dist');
    const file = resolve(directory, '.' + decodeURIComponent(url.pathname === '/' ? '/index.html' : url.pathname));
    if (!['workbench', 'chat'].includes(url.host) || !file.startsWith(directory + sep)) return new Response('Not found', { status: 404 });
    return net.fetch(pathToFileURL(file).href).then((response) => {
      const headers = new Headers(response.headers);
      headers.set('Content-Security-Policy', "default-src 'self'; script-src 'self' 'wasm-unsafe-eval'; style-src 'self' 'unsafe-inline'; img-src 'self' data: blob:; connect-src 'self'; worker-src 'self'; frame-src pero-app: pero://chat http://127.0.0.1:*; object-src 'none'");
      return new Response(response.body, { status: response.status, headers });
    });
  });
  protocol.handle('pero-app', request => apps.serve(request));
  const home = prepareWorkbenchHome(process.env, app.getPath('userData'));
  runtimeSettingsPath = home.settings;
  harness = new HarnessPreferences(process.env.PERO_ENV_FILE || resolve(app.isPackaged ? app.getPath('userData') : root, '.env'), runtimeSettingsPath, send, fields => savePreference('settings.harness', fields));
  await harness.initialize();
  localExecution = new LocalExecutionController(resolve(app.getPath('userData'),'local-execution.json'),remote,request=>{
    if (!ready || !host?.stdin.writable) throw new Error('The local runtime is unavailable.');
    host.stdin.write(JSON.stringify(request)+'\n');
  },send);
  // Local Agents must not inherit the Desktop's cloud operator/database credentials.
  const hostEnvironment = Object.fromEntries(Object.entries(process.env).filter(([key]) => !key.startsWith('PERO_')));
  computer = new DesktopComputer(resolve(root, `${app.isPackaged ? 'bin' : 'target/debug'}/pero-computer${process.platform === 'win32' ? '.exe' : ''}`), resolve(app.getPath('userData'),'computer-use'), send, {
    save: enabled => savePreference('settings.computer',{enabled}),
    saveApplication: (application_id, allowed) => savePreference('settings.computer.application',{application_id,allowed}),
    applicationGrants: !sshProfile && process.platform === 'darwin',
    ...(sshProfile ? { status: () => {
      const state = linuxDesktop?.session.state;
      const available = Boolean(state?.remoteManaged && (state.phase === 'watching' || state.phase === 'controlling'));
      return { available, accessibility: 'unsupported' as const, screen_recording: 'unsupported' as const,
        message: t(available ? 'linux_desktop.ready_host' : 'linux_desktop.attach_host') };
    } } : { permissions: computerPermissions }),
  });
  if (process.platform !== 'win32') {
    linuxDesktop = new LinuxDesktopWindow(__dirname, computer, () => locale, async () => appUse?.authority.selectedOrdinaryConversation(), sshProfile);
    computer.linuxRoute = thread => linuxDesktop?.session.route(thread) ??
      (sshProfile ? { reason: 'Connect this conversation to a remote Linux desktop before using Computer Use.' } : undefined);
    nativeTheme.on('updated', () => linuxDesktop?.publish());
  }
  globalShortcut.register('CommandOrControl+Shift+Escape', () => {
    remote.stopBrowserShare();
    void Promise.allSettled([computer?.command({action:'computer_stop'}), linuxDesktop?.session.stop()]);
  });
  const browserEvidence = resolve(app.getPath('userData'), 'browser-use-evidence');
  const siteTools = sshProfile ? undefined : browserSiteTools;
  const embedded = browserUse = new BrowserUse(browserEvidence, async url => {
    if (!webPages) throw new Error('Web views are unavailable.');
    const {tabId,ready}=webPages.openNewTab(url,new URL(url).origin);
    await ready;
    return tabId;
  }, options => net.request(options), sshProfile ? undefined : browserDeveloperMode.approve, siteTools);
  appUse = new DesktopAppUse(() => window, send, resolve(app.getPath('userData'), 'app-use-evidence'),{describe:()=>apps.describeWrites(),apply:(write,signal,goal)=>apps.applyWrite(write,signal,goal)},computer,artifactDelivery.deliver,new NotebookInspector(__dirname),
    selected => new WorkbenchBrowserUse(embedded, selected, browserEvidence, undefined, sshProfile ? 'ssh' : 'local', {
      currentTurn: thread => appUse?.authority.browserTurn(thread),
      prompt: async (thread, origin) => {
        if (window.isDestroyed() || await selected() !== thread) return 'decline';
        const { response } = await dialog.showMessageBox(window, {
          type: 'question', message: t('browser_use.site_prompt'),
          detail: [origin, t('browser_use.site_detail'), ...(sshProfile ? [sshProfile.host] : [])].join('\n'),
          buttons: [t('browser_use.deny'), t('browser_use.site_once'), t('browser_use.site_allow'), t('browser_use.site_block')],
          defaultId: 0, cancelId: 0, noLink: true,
        });
        return ['decline', 'once', 'allow', 'block'][response];
      },
    }, sshProfile ? undefined : browserDeveloperMode.approve, siteTools),
    sshProfile ? undefined : new ConversationRepl('javascript', startJavaScriptRepl));
  const appUseEnvironment = await appUse.start();
  let connectorEnvironment: Record<string, string> = {};
  if (process.platform === 'darwin' || process.platform === 'linux') {
    const connectorRoot = resolve(dirname(runtimeSettingsPath), 'connectors');
    const connectorOwner = new HostConnectors({
      root: connectorRoot,
      executable: resolve(root, `${app.isPackaged ? 'bin' : 'target/debug'}/pero-connector-worker`),
      store: new ConnectorSecretStore(resolve(connectorRoot, 'credentials'), {
        available: async () => await safeStorage.isAsyncEncryptionAvailable() && !(process.platform === 'linux' && ['basic_text', 'unknown'].includes(safeStorage.getSelectedStorageBackend())),
        encrypt: value => safeStorage.encryptStringAsync(value),
        decrypt: async bytes => (await safeStorage.decryptStringAsync(bytes)).result,
      }),
      authorize: () => apps.requireConnectorsGrant(),
      openURL: async value => {
        const url = new URL(value);
        if (url.protocol !== 'https:' && !(url.protocol === 'http:' && url.hostname === '127.0.0.1')) throw new Error('MCP_AUTH_URL');
        await shell.openExternal(url.href);
      },
      nodeExecutable: process.execPath, helpers: resolve(root, 'packages/connectors/helpers'),
    });
    await connectorOwner.start();
    if (!sshProfile) appUse.connectorTools = thread => connectorOwner.tools(thread);
    apps.connectors = request => connectorOwner.request(request);
    connectorMcp = new ConnectorMcp(connectorOwner);
    connectorEnvironment = await connectorMcp.start();
  } else {
    apps.connectors = async () => ({ ok: false, code: 'MCP_PLATFORM_UNSUPPORTED' });
  }
  host = sshProfile ? await openSshHost(sshProfile, appUseEnvironment) :
    spawn(process.env.PERO_HOST_EXECUTABLE || resolve(root, `${app.isPackaged ? 'bin' : 'target/debug'}/pero-host${process.platform === 'win32' ? '.exe' : ''}`), ['--stdio'], { cwd: app.isPackaged ? app.getPath('home') : root, stdio: 'pipe', env: {
    ...hostEnvironment, ...harness.environment(), ...appUseEnvironment, ...connectorEnvironment, PATH: [resolve(root,'bin'),resolve(root,'node_modules/.bin'),process.env.PATH,resolve(app.getPath('home'),'.opencode/bin'),'/opt/homebrew/bin',resolve(app.getPath('home'),'.local/bin')].filter(Boolean).join(delimiter), PERO_LOCALE: locale,
    PERO_AGENT_ROOT: root,
    ...(app.isPackaged ? { PERO_ADAPTER_NODE: process.execPath } : {}),
    ...(process.env.PERO_AGENTS_FILE ? { PERO_AGENTS_FILE: process.env.PERO_AGENTS_FILE } : {}),
    ...(process.env.PERO_SKILLS_CATALOG ? { PERO_SKILLS_CATALOG: process.env.PERO_SKILLS_CATALOG } : {}),
    PERO_SETTINGS_PATH: runtimeSettingsPath,
    PERO_MCP_EXTERNAL:'1',
    PERO_APPS_ROOT: home.apps,
    PERO_BUILTIN_APPS_ROOT: resolve(root, 'apps'),
    // A source checkout holds test-only Apps too; seed only those the Pero product builds.
    // Required names stay enabled. They are not a field of the App manifest.
    ...(() => {
      const productPath = resolve(root, 'products/pero.json');
      const product = existsSync(productPath) ? JSON.parse(readFileSync(productPath, 'utf8')) as { apps?: string[]; required?: string[] } : {};
      return {
        PERO_REQUIRED_APPS: process.env.PERO_REQUIRED_APPS || (product.required || []).join(','),
        ...(app.isPackaged ? {} : { PERO_BUILTIN_APPS: process.env.PERO_BUILTIN_APPS || (product.apps || []).join(',') }),
      };
    })(),
    PERO_APP_NODE: process.env.PERO_APP_NODE || process.execPath,
    ...(process.env.PERO_APP_PYTHON ? { PERO_APP_PYTHON: process.env.PERO_APP_PYTHON } : {}),
    ...(process.env.PERO_PAPER_PCGYM_CHECKOUT ? { PERO_PAPER_PCGYM_CHECKOUT: process.env.PERO_PAPER_PCGYM_CHECKOUT } : {}),
    ...(process.env.PERO_PAPER_SCIENTIFIC_PYTHON ? { PERO_PAPER_SCIENTIFIC_PYTHON: process.env.PERO_PAPER_SCIENTIFIC_PYTHON } : {}),
    PERO_HISTORY_PATH: process.env.PERO_HISTORY_PATH || resolve(app.getPath('userData'), 'sessions.jsonl'),
  } });
  createInterface({ input: host.stdout }).on('line', (line) => {
    try {
      const message = JSON.parse(line);
      if (artifactDelivery.accept(message)) return;
      connectorMcp?.accept(message);
      if(mcpRpc.accept(message))return;
      mcpSessions?.observe(message);
      if(message.kind==='mcp_permitted'||message.kind==='mcp_error'){
        const request=mcpRequests.get(message.request_id);
        if(!request)return;
        mcpRequests.delete(message.request_id);
        if(message.kind==='mcp_error'){send({...message,request_id:request.request_id});return;}
        if((message.thread_id||undefined)!==request.thread)return;
        void (async()=>{
          let url:string;
          if(request.mode==='session'){
            if(message.data?.mode!=='session'||!mcpSessions)throw new Error('Session MCP provider is unavailable');
            const scope=mcpSessionScope.parse(message.data.session);
            if(scope.thread_id!==request.thread)throw new Error('MCP session does not match the requested conversation');
            url=await mcpSessions.open(scope,locale,request.call);
          }else{
            if(!mcpHost)throw new Error('MCP Apps provider is unavailable');
            mcpReady ||= mcpHost.start();await mcpReady;url=mcpHost.open(request.thread,locale);
          }
          send({version:1,kind:request.call?'mcp_app_view':'mcp_sources',request_id:request.request_id,thread_id:request.thread,text:'',data:{url,...(request.call?{tool_call:request.call.tool_call}:{})}});
        })().catch(error=>{mcpReady=undefined;send({version:1,kind:'mcp_error',request_id:request.request_id,thread_id:request.thread,text:error instanceof Error?error.message:String(error)});});return;
      }
      if (message.kind === 'session_deleted' && message.thread_id) {
        mcpHost?.forgetThread(message.thread_id);
        void linuxDesktop?.session.forget(message.thread_id).catch(error => console.error(error));
      }
      if (message.kind === 'harness_settings_saved' || message.kind === 'harness_settings_error') {
        const pending = preferenceWrites.get(message.request_id);
        if (pending) { clearTimeout(pending.timer); preferenceWrites.delete(message.request_id);
          if (message.kind === 'harness_settings_saved') pending.resolve(); else pending.reject(new Error('harness.save_error')); }
        return;
      }
      if(message.kind==='computer_settings'||message.kind==='computer_settings_error'){
        const pending=preferenceWrites.get(message.request_id);
        if(pending){clearTimeout(pending.timer);preferenceWrites.delete(message.request_id);}
        if(message.kind==='computer_settings')void computer!.restore(message.data.enabled, message.data.allowed_applications).then(()=>pending?.resolve(),error=>pending?.reject(error));
        else pending?.reject(new Error('Could not save Computer Use settings'));
        return;
      }
      appUse?.accept(message);
      localExecution?.accept(message);
      if (apps.accept(message)) return;
      if (contributions.accept(message)) return;
      if (message.kind === 'remote_settings_saved' || message.kind === 'remote_settings_error') {
        const pending = preferenceWrites.get(message.request_id);
        if (pending) {
          clearTimeout(pending.timer); preferenceWrites.delete(message.request_id);
          if (message.kind === 'remote_settings_saved') pending.resolve();
          else pending.reject(new Error('The runtime could not save the connection. Check the settings location and retry.'));
        }
        return; // Internal acknowledgement; never publish stored credential envelopes.
      }
      if(message.kind==='workspace_saved'||message.kind==='workspace_error') {
        const pending=preferenceWrites.get(message.request_id);
        if(pending){clearTimeout(pending.timer);preferenceWrites.delete(message.request_id);if(message.kind==='workspace_saved')pending.resolve();else pending.reject(new Error(message.text||t('workspace.save_failed')));}
      }
      if (message.kind === 'workbench_settings') {
        const appearance = message.data?.appearance;
        if (appearance === 'light' || appearance === 'dark' || appearance === 'system') nativeTheme.themeSource = appearance;
      }
      if (message.kind === 'settings') { locale = normalizeLocale(message.text); updateMenus(); linuxDesktop?.publish(); }
      if (message.kind === 'ready') ready = true;
      send(message);
    }
    catch { console.error('Invalid Host event'); }
  });
  host.stderr.on('data', (data) => console.error(String(data)));
  host.on('error', () => { ready = false; mcpRequests.clear(); mcpRpc.close(); void mcpSessions?.close(); artifactDelivery.close(); appUse?.reset(); void connectorMcp?.close(); void computer?.stop(); apps.close(); contributions.close(); rejectPreferenceWrites(); send(event('disconnected', 'error.host_start')); });
  host.on('exit', () => { ready = false; mcpRequests.clear(); mcpRpc.close(); void mcpSessions?.close(); artifactDelivery.close(); appUse?.reset(); void connectorMcp?.close(); void computer?.stop(); apps.close(); contributions.close(); rejectPreferenceWrites(); send(event('disconnected', 'error.host_stopped')); });
  void remote.initialize();
  const trusted = (sender: Electron.IpcMainInvokeEvent) => {
    if (sender.sender !== window.webContents || sender.senderFrame?.url !== 'pero://workbench/') throw new Error('Untrusted sender');
  };
  ipcMain.handle('pero:shortcuts', (sender, menu: ShortcutMenu) => {
    trusted(sender);
    shortcutMenu = menu;
    updateMenus();
  });
  ipcMain.handle('pero:connect', async (sender) => {
    trusted(sender);
    // The child normally starts before the renderer; wait for its actual ready event.
    for (let i = 0; i < 100 && !ready; i++) await new Promise((resolveWait) => setTimeout(resolveWait, 20));
    return event(ready ? 'ready' : 'disconnected', ready ? 'status.host_ready' : 'error.host_wait');
  });
  ipcMain.handle('pero:locale:get', (sender) => { trusted(sender); return locale; });
  ipcMain.handle('pero:remote', async (sender, command: unknown) => {
    trusted(sender);
    if ((command as { action?: string })?.action === 'remote_notebook_run_artifact') {
      return remote.notebookRunArtifact((command as { locator?: unknown }).locator);
    }
    if ((command as { action?: string })?.action?.startsWith('remote_contribution_')) return contributions.command(command);
    if (['remote_disconnect', 'remote_configure'].includes((command as { action?: string })?.action || '')) contributions.reset();
    await remote.command(command);
  });
  ipcMain.handle('pero:apps', (sender, command: unknown) => { trusted(sender); return apps.command(command); });
  ipcMain.handle('pero:computer',(sender,command:unknown)=>{trusted(sender);return computer!.command(command);});
  ipcMain.handle('pero:content-read', (sender, value: unknown) => {
    trusted(sender);
    if(!appUse) throw new Error('Result files are unavailable');
    const request=ConversationContentRead.parse(value);
    return appUse.results.read(request.thread,request.request);
  });
  ipcMain.handle('pero:app-use', async (sender, command: {action?:string;thread_id?:string;scope?:{app:string;panel:string};options?:unknown}) => {
    trusted(sender);
    if(command?.action==='context'&&command.scope&&typeof command.thread_id==='string'){if(!appUse)throw new Error('App context is unavailable');return appUse.draftContext.freeze(command.scope,command.thread_id,command.options);}
    if(command?.action==='select'){appUse?.authority.select(command.thread_id||undefined);return;}
    if(command?.action!=='revoke'||typeof command.thread_id!=='string')throw new Error('Invalid App Use command');
    appUse?.authority.revoke(command.thread_id,command.scope);
  });
  ipcMain.handle('pero:locale:set', (sender, value: string) => { trusted(sender); changeLocale(value); });
  ipcMain.handle('pero:probe', (sender, request: unknown) => {
    trusted(sender);
    const r = request as { id?: unknown; text?: unknown };
    if (!r || typeof r.id !== 'string' || r.id.length > 128 || typeof r.text !== 'string' || Array.from(r.text).length > 4096 || !ready) throw new Error('Invalid probe');
    host.stdin.write(JSON.stringify({ id: r.id, text: r.text }) + '\n');
  });
  ipcMain.handle('pero:linux-desktop-surface', (sender, value: unknown) => {
    trusted(sender);
    return linuxDesktop?.setSurface(window, linuxDesktopSurface.parse(value));
  });
  ipcMain.handle('pero:web',async(sender,command:unknown)=>{
    trusted(sender);
    try {if(!webPages)throw new Error('Web views are unavailable');await webPages.command(command);}
    catch(error){send({version:1,kind:'web_error',request_id:null,text:error instanceof Error?error.message:String(error)});}
  });
  const waitUntilReady = async () => {
    for (let i = 0; i < 250 && !ready; i++) await new Promise(resolveWait => setTimeout(resolveWait, 20));
    return ready;
  };
  ipcMain.handle('pero:session', async (sender, command: unknown) => {
    trusted(sender);
    if (!command || typeof command !== 'object') throw new Error('Invalid session command');
    if (!await waitUntilReady()) throw new Error('The local runtime is unavailable');
    const action = (command as { action?: string }).action;
    const method = (command as { method?: string }).method;
    if(method==='mcp'){
      const request=command as {action?:unknown;thread_id?:unknown;mode?:unknown;request_id?:unknown};
      if(request.mode!==undefined&&request.mode!=='session'&&request.mode!=='standalone')throw new Error('Invalid MCP source mode');
      if(!['open','adopt'].includes(String(request.action))||request.thread_id!==null&&request.thread_id!==undefined&&typeof request.thread_id!=='string')throw new Error('Invalid MCP source intent');
      const id=randomUUID(),thread=typeof request.thread_id==='string'?request.thread_id:undefined;
      const call=request.action==='adopt'?mcpOriginalCall.parse(command):undefined;
      if(call&&!thread)throw new Error('A tool result requires its original conversation');
      const mode=call||request.mode==='session'?'session':'standalone';
      const callerId=request.request_id===undefined?id:z.string().min(1).max(128).parse(request.request_id);
      mcpRequests.set(id,{request_id:callerId,thread,mode,call});
      host.stdin.write(JSON.stringify({method:'mcp',action:call?'adopt':'open',request_id:id,thread_id:thread,mode,...call})+'\n');return;
    }
    if (action === 'linux_desktop_open') {
      if (!linuxDesktop) throw new Error('Linux desktop is unavailable');
      return linuxDesktop.open();
    }
    if (action === 'composer_catalog' && appUse) return appUse.composerCatalog(command as {thread_id?: unknown; request_id?: unknown});
    if (action === 'harness_get' || action === 'harness_save') return harness.command(command);
    if (method === 'settings.harness') throw new Error('Use harness controls');
    if (action?.startsWith('local_worker_')) {
      if (!['local_worker_init','local_worker_enroll','local_worker_resume','local_worker_disable','local_worker_skip'].includes(action)) throw new Error('Invalid local execution action');
      await localExecution!.command(command);return;
    }
    if (action === 'choose_worker_workspace') {
      const selected=await dialog.showOpenDialog(window,{properties:['openDirectory']});
      if (!selected.canceled && selected.filePaths[0]) send({version:1,kind:'local_worker_workspace',request_id:null,text:'',data:{path:realpathSync(selected.filePaths[0])}});
      return;
    }
    if(action==='choose_document_save') {
      const request=command as {request_id?:unknown;suggested?:unknown};
      if(typeof request.request_id!=='string'||typeof request.suggested!=='string')throw new Error('Invalid save picker intent');
      try {
        const selected=await dialog.showSaveDialog(window,{title:t('content.save_as'),defaultPath:request.suggested,properties:['showOverwriteConfirmation','createDirectory']});
        send({version:1,kind:selected.canceled||!selected.filePath?'document_save_cancelled':'document_save_path',request_id:request.request_id,text:'',...(selected.filePath&&!selected.canceled?{data:{path:selected.filePath}}:{})});
      } catch {send({version:1,kind:'document_error',request_id:request.request_id,text:'',data:{source:'',reason:'read_write'}});}
      return;
    }
    if (action === 'choose_document') {
      const selected=await dialog.showOpenDialog(window,{properties:['openFile']});
      if(!selected.canceled && selected.filePaths[0]) host.stdin!.write(JSON.stringify({method:'documents',action:'open',request_id:'open-file',path:selected.filePaths[0]})+'\n');
      return;
    }
    if (action === 'choose_artifact_file') {
      const request = command as { thread_id?: unknown };
      if (typeof request.thread_id !== 'string') throw new Error('Invalid artifact picker intent');
      const selected = await dialog.showOpenDialog(window, { properties: ['openFile'] });
      if (!selected.canceled && selected.filePaths[0]) host.stdin.write(JSON.stringify({ method: 'artifacts', action: 'register_file', request_id: randomUUID(), thread_id: request.thread_id, path: selected.filePaths[0] }) + '\n');
      return;
    }
    if(action==='choose_icon_theme'){
      const selected=await dialog.showOpenDialog(window,{title:t('icons.install'),properties:['openFile'],filters:[{name:'Icon theme JSON',extensions:['json']}]});
      host.stdin.write(JSON.stringify(selected.canceled||!selected.filePaths[0]?{method:'icons',action:'get',request_id:'icons'}:
        {method:'icons',action:'install',request_id:'icons',path:realpathSync(selected.filePaths[0])})+'\n');return;
    }
    if(method==='workspace') {
      if(['get','read','reset','source_begin','source_chunk','store_draft'].includes(action||'')){host.stdin.write(JSON.stringify(command)+'\n');return;}
      const request=command as {request_id?:unknown};
      if(action!=='save'||typeof request.request_id!=='string'||!request.request_id||request.request_id.length>128||JSON.stringify(command).length>16_000_000)throw new Error('Invalid workspace checkpoint');
      const id=request.request_id;
      await new Promise<void>((resolveWrite,rejectWrite)=>{
        const timer=setTimeout(()=>{preferenceWrites.delete(id);rejectWrite(new Error(t('workspace.save_failed')));},10000);
        preferenceWrites.set(id,{resolve:resolveWrite,reject:rejectWrite,timer});
        host.stdin.write(JSON.stringify(command)+'\n',error=>{if(error){clearTimeout(timer);preferenceWrites.delete(id);rejectWrite(error);}});
      });return;
    }
    if (method === 'shared_project_dataset_impacts') {
      const { request_id, request, run, notebook } = command as { request_id?: unknown; request?: unknown; run?: unknown; notebook?: unknown };
      if (typeof request_id !== 'string' || !request_id || request_id.length > 128 || JSON.stringify(command).length > 65536)
        throw new Error('Invalid shared Project dataset impact request');
      const data = await remote.sharedDatasetImpacts(request, run, notebook)
        .then(value => ({ ok: true, value }), (error: unknown) => {
          const status = error instanceof RemoteRequestError ? error.status ?? 0 : 0;
          const failure = status === 401 || status === 403 ? 'denied'
            : (error instanceof RemoteRequestError && error.kind === 'network') ||
              status === 408 || status === 429 || status >= 500 ? 'retryable' : 'invalid';
          return { ok: false, failure };
        });
      send({ version: 1, kind: 'project_dataset_impacts_result', request_id, data, text: '' });
      return;
    }
    if (method === 'shared_project_sources' || method === 'shared_project_campaigns') {
      const { request_id, request } = command as { request_id?: unknown; request?: { kind?: unknown } };
      const notebookSave = request?.kind === 'notebook-save';
      if (typeof request_id !== 'string' || !request_id || request_id.length > 128 || JSON.stringify(command).length > (notebookSave ? 65536 : 4096))
        throw new Error('Invalid shared Project source reader request');
      const campaigns = method === 'shared_project_campaigns';
      const data = await (campaigns ? remote.sharedCampaign(request) : remote.sharedWebSource(request))
        .then(value => ({ ok: true, value }), error => ({ ok: false, error: error instanceof Error ? error.message : 'Shared Project request failed' }));
      send({ version: 1, kind: campaigns ? 'project_campaigns_result' : 'project_sources_result', request_id, data, text: '' });
      return;
    }
    if (method === 'project_sources') {
      const request = (command as { request?: { kind?: string } }).request;
      if (!['list', 'read'].includes(request?.kind ?? '') || JSON.stringify(command).length > 4096)
        throw new Error('Invalid Project source reader request');
      host.stdin.write(JSON.stringify(command) + '\n');
      return;
    }
    if ((!['list_agents','load_thread_history','workspace','load_roadmap','new_session', 'reconnect_session','read_team_board','prompt','cancel','permission','answer_user_questions','model','configure','authenticate','close','delete','search_context','resolve_context','attach_files'].includes(action || '') && !['settings.workbench', 'settings.workbench.get', 'settings.mcp.get', 'settings.mcp.set', 'settings.engram', 'settings.engram.get', 'settings.engram.document', 'documents','workspace_files','artifacts','workspace_changes','pull_requests','project_agent','icons','automation','terminal'].includes(method || '')) || JSON.stringify(command).length > 16_000_000) throw new Error('Invalid session command');
    appUse?.command(command as {action?:string;thread_id?:string});
    host.stdin.write(JSON.stringify(command) + '\n');
  });
  ipcMain.handle('pero:workspace', async (sender) => {
    trusted(sender);
    if (sshProfile) {
      host.stdin.write(JSON.stringify({ action: 'workspace', path: sshProfile.workspace }) + '\n');
      return;
    }
    const selected = await dialog.showOpenDialog(window, { properties: ['openDirectory'] });
    if (!selected.canceled && selected.filePaths[0]) host.stdin.write(JSON.stringify({action:'workspace',path:selected.filePaths[0]})+'\n');
  });
  ipcMain.handle('pero:context', async (sender, request?: unknown) => {
    trusted(sender);
    if (request === undefined) {
      const selected = await dialog.showOpenDialog(window, { properties: ['openFile', 'multiSelections'] });
      if (!selected.canceled && selected.filePaths.length) host.stdin.write(JSON.stringify({ action: 'attach_files', paths: selected.filePaths }) + '\n');
      return;
    }
    const command = request as { kind?: unknown; request_id?: unknown };
    if (!command || typeof command.kind !== 'string' || !['file', 'image', 'directory'].includes(command.kind) || typeof command.request_id !== 'string' || !command.request_id || command.request_id.length > 128) throw new Error('Invalid context picker request');
    const selected = await dialog.showOpenDialog(window, {
      properties: command.kind === 'directory' ? ['openDirectory'] : ['openFile'],
      ...(command.kind === 'image' ? { filters: [{ name: 'Images', extensions: ['png', 'jpg', 'jpeg', 'gif', 'webp'] }] } : {}),
    });
    if (!selected.canceled && selected.filePaths[0]) host.stdin.write(JSON.stringify({ action: 'resolve_context', request_id: command.request_id, kind: command.kind, source: selected.filePaths[0] }) + '\n');
  });
  window = new BrowserWindow({ ...testWindowOptions, width: 1488, height: 1086, minWidth: 1000, minHeight: 680,
    title: t('window.title'), backgroundColor: '#F7F9FC',
    webPreferences: { ...testWindowOptions.webPreferences, preload: resolve(__dirname, 'preload.cjs'), contextIsolation: true, nodeIntegration: false, sandbox: true } });
  if (sshProfile) window.on('page-title-updated', event => event.preventDefault());
  webPages=new WebPages(window,send,resolve(app.getPath('userData'),'web-sessions.json'),url=>!!mcpHost?.ownsPanel(url)||!!mcpSessions?.ownsPanel(url));
  mcpHost=new McpHost(resolve(dirname(runtimeSettingsPath),'mcp-servers.json'),__dirname,url=>shell.openExternal(url),binding=>send({version:1,kind:'mcp_app_opened',request_id:null,thread_id:binding.thread_id,text:'',data:binding}));
  mcpSessions=new McpSessionPanels(mcpRpc,__dirname,url=>shell.openExternal(url),binding=>send({version:1,kind:'mcp_app_opened',request_id:null,thread_id:binding.thread_id,text:'',data:binding}),selection=>{const {thread_id,...data}=selection;send({version:1,kind:'mcp_resource_selected',request_id:null,thread_id,text:'',data});});
  window.on('closed',()=>webPages?.dispose());
  bindAppFrameEditing(window.webContents);
  window.webContents.on('before-input-event', (event, input) => {
    const command = embeddedShortcut(shortcutMenu, input, window.webContents.focusedFrame?.url);
    if (!command) return;
    event.preventDefault();
    send({version:1,kind:'shortcut_command',request_id:null,text:'',data:command});
  });

  window.webContents.on('did-start-navigation', (_event, _url, _inPlace, main) => { if (main) appUse?.reset(); });
  window.webContents.on('render-process-gone', () => appUse?.reset());
  let workspaceWindowPending=false;
  const finishWorkspaceWindow=async(reload:boolean)=>{
    if(workspaceWindowPending)return;workspaceWindowPending=true;
    const finish=async()=>{if(reload){await window.webContents.executeJavaScript('window.peroAllowUnloadOnce=true');window.webContents.reload();}else window.destroy();};
    try {
      const ready=await window.webContents.executeJavaScript('window.peroPrepareWindowClose ? window.peroPrepareWindowClose() : true');
      if(!ready)return;
      await webPages?.checkpoint();
      await webPages?.prepareClose(url=>!!mcpHost?.ownsPanel(url)||!!mcpSessions?.ownsPanel(url));
      await window.webContents.executeJavaScript('window.peroWorkspaceCheckpoint?.(true)');
      await finish();
    } catch(error) {
      if(window.isDestroyed())return;
      const answer=dialog.showMessageBoxSync(window,{type:'error',message:t('workspace.save_failed'),detail:error instanceof Error?error.message:String(error),buttons:[t('content.keep_editing'),t('workspace.recovery_close')],defaultId:0,cancelId:0});
      if(answer===1)await finish();
    } finally {workspaceWindowPending=false;}
  };
  closeWorkspaceForQuit=()=>finishWorkspaceWindow(false);
  window.on('close',event=>{event.preventDefault();void finishWorkspaceWindow(false);});
  // The renderer blocks a reload until the latest reading state/draft decision is durable.
  window.webContents.on('will-prevent-unload',()=>{void finishWorkspaceWindow(true);});
  window.webContents.setWindowOpenHandler(({ url }) => {
    if (/^https?:\/\//.test(url)) void shell.openExternal(url);
    return { action: 'deny' };
  });
  window.webContents.on('will-navigate', (event) => event.preventDefault());
  updateMenus();
  await window.loadURL('pero://workbench/');
  acceptDeepLink = url => {
    if (!backgroundTest) {
      if (window.isMinimized()) window.restore();
      window.show(); window.focus();
    }
    send({ version: 1, kind: 'remote_open', request_id: null, text: 'desktop_login' });
    // The adapter validates the identifier; without a connection the Cloud page shows its setup instead.
    if (url.startsWith('pero://tasks/')) void remote.command({ action: 'remote_select', task_id: new URL(url).pathname.slice(1) });
    else void remote.acceptDeepLink(url);
  };
  const initialLink = pendingDeepLink || process.argv.find(deepLink);
  if (initialLink) acceptDeepLink(initialLink);
  pendingDeepLink = undefined;
}).catch(error => {
  dialog.showErrorBox(t('window.title'), error instanceof Error ? error.message : String(error));
  app.exit(1);
});
app.on('window-all-closed', () => app.quit());
let shuttingDown = false;
let shutdownComplete = false;
app.on('before-quit', quit => {
  if (shutdownComplete) return;
  quit.preventDefault();
  if (shuttingDown) return;
  shuttingDown = true;
  void (async()=>{
    if(window&&!window.isDestroyed()) {
      await closeWorkspaceForQuit?.();
      if(!window.isDestroyed()){shuttingDown=false;return;}
    }
  mcpRpc.close();
  const computerClosed=Promise.all([appUse?.close(),mcpHost?.close(),mcpSessions?.close(),connectorMcp?.close(),linuxDesktop?.close()]); globalShortcut.unregisterAll(); localExecution?.close(); remote.close(); apps.close(); contributions.close(); rejectPreferenceWrites();mcpRequests.clear();
  if (!host?.pid || host.exitCode !== null || host.signalCode !== null) {
    void computerClosed.catch(error=>console.error(error)).finally(()=>{shutdownComplete = true; app.quit();}); return;
  }
  let timer: ReturnType<typeof setTimeout> | undefined;
  let finishing = false;
  const finish = () => {
    if (finishing) return;
    finishing = true;
    clearTimeout(timer);
    void computerClosed.catch(error=>console.error(error)).finally(()=>{shutdownComplete = true; app.quit();});
  };
  // EOF tells the known Host to stop its supervised Worker and Agents. Wait
  // for observed process exit before permitting a replacement Desktop process
  // to open the same Worker journal during a normal restart.
  host.once('exit',finish);
  timer = setTimeout(() => {
    host.kill('SIGTERM');
    timer = setTimeout(() => { host.kill('SIGKILL'); finish(); },2000);
  },10000);
  void computerClosed.catch(error=>console.error(error)).finally(()=>host.stdin.end());
  })();
});
