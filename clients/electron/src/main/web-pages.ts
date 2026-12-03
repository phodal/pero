import {WebContentsView,dialog,session,type BrowserWindow,type Session,type Event as ElectronEvent} from 'electron';
import {createHash,randomUUID} from 'node:crypto';
import type {WebCommand,WebDocument,SurfaceBounds,WebSurfaceSlot} from '../../../../protocol/generated/host';
import {WebAddress} from '../../../../packages/content-source/web-address.ts';
import {WebLocation,inlineHtml} from '../../../../packages/content-source/web-location.ts';
import {WebSessions,restorePage,type WebPageState} from './web-sessions.ts';
import type {BrowserTab,PageEffects} from './browser-use/browser-use.ts';
type Event={version:1;kind:string;request_id:null;text:string;data?:unknown};
type Page={view:WebContentsView;document:WebDocument;browserAuthorization?:string;effects?:PageEffects};

/** Browser engines own navigation; GPUI supplies selected sources and measured slots. */
export class WebPages {
  private pages=new Map<string,Page>();
  private html=new Map<string,string>();
  private partition:Session;
  private sessions:WebSessions;
  private loaded:Promise<void>;
  private permissions=new Set<string>();
  private focusedSurface:string|undefined;
  constructor(private window:BrowserWindow,private send:(event:Event)=>void,sessionPath:string,private ownsMcp:(url:string)=>boolean=()=>false) {
    this.sessions=new WebSessions(sessionPath);
    this.loaded=this.sessions.load().catch(error=>this.error(String(error)));
    this.partition=session.fromPartition('persist:pero-web-content');
    this.partition.protocol.handle('pero-html',request=>{
      const html=this.html.get(request.url);
      return html===undefined?new Response('HTML source is unavailable',{status:404}):
        new Response(html,{headers:{'Content-Type':'text/html; charset=utf-8','Cache-Control':'no-store','Content-Security-Policy':"object-src 'none'"}});
    });
    const permissionKey=(origin:string,permission:string)=>{const url=URL.canParse(origin)?new URL(origin):undefined;return `${url?`${url.protocol}//${url.host}`:origin}|${permission}`;};
    this.partition.setPermissionCheckHandler((_contents,permission,origin)=>this.permissions.has(permissionKey(origin,permission)));
    this.partition.setPermissionRequestHandler((contents,permission,respond,details)=>{
      const page=[...this.pages.values()].find(page=>page.view.webContents===contents);
      if(!page){respond(false);return;}
      void dialog.showMessageBox(this.window,{type:'question',message:`Allow ${permission}?`,
        detail:details.requestingUrl||contents.getURL(),buttons:['Deny','Allow for this session'],defaultId:0,cancelId:0})
        .then(answer=>{if(answer.response===1)this.permissions.add(permissionKey(details.requestingUrl||contents.getURL(),permission));respond(answer.response===1);this.notice(page,answer.response===1?`${permission} allowed for this session`:`${permission} denied`);},()=>respond(false));
    });
    this.partition.setDisplayMediaRequestHandler((request,respond)=>{
      respond({});
      const page=[...this.pages.values()].find(page=>page.view.webContents.mainFrame===request.frame?.top);
      if(page)this.notice(page,'The operating-system screen picker is unavailable.');
    },{useSystemPicker:true});
    this.partition.on('will-download',(event,item,contents)=>{
      const page=[...this.pages.values()].find(page=>page.view.webContents===contents);
      if(page?.effects?.download){page.effects.download(event,item);return;}
      item.setSaveDialogOptions({title:'Save download',defaultPath:item.getFilename()});
      item.on('updated',()=>{if(page)this.notice(page,`Downloading ${item.getFilename()}: ${item.getReceivedBytes()} / ${item.getTotalBytes()} bytes`);});
      item.once('done',(_event,state)=>{if(page)this.notice(page,state==='completed'?`Saved ${item.getSavePath()}`:`Download ${state}`);});
    });
  }
  private error(text:string){this.send({version:1,kind:'web_error',request_id:null,text});}
  private notice(page:Page,text:string){page.document.observation.notice=text;this.emit('web_state',page);}
  private emit(kind:string,page:Page) {
    const contents=page.view.webContents;
    page.document.observation.can_back=contents.navigationHistory.canGoBack();
    page.document.observation.can_forward=contents.navigationHistory.canGoForward();
    const data=page.browserAuthorization ? {...page.document,observation:{...page.document.observation,notice:page.browserAuthorization}} : page.document;
    this.send({version:1,kind,request_id:null,text:'',data});
  }
  private fail(page:Page,message:string) {page.document.observation.load={kind:'failed',message};this.emit('web_state',page);}
  private navigate(page:Page,address:WebAddress) {
    page.document.observation.url=address.text;
    page.document.observation.load={kind:'loading'};this.emit('web_state',page);
    if(page.view.getVisible()&&this.window.isVisible()&&this.window.isFocused())page.view.webContents.focus();
    void page.view.webContents.loadURL(address.text).catch(error=>{if(!page.view.webContents.isDestroyed()&&error.code!=='ERR_ABORTED')this.fail(page,error.message);});
  }
  private async open(document:WebDocument,restored=false,initialOrigin?:string) {
    const previous=this.pages.get(document.id);
    if(previous){this.emit(restored?'web_state':'web_opened',previous);return;}
    const view=new WebContentsView({webPreferences:{sandbox:true,contextIsolation:true,nodeIntegration:false,
      session:this.partition,enableBlinkFeatures:'WebMCP'}});
    view.setVisible(false);this.window.contentView.addChildView(view);
    const page:Page={view,document};this.pages.set(document.id,page);
    if(document.html){
      const url=`pero-html://${createHash('sha256').update(document.id).digest('hex')}/`;
      this.html.set(url,document.html.html);
      if(document.observation.url==='about:blank')document.observation.url=url;
    }
    const contents=view.webContents;
    let pageState:WebPageState|undefined;
    const observe=()=>{
      try {page.document.observation.url=WebLocation.parse(contents.getURL()||page.document.observation.url).text;}catch {return;}
      page.document.observation.title=contents.getTitle()||document.observation.title;this.emit('web_state',page);
    };
    contents.on('focus',()=>this.send({version:1,kind:'web_focused',request_id:null,text:'',data:{id:page.document.id}}));
    contents.on('did-start-loading',()=>{page.document.observation.load={kind:'loading'};this.emit('web_state',page);});
    contents.on('did-finish-load',()=>{
      if(page.document.observation.load.kind!=='failed')page.document.observation.load={kind:'ready'};
      observe();
      if(pageState){const state=pageState;pageState=undefined;void contents.executeJavaScript(`(${restorePage.toString()})(${JSON.stringify(state)})`).catch(error=>this.notice(page,`Page state could not be restored: ${String(error)}`));}
    });
    contents.on('did-navigate',(_event,_url,status)=>{if(status>=400)this.fail(page,`HTTP ${status}`);observe();});
    contents.on('did-navigate-in-page',observe);contents.on('page-title-updated',observe);
    contents.on('did-fail-load',(_event,code,message,_url,main)=>{if(main&&code!==-3)this.fail(page,message);});
    contents.on('render-process-gone',(_event,details)=>this.fail(page,details.reason));
    contents.on('before-input-event',(event,input)=>{
      if(input.type!=='keyDown'||input.alt||input.shift)return;
      const key=input.key.toLowerCase();
      if((input.meta||input.control)&&key==='l') {
        event.preventDefault();if(this.window.isFocused())this.window.webContents.focus();this.send({version:1,kind:'web_choose',request_id:null,text:''});
        return;
      }
      const primary=process.platform==='darwin'?input.meta:input.control;
      if(!primary)return;
      if(key==='c')contents.copy();
      else if(key==='x')contents.cut();
      else if(key==='v')contents.paste();
      else if(key==='a')contents.selectAll();
      else return;
      event.preventDefault();
    });
    const navigation=(event:ElectronEvent,url:string)=>{
      try {WebAddress.parse(url);}catch {event.preventDefault();this.notice(page,'This navigation is unavailable. Use an HTTP or HTTPS address.');}
    };
    contents.on('will-navigate',navigation);contents.on('will-redirect',navigation);
    contents.setWindowOpenHandler(({url})=>{
      const effects=page.effects;
      try {
        const address=effects?effects.approvePopup(url):WebAddress.parse(url).text;
        if(!address){effects?.popup({kind:'blocked',reason:'The new tab is outside the authorized site.'});return {action:'deny'};}
        const {tabId,ready}=this.openNewTab(address,effects?new URL(address).origin:undefined);
        effects?.popup({kind:'tabOpened',tabId,authorized:false});
        void ready.catch(error=>this.error(String(error)));
      } catch {this.notice(page,'This popup cannot be opened as an HTTP or HTTPS page.');}
      return {action:'deny'};
    });
    this.emit(restored?'web_state':'web_opened',page);
    await this.loaded;
    if(contents.isDestroyed())return;
    const saved=restored?this.sessions.get(document.id):undefined;
    if(saved){
      pageState=saved.page;
      await contents.navigationHistory.restore({entries:saved.entries,index:saved.index}).catch(error=>this.fail(page,`Browser history could not be restored: ${String(error)}`));
    } else {
      let blockedRedirect=false;
      const redirect=(event:Electron.Event<Electron.WebContentsWillRedirectEventParams>)=>{
        if(event.isMainFrame&&new URL(event.url).origin!==initialOrigin){
          blockedRedirect=true;
          event.preventDefault();
        }
      };
      if(initialOrigin)contents.on('will-redirect',redirect);
      try {
        await contents.loadURL(document.observation.url).catch(error=>{
          if(contents.isDestroyed())return;
          if(blockedRedirect)this.fail(page,'The new tab redirected outside the authorized site.');
          else if(error.code!=='ERR_ABORTED')this.fail(page,error.message);
        });
      } finally {
        if(initialOrigin&&!contents.isDestroyed())contents.off('will-redirect',redirect);
      }
    }
  }
  private urlDocument(address:WebAddress):WebDocument {
    return {id:address.text,observation:{url:address.text,title:address.title,load:{kind:'loading'},can_back:false,can_forward:false}};
  }
  private surfaces(slots:WebSurfaceSlot[]) {
    const focused=slots.find(slot=>slot.focused)?.id;
    for(const [id,page] of this.pages) {
      const slot=slots.find(slot=>slot.id===id);
      const visible=!!slot&&slot.bounds.width>0&&slot.bounds.height>0;
      if(visible){const bounds=slot.bounds;page.view.setBounds({x:Math.round(bounds.x),y:Math.round(bounds.y),width:Math.round(bounds.width),height:Math.round(bounds.height)});}
      const wasVisible=page.view.getVisible();page.view.setVisible(visible);
      if(visible&&slot.focused&&(this.focusedSurface!==id||!wasVisible)&&this.window.isVisible()&&this.window.isFocused())page.view.webContents.focus();
    }
    this.focusedSurface=focused;
  }

  openNewTab(url:string,initialOrigin?:string) {
    const document=this.urlDocument(WebAddress.parse(url));
    document.id='web-tab:'+randomUUID();
    return {tabId:document.id,ready:this.open(document,false,initialOrigin)};
  }
  focusedBrowserTab(authorizationNotice?:string): BrowserTab | undefined {
    const id=this.focusedSurface;
    if(!id)return;
    const page=this.pages.get(id);
    if(!page||page.document.html||this.ownsMcp(page.view.webContents.getURL()))return;
    const contents=page.view.webContents;
    return {
      id, contents,
      focused:()=>this.focusedSurface===id,
      visible:()=>!this.window.isDestroyed()&&!this.window.isMinimized()&&this.pages.get(id)===page&&page.view.getVisible(),
      activate:()=>this.emit('web_opened',page),
      close:()=>this.command({action:'web_close',id}),
      trackEffects:effects=>{
        page.effects=effects;
        return ()=>{if(page.effects===effects)delete page.effects;};
      },
      authorizationChanged:active=>{
        page.browserAuthorization=active?authorizationNotice:undefined;
        if(!contents.isDestroyed())this.emit('web_state',page);
      },
    };
  }
  async checkpoint(){await this.sessions.save(new Map([...this.pages].map(([id,page])=>[id,page.view.webContents])));}
  async prepareClose(owns:(url:string)=>boolean){for(const page of this.pages.values())if(owns(page.view.webContents.getURL()))await page.view.webContents.executeJavaScript('window.peroMcpTeardown?.()');}
  async command(input:unknown) {
    // Only trusted renderer transport reaches this entry. Pages have no preload/IPC.
    if(!input||typeof input!=='object'||Array.isArray(input))throw new Error('Invalid Web command');
    const value=input as Record<string,unknown>,action=value.action;
    if(typeof action!=='string'||!['web_open','web_html','web_restore','web_navigate','web_back','web_forward','web_reload','web_close','web_surface','web_surfaces'].includes(action))throw new Error('Invalid Web action');
    const bounds=(input:unknown):SurfaceBounds=>{
      const value=input as Record<string,unknown>;
      if(!value||typeof value!=='object'||Object.keys(value).length!==4||!['x','y','width','height'].every(key=>typeof value[key]==='number'&&Number.isFinite(value[key]))||Number(value.width)<0||Number(value.height)<0)throw new Error('Invalid Web geometry');
      return value as unknown as SurfaceBounds;
    };
    if(action==='web_surfaces') {
      if(Object.keys(value).some(key=>!['action','surfaces'].includes(key))||!Array.isArray(value.surfaces))throw new Error('Invalid Web surfaces');
      const slots=value.surfaces.map((input:unknown):WebSurfaceSlot=>{
        if(!input||typeof input!=='object'||Array.isArray(input))throw new Error('Invalid Web surface');
        const slot=input as Record<string,unknown>;
        if(Object.keys(slot).some(key=>!['id','bounds','focused'].includes(key))||typeof slot.id!=='string'||typeof slot.focused!=='boolean')throw new Error('Invalid Web surface');
        return {id:slot.id,bounds:bounds(slot.bounds),focused:slot.focused};
      });
      this.surfaces(slots);return;
    }
    const keys=action==='web_html'?['action','source']:action==='web_open'?['action','url']:action==='web_restore'?['action','id','url','html']:action==='web_navigate'?['action','id','url']:action==='web_surface'?['action','id','bounds']:['action','id'];
    if(Object.keys(value).some(key=>!keys.includes(key))||(action==='web_open'||action==='web_restore'||action==='web_navigate')&&typeof value.url!=='string'||action!=='web_open'&&action!=='web_html'&&!(typeof value.id==='string'||action==='web_surface'&&value.id===null))throw new Error('Invalid Web command');
    if(action==='web_surface'&&value.bounds!==undefined)bounds(value.bounds);
    const command=value as unknown as Exclude<WebCommand,{action:"web_surfaces"}>;
    if(command.action==='web_open'){await this.open(this.urlDocument(WebAddress.parse(command.url)));return;}
    if(command.action==='web_html'){
      const html=inlineHtml(command.source);await this.open({id:`html:${html.id}`,html,observation:{url:'about:blank',title:html.title,load:{kind:'loading'},can_back:false,can_forward:false}});return;
    }
    if(command.action==='web_restore'){
      const html=command.html?inlineHtml(command.html):undefined;
      if(html&&command.id!==`html:${html.id}`)throw new Error('HTML source identity changed');
      if(!html&&!/^web-tab:[a-f0-9]{8}(?:-[a-f0-9]{4}){3}-[a-f0-9]{12}$/i.test(command.id))WebAddress.parse(command.id);
      const document=html?{id:command.id,html,observation:{url:WebLocation.parse(command.url).text,title:html.title,load:{kind:'loading' as const},can_back:false,can_forward:false}}:this.urlDocument(WebAddress.parse(command.url));
      document.id=command.id;
      await this.open(document,true);return;
    }
    if(command.action==='web_surface'){this.surfaces(command.id&&command.bounds?[{id:command.id,bounds:command.bounds,focused:true}]:[]);return;}
    const page=this.pages.get(command.id);if(!page)throw new Error('The Web page is closed');
    if(command.action==='web_navigate'){this.navigate(page,WebAddress.parse(command.url));return;}
    const history=page.view.webContents.navigationHistory;
    if(command.action==='web_back'&&history.canGoBack())history.goBack();
    if(command.action==='web_forward'&&history.canGoForward())history.goForward();
    if(command.action==='web_reload')page.view.webContents.reload();
    if(command.action==='web_close') {
      if(this.ownsMcp(page.view.webContents.getURL()))await page.view.webContents.executeJavaScript('window.peroMcpTeardown?.()');
      this.window.contentView.removeChildView(page.view);page.view.webContents.close();this.pages.delete(command.id);
      if(page.document.html)this.html.delete(`pero-html://${createHash('sha256').update(command.id).digest('hex')}/`);
      this.send({version:1,kind:'web_closed',request_id:null,text:'',data:{id:command.id}});
    }
  }
  dispose() {for(const page of this.pages.values()){if(!this.window.isDestroyed())this.window.contentView.removeChildView(page.view);if(!page.view.webContents.isDestroyed())page.view.webContents.close();}this.pages.clear();this.html.clear();this.permissions.clear();this.partition.protocol.unhandle('pero-html');}
}
