import { NotebookInspector } from './notebook-inspector.ts';
import { harnessEnvironment } from './harness-environment';
import {ConversationContentRead} from '../../../../packages/content-source/index.ts';
import { app, BrowserWindow, ipcMain, Menu, protocol, nativeTheme, net, dialog, globalShortcut, shell } from 'electron';
import { spawn } from 'node:child_process';
import { createInterface } from 'node:readline';
import { readFileSync } from 'node:fs';
import { resolve, sep, delimiter } from 'node:path';
import { pathToFileURL } from 'node:url';
import { DesktopApps } from './apps';
import { confirmDoclingSetup } from './docling-runtime-dialog.ts';
import { confirmReproduction } from './reproduction-approval.ts';
import { DesktopAppUse } from './app-use-mcp';
import { HostArtifactDelivery } from './artifact-delivery.ts';
import { DesktopComputer } from './computer';
import type { ComputerApplicationAccess } from '../../../../protocol/generated/computer-response';
import { computerPermissions } from './computer-electron';
import { randomUUID } from 'node:crypto';
import { translate } from '../../../../resources/locales';
import { Product } from '../../../../packages/product/product';
import { testWindowOptions } from './test-display';
import { bindAppFrameEditing } from './frame-editing.ts';

const root = resolve(__dirname, '../..');
const product = Product.parse(JSON.parse(readFileSync(resolve(root, 'product.json'), 'utf8')));
if (product.shell !== 'app') throw new Error('This entry requires an App Product');
app.setName(product.name);
app.setPath('userData', process.env.PERO_DESKTOP_DATA_DIR || resolve(app.getPath('appData'), product.id));
protocol.registerSchemesAsPrivileged(['pero', 'pero-app'].map(scheme => ({ scheme, privileges: { standard: true, secure: true, supportFetchAPI: true } })));
let window: BrowserWindow;
let host: ReturnType<typeof spawn>;
let hostClosed = Promise.resolve();
function send(channel: string, value: unknown) {
  if (window && !window.isDestroyed() && !window.webContents.isDestroyed()) window.webContents.send(channel, value);
}
let ready = false;
const artifactDelivery = new HostArtifactDelivery(request => {
  if (!ready || !host.stdin?.writable) throw new Error('The local runtime is unavailable');
  host.stdin.write(JSON.stringify(request) + '\n');
});
let appUse: DesktopAppUse | undefined;
let computer: DesktopComputer | undefined;
let computerEnabled = false;
let computerApplications: ComputerApplicationAccess[] = [];
const computerWrites = new Map<string, { resolve(): void; reject(error: Error): void; timer: ReturnType<typeof setTimeout> }>();
let resolveReady: () => void;
const hostReady = new Promise<void>(resolve => { resolveReady = resolve; });
const apps = new DesktopApps(request => {
  if (!ready || !host.stdin?.writable) throw new Error('The local runtime is unavailable. Restart the application.');
  host.stdin.write(JSON.stringify(request) + '\n');
}, event => send('product:event', event), async () => undefined,async(name,token)=>{if(!appUse)throw new Error('App input unavailable');return appUse.input(name,token);},
sessionId => appUse?.authority.command({ action: 'cancel', thread_id: sessionId }),
(summary, signal) => confirmReproduction(window, summary, signal),
(summary, signal, operation) => confirmDoclingSetup(window, summary, signal, operation),
(summary, signal, scope) => confirmReproduction(window, summary, signal, scope === 'project' ? 'project' : true));
apps.artifactSnapshot = artifactDelivery.resolveSnapshot;
let locale: 'en' | 'zh-CN' = 'en';
function context() { return { product, locale, dark: nativeTheme.shouldUseDarkColors, connected: ready }; }
async function saveComputer(method: 'settings.computer' | 'settings.computer.application', fields: object) {
  if (!ready || !host.stdin?.writable) throw new Error('The local runtime is unavailable');
  const id = randomUUID();
  await new Promise<void>((resolve, reject) => {
    const timer = setTimeout(() => { computerWrites.delete(id); reject(new Error('Saving Computer Use settings timed out')); }, 5000);
    computerWrites.set(id, {resolve, reject, timer});
    host.stdin!.write(JSON.stringify({method, id, ...fields}) + '\n');
  });
}
async function updateComputerMenu(command: { action: 'computer_get' } | { action: 'computer_application_set'; application_id: string; allowed: boolean }) {
  if (!computer) return;
  try {
    const state = await computer.command(command);
    computerApplications = state.applications ?? [];
  } catch (error) {
    dialog.showErrorBox(translate(locale, 'computer.title'), String(error));
  } finally {
    menus();
  }
}
function menus() {
  Menu.setApplicationMenu(Menu.buildFromTemplate([
    { label: product.name, submenu: [{ role: 'about' }, { role: 'quit' }] },
    { role: 'editMenu' },
    { label: 'View / 显示', submenu: [{ role: 'reload' }, { role: 'toggleDevTools' },
      { label: 'Light / 浅色', click: () => { nativeTheme.themeSource = 'light'; } },
      { label: 'Dark / 深色', click: () => { nativeTheme.themeSource = 'dark'; } }] },
    { label: 'Language / 语言', submenu: (['en', 'zh-CN'] as const).map(value => ({ id: `locale-${value}`, label: value === 'en' ? 'English' : '简体中文', type: 'radio' as const, checked: locale === value,
      click: () => { host.stdin?.write(JSON.stringify({ method: 'settings.locale', locale: value }) + '\n'); } })) },
    ...(product.chat ? [{ label: translate(locale, 'computer.title'), submenu: [
      { id:'computer-enable', label: translate(locale, 'computer.enable'), type: 'checkbox' as const, checked: computerEnabled, enabled: ['darwin','win32','linux'].includes(process.platform) || computerEnabled, click: () => { void computer?.command({action:'computer_set',enabled:!computerEnabled}).catch(error => dialog.showErrorBox(translate(locale,'computer.title'),String(error))); } },
      { id:'computer-permissions', label: translate(locale, 'computer.permissions'), enabled: process.platform === 'darwin', click: () => { void computer?.command({action:'computer_permissions'}).catch(error => dialog.showErrorBox(translate(locale,'computer.title'),String(error))); } },
      ...(process.platform === 'darwin' ? [{
        label: translate(locale, 'computer.application_access'),
        submenu: [
          { label: translate(locale, 'computer.refresh'), click: () => { void updateComputerMenu({action:'computer_get'}); } },
          ...computerApplications.map(({ application_id, name, allowed }) => ({
            label: name, type: 'checkbox' as const, checked: allowed,
            click: () => { void updateComputerMenu({action:'computer_application_set',application_id,allowed:!allowed}); },
          })),
        ],
      }] : []),
      { id:'computer-status', label: translate(locale, 'computer.refresh'), click: async () => {
        if (!computer) return;
        const state = await computer.status();
        const permission = (value: 'granted'|'not_detected'|'unsupported') => translate(locale,`computer.${value}`);
        await dialog.showMessageBox(window,{title:translate(locale,'computer.title'),message:translate(locale,state.status.available?(state.enabled?'computer.ready':'computer.disabled'):'computer.unsupported'),detail:`${translate(locale,'computer.accessibility')}: ${permission(state.status.accessibility)}\n${translate(locale,'computer.screen_recording')}: ${permission(state.status.screen_recording)}\n${state.error||state.status.message}`,buttons:['OK']});
      } },
      { id:'computer-stop', label: translate(locale, 'computer.stop'), enabled:computerEnabled, accelerator: 'CommandOrControl+Shift+Escape', click: () => { void computer?.command({action:'computer_stop'}).catch(error=>console.error(error)); } },
    ] }] : []),
  ]));
}
app.whenReady().then(async () => {
  locale = (process.env.PERO_LOCALE || app.getLocale()).startsWith('zh') ? 'zh-CN' : 'en';
  const profile = app.getPath('userData');
  window = new BrowserWindow({ ...testWindowOptions, title: product.name, width: 1280, height: 900, minWidth: 760, minHeight: 600,
    webPreferences: { ...testWindowOptions.webPreferences, preload: resolve(__dirname, 'product-preload.cjs'), contextIsolation: true, nodeIntegration: false, sandbox: true } });
  protocol.handle('pero-app', request => apps.serve(request));
  // Only the product shell has a preload; App documents retain their separate origin.
  protocol.handle('pero', async request => {
    const url = new URL(request.url);
    if (url.host === 'reader' || product.chat && url.host === 'chat') {
      const directory = resolve(root, 'web', url.host);
      const file = resolve(directory, '.' + decodeURIComponent(url.pathname));
      if (!file.startsWith(directory + sep)) return new Response('Not found', { status: 404 });
      const response = await net.fetch(pathToFileURL(file).href);
      const headers = new Headers(response.headers);
      headers.set('Content-Security-Policy', "default-src 'self'; script-src 'self' 'wasm-unsafe-eval'; style-src 'self' 'unsafe-inline'; img-src 'self' data: blob:; connect-src 'self'; worker-src 'self'; " + (url.host === 'chat' ? 'frame-src pero-app: http://127.0.0.1:*; ' : '') + "object-src 'none'");
      return new Response(response.body, { status: response.status, headers });
    }
    if (url.host !== 'workbench' || url.pathname !== '/') return new Response('Not found', { status: 404 });
    return new Response(readFileSync(resolve(root, 'desktop/dist/product.html')), {
      headers: { 'Content-Type': 'text/html', 'Content-Security-Policy': "default-src 'none'; script-src 'unsafe-inline'; style-src 'unsafe-inline'; img-src data: blob:; frame-src pero-app: pero://chat pero://reader" },
    });
  });
  if (product.chat) {
    computer = new DesktopComputer(resolve(root,'bin',process.platform==='win32'?'pero-computer.exe':'pero-computer'),resolve(profile,'computer-use'),event=>send('product:event',event),{
      permissions: computerPermissions,
      save: enabled => saveComputer('settings.computer', { enabled }),
      saveApplication: (application_id, allowed) => saveComputer('settings.computer.application', { application_id, allowed }),
    });
    globalShortcut.register('CommandOrControl+Shift+Escape',()=>{void computer?.command({action:'computer_stop'}).catch(error=>console.error(error));});
  }
  appUse = product.chat ? new DesktopAppUse(() => window, event => send('product:event', event), resolve(profile, 'app-use-evidence'),{describe:()=>apps.describeWrites(),apply:(write,signal,goal)=>apps.applyWrite(write,signal,goal)},computer,artifactDelivery.deliver,new NotebookInspector(__dirname)) : undefined;
  const appUseEnvironment = await appUse?.start();
  host = spawn(resolve(root, 'bin', process.platform === 'win32' ? 'pero-host.exe' : 'pero-host'), ['--stdio'], { cwd: app.getPath('home'), env: {
    ...Object.fromEntries(Object.entries(process.env).filter(([key]) => !key.startsWith('PERO_'))),
    ...harnessEnvironment(process.env.PERO_ENV_FILE || resolve(profile, '.env')),
    ...appUseEnvironment,
    PERO_SETTINGS_PATH: resolve(profile, 'runtime-settings.json'), PERO_HISTORY_PATH: resolve(profile, 'sessions.jsonl'),
    PERO_APPS_ROOT: resolve(profile, 'apps'), PERO_BUILTIN_APPS_ROOT: resolve(root, 'apps'),
    PERO_REQUIRED_APPS: product.required.join(','),
    PERO_APP_NODE: product.node === 'bundled' ? resolve(root, 'runtime/node/bin/node') : product.node === 'system' ? 'node' : resolve(root, 'runtime/unavailable-node'),
    PERO_LOCALE: locale,
    ...(product.python === 'bundled' ? { PERO_BUNDLED_APP_PYTHON: resolve(root, 'runtime/python/bin/python3') } : {}),
    ...(process.env.PERO_PAPER_PCGYM_CHECKOUT ? { PERO_PAPER_PCGYM_CHECKOUT: process.env.PERO_PAPER_PCGYM_CHECKOUT } : {}),
    ...(process.env.PERO_PAPER_SCIENTIFIC_PYTHON ? { PERO_PAPER_SCIENTIFIC_PYTHON: process.env.PERO_PAPER_SCIENTIFIC_PYTHON } : {}),
    ...(product.chat ? {
      PATH: [resolve(root, 'bin'), resolve(root, 'node_modules/.bin'), process.env.PATH, resolve(app.getPath('home'), '.local/bin'), '/opt/homebrew/bin'].filter(Boolean).join(delimiter),
      PERO_AGENT_ROOT: root, PERO_ADAPTER_NODE: process.execPath,
      PERO_MCP_PROVIDER_SCRIPT: resolve(__dirname, 'mcp-provider.cjs'),
      PERO_NODE_BINARY: product.node === 'bundled' ? resolve(root, 'runtime/node/bin/node') : product.node === 'system' ? 'node' : process.execPath,
      ...(process.env.PERO_AGENTS_FILE ? { PERO_AGENTS_FILE: process.env.PERO_AGENTS_FILE } : {}),
    } : {}),
  }, stdio: 'pipe' });
  // ChildProcess close follows exit AND stdio closure, including final Host events.
  hostClosed = new Promise<void>(resolve => host.once('close', () => resolve()));
  createInterface({ input: host.stdout! }).on('line', line => {
    const message = JSON.parse(line);
    if (artifactDelivery.accept(message)) return;
    if (message.kind === 'computer_settings' || message.kind === 'computer_settings_error') {
      const pending = computerWrites.get(message.request_id);
      if (pending) { clearTimeout(pending.timer); computerWrites.delete(message.request_id); }
      if (message.kind === 'computer_settings') {
        computerEnabled = message.data.enabled;
        void computer?.restore(computerEnabled, message.data.allowed_applications).then(()=>pending?.resolve(),error=>pending?.reject(error)); menus();
      } else pending?.reject(new Error('Could not save Computer Use settings'));
      return;
    }
    appUse?.accept(message);
    if (apps.accept(message)) return;
    if (message.kind === 'ready') { ready = true; resolveReady(); }
    if (message.kind === 'settings') {
      locale = message.text === 'zh-CN' ? 'zh-CN' : 'en'; menus();
      send('product:context', context());
    }
    if (product.chat && ['ready', 'session_history_status', 'agents', 'workspace', 'replay', 'thread_history', 'thread_history_error', 'mcp_runtime', 'mcp_app_view', 'mcp_error', 'workbench_settings', 'context_files', 'context_candidates', 'context_resolved', 'context_error', 'artifact_catalog', 'artifact_registered', 'artifact_presented', 'artifact_document', 'artifact_context', 'artifact_error', 'workspace_files_list', 'workspace_files_document', 'workspace_files_error', 'workspace_changes', 'workspace_changes_catalog', 'workspace_change_diff', 'workspace_changes_error', 'session_created', 'agent_info', 'session_authenticated', 'session_auth_required', 'session_auth_error', 'user_message', 'session_connecting', 'session_ready', 'session_update', 'model_changed', 'configuration_changed', 'turn_started', 'turn_finished', 'session_usage', 'permission', 'user_questions', 'user_questions_resolved', 'user_questions_error', 'session_error', 'session_closed', 'session_deleted', 'command_rejected', 'error'].includes(message.kind)) {
      send('product:event', message);
    }
  });
  host.stderr?.on('data', data => console.error(String(data)));
  const stopped = () => { ready = false; artifactDelivery.close(); appUse?.reset(); void computer?.stop(); apps.close(); for (const pending of computerWrites.values()) { clearTimeout(pending.timer); pending.reject(new Error('The local runtime stopped')); } computerWrites.clear(); send('product:event', { version: 1, kind: 'disconnected', request_id: null, text: '' }); };
  host.on('error', stopped); host.on('exit', stopped);
  const trusted = (event: Electron.IpcMainInvokeEvent) => {
    if (event.sender !== window.webContents || event.senderFrame?.url !== 'pero://workbench/') throw new Error('Untrusted sender');
  };
  ipcMain.handle('product:connect', event => { trusted(event); return context(); });
  ipcMain.handle('product:content-read', (sender, value: unknown) => {
    trusted(sender);
    if(!appUse) throw new Error('Result files are unavailable');
    const request=ConversationContentRead.parse(value);
    return appUse.results.read(request.thread,request.request);
  });
  ipcMain.handle('product:app-use', async (event, command: {action?:string;thread_id?:string;scope?:{app:string;panel:string};options?:unknown}) => {
    trusted(event);
    if(command?.action==='context'&&command.scope&&typeof command.thread_id==='string'){if(!appUse)throw new Error('App context is unavailable');return appUse.draftContext.freeze(command.scope,command.thread_id,command.options);}
    if(command?.action==='select'){appUse?.authority.select(command.thread_id||undefined);return;}
    if(command?.action!=='revoke'||typeof command.thread_id!=='string')throw new Error('Invalid App Use command');
    appUse?.authority.revoke(command.thread_id,command.scope);
  });
  ipcMain.handle('product:open-external', async (event, value: unknown) => {
    trusted(event);
    if(typeof value!=='string'||value.length>4096)throw new Error('Invalid link');
    const url=new URL(value);
    if(!['http:','https:'].includes(url.protocol))throw new Error('Unsupported link');
    await shell.openExternal(url.href);
  });
  ipcMain.handle('product:session', async (event, command: unknown) => {
    trusted(event);
    if (!product.chat || !ready || !command || typeof command !== 'object' || Array.isArray(command)) throw new Error('Chat runtime is unavailable');
    const value = command as { action?: string; method?: string; kind?: unknown; request_id?: unknown; thread_id?: unknown };
    if (value.action === 'composer_catalog' && appUse) return appUse.composerCatalog(value);
    if (value.action === 'choose_workspace') {
      const selected = await dialog.showOpenDialog(window, { properties: ['openDirectory'] });
      if (!selected.canceled && selected.filePaths[0]) host.stdin!.write(JSON.stringify({ action: 'workspace', path: selected.filePaths[0] }) + '\n');
      return;
    }
    if (value.action === 'choose_context') {
      const kind = value.kind ?? undefined;
      if (kind !== undefined && (!['file', 'image', 'directory'].includes(String(kind)) || typeof value.request_id !== 'string' || !value.request_id || value.request_id.length > 128)) throw new Error('Invalid context picker request');
      const selected = await dialog.showOpenDialog(window, {
        properties: kind === 'directory' ? ['openDirectory'] : kind === undefined ? ['openFile', 'multiSelections'] : ['openFile'],
        ...(kind === 'image' ? { filters: [{ name: 'Images', extensions: ['png', 'jpg', 'jpeg', 'gif', 'webp'] }] } : {}),
      });
      if (!selected.canceled && selected.filePaths.length) host.stdin!.write(JSON.stringify(kind === undefined
        ? { action: 'attach_files', paths: selected.filePaths }
        : { action: 'resolve_context', request_id: value.request_id, kind, source: selected.filePaths[0] }) + '\n');
      return;
    }
    if (value.action === 'choose_document') {
      const selected=await dialog.showOpenDialog(window,{properties:['openFile']});
      if(!selected.canceled && selected.filePaths[0]) host.stdin!.write(JSON.stringify({method:'documents',action:'open',request_id:'open-file',path:selected.filePaths[0]})+'\n');
      return;
    }
    if (value.action === 'choose_artifact_file') {
      if (typeof value.thread_id !== 'string') throw new Error('Invalid artifact picker intent');
      const selected = await dialog.showOpenDialog(window, { properties: ['openFile'] });
      if (!selected.canceled && selected.filePaths[0]) host.stdin!.write(JSON.stringify({ method: 'artifacts', action: 'register_file', request_id: randomUUID(), thread_id: value.thread_id, path: selected.filePaths[0] }) + '\n');
      return;
    }
    if ((!['list_agents', 'load_thread_history', 'workspace', 'new_session', 'reconnect_session', 'prompt', 'cancel', 'permission', 'answer_user_questions', 'model', 'configure', 'authenticate', 'close', 'delete', 'search_context', 'resolve_context', 'attach_files'].includes(value.action || '') && !['mcp', 'settings.workbench', 'settings.workbench.get', 'settings.engram', 'settings.engram.get', 'settings.engram.document', 'documents', 'workspace_files', 'artifacts', 'workspace_changes'].includes(value.method || '')) || JSON.stringify(value).length > 16_000_000) throw new Error('Invalid session command');
    appUse?.command(value as {action?:string;thread_id?:string});
    host.stdin!.write(JSON.stringify(value) + '\n');
  });
  ipcMain.handle('product:open', async (event, name: unknown, panel: unknown) => {
    trusted(event);
    const entry = product.selectApp(name, panel);
    let timer: ReturnType<typeof setTimeout> | undefined;
    try {
      await Promise.race([hostReady, new Promise((_, reject) => { timer = setTimeout(() => reject(new Error('Runtime startup timed out. Restart the application.')), 10000); })]);
      await apps.command({ action: 'apps_list' });
      await apps.command({ action: 'apps_open', name: entry.app, panel: entry.panel });
    } finally { clearTimeout(timer); }
  });
  nativeTheme.on('updated', () => { send('product:context', context()); });
  bindAppFrameEditing(window.webContents);
  window.webContents.on('did-start-navigation', (_event, _url, _inPlace, main) => { if (main) appUse?.reset(); });
  window.webContents.on('render-process-gone', () => appUse?.reset());
  window.webContents.setWindowOpenHandler(({ url }) => {
    if (/^https?:\/\//.test(url)) void shell.openExternal(url);
    return { action: 'deny' };
  });
  window.webContents.on('will-navigate', event => event.preventDefault());
  menus();
  await window.loadURL('pero://workbench/');
});
app.on('window-all-closed', () => app.quit());
let quitting = false;
let quitReady = false;
app.on('before-quit', event => {
  if (quitReady) return;
  event.preventDefault();
  if (quitting) return;
  quitting = true; globalShortcut.unregisterAll(); apps.close();
  void (appUse?.close() || Promise.resolve()).catch(error=>console.error(error)).finally(async () => {
    host?.stdin?.end();
    await hostClosed;
    quitReady = true;
    app.quit();
  });
});
