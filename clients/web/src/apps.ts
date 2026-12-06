import { appPanelSlot, type AppPanelSlot } from '../../../packages/app-sdk/src/surfaces/app-panel-slot';
import { appPresentation } from './app-sdk-presentation';
import { admitPaperNavigation } from './app-navigation';
import { mountAppExamples } from './app-examples';
import { reclaimAfterCanvasPress, type CanvasFocus } from './canvas-focus';
import { mountAppPreparation } from './app-preparation';
import { translate, normalizeLocale } from '../../../resources/locales';
import type { HostEvent } from './bootstrap';
import themes from './theme.generated.json';
import { applyAppearance, type AppearanceSnapshot } from '../../../packages/app-sdk/src/tokens/appearance';
import { mountAppUseFrames } from './app-use';
import { AppDocuments } from '../../../packages/content-source/app-document';
import type { IconThemePackage } from '../../../packages/icons/theme';
import type { DocumentHeader } from '../../../protocol/generated/host';

declare global { interface Window { peroColumnHeader?(json: string): void } }

export type AppSurface = { visible: boolean; name?: string; panel?: string; projectId?: string; left?: number; top?: number; width?: number; height?: number; roundTopLeft?: boolean; dark: boolean; locale: string; appearance?: AppearanceSnapshot; pane?:number; focused?:boolean; open?:{name:string;panel:string}[] };
export type AppSurfaceSlot=Omit<AppSurface,'dark'|'locale'|'appearance'|'open'>;
export type AppSurfaceBatch = {surfaces:AppSurfaceSlot[];dark:boolean;locale:string;appearance?:AppearanceSnapshot;open?:{name:string;panel:string}[]};
type Mount = {region:HTMLElement;status:HTMLDivElement;useStatus:HTMLDivElement;surface:AppSurface;error:string;statusKey?:string;embedded?:boolean;presenceExpiry?:ReturnType<typeof setTimeout>};
type Frame = { documents:AppDocuments; element: HTMLIFrameElement; name: string; panel: string; ready: boolean; windowModal?: boolean; failed: boolean; timer: ReturnType<typeof setTimeout>; contextKey?: string; dispose(): void };
type AppUsePresence = { scope: { app: string; panel: string }; title?: string; standing: string[]; tasks: { id: string; actions: string[]; expiresAt: number }[] };
export type AppChatSlot = { scope: { app: string; panel: string }; rect: { x: number; y: number; width: number; height: number } };
type SlotRequest = { frame: Frame; id: string; rect: AppChatSlot['rect'] };

