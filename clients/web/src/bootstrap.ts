import {mountMcpSurfaces} from './mcp-surfaces';
import { connectHost } from './host-connection';
import { installAutomation } from './automation';
import {installContentAnalysis} from './content-analysis';
import { loadContentResult, cancelContentResult } from './content-results';
import type { ContentChunk, ConversationReadParameters } from '../../../packages/content-source/index';
import init, { run, receive_host_event, snapshot, has_unsaved_documents, checkpoint_workspace, request_window_close, paste_image, set_system_theme } from './wasm/pero_ui';
import { appChatLauncher } from './app-chat';
import { openExistingAppSession } from './app-session';
import { previewContext } from './context-preview';
import themes from './theme.generated.json';
import './shell.css';
import { applyAppearance } from '../../../packages/app-sdk/src/tokens/appearance';
import { normalizeLocale, translate } from '../../../resources/locales';
import { mountAppSurfaces, type AppSurface, type AppSurfaceBatch } from './apps';
import { admitAgents, exchangeMcpSettings } from './mcp-settings-bridge';
import { mountArtifactPreview, type ArtifactSurface } from './artifact-preview';
import { mountLinuxDesktop, type LinuxDesktopHost } from './linux-desktop-surface';

export interface HostEvent { version: number; kind: string; request_id: string | null; text: string; message_key?: string; thread_id?: string; data?: unknown }
declare global {
  interface Window {
    peroShortcutMenu(json:string):void;
    peroHasUnsavedDocuments():boolean;
    peroWorkspaceCheckpoint(discard?:boolean):Promise<void>;
    peroPrepareWindowClose():Promise<boolean>;
    peroWindowCloseResult(ready:boolean):void;
    peroAllowUnloadOnce?:boolean;
    pero?: LinuxDesktopHost & { shortcutMenu(menu:import('../../../protocol/generated/shortcuts').ShortcutMenu):Promise<void>; webCommand(command:object):Promise<void>; readContent(request:ConversationReadParameters):Promise<ContentChunk>; connect(): Promise<HostEvent>; getLocale(): Promise<string>; setLocale(locale: string): Promise<void>; sendProbe(request: { id: string; text: string }): Promise<void>; onEvent(callback: (event: HostEvent) => void): () => void; sessionCommand(command: object): Promise<void>; remoteCommand(command: object): Promise<unknown>; computerCommand(command: object): Promise<unknown>; appsCommand(command: object): Promise<void>; appUseCommand(command: object): Promise<unknown>; chooseWorkspace(): Promise<void>; chooseContext(command?: object): Promise<void> };
    peroSendProbe(json: string): void;
    peroSetLocale(locale: string): void;
    peroSessionCommand(json: string): void;
    peroAppSurface(json: string): void;
    peroLinuxDesktopSurface(json: string): void;
    peroArtifactSurface(json: string): void;
    peroOpenAppLocation(json:string):void;
    peroAppChatOverlay(json: string): void;
    peroDiagnostics: { snapshot: typeof snapshot };
  }
}
const loading = document.getElementById('loading')!;
let locale = normalizeLocale(navigator.language);
const t = (key: Parameters<typeof translate>[1]) => translate(locale, key);
const updateDocument = () => { document.documentElement.lang = locale; document.title = t('window.title'); loading.textContent = t('loading'); };
updateDocument();
try {
  if (window.pero) locale = normalizeLocale(await window.pero.getLocale());
  updateDocument();
  const dark = matchMedia('(prefers-color-scheme: dark)').matches;
  for (const [key, value] of Object.entries(dark ? themes.dark : themes.light)) {
    document.documentElement.style.setProperty(`--pero-${key}`, value);
  }
  window.peroShortcutMenu = json => { void window.pero?.shortcutMenu(JSON.parse(json)); };
  await init();
  const mcpSurfaces=mountMcpSurfaces();
  window.peroMcpAppSurface=json=>mcpSurfaces.update(JSON.parse(json));
  window.peroLinuxDesktopSurface = window.pero ? mountLinuxDesktop(window.pero, t('linux_desktop.title')) : () => {};
  const artifactPreview = mountArtifactPreview(
    (target, text, id) => receive_host_event(JSON.stringify({ version: 1, kind: 'artifact_compose', request_id: id, text, data: target })),
    target => receive_host_event(JSON.stringify({ version: 1, kind: 'artifact_select', request_id: null, text: '', data: target })),
    (target, action) => receive_host_event(JSON.stringify({ version: 1, kind: 'artifact_inline_action', request_id: null, text: action, data: target })),
  );
  window.peroArtifactSurface = json => artifactPreview.update(JSON.parse(json) as ArtifactSurface);
  installContentAnalysis();
  let closeDecision:((ready:boolean)=>void)|undefined;
  window.peroWindowCloseResult=ready=>{const decide=closeDecision;closeDecision=undefined;decide?.(ready);};
  window.peroPrepareWindowClose=()=>new Promise(resolve=>{
    if(closeDecision){resolve(false);return;}
    closeDecision=resolve;
    request_window_close();
  });
  window.peroHasUnsavedDocuments=has_unsaved_documents;
  window.peroWorkspaceCheckpoint=async(discard=false)=>{
    const json=checkpoint_workspace(discard);
    if(!json||!window.pero)throw new Error(t('workspace.save_failed'));
    await window.pero.sessionCommand(JSON.parse(json));
  };
  window.addEventListener('beforeunload',event=>{
    if(window.peroAllowUnloadOnce){window.peroAllowUnloadOnce=false;return;}
    if(window.pero||has_unsaved_documents()){event.preventDefault();event.returnValue='';}
  });
  const launchAppChat=appChatLauncher({
    open:scope=>receive_host_event(JSON.stringify({version:1,kind:'app_scope',request_id:null,text:'',data:scope})),
    draft:async()=>{const state=JSON.parse(snapshot());return {threadId:state.chats?.[state.activeChat]?.id,scope:state.scope};},
    command:async value=>{
      if(!window.pero)throw new Error(t('error.browser'));
      const request=value as {action?:string;options?:{capture?:boolean}};
      if(request.action!=='context'||request.options?.capture!==true)return window.pero.appUseCommand(value);
      apps.suspendChatOverlay(true);
      try {
        await new Promise<void>(resolve=>requestAnimationFrame(()=>requestAnimationFrame(()=>resolve())));
        return await window.pero.appUseCommand(value);
      } finally { apps.suspendChatOverlay(false); }
    },
    deliver:(thread_id,contexts,text,replace)=>receive_host_event(JSON.stringify({version:1,kind:'compose_context',request_id:null,text,data:{thread_id,contexts,replace}})),
  });
  let webSurfaces: object = {action:'web_surfaces', surfaces:[]};
  const apps = mountAppSurfaces(async value=>{
    if ('action' in value && value.action === 'remote_notebook_run_artifact') {
      if (!window.pero) throw new Error('Open Notebook in the connected Desktop Workbench.');
      return window.pero.remoteCommand(value);
    }
    if ('action' in value && value.action === 'skill_chat_open') {
      receive_host_event(JSON.stringify({version:1,kind:'skill_chat_open',request_id:null,text:'',data:value})); return;
    }
    if ('action' in value && ['sdkpage','sdkbadge'].includes(String(value.action))) {
      receive_host_event(JSON.stringify({version:1,kind:value.action === 'sdkpage' ? 'app_sdk_page' : 'app_sdk_badge',request_id:null,text:'',data:value})); return;
    }
    if ('action' in value && value.action === 'scientific_paper_open') {
      const before = JSON.parse(snapshot());
      if (!before.apps?.some((app: { name: string; enabled: boolean; panels: { id: string }[] }) => app.name === 'paper-agent' && app.enabled && app.panels.some(panel => panel.id === 'main'))) throw new Error('Paper App is not installed and enabled in this product');
      receive_host_event(JSON.stringify({ version: 1, kind: 'scientific_paper_open', request_id: null, text: '', data: {} }));
      const deadline = performance.now() + 5000;
      while (performance.now() < deadline) {
        await new Promise<void>(resolve => requestAnimationFrame(() => resolve()));
        const current = JSON.parse(snapshot());
        if (current.activeApp?.name === 'paper-agent' && current.activeApp?.panel === 'main') return;
      }
      throw new Error('Paper App did not open');
    }
    if ('action' in value && value.action === 'automation_session_open') {
      return openExistingAppSession((value as {action:'automation_session_open';sessionId:string}).sessionId, {
        snapshot: () => JSON.parse(snapshot()),
        open: () => receive_host_event(JSON.stringify({version:1,kind:'automation_session_open',request_id:null,text:'',data:value})),
        frame: () => new Promise<void>(resolve => requestAnimationFrame(() => resolve())),
        now: () => performance.now(),
      });
    }
    if ('action' in value && (value.action === 'notebook_research_source' || value.action === 'project_pdf_source') && 'app' in value) {
      const catalog = JSON.parse(snapshot()).apps as { name: string; enabled: boolean; panels: { id: string }[] }[] | undefined;
      if (!catalog?.some(app => app.name === value.app && app.enabled && app.panels.some(panel => panel.id === 'main')))
        throw new Error('Research source App is unavailable');
      receive_host_event(JSON.stringify({version:1,kind:value.action,request_id:null,text:'',data:value}));
      return;
    }
    return window.pero?window.pero.appsCommand(value):Promise.reject(new Error(t('error.browser')));},launchAppChat,({header,text,location})=>receive_host_event(JSON.stringify({version:1,kind:'document_open',request_id:null,text,data:location?{header,location}:header})),pane=>receive_host_event(JSON.stringify({version:1,kind:'pane_focus',request_id:null,text:'',data:{id:pane}})),async slot=>{
    receive_host_event(JSON.stringify({version:1,kind:'app_chat_slot',request_id:null,text:'',data:slot}));
    if(!slot)return false;
    const deadline=performance.now()+5000;
    while(performance.now()<deadline) {
      await new Promise<void>(resolve=>requestAnimationFrame(()=>resolve()));
      const rendered=JSON.parse(snapshot()).appChatSlot;
      if(rendered?.scope?.app===slot.scope.app && rendered.scope.panel===slot.scope.panel &&
        (['x','y','width','height'] as const).every(key=>Math.abs(rendered.rect?.[key]-slot.rect[key])<0.01) && apps.overlayMatches(slot.rect)) {
        await new Promise<void>(resolve=>requestAnimationFrame(()=>requestAnimationFrame(()=>resolve())));
        return apps.overlayMatches(slot.rect);
      }
    }
    return false;
  },receive_host_event, input => {
    if (!window.pero) return Promise.reject(new Error('unavailable'));
    return exchangeMcpSettings({
      sessionCommand: command => window.pero!.sessionCommand(command),
      onEvent: callback => window.pero!.onEvent(callback),
    }, input, admitAgents(JSON.parse(snapshot()).agents), `app-mcp-${crypto.randomUUID()}`);
  }, open => {
    // Browser tabs use Electron child views, which sit above the rendered backdrop.
    void window.pero?.webCommand(open ? {action:'web_surfaces', surfaces:[]} : webSurfaces)
      .catch(error => console.error(error));
  });
  window.peroAppUseRevoke = async(thread,scope) => {await window.pero!.appUseCommand({action:'revoke',thread_id:thread,scope});};
  window.peroOpenAppLocation = input => {const value=JSON.parse(input);apps.openLocation(value.app,value.panel,value.location);};
  window.peroAppSurface = json => apps.surface(JSON.parse(json) as AppSurface|AppSurfaceBatch);
  window.peroAppChatOverlay = json => apps.overlay(JSON.parse(json));
  window.peroSendProbe = (json) => {
    const request = JSON.parse(json);
    if (!window.pero) {
      queueMicrotask(() => receive_host_event(JSON.stringify({ version: 1, kind: 'error', request_id: request.id, text: '', message_key: 'error.browser' })));
      return;
    }
    window.pero.sendProbe(request).catch(() => receive_host_event(JSON.stringify({ version: 1, kind: 'error', request_id: request.id, text: '', message_key: 'error.connection' })));
  };
  // Workbench operator controls are not exposed through App write routes.
  const automationOperations = installAutomation(command => window.pero
    ? window.pero.sessionCommand(command) : Promise.reject(new Error('Desktop Host required')));
  const onEvent = (event: HostEvent) => {
    mcpSurfaces.observe(event);
    automationOperations.event(event);
    if (event.kind === 'automation_operations_open') return;
    if (event.kind === 'settings') { locale = normalizeLocale(event.text); updateDocument(); }
    if (event.kind === 'shortcut_command' && apps.windowModal) return;
    receive_host_event(JSON.stringify(event));
    if (event.kind === 'workbench_settings') applyAppearance(JSON.parse(snapshot()).appearance);
    apps.event(event);
  };
  window.peroSetLocale = (value) => {
    if (window.pero) window.pero.setLocale(value).catch(() => onEvent({ version: 1, kind: 'error', request_id: null, text: '', message_key: 'error.settings' }));
    else queueMicrotask(() => onEvent({ version: 1, kind: 'settings', request_id: null, text: normalizeLocale(value) }));
  };
  window.peroSessionCommand = (json) => {
    const command = JSON.parse(json);
    if(command.action==='artifact_compose_result'){artifactPreview.reply(command.id,command.error);return;}
    if(command.action==='automation_open'){onEvent({version:1,kind:'automation_open',request_id:null,text:''});return;}
    if(typeof command.action==='string'&&command.action.startsWith('web_')) {
      if (command.action === 'web_surface' || command.action === 'web_surfaces') {
        webSurfaces = command;
        if (apps.windowModal) return;
      }
      if(window.pero)void window.pero.webCommand(command).catch(()=>onEvent({version:1,kind:'web_error',request_id:null,text:t('error.connection')}));else onEvent({version:1,kind:'web_error',request_id:null,text:t('error.browser')});return;}
    if(command.action==='cancel_read_result'){cancelContentResult(command.request_id);return;}
    if(command.action==='read_result'){void loadContentResult(command,request=>window.pero?window.pero.readContent(request):Promise.reject(new Error(t('error.browser'))),onEvent);return;}
    if(command.action==='app_context_preview'){previewContext(command.reference,context=>receive_host_event(JSON.stringify({version:1,kind:'compose_context',request_id:null,text:'',data:{thread_id:command.thread_id,contexts:[context]}})));return;}
    if (!window.pero && command.method === 'settings.workbench') {
      // Browser preview keeps appearance in memory; Desktop persists via Host.
      queueMicrotask(() => onEvent({version:1,kind:'workbench_settings',request_id:null,text:'',data:command.preferences}));
      return;
    }
    if (!window.pero) { queueMicrotask(() => onEvent({version:1,kind:'error',request_id:null,text:'',message_key:'error.agent_browser'})); return; }
    const pending = command.action==='app_use_selection' ? window.pero.appUseCommand({action:'select',thread_id:command.thread_id}) : typeof command.action === 'string' && command.action.startsWith('apps_') ? window.pero.appsCommand(command) : typeof command.action === 'string' && command.action.startsWith('computer_') ? window.pero.computerCommand(command) : typeof command.action === 'string' && command.action.startsWith('remote_') ? window.pero.remoteCommand(command) : command.action === 'choose_workspace' ? window.pero.chooseWorkspace() : command.action === 'choose_context' ? window.pero.chooseContext(command.kind ? command : undefined) : window.pero.sessionCommand(command);
    pending.catch(() => {
      if (command.method === 'shared_project_campaigns') {
        onEvent({version:1,kind:'project_campaigns_result',request_id:command.request_id ?? null,
          text:'',data:{ok:false,error:t('error.connection')}});
        return;
      }
      onEvent({version:1,kind:command.method === 'project_agent' ? 'project_agent_error' : command.method === 'pull_requests' ? 'pull_request_error' : command.method === 'workspace_changes' ? 'workspace_changes_error' : command.action === 'load_thread_history' ? 'thread_history_error' : command.action === 'search_context' || command.action === 'resolve_context' || command.action === 'choose_context' && command.kind ? 'context_error' : command.thread_id?'session_error':'error',thread_id:command.thread_id,request_id:command.request_id ?? null,text:t('error.connection')});
    });
  };
  run(JSON.stringify(themes), dark, locale);
  matchMedia('(prefers-color-scheme: dark)').addEventListener('change', event => {
    set_system_theme(event.matches);
    applyAppearance(JSON.parse(snapshot()).appearance);
  });
  window.peroDiagnostics = { snapshot };
  document.addEventListener('paste', (event: ClipboardEvent) => {
    const before = JSON.parse(snapshot());
    if (!before.composerFocused || !before.chatVisible) return;
    const images = [...(event.clipboardData?.items ?? [])].filter(item=>item.kind === 'file' && item.type.startsWith('image/'));
    if (!images.length) return;
    event.preventDefault();
    for (const item of images) {
      const file = item.getAsFile();
      if (!file) continue;
      if (file.size > 10_000_000) { paste_image('', file.type); continue; }
      const reader = new FileReader();
      reader.addEventListener('load', () => {
        if (JSON.parse(snapshot()).activeChat === before.activeChat) paste_image(String(reader.result).split(',')[1], file.type);
      });
      reader.readAsDataURL(file);
    }
  }, true);
  // GPUI opens its Web window after asynchronous GPU initialization.
  const deadline = performance.now() + 30000;
  while (!JSON.parse(snapshot()).ready) {
    if (performance.now() > deadline) throw new Error('GPUI initialization timed out');
    await new Promise(requestAnimationFrame);
  }
  if (window.pero) {
    await connectHost(window.pero, onEvent);
    await window.pero.sessionCommand({method:'settings.workbench.get'});
    await window.pero.sessionCommand({method:'icons',action:'get',request_id:'icon-themes-startup'});
    await window.pero.sessionCommand({action:'list_agents',history:'catalog'});
    // The local workbench is ready even while Cloud refresh/enrollment waits.
    void window.pero.remoteCommand({action:'remote_refresh'}).catch(() => {});
    void window.pero.computerCommand({action:'computer_get'}).catch(() => {});
    void window.pero.sessionCommand({action:'local_worker_init'}).catch(() => onEvent({version:1,kind:'error',request_id:null,text:'',message_key:'error.connection'}));
    await window.pero.appsCommand({action:'apps_list'});
  }
  loading.remove();
} catch (error) {
  console.error(error);
  loading.textContent = t('error.loading');
  loading.setAttribute('role', 'alert');
}