/** Retains App documents across navigation; GPUI owns selection and layout. */
export function mountAppSurfaces(command: (value: object) => Promise<unknown>, onChat?: (context: { name: string; panel: string; text?: string;options?:unknown }) => void|Promise<unknown>, onDocument?:(value:ReturnType<AppDocuments['admit']>)=>void,onFocus?:(pane:number)=>void,onChatSlot?:(slot:AppChatSlot|null)=>boolean|Promise<boolean>,onExamples?:(json:string)=>void,mcpSettings?:(input:unknown)=>Promise<unknown>, onWindowModal?:(open:boolean)=>void) {
  const frames = new Map<string, Frame>();
  const examples=mountAppExamples((scope,request)=>frames.get(`${scope.app}:${scope.panel}`)?.element.contentWindow?.postMessage(request,'*'),onExamples);
  window.peroColumnHeader = json => {
    const value = JSON.parse(json) as { name?: string; panel?: string; id?: string };
    const frame = frames.get(`${value.name}:${value.panel}`);
    frame?.element.contentWindow?.postMessage({ type: 'pero:app:event', event: 'column-header', value: { id: value.id } }, '*');
  };
  const appUse = mountAppUseFrames();
  const presence = new Map<string, AppUsePresence & { thread: string }>();
  const mounts=new Map<string,Mount>();
  const panelRequests = new Map<string, { owner: Frame; value: AppPanelSlot; error?: string }>();
  const panelLoads = new Set<string>();
  const panelReply = (owner: Frame, id: string, active: boolean, error?: string) => {
    owner.element.contentWindow?.postMessage({ type: 'pero:app:panel-slot-result', id, active, ...(error ? { error } : {}) }, '*');
  };
  let iconTheme:IconThemePackage|null=null;
  const region = document.createElement('section');
  region.id = 'pero-app-surface';
  region.setAttribute('aria-label', 'App');
  region.hidden = true;
  const backdrop = document.createElement('div');
  backdrop.className = 'app-window-backdrop';
  backdrop.hidden = true;
  backdrop.addEventListener('pointerdown', event => event.preventDefault());
  region.append(backdrop);
  document.body.append(region);
  let modalFrame: Frame | undefined;
  let surface: AppSurface = { visible: false, dark: false, locale: 'en' };
  const preparation = mountAppPreparation(command, () => normalizeLocale(surface.locale) === 'zh-CN');
  let chatOverlay: {x:number;y:number;width:number;height:number}|null = null;
  let chatOverlaySuspended = false;
  const slotRequests = new Map<Frame, SlotRequest>();
  let presentedSlot: SlotRequest | undefined;
  let presentedKey = '';
  let slotGeneration = 0;
  const key = (name?: string, panel?: string) => `${name}:${panel}`;
  const respondSlot = (request: SlotRequest, active: boolean) => {
    const url = new URL(request.frame.element.src);
    request.frame.element.contentWindow?.postMessage({type:'pero:app:chat-slot-result',id:request.id,active},`${url.protocol}//${url.host}`);
  };
  const reconcileSlot = () => {
    let candidate: { request: SlotRequest; value: AppChatSlot } | undefined;
    for (const request of slotRequests.values()) {
      const {frame,rect} = request;
      const slot = mounts.get(key(frame.name,frame.panel));
      if (!frame.element.isConnected || !frame.ready || !slot?.surface.visible) continue;
      const box=frame.element.getBoundingClientRect();
      const x=box.left+rect.x, y=box.top+rect.y;
      if (rect.x < 0 || rect.y < 0 || rect.width < 320 || rect.height < 240 ||
          rect.x+rect.width > box.width || rect.y+rect.height > box.height ||
          x < 0 || y < 0 || x+rect.width > innerWidth || y+rect.height > innerHeight) continue;
      candidate={request,value:{scope:{app:frame.name,panel:frame.panel},rect:{x,y,width:rect.width,height:rect.height}}};
      break;
    }
    const nextKey = candidate ? JSON.stringify([candidate.request.id,candidate.value]) : '';
    if (nextKey === presentedKey) return;
    if (presentedSlot) respondSlot(presentedSlot,false);
    presentedSlot=candidate?.request; presentedKey=nextKey;
    const generation=++slotGeneration;
    const current=candidate;
    void Promise.resolve(onChatSlot?.(current?.value ?? null) ?? false).then(accepted=>{
      if (generation !== slotGeneration || !current) return;
      respondSlot(current.request,accepted);
    },()=>{if(generation===slotGeneration && current)respondSlot(current.request,false);});
  };
  const mount=(name:string,panel:string)=>{
    const identity=key(name,panel);let slot=mounts.get(identity);if(slot)return slot;
    const element=document.createElement('section');element.className='app-panel-surface';element.setAttribute('aria-label',name);
    const status=document.createElement('div');status.className='app-panel-status';
    const useStatus=document.createElement('div');useStatus.className='app-panel-use-status';useStatus.hidden=true;useStatus.setAttribute('aria-label','App Use');
    useStatus.style.cssText='position:absolute;bottom:0;left:0;right:0;display:none;flex-wrap:wrap;gap:6px 12px;padding:5px 10px;box-sizing:border-box;border-top:1px solid var(--pero-border);background:var(--pero-surface);color:var(--pero-text);font:12px system-ui';
    element.append(status,useStatus);region.append(element);
    slot={region:element,status,useStatus,surface:{...surface,name,panel,visible:false},error:''};mounts.set(identity,slot);return slot;
  };
  const active = (slot:Mount) => frames.get(key(slot.surface.name,slot.surface.panel));
  // Geometry updates on every prepaint during window resize. Re-posting Host
  // context each time remounts App theme effects and blanks EmbedPDF/canvas.
  const context = (frame:Frame) => {
    // Cache only deliveries made after the App has installed its listener.
    if (!frame.ready) return;
    const value=mounts.get(key(frame.name,frame.panel))?.surface||surface;
    const next={appearance:value.appearance,dark:value.dark,locale:normalizeLocale(value.locale),active:value.visible,titlebar:true,hostColumnHeader:true,
      ...(frame.name === 'insights' ? { projectId: value.projectId ?? null } : {})};
    const serialized=JSON.stringify(next);
    if(frame.contextKey===serialized)return;
    frame.contextKey=serialized;
    frame.element.contentWindow?.postMessage({type:'pero:app:context',context:next},'*');
  };
  const renderPresence = (slot:Mount) => {
    const {surface,useStatus}=slot;
    clearTimeout(slot.presenceExpiry);
    const now = Date.now();
    let nextExpiry = Infinity;
    const chinese = normalizeLocale(surface.locale) === 'zh-CN';
    const reading = new Set(['observe', 'capture', 'verify', 'geometry', 'annotation', 'semantic']);
    useStatus.replaceChildren();
    if(onChat && active(slot)?.ready && !slot.embedded && !surface.projectId){
      const capture=document.createElement('button');capture.type='button';capture.textContent=chinese?'截图到对话':'Capture to chat';
      capture.style.cssText='font:inherit;border:1px solid var(--pero-border);border-radius:3px;padding:2px 7px;color:var(--pero-text);background:var(--pero-surface);cursor:pointer';
      capture.onclick=()=>{capture.disabled=true;const frame=active(slot);if(!frame)return;void Promise.resolve(onChat({name:frame.name,panel:frame.panel,options:{capture:true}})).then(()=>{capture.disabled=false;},error=>{capture.disabled=false;const message=document.createElement('span');message.setAttribute('role','alert');message.textContent=error instanceof Error?error.message:String(error);useStatus.append(message);});};
      useStatus.append(capture);
    }
    for (const value of presence.values()) {
      if (value.scope.app !== surface.name || value.scope.panel !== surface.panel) continue;
      const tasks = value.tasks.filter(task => task.expiresAt > now);
      if (!tasks.length && !value.standing.length) continue;
      for (const task of tasks) nextExpiry = Math.min(nextExpiry, task.expiresAt);
      const row = document.createElement('span');
      row.style.cssText = 'display:inline-flex;align-items:center;gap:8px';
      const label = document.createElement('span');
      const operating = tasks.some(task => task.actions.some(action => !reading.has(action)));
      const state = tasks.length ? operating ? chinese ? '正在操作' : 'operating' : chinese ? '正在读取' : 'reading' : chinese ? '允许读取' : 'reading allowed';
      label.textContent = `${value.title || 'Agent'} · ${state}${tasks.length > 1 ? ` (${tasks.length})` : ''}`;
      label.setAttribute('role', 'status');
      const revoke = document.createElement('button');
      revoke.type = 'button'; revoke.textContent = chinese ? '撤销此应用' : 'Revoke App';
      revoke.disabled = !window.peroAppUseRevoke;
      revoke.setAttribute('aria-label', `${chinese ? '撤销' : 'Revoke'} ${value.title || 'Agent'} App Use`);
      revoke.style.cssText = 'font:inherit;border:1px solid var(--pero-border);border-radius:3px;padding:2px 7px;color:var(--pero-text);background:var(--pero-surface);cursor:pointer';
      revoke.onclick = () => {
        if (!window.peroAppUseRevoke) return;
        revoke.disabled = true;
        void window.peroAppUseRevoke(value.thread,value.scope).catch(error => { label.textContent = error instanceof Error ? error.message : String(error); revoke.disabled = false; });
      };
      row.append(label, revoke); useStatus.append(row);
    }
    useStatus.hidden = !useStatus.childElementCount;
    useStatus.style.display = useStatus.hidden ? 'none' : 'flex';
    const height = useStatus.hidden ? 0 : useStatus.getBoundingClientRect().height;
    const frame=active(slot);if(frame)frame.element.style.height=height?`calc(100% - ${height}px)`:'100%';
    if(Number.isFinite(nextExpiry))slot.presenceExpiry=setTimeout(()=>renderPresence(slot),Math.max(1,nextExpiry-now));
  };
  const renderStatus = (slot:Mount) => {
    const {surface,status}=slot;
    const frame = active(slot);
    const record = preparation.get(surface.name);
    if (surface.visible) preparation.showInPanel(surface.name);
    const phase = record?.value.phase === 'ready' ? undefined : record?.value.phase;
    const t = (key: Parameters<typeof translate>[1]) => translate(normalizeLocale(surface.locale), key);
    const message = phase ? '' : slot.error || (frame?.failed ? t('apps.panel_timeout') : '');
    status.hidden = !!frame?.ready && !phase && !message;
    const nextKey = JSON.stringify([surface.locale, phase, message, status.hidden]);
    const log = phase ? record?.log.join('\n') ?? '' : '';
    if (nextKey === slot.statusKey) {
      const output = status.querySelector('pre');
      if (output && output.textContent !== log) output.textContent = log;
      return;
    }
    slot.statusKey = nextKey;
    const expanded = status.querySelector('details')?.open ?? false;
    const logFocused = status.querySelector('summary') === document.activeElement;
    status.replaceChildren();
    status.toggleAttribute('data-preparation', !!phase);
    if (status.hidden) return;
    const busy = !message && phase !== 'required' && phase !== 'failed';
    const card = document.createElement('div'); card.className = 'app-panel-status-card';
    const motif = document.createElement('div'); motif.className = 'app-panel-status-motif';
    motif.setAttribute('aria-hidden', 'true');
    motif.append(document.createElement('span'), document.createElement('span'), document.createElement('span'));
    const kicker = document.createElement('div'); kicker.className = 'app-panel-status-kicker';
    kicker.textContent = t(phase ? 'apps.env_panel_kicker' : 'apps.loading_panel_kicker');
    const title = document.createElement('strong');
    title.setAttribute('role', phase === 'failed' || message ? 'alert' : 'status');
    title.textContent = phase ? t(`apps.env_${phase}`) : t(message ? 'apps.open_failed' : 'apps.loading_panel');
    const description = document.createElement('p');
    description.textContent = message || t(phase === 'required' ? 'apps.env_notice' : phase === 'failed' ? 'apps.env_failed_hint' : phase ? 'apps.env_preparing_hint' : 'apps.loading_panel_hint');
    card.append(motif, kicker, title, description);
    if (busy) {
      const progress = document.createElement('div'); progress.className = 'app-panel-status-spinner';
      progress.setAttribute('aria-hidden', 'true');
      card.append(progress);
    }
    if (phase === 'required' || phase === 'failed') {
      const prepare = document.createElement('button');
      prepare.textContent = t(phase === 'required' ? 'apps.env_prepare' : 'apps.env_retry');
      prepare.onclick = async () => {
        prepare.disabled = true;
        try {
          await command({ action: 'apps_prepare', name: surface.name });
        } finally {
          prepare.disabled = false;
        }
      };
      card.append(prepare);
    } else if (message) {
      const retry = document.createElement('button');
      retry.textContent = t('apps.refresh');
      retry.onclick = () => {
        if (!surface.name) return;
        if (frame) { clearTimeout(frame.timer); frame.dispose(); frame.element.remove(); frames.delete(key(frame.name, frame.panel)); slotRequests.delete(frame); reconcileSlot(); }
        slot.error = ''; renderStatus(slot);
        void command({ action: 'apps_open', name: surface.name, panel: surface.panel });
      };
      card.append(retry);
    }
    if (phase) {
      const details = document.createElement('details'); details.open = expanded;
      const summary = document.createElement('summary'); summary.textContent = t('apps.env_log');
      const output = document.createElement('pre'); output.textContent = log;
      details.append(summary, output); card.append(details);
    }
    status.append(card);
    if (logFocused) card.querySelector('summary')?.focus({ preventScroll: true });
  };
  const update=()=>{
    for (const slot of mounts.values()) if (slot.embedded) slot.surface.visible = false;
    const paintedPanels = new Set<string>();
    for (const [id, request] of panelRequests) {
      const { owner, value } = request, parent = mounts.get(key(owner.name, owner.panel));
      if (!owner.element.isConnected || !frames.has(key(owner.name, owner.panel))) { panelRequests.delete(id); continue; }
      const target = mount(value.app, value.panel), rect = value.rect;
      const valid = !!rect && !!parent?.surface.visible && rect.x + rect.width <= (parent.surface.width || 0) + 1 && rect.y + rect.height <= (parent.surface.height || 0) + 1;
      if (target.surface.visible && !target.embedded) { panelReply(owner, id, false, 'This App panel is already visible in the workspace.'); continue; }
      if (valid && paintedPanels.has(key(value.app,value.panel))) { panelReply(owner,id,false,'This App panel is already embedded in another region.'); continue; }
      if (valid) {
        paintedPanels.add(key(value.app,value.panel));
        target.embedded = true;
        target.surface = { ...parent!.surface, name: value.app, panel: value.panel,
          left: (parent!.surface.left || 0) + rect!.x, top: (parent!.surface.top || 0) + rect!.y, width: rect!.width, height: rect!.height,
          roundTopLeft: !!parent!.surface.roundTopLeft && rect!.x <= 0 && rect!.y <= 0 };
      }
      panelReply(owner, id, valid && !!active(target)?.ready, request.error);
    }
    const visible=[...mounts.values()].filter(slot=>slot.surface.visible);
    region.hidden=!visible.length;
    const left=visible.length?Math.min(...visible.map(slot=>slot.surface.left||0)):0,top=visible.length?Math.min(...visible.map(slot=>slot.surface.top||0)):0;
    const right=Math.max(...visible.map(slot=>(slot.surface.left||0)+(slot.surface.width||0))),bottom=Math.max(...visible.map(slot=>(slot.surface.top||0)+(slot.surface.height||0)));
    region.style.cssText=visible.length?`left:${left}px;top:${top}px;width:${right-left}px;height:${bottom-top}px;pointer-events:none;overflow:visible;background:transparent`:'';
    for(const [name,value] of Object.entries(surface.dark?themes.dark:themes.light))region.style.setProperty(`--pero-${name}`,value);
    if(surface.appearance)applyAppearance(surface.appearance,region);
    for(const slot of mounts.values()) {
      const value=slot.surface;slot.region.hidden=!value.visible;
      // Page chrome, not reading surface: short App documents must not flash a
      // white slab through the iframe when their height chain is incomplete.
      // Match the workbench content cutout when this panel sits at that corner.
      const corner = value.roundTopLeft ? 'var(--pero-radius-panel)' : '0';
      slot.region.style.cssText=`position:absolute;left:${(value.left||0)-left}px;top:${(value.top||0)-top}px;width:${value.width||0}px;height:${value.height||0}px;overflow:hidden;border-top-left-radius:${corner};pointer-events:auto;color-scheme:${value.dark?'dark':'light'};background:var(--pero-material-chrome)`;
      const frame = active(slot);
      const x = value.left || 0, y = value.top || 0, w = value.width || 0, h = value.height || 0;
      const overlay = chatOverlaySuspended ? null : chatOverlay;
      const x1 = Math.max(0, (overlay?.x ?? 0) - x), y1 = Math.max(0, (overlay?.y ?? 0) - y);
      const x2 = Math.min(w, (overlay?.x ?? 0) + (overlay?.width ?? 0) - x), y2 = Math.min(h, (overlay?.y ?? 0) + (overlay?.height ?? 0) - y);
      const covered = !!overlay && value.visible && x2 > x1 && y2 > y1;
      if (frame) frame.element.dataset.peroChatCovered = String(covered);
      if (covered) slot.region.style.clipPath = `polygon(0 0,100% 0,100% 100%,0 100%,0 ${y1}px,${x1}px ${y1}px,${x1}px ${y2}px,${x2}px ${y2}px,${x2}px ${y1}px,0 ${y1}px)`;
      else slot.region.style.clipPath = '';
      renderStatus(slot);renderPresence(slot);
    }
    for(const frame of frames.values()) {
      // Keep the iframe in the layout tree while hidden: display:none after a
      // resize flicker blanks Chromium's compositor until a full reload.
      const shown=!!mounts.get(key(frame.name,frame.panel))?.surface.visible;
      frame.element.hidden=false;
      frame.element.style.visibility=shown?'visible':'hidden';
      frame.element.style.pointerEvents=shown?'auto':'none';
      frame.element.setAttribute('aria-hidden', shown ? 'false' : 'true');
      context(frame);
    }
    const hadModal = !!modalFrame;
    modalFrame = [...frames.values()].find(frame =>
      frame.windowModal && frame.ready && mounts.get(key(frame.name, frame.panel))?.surface.visible);
    backdrop.hidden = !modalFrame;
    region.classList.toggle('app-window-modal', !!modalFrame);
    for (const slot of mounts.values()) {
      const owner = !!modalFrame && active(slot) === modalFrame;
      slot.region.classList.toggle('app-window-modal-owner', owner);
      slot.region.inert = !!modalFrame && !owner;
    }
    if (hadModal !== !!modalFrame) onWindowModal?.(!!modalFrame);
    reconcileSlot();
  };
  const focus=()=>{
    const frame=[...frames.values()].find(frame=>frame.element===document.activeElement);
    const value=frame&&mounts.get(key(frame.name,frame.panel))?.surface;
    if(value?.visible&&value.pane!==undefined&&!value.focused)onFocus?.(value.pane);
  };
  window.addEventListener('blur',()=>queueMicrotask(focus));
  window.addEventListener('focus',focus);
  // GPUI reports composer focus from its own hit test. A retained cross-origin
  // tool iframe can take document.activeElement after pointerup. An App pane
  // iframe that this shell just focused keeps the keyboard.
  const canvasFocusOf = (active: Element | null): { active: CanvasFocus; paneFocused: boolean } => {
    if (active instanceof HTMLIFrameElement) {
      for (const frame of frames.values()) {
        if (frame.element !== active) continue;
        const surface = mounts.get(key(frame.name, frame.panel))?.surface;
        if (surface?.visible && surface.focused) return { active: 'pane-iframe', paneFocused: true };
      }
      return { active: 'tool-iframe', paneFocused: false };
    }
    if (active instanceof HTMLCanvasElement && active.hasAttribute('data-gpui-input')) {
      return { active: 'composer-input', paneFocused: false };
    }
    return { active: 'canvas', paneFocused: false };
  };
  const composerIsFocused = () => {
    const diagnostics = (window as unknown as { peroDiagnostics?: { snapshot?: () => string } }).peroDiagnostics;
    try { return JSON.parse(diagnostics?.snapshot?.() ?? '{}').composerFocused === true; }
    catch { return false; }
  };
  const reclaimCanvasInput = (target: HTMLCanvasElement) => {
    let pending = 0;
    const focusInput = () => {
      const where = canvasFocusOf(document.activeElement);
      const next = reclaimAfterCanvasPress({ composerFocused: composerIsFocused(), ...where });
      if (next === 'composer-input' && where.active !== 'composer-input') {
        const input = document.querySelector<HTMLElement>('[data-gpui-input]');
        (input ?? target).focus({ preventScroll: true });
      }
      if (pending++ < 6) requestAnimationFrame(focusInput);
    };
    focusInput();
  };
  const paintCanvas = (target: EventTarget | null): target is HTMLCanvasElement =>
    target instanceof HTMLCanvasElement && !target.hasAttribute('data-gpui-input');
  document.addEventListener('pointerdown', event => {
    if (paintCanvas(event.target)) reclaimCanvasInput(event.target);
  }, true);
  document.addEventListener('pointerup', event => {
    if (paintCanvas(event.target)) reclaimCanvasInput(event.target);
  }, true);
  window.addEventListener('message', event => {
    const frame = [...frames.values()].find(frame => frame.element.contentWindow === event.source);
    if (!frame) return;
    if (event.data?.type === 'pero:app:window-modal') {
      const url = new URL(frame.element.src);
      if (event.origin !== `${url.protocol}//${url.host}` || typeof event.data.open !== 'boolean') return;
      if (event.data.open && (modalFrame && modalFrame !== frame || !mounts.get(key(frame.name, frame.panel))?.surface.visible)) return;
      frame.windowModal = event.data.open;
      update();
      return;
    }
    if (event.data?.type === 'pero:app:panel-slot') {
      const url = new URL(frame.element.src);
      if (frame.name !== 'notebook' || event.origin !== `${url.protocol}//${url.host}`) return;
      try {
        const value = appPanelSlot(event.data), existing = panelRequests.get(value.id);
        if (existing && existing.owner !== frame) return;
        if (value.release) {
          panelRequests.delete(value.id);
          const identity = key(value.app, value.panel), slot = mounts.get(identity);
          if (slot?.embedded && ![...panelRequests.values()].some(request => key(request.value.app, request.value.panel) === identity)) {
            const embeddedFrame = frames.get(identity);
            if (embeddedFrame) { clearTimeout(embeddedFrame.timer); embeddedFrame.dispose(); embeddedFrame.element.remove(); frames.delete(identity); slotRequests.delete(embeddedFrame); }
            slot.region.remove(); mounts.delete(identity);
          }
        }
        else panelRequests.set(value.id, { owner: frame, value });
        const target = key(value.app, value.panel);
        if (!value.release && value.rect && !frames.has(target) && !panelLoads.has(target)) {
          panelLoads.add(target);
          void command({ action: 'apps_open', name: value.app, panel: value.panel, request_id: `app-panel:${value.id}` });
        }
        update();
      } catch (error) { if (typeof event.data.id === 'string') panelReply(frame, event.data.id, false, String(error)); }
      return;
    }
    if (event.data?.type === 'pero:app:sdk') {
      const url = new URL(frame.element.src), origin = `${url.protocol}//${url.host}`;
      const {id,operation,input} = event.data;
      if (event.origin !== origin || typeof id !== 'string' || !id || id.length > 128) return;
      const slot = mounts.get(key(frame.name,frame.panel));
      const apply = async () => {
        if (!slot?.surface.visible) throw new Error('Open the App before using its Host presentation');
        if (operation === 'verify-run-artifact') {
          if (frame.name !== 'notebook' || frame.panel !== 'main') throw new Error('Open Notebook to attach Run evidence.');
          return command({ action: 'remote_notebook_run_artifact', locator: input?.locator });
        }
        if (operation === 'mcp-settings') {
          if (frame.name !== 'connectors') throw new Error('This App cannot edit Agent MCP connectors');
          if (!mcpSettings) throw new Error('MCP connectors are unavailable');
          return mcpSettings(input);
        }
        const value = appPresentation(operation,input);
        if (value.kind === 'project-source') {
          if (frame.name !== 'research-ontology' || frame.panel !== 'main') throw new Error('Research Ontology App required');
          return command({action:'project_source',app:value.app,href:value.href});
        }
        if (value.kind === 'research-source') {
          if (frame.name !== 'notebook' || frame.panel !== 'main') throw new Error('This App cannot open Notebook evidence');
          return command({action:'notebook_research_source',app:value.app,href:value.href});
        }
        if (value.kind === 'skill') {
          if (frame.name !== 'connectors' && frame.name !== 'skills') throw new Error('Open installed skills from Customize');
          return command({action:'skill_chat_open',source:value.source,message:value.message});
        }
        if (value.kind === 'session') {
          if (!['insights', 'automations'].includes(frame.name)) throw new Error('This App cannot open Host sessions');
          return command({action:'automation_session_open',sessionId:value.sessionId});
        }
        if (value.kind === 'app') return command({action:'open',name:value.name,panel:value.panel});
        if (value.kind === 'page') return command({action:'sdkpage',page:value.page});
        if (value.kind === 'badge') return command({action:'sdkbadge',name:frame.name,count:value.count});
        const previous = slot.region.querySelector('[data-app-notice]'); previous?.remove();
        const notice = document.createElement('div'); notice.dataset.appNotice = ''; notice.setAttribute('role',value.tone === 'error' ? 'alert' : 'status');
        notice.style.cssText = 'position:absolute;top:8px;right:8px;left:8px;z-index:5;display:flex;gap:12px;align-items:center;padding:8px 12px;border:1px solid var(--pero-border);background:var(--pero-surface);color:var(--pero-text);font:13px system-ui';
        const text = document.createElement('span'); text.textContent = value.message; text.style.flex = '1';
        const close = document.createElement('button'); close.type = 'button'; close.textContent = '×'; close.setAttribute('aria-label',normalizeLocale(surface.locale) === 'zh-CN' ? '关闭通知' : 'Dismiss notification'); close.onclick = () => notice.remove();
        notice.append(text,close);slot.region.append(notice);
      };
      void apply().then(value => frame.element.contentWindow?.postMessage({type:'pero:app:sdk-result',id,ok:true,value},origin),
        error => frame.element.contentWindow?.postMessage({type:'pero:app:sdk-result',id,ok:false,error:String(error)},origin));
      return;
    }
    if (event.data?.type === 'pero:app:navigate') {
      const url = new URL(frame.element.src), origin = `${url.protocol}//${url.host}`;
      const id = admitPaperNavigation({ name: frame.name, panel: frame.panel, visible: !!mounts.get(key(frame.name, frame.panel))?.surface.visible, origin: event.origin, expectedOrigin: origin }, event.data);
      if (!id) return;
      void command({ action: 'scientific_paper_open' }).then(() => {
        frame.element.contentWindow?.postMessage({ type: 'pero:app:navigate-result', id, ok: true }, origin);
      }, error => frame.element.contentWindow?.postMessage({ type: 'pero:app:navigate-result', id, ok: false, error: String(error) }, origin));
      return;
    }
    if(event.data?.type==='pero:app:open-session' && frame.name==='automations' && mounts.get(key(frame.name,frame.panel))?.surface.visible) {
      const url=new URL(frame.element.src), sessionId=event.data.sessionId;
      if(event.origin===`${url.protocol}//${url.host}` && typeof sessionId==='string' && sessionId.length<=128)
        void command({action:'automation_session_open',sessionId});
      return;
    }
    if(event.data?.type==='pero:app:examples'){examples({app:frame.name,panel:frame.panel},event.data.state);return;}
    if(event.data?.type==='pero:app:chat-slot') {
      const url=new URL(frame.element.src), origin=`${url.protocol}//${url.host}`;
      const {id,rect}=event.data;
      if(event.origin!==origin || typeof id!=='string' || !id || id.length>128) return;
      const previous=slotRequests.get(frame);
      if(previous && previous.id!==id) respondSlot(previous,false);
      if(rect===null) {
        if(previous?.id===id) slotRequests.delete(frame);
        frame.element.contentWindow?.postMessage({type:'pero:app:chat-slot-result',id,active:false},origin);
      } else if(rect && [rect.x,rect.y,rect.width,rect.height].every((value:unknown)=>typeof value==='number' && Number.isFinite(value))) {
        slotRequests.set(frame,{frame,id,rect:{x:rect.x,y:rect.y,width:rect.width,height:rect.height}});
      } else return;
      reconcileSlot();
      if(rect!==null && presentedSlot?.frame!==frame) respondSlot({frame,id,rect},false);
      return;
    }
    if(event.data?.type==='pero:app:document' && typeof event.data.id==='string') {
      const url=new URL(frame.element.src);
      const origin=`${url.protocol}//${url.host}`;
      if(event.origin!==origin || !onDocument)return;
      try {
        onDocument(frame.documents.admit(event.data.document));
        frame.element.contentWindow?.postMessage({type:'pero:app:document-result',id:event.data.id,ok:true},origin);
      } catch(error) {
        frame.element.contentWindow?.postMessage({type:'pero:app:document-result',id:event.data.id,ok:false,error:error instanceof Error?error.message:String(error)},origin);
      }
      return;
    }
    if (event.data?.type === 'pero:app:chat') {
      if (event.data.text !== undefined && (typeof event.data.text !== 'string' || event.data.text.length > 64000)) return;
      const request=event.data;
      void Promise.resolve(onChat?.({name:frame.name,panel:frame.panel,text:request.text,options:request.options})).then(value=>{if(request.id)frame.element.contentWindow?.postMessage({type:'pero:app:chat-result',id:request.id,ok:true,value},'*');},error=>{if(request.id)frame.element.contentWindow?.postMessage({type:'pero:app:chat-result',id:request.id,ok:false,error:error instanceof Error?error.message:String(error)},'*');});
      return;
    }
    if (event.data?.type !== 'pero:app:ready') return;
    clearTimeout(frame.timer); frame.ready = true; frame.contextKey = undefined;
    frame.element.contentWindow?.postMessage({type:'pero:app:icon-theme',theme:iconTheme},'*');
    const slot=mounts.get(key(frame.name,frame.panel));if(slot?.surface.visible&&slot.surface.pane!==undefined&&slot.surface.focused)frame.element.contentWindow?.focus();
    context(frame);
    const location=pendingLocations.get(key(frame.name,frame.panel));
    if(location){frame.element.contentWindow?.postMessage({type:'pero:app:location',location},'*');pendingLocations.delete(key(frame.name,frame.panel));}
    update();
  });
  const pendingLocations=new Map<string,string>();
  return {
    get windowModal() { return !!modalFrame; },
    openLocation(app:string,panel:string,location:string) {const identity=key(app,panel),frame=frames.get(identity);if(frame?.ready)frame.element.contentWindow?.postMessage({type:'pero:app:location',location},'*');else pendingLocations.set(identity,location);},
    overlayMatches(rect: AppChatSlot['rect']) {
      if (chatOverlaySuspended || !chatOverlay) return false;
      // GPUI reports the painted area inside the slot border, not its outer box.
      return Math.abs(chatOverlay.x-rect.x)<=2 && Math.abs(chatOverlay.y-rect.y)<=2 &&
        Math.abs(chatOverlay.x+chatOverlay.width-rect.x-rect.width)<=2 &&
        Math.abs(chatOverlay.y+chatOverlay.height-rect.y-rect.height)<=2;
    },
    overlay(value: {x:number;y:number;width:number;height:number}|null) {
      if (JSON.stringify(chatOverlay) === JSON.stringify(value)) return;
      const closed = !!chatOverlay && !value;
      chatOverlay=value; update();
      if (!closed) return;
      for (const frame of frames.values()) frame.element.contentWindow?.postMessage({type:'pero:app:event', event:'chat:closed'}, '*');
    },
    suspendChatOverlay(value: boolean) { chatOverlaySuspended=value; update(); },
    surface(value: AppSurface|AppSurfaceBatch) {
      surface={visible:false,dark:value.dark,locale:value.locale,appearance:value.appearance};
      const previous=new Map([...mounts].map(([id,slot])=>[id,slot.surface]));
      for(const slot of mounts.values())slot.surface={...slot.surface,...surface};
      const values='surfaces' in value?value.surfaces:[value];
      for(const item of values)if(item.name&&item.panel) {
        const slot=mount(item.name,item.panel);const before=previous.get(key(item.name,item.panel));
        slot.embedded = false; slot.surface={...surface,...item};
        if(item.pane!==undefined&&item.focused&&(!before?.focused||!before?.visible)&&item.visible)active(slot)?.element.contentWindow?.focus();
      }
      if(value.open)for(const [identity,slot] of mounts) {
        if(value.open.some(item=>key(item.name,item.panel)===identity) || [...panelRequests.values()].some(request => value.open!.some(item => item.name === request.owner.name && item.panel === request.owner.panel) && key(request.value.app, request.value.panel) === identity))continue;
        const frame=frames.get(identity);if(frame){clearTimeout(frame.timer);frame.dispose();frame.element.remove();frames.delete(identity);slotRequests.delete(frame);}
        clearTimeout(slot.presenceExpiry);slot.region.remove();mounts.delete(identity);
      }
      update();
    },
    event(event: HostEvent) {
      if (event.kind === 'apps_preparation') {
        const value = event.data as { name: string; phase: string };
        const panels = [...mounts.values()].filter(slot => slot.surface.name === value.name);
        preparation.event(event, panels.length === 0);
        for (const slot of panels) {
          if (value.phase === 'ready' && slot.error && slot.surface.visible) {
            slot.error = '';
            void command({ action: 'apps_open', name: value.name, panel: slot.surface.panel });
          }
          renderStatus(slot);
        }
      }
      if(event.kind==='icon_themes'||event.kind==='icon_themes_error'){iconTheme=(event.data as {theme:IconThemePackage|null}).theme;for(const frame of frames.values())frame.element.contentWindow?.postMessage({type:'pero:app:icon-theme',theme:iconTheme},'*');}
      if(event.kind==='app_written'){for(const frame of frames.values())if(frame.name===(event.data as {app:string}).app){frame.element.contentWindow?.postMessage({type:'pero:app:data-changed'},'*');frame.element.contentWindow?.postMessage({type:'pero:app:event',event:'app:written',value:{app:frame.name}},'*');}}
      if (event.kind === 'apps_opened') {
        const value = event.data as { name: string; panel: string; url: string };
        const identity = key(value.name, value.panel);
        panelLoads.delete(identity);
        if (event.request_id?.startsWith('app-panel:') && !panelRequests.has(event.request_id.slice(10))) return;
        const slot=mount(value.name,value.panel);
        if (!frames.has(identity)) {
          const element = document.createElement('iframe');
          element.title = value.name;
          element.allow = 'clipboard-read; clipboard-write';
          element.sandbox.add('allow-scripts', 'allow-same-origin', 'allow-downloads', 'allow-popups', 'allow-forms');
          const frame: Frame = { documents:new AppDocuments(value.name,value.panel),element, name: value.name, panel: value.panel, ready: false, failed: false, dispose: () => {}, timer: setTimeout(() => {
            frame.failed = true;
            renderStatus(slot);
          }, 15000) };
          frames.set(identity, frame);
          element.src = value.url;
          frame.dispose = appUse.register(element, frame.name, frame.panel, () => frame.ready && slot.surface.visible);
          slot.region.prepend(element);
        }
        slot.error = ''; update();
      } else if (event.kind === 'apps_error' && event.request_id?.startsWith('app-panel:')) {
        const id = event.request_id.slice(10), request = panelRequests.get(id);
        if (request) { request.error = event.text; panelLoads.delete(key(request.value.app, request.value.panel)); panelReply(request.owner, id, false, event.text); }
      } else if (event.kind === 'apps_error') {
        const slot=[...mounts.values()].find(slot=>slot.surface.visible&&slot.surface.focused)||[...mounts.values()].find(slot=>slot.surface.visible);if(slot){slot.error=event.text;renderStatus(slot);}
      } else if (event.kind === 'apps_catalog') {
        const catalog = event.data as { name: string; enabled: boolean }[];
        for (const [identity, frame] of frames) {
          if (!catalog.some(app => app.name === frame.name && app.enabled)) {
            clearTimeout(frame.timer); frame.dispose(); frame.element.remove(); frames.delete(identity); slotRequests.delete(frame);
          }
        }
        update();
      } else if (event.kind === 'app_use_presence' && event.thread_id) {
        const value = event.data as AppUsePresence;
        presence.set(JSON.stringify([event.thread_id, value.scope.app, value.scope.panel]), { ...value, thread: event.thread_id }); for(const slot of mounts.values())renderPresence(slot);
      } else if (event.kind === 'disconnected') {
        for (const frame of frames.values()) { clearTimeout(frame.timer); frame.dispose(); frame.element.remove(); }
        frames.clear(); slotRequests.clear();
        presence.clear();
        for(const slot of mounts.values())if(slot.surface.visible)slot.error=translate(normalizeLocale(surface.locale),'error.connection');
        update();
      }
    },
  };
}
