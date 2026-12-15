// Host JSONL protocol between the Electron shell and `pero-host --stdio`.
// Source of truth for protocol/generated/; run `npm run gen:contracts` after edits.
import "@typespec/json-schema";
import "./apps.tsp";
import "./shortcuts.tsp";
import "./contributions.tsp";
import "./automation.tsp";
import "./session-artifacts.tsp";
import "./workspace-changes.tsp";
import "./pull-requests.tsp";

using JsonSchema;

@jsonSchema
namespace Pero.Host;

@minLength(1) @maxLength(128) scalar ThreadId extends string;

/** Catalog key resolved by the UI from locales/*.json. */
scalar MessageKey extends string;

/** ACP payload forwarded unchanged; its shape is owned by the ACP schema. */
model AcpPayload is Record<unknown>;

/** Spread into a model to reject unknown fields, matching serde `deny_unknown_fields`. */
model Closed {
  ...Record<never>;
}

model LocalWorkerBinding {project_id:string; workspace_key:string; path:string; agent_ids:string[]; ...Closed}
model LocalWorkerSummary {id:string; name:string; url:string; bindings:LocalWorkerBinding[]; ...Closed}
model LocalWorkerConfig {id:string; name:string; url:string; token:string; bindings:LocalWorkerBinding[]; ...Closed}
model LocalWorkerStartCommand {action:"local_worker_start"; request_id:string; worker:LocalWorkerConfig; ...Closed}
model LocalWorkerStopCommand {action:"local_worker_stop"; request_id:string; ...Closed}
model LocalWorkerGetCommand {action:"local_worker_get"; request_id:string; ...Closed}
@oneOf union LocalWorkerRequest {LocalWorkerStartCommand,LocalWorkerStopCommand,LocalWorkerGetCommand}

// Standalone workspace documents are UI content, outside Agent history.
model ConversationOrigin {kind:"conversation";thread_id:string;...Closed}
model FileOrigin {kind:"file";path:string;...Closed}
model AppOrigin {kind:"app";app:string;panel:string;...Closed}
model McpOrigin {kind:"mcp";server:string;thread_id:string;...Closed}
@oneOf union ContentOrigin {ConversationOrigin,FileOrigin,AppOrigin,McpOrigin}
model DocumentSource {id:string;title:string;origin:ContentOrigin;...Closed}
model PlainContentFormat {kind:"json"|"json_lines"|"text"|"markdown";...Closed}
model CodeContentFormat {kind:"code";language:string;...Closed}
@oneOf union ContentFormat {PlainContentFormat,CodeContentFormat}
model DocumentHeader {source:DocumentSource;revision:safeint;format:ContentFormat;...Closed}
model OpenFileDocument {method:"documents";action:"open";request_id:string;path:string;...Closed}
model FollowFileDocument {method:"documents";action:"follow";request_id:string;source:string;href:string;...Closed}
model SaveFileDocument {method:"documents";action:"save";request_id:string;source:string;revision:safeint;text:string;...Closed}
model FileCopy {path:string;text:string;protected_sources:string[];...Closed}
model SaveAsFileDocument {method:"documents";action:"save_as";request_id:string;copy:FileCopy;...Closed}
model SaveDraftFileDocument {method:"documents";action:"save_draft";request_id:string;draft:DraftRef;...Closed}
model SaveAsReferenceFileDocument {method:"documents";action:"save_as_reference";request_id:string;path:string;source:SourceKey;draft:DraftRef|null;protected_sources:string[];...Closed}
model ChooseDocumentSave {action:"choose_document_save";request_id:string;suggested:string;...Closed}
model ReleaseFileDocument {method:"documents";action:"release";source:string;...Closed}
@oneOf union FileDocumentRequest {OpenFileDocument,FollowFileDocument,SaveFileDocument,SaveAsFileDocument,SaveDraftFileDocument,SaveAsReferenceFileDocument,ReleaseFileDocument}
model DocumentSaveChooseEvent {kind:"document_save_choose";...EventBase}
model DocumentSavePathEvent {kind:"document_save_path";...EventBase;data:{path:string;...Closed}}
model DocumentSaveCancelledEvent {kind:"document_save_cancelled";...EventBase}
model DocumentChooseEvent {kind:"document_choose";...EventBase}
model ReaderLocation {record:uint32;...Closed}
model LocatedDocumentHeader {header:DocumentHeader;location:ReaderLocation;...Closed}
model DocumentOpenEvent {kind:"document_open";...EventBase;data:DocumentHeader|LocatedDocumentHeader}
model FileDocumentEvent {kind:"document_file";...EventBase;data:DocumentHeader}
model FileDocumentErrorEvent {kind:"document_error";...EventBase;data:{source:string;reason:"conflict"|"unsupported"|"unavailable"|"read_write";...Closed}}

// Workspace browsing is UI-only and scoped by the original conversation.
model WorkspaceFilesRequest {method:"workspace_files";action:"list"|"read";request_id:string;thread_id:ThreadId;path:string;...Closed}
model WorkspaceEntry {name:string;kind:"directory"|"file"|"symlink"|"other";...Closed}
model DirectoryListing {workspace:string;path:string;entries:WorkspaceEntry[];truncated:boolean;...Closed}
model WorkspaceFilesListEvent {kind:"workspace_files_list";...ThreadEventBase;data:DirectoryListing}
model WorkspaceFilesDocumentEvent {kind:"workspace_files_document";...ThreadEventBase;data:DocumentHeader}
model WorkspaceFilesErrorEvent {kind:"workspace_files_error";...ThreadEventBase}

// Durable recovery is separate from tool execution and Desktop preference settings.
model ReaderRange {start:safeint;end:safeint;...Closed}
model ReaderSearch {case_insensitive:boolean;regex:boolean;whole_word:boolean;...Closed}
model ReaderState {source_revision?:safeint|null;source:boolean;selection:ReaderRange;scroll:[float64,float64];preview_scroll:[float64,float64];preview_reveal?:ReaderRange|null;query:string;search_open:boolean;search:ReaderSearch;folded_lines:safeint[];path:ReaderRange[];...Closed}
model WorkspaceSimpleItem {kind:"conversation"|"web"|"project"|"task"|"pull_request";value:string;...Closed}
model WorkspaceDocumentItem {kind:"document";value:{origin:ContentOrigin;source:string;...Closed};...Closed}
model WorkspaceAppItem {kind:"app";value:{name:string;panel:string;...Closed};...Closed}
model WorkspaceComputeItem {kind:"compute";...Closed}
@oneOf union WorkspaceItem {WorkspaceSimpleItem,WorkspaceDocumentItem,WorkspaceAppItem,WorkspaceComputeItem}
scalar WorkbenchPage extends string;
model WorkspacePageRoute {kind:"page";value:"conversation"|"document"|"web"|"projects"|"agents"|"tasks"|"workers"|"apps"|"insights"|"connections";...Closed}
model WorkspaceContentRoute {kind:"content";value:WorkspaceItem;...Closed}
@oneOf union WorkspaceRoute {WorkspacePageRoute,WorkspaceContentRoute}
// Legacy route-only history and one-item leaves migrate only while reading local checkpoints.
union PaneItemKind {"primary","rendered_preview"}
model HistoryEntry {route:WorkspaceRoute;reading?:ReaderState|null;preview?:boolean;view_kind?:PaneItemKind;...Closed}
model WorkspaceHistory {reading:ReaderState|null;preview?:boolean;view_kind?:PaneItemKind;back:HistoryEntry[];forward:HistoryEntry[];...Closed}
model PaneItem {id:safeint;route:WorkspaceRoute;kind?:PaneItemKind;reading?:ReaderState|null;...Closed}
model PaneTabSet {items:PaneItem[];active:safeint|null;preview:safeint|null;pinned_count:safeint;activation_history:safeint[];history:WorkspaceHistory;closed:HistoryEntry[];...Closed}
model PaneLeaf {id:safeint;tabs:PaneTabSet;...Closed}
model PaneLeafNode {kind:"leaf";view:PaneLeaf;...Closed}
model PaneSplitNode {kind:"split";id:safeint;axis:"horizontal"|"vertical";ratio:float64;first:PaneNode;second:PaneNode;...Closed}
@oneOf union PaneNode {PaneLeafNode,PaneSplitNode}
model PaneLayout {root:PaneNode|null;focused:safeint|null;next_id:safeint;next_view_id:safeint;...Closed}
model WorkspaceSnapshot {items:WorkspaceItem[];route:WorkspaceRoute;other:WorkspaceRoute|null;focused:"left"|"right";panes:PaneLayout;...WorkspaceHistory}
model SourceKey {origin:ContentOrigin;source:string;revision:safeint;...Closed}
model DraftRef {source:SourceKey;version:safeint;...Closed}
model DraftEdit {old:ReaderRange;inserted:string;...Closed}
model SavedDocument {header:DocumentHeader;reading:ReaderState;draft:string|null;draft_ref?:DraftRef|null;legacy_draft?:boolean;...Closed}
model InlineHtml {id:string;title:string;html:string;...Closed}
model SavedWeb {id:string;url:string;html?:InlineHtml;...Closed}
model ViewedFile {path:string;head:string;...Closed}
model PullRequestReading {reference:string;tab:"changes"|"description"|"commits"|"checks"|"reviews";selected_file:string|null;viewed:ViewedFile[];...Closed}
model WorkspaceSession {version:1;workspace:string;navigation:WorkspaceSnapshot;documents:SavedDocument[];web:SavedWeb[];pull_requests?:PullRequestReading[];...Closed}
model WorkspaceSource {header:DocumentHeader;text:string;...Closed}
model WorkspaceRestore {session:WorkspaceSession|null;sources:WorkspaceSource[];conflicts:string[];unavailable:SourceKey[];...Closed}
model GetWorkspaceSession {method:"workspace";action:"get";...Closed}
model SaveWorkspaceSession {method:"workspace";action:"save";request_id:string;refresh:SourceKey[];session:WorkspaceSession;sources:WorkspaceSource[];...Closed}
model ReadWorkspaceSource {method:"workspace";action:"read";request_id:string;key:SourceKey;...Closed}
model ResetWorkspaceSession {method:"workspace";action:"reset";request_id:string;...Closed}
model SourceChunk {offset:safeint;text:string;done:boolean;...Closed}
model BeginWorkspaceSource {method:"workspace";action:"source_begin";request_id:string;header:DocumentHeader;total_bytes:safeint;...Closed}
model AppendWorkspaceSource {method:"workspace";action:"source_chunk";request_id:string;chunk:SourceChunk;...Closed}
model StoreWorkspaceDraft {method:"workspace";action:"store_draft";request_id:string;base:DraftRef|null;draft:DraftRef;edits:DraftEdit[];...Closed}
@oneOf union WorkspaceSessionRequest {GetWorkspaceSession,SaveWorkspaceSession,ReadWorkspaceSource,ResetWorkspaceSession,BeginWorkspaceSource,AppendWorkspaceSource,StoreWorkspaceDraft}
model WorkspaceRestoredEvent {kind:"workspace_restored";...EventBase;data:WorkspaceRestore}
model WorkspaceSavedEvent {kind:"workspace_saved";...EventBase}
model WorkspaceErrorEvent {kind:"workspace_error";...EventBase}
model WorkspaceSourceEvent {kind:"workspace_source";...EventBase;data:{source:WorkspaceSource;conflict:boolean;draft?:string|null;...Closed}}
model WorkspaceSourceErrorEvent {kind:"workspace_source_error";...EventBase;data:{key:SourceKey;draft?:string|null;...Closed}}
model WorkspaceResetEvent {kind:"workspace_reset";...EventBase}
model WorkspaceSourceStoredEvent {kind:"workspace_source_stored";...EventBase}
model DraftStoredEvent {kind:"draft_stored";...EventBase;data:DraftRef}

// Browser engines supply navigation observations; workspace IDs remain stable.
model WebLoading {kind:"loading";...Closed}
model WebReady {kind:"ready";...Closed}
model WebFailed {kind:"failed";message:string;...Closed}
@oneOf union WebLoad {WebLoading,WebReady,WebFailed}
model WebObservation {url:string;title:string;load:WebLoad;can_back:boolean;can_forward:boolean;notice?:string;...Closed}
model WebDocument {id:string;observation:WebObservation;html?:InlineHtml;...Closed}
model WebOpenedEvent {kind:"web_opened";...EventBase;data:WebDocument}
model WebStateEvent {kind:"web_state";...EventBase;data:WebDocument}
model WebClosedEvent {kind:"web_closed";...EventBase;data:{id:string;...Closed}}
model WebErrorEvent {kind:"web_error";...EventBase}
model WebChooseEvent {kind:"web_choose";...EventBase}
model WebOpenCommand {action:"web_open";url:string;...Closed}
model WebHtmlCommand {action:"web_html";source:InlineHtml;...Closed}
model WebRestoreCommand {action:"web_restore";id:string;url:string;html?:InlineHtml|null;...Closed}
model WebNavigateCommand {action:"web_navigate";id:string;url:string;...Closed}
model WebControlCommand {action:"web_back"|"web_forward"|"web_reload"|"web_close";id:string;...Closed}
model SurfaceBounds {x:float64;y:float64;width:float64;height:float64;...Closed}
model WebSurfaceCommand {action:"web_surface";id:string|null;bounds?:SurfaceBounds;...Closed}
model WebSurfaceSlot {id:string;bounds:SurfaceBounds;focused:boolean;...Closed}
model WebSurfacesCommand {action:"web_surfaces";surfaces:WebSurfaceSlot[];...Closed}
model WebFocusedEvent {kind:"web_focused";...EventBase;data:{id:string;...Closed}}
/** Private Desktop/native browser-engine commands, not Host stdin. */
@oneOf union WebCommand {WebOpenCommand,WebHtmlCommand,WebRestoreCommand,WebNavigateCommand,WebControlCommand,WebSurfaceCommand,WebSurfacesCommand}
model IconVariants {light:string;dark?:string;...Closed}
model IconGlyphMap is Record<IconVariants>;
model IconAssociationMap is Record<string>;
model IconThemeAssociations {kinds?:IconAssociationMap;languages?:IconAssociationMap;filenames?:IconAssociationMap;extensions?:IconAssociationMap;apps?:IconAssociationMap;...Closed}
model IconThemePackage {version:1;id:string;name:string;icons:IconGlyphMap;associations:IconThemeAssociations;...Closed}
model IconThemeInfo {id:string;name:string;...Closed}
model IconThemeState {installed:IconThemeInfo[];selected:string|null;theme:IconThemePackage|null;...Closed}
model GetIconThemes {method:"icons";action:"get";request_id:string;...Closed}
model InstallIconTheme {method:"icons";action:"install";request_id:string;path:string;...Closed}
model SelectIconTheme {method:"icons";action:"select";request_id:string;id:string|null;...Closed}
model RemoveIconTheme {method:"icons";action:"remove";request_id:string;id:string;...Closed}
@oneOf union IconThemeRequest {GetIconThemes,InstallIconTheme,SelectIconTheme,RemoveIconTheme}
model IconThemesEvent {kind:"icon_themes"|"icon_themes_error";...EventBase;data:IconThemeState}
model McpSourceRequest {method:"mcp";action:"open"|"adopt";request_id:string;thread_id?:string|null;mode?:"standalone"|"session"="standalone";server?:string;generation?:safeint;tool_call?:string;...Closed}
model McpSourceSession {thread_id:string;incarnation:safeint;revision:safeint;...Closed}
model McpAppBinding {id:string;server:string;resource_uri:string;tool:string;tool_call:string;thread_id:string;...Closed}
model McpPermittedEvent {kind:"mcp_permitted";...EventBase;thread_id?:string;data:{locale:string;mode?:"standalone"|"session";session?:McpSourceSession|null;action?:"open"|"adopt";server?:string;generation?:safeint;tool_call?:string;...Closed}}
model McpSourcesEvent {kind:"mcp_sources";...EventBase;thread_id?:string;data:{url:string;...Closed}}
model McpErrorEvent {kind:"mcp_error";...EventBase;thread_id?:string}
model McpAppOpenedEvent {kind:"mcp_app_opened";...ThreadEventBase;data:McpAppBinding}
model McpAppViewEvent {kind:"mcp_app_view";...ThreadEventBase;data:{tool_call:string;url:string;...Closed}}
model McpMessageRequest {method:"mcp.message";request_id:string;thread_id:string;incarnation:safeint;revision:safeint;text:string;...Closed}

model McpSessionArguments is Record<unknown>;
// Operations on the existing Agent-owned MCP session; the shell never supplies an ACP session ID.
model McpSessionRequest {
  method:"mcp.session";request_id:string;thread_id:string;incarnation:safeint;revision:safeint;
  action:"list"|"resources"|"templates"|"read"|"prepare"|"adopt"|"tool"|"resource"|"close";
  server?:string;generation?:safeint;name?:string;uri?:string;cursor?:string;arguments?:McpSessionArguments;binding?:string;tool_call?:string;...Closed
}
model McpResourceText {uri:string;text:string;mimeType?:string;...Closed}
model McpResourceSelectedEvent {kind:"mcp_resource_selected";...ThreadEventBase;data:{incarnation:safeint;revision:safeint;server:string;generation:safeint;uri:string;tool_call?:string;contents:McpResourceText[];...Closed}}
model McpSessionEvent {kind:"mcp_session";...ThreadEventBase;data:{incarnation:safeint;revision:safeint;result:unknown;...Closed}}
model McpSessionErrorEvent {kind:"mcp_session_error";...ThreadEventBase;data:{incarnation:safeint;revision:safeint;reason:"invalid"|"unavailable"|"stale"|"unsupported"|"denied";...Closed}}

// User-managed non-secret MCP configuration, scoped to one local ACP Agent.
model McpStdioTransport { type:"stdio";command:string;args?:string[];...Closed }
model McpHttpTransport { type:"http";url:string;...Closed }
@oneOf union McpTransport { McpStdioTransport,McpHttpTransport }
union McpToolDecision {"allow","ask","deny"}
model McpToolRules is Record<McpToolDecision>;
model McpToolPolicy {default:McpToolDecision;tools?:McpToolRules;...Closed}
model McpServerConfig {name:string;enabled?:boolean=false;transport:McpTransport;tool_policy?:McpToolPolicy|null;...Closed}
model GetMcpSettingsRequest {method:"settings.mcp.get";request_id:string;agent_id:string;...Closed}
model SetMcpSettingsRequest {method:"settings.mcp.set";request_id:string;agent_id:string;revision:safeint;servers:McpServerConfig[];...Closed}
@oneOf union McpSettingsRequest {GetMcpSettingsRequest,SetMcpSettingsRequest}
model McpRuntimeServer {server:string;generation:safeint;status:"connecting"|"connected"|"disconnected"|"error"|"closed";tools:string[];...Closed}
model McpRuntimeSession {incarnation:safeint;agent_id:string;thread_id:string;session_id:string|null;revision:safeint;observable:boolean;closed:boolean;servers:McpRuntimeServer[];...Closed}
model McpRuntimeEvent {kind:"mcp_runtime";...ThreadEventBase;data:McpRuntimeSession}
model McpSettingsEvent {kind:"mcp_settings";...EventBase;data:{agent_id:string;revision:safeint;servers:McpServerConfig[];sessions:McpRuntimeSession[];...Closed}}
model McpSettingsErrorEvent {kind:"mcp_settings_error";...EventBase;data:{agent_id:string;reason:"conflict"|"invalid"|"unavailable"|"read_write";...Closed}}

// ---------- Host input: one JSON object per stdin line ----------

/** Bootstrap transport probe. */
model EchoRequest {
  @minLength(1) @maxLength(128) id: string;
  @minLength(1) @maxLength(4096) text: string;
  ...Closed;
}

model SetLocaleRequest {
  method: "settings.locale";
  locale: "en" | "zh-CN";
  ...Closed;
}

model ProjectBinding { @minLength(1) @maxLength(4096) workspace: string; @maxLength(128) project_id: string; ...Closed }
union ArtifactView { "icons", "list", "gallery" }
model PaperWorkspaceLayout {
  @minValue(320) @maxValue(1200) library_inspector?: uint16 = 400;
  @minValue(280) @maxValue(1200) search_preview?: uint16 = 420;
  @minValue(300) @maxValue(1200) research_records?: uint16 = 384;
  ...Closed;
}
model LayoutPreferences {
  @minValue(320) @maxValue(640) chat_width?: uint16 = 420;
  chat_open?: boolean = false;
  @minValue(200) @maxValue(480) sidebar_width?: uint16 = 260;
  @minValue(280) @maxValue(1200) artifact_pane_width?: uint16 = 280;
  @minValue(200) @maxValue(480) sessions_width?: uint16 = 280;
  sessions_open?: boolean = true;
  artifact_view?: ArtifactView = "icons";
  resource_tab?: "files" | "artifacts" = "artifacts";
  link_surface?: "in_app" | "external_browser" = "in_app";
  diff_soft_wrap?: boolean = true;
  ...Closed;
}
model TypographyPreferences {
  @minValue(12) @maxValue(24) ui_size?: uint8;
  @minValue(12) @maxValue(24) chat_size?: uint8 | null;
  @minValue(12) @maxValue(24) code_size?: uint8 | null;
  ...Closed
}
model ResearchProject { @minLength(1) @maxLength(128) id: string; @minLength(1) @maxLength(200) title: string; @maxLength(4000) goal: string; workspace: string | null; @maxItems(256) resources: Pero.Apps.ProjectResourceRef[]; ...Closed }
model RemovedWorkspaceProjectSource { kind: "workspace"; @minLength(1) @maxLength(4096) value: string; ...Closed }
model RemovedSharedProjectSource { kind: "shared"; @minLength(1) @maxLength(128) value: string; ...Closed }
union RemovedProjectSource { workspace: RemovedWorkspaceProjectSource, shared: RemovedSharedProjectSource }
model WorkbenchPreferences { shortcuts?: Pero.Shortcuts.ShortcutOverrides; accent?: "teal" | "blue" | "neutral"; typography?: TypographyPreferences; appearance: "light" | "dark" | "system"; @maxItems(128) projects: ProjectBinding[]; @maxItems(128) research_projects?: ResearchProject[]; removed_project_sources?: RemovedProjectSource[]; layout?: LayoutPreferences; paper_workspace?: PaperWorkspaceLayout; ...Closed }
model GetWorkbenchSettingsRequest { method: "settings.workbench.get"; ...Closed }
model SetWorkbenchSettingsRequest { method: "settings.workbench"; preferences: WorkbenchPreferences; ...Closed }

/** Internal main-process/runtime preferences; never exposed in renderer snapshots. */
model RemoteConnectionSettings {
  @minLength(1) @maxLength(2048) url: string;
  mode: "client" | "operator";
  @minLength(1) @maxLength(4096) encrypted_token: string;
  ...Closed;
}
model SetRemoteSettingsRequest {
  method: "settings.remote";
  @minLength(1) @maxLength(128) id: string;
  connection: RemoteConnectionSettings | null;
  ...Closed;
}

model ListAgentsCommand { action: "list_agents"; history?: "catalog"; ...Closed }
model LoadThreadHistoryCommand { action: "load_thread_history"; thread_id: ThreadId; @minLength(1) @maxLength(128) request_id: string; ...Closed }
model ReconnectSessionCommand { action: "reconnect_session"; thread_id: ThreadId; ...Closed }
model WorkspaceCommand { action: "workspace"; path: string; ...Closed }
model LoadRoadmapCommand { action: "load_roadmap"; ...Closed }
model AttachFilesCommand { action: "attach_files"; paths: string[]; ...Closed }
enum ContextKind { file, directory, symbol, thread, skill, image, selection, branch_diff, fetch, app_object, capability }
model TextContextContent { type: "text"; text: string; ...Closed }
model ImageContextContent { type: "image"; data: string; mime_type: "image/png" | "image/jpeg" | "image/gif" | "image/webp"; ...Closed }
model BrowserSelection { kind: "browser"; ...Closed }
model BrowserTabSelection { kind: "browser_tab"; tab_id: string; origin: string; ...Closed }
model ComputerSelection { kind: "computer"; ...Closed }
model RemoteDesktopSelection { kind: "remote_desktop"; attachment: string; ...Closed }
model AppDataSelection { kind: "app_data"; app: string; panel: string; ...Closed }
model AppPanelSelection { kind: "app_panel"; app: string; panel: string; surface_id: string; instance: string; ...Closed }
model ConnectorSelection { kind: "connector"; connector_id: string; ...Closed }
model DelegateSelection { kind: "project_delegate"; ...Closed }
model ScienceSelection { kind: "science"; language: "python" | "r"; ...Closed }
@oneOf union CapabilitySelection { BrowserSelection, BrowserTabSelection, ComputerSelection, RemoteDesktopSelection, AppDataSelection, AppPanelSelection, ConnectorSelection, DelegateSelection, ScienceSelection }
model ComposerCapability { selection: CapabilitySelection; target?: string; needs?: "tab_grant" | "computer_enabled" | "panel_visible"; ...Closed }
model CapabilityContextContent { type: "capability"; selection: CapabilitySelection; ...Closed }
@oneOf union ContextContent {TextContextContent, ImageContextContent, CapabilityContextContent}
model ContextCandidate { kind: ContextKind; label: string; source: string; detail: string; ...Closed }
model ContextReference { id: string; kind: ContextKind; label: string; source: string; content: ContextContent; ...Closed }
model ComposerCatalogCommand { action: "composer_catalog"; thread_id: string; request_id: string; ...Closed }
model SearchContextCommand {action: "search_context"; request_id: string; kind: ContextKind; query: string; project_id?: string | null; ...Closed}
model ResolveContextCommand {action: "resolve_context"; request_id: string; kind: ContextKind; source: string; start_line?: uint32 | null; end_line?: uint32 | null; project_id?: string | null; ...Closed}
model AuthenticateCommand { action: "authenticate"; thread_id: string; method_id: string; ...Closed }
model AppChatScope { app: string; panel: string; ...Closed }
model NewSessionCommand { action: "new_session"; thread_id: ThreadId; agent_id: string; scope?: AppChatScope; ...Closed }
model PromptCommand { action: "prompt"; thread_id: string; @maxLength(64000) text: string; contexts?: ContextReference[]; ...Closed }
model CancelCommand { action: "cancel"; thread_id: string; ...Closed }
model PermissionCommand {
  action: "permission";
  thread_id: string;
  request_id: string;
  option_id?: string | null;
  ...Closed;
}
model QuestionOption { label: string; description: string; preview?: string; ...Closed }
model UserQuestion {
  question: string;
  @maxLength(12) header: string;
  @minItems(2) @maxItems(4) options: QuestionOption[];
  multiSelect?: boolean;
  ...Closed;
}
model QuestionAnswer { questionIndex: uint32; selectedOptions?: uint32[]; text?: string; ...Closed }
model AnsweredQuestions { outcome: "answered"; answers: QuestionAnswer[]; ...Closed }
model CancelledQuestions { outcome: "cancelled"; ...Closed }
@oneOf union QuestionReply { AnsweredQuestions, CancelledQuestions }
model AnswerUserQuestionsCommand {
  action: "answer_user_questions";
  thread_id: string;
  request_id: string;
  reply: QuestionReply;
  ...Closed;
}
model ModelCommand { action: "model"; thread_id: string; model_id: string; ...Closed }
model ConfigureCommand { action: "configure"; thread_id: ThreadId; config_id: string; value: string; ...Closed }
model TeamTaskRef { id: string; revision: safeint; ...Closed }
model ReadTeamBoardCommand { action: "read_team_board"; request_id: string; thread_id: ThreadId; incarnation: safeint; task?: TeamTaskRef; ...Closed }
model TeamTaskDetail { ...TeamTaskRef; description: string; ...Closed }
model TeamBoardTask { id: string; subject: string; revision: safeint; status: "pending" | "in_progress" | "completed"; ready: boolean; owner?: string; ownerName?: string; ...Closed }
model TeamBoard { revision: safeint; enabled: boolean; tasks: TeamBoardTask[]; ...Closed }
model TeamBoardEvent { kind: "team_board"; ...ThreadEventBase; data: { incarnation: safeint; board: TeamBoard; ...Closed } }
model TeamTaskDetailEvent { kind: "team_task_detail"; ...ThreadEventBase; data: { incarnation: safeint; task: TeamTaskDetail; ...Closed } }
model TeamBoardChangedEvent { kind: "team_board_changed"; ...ThreadEventBase; data: { incarnation: safeint; revision: safeint; ...Closed } }
model TeamBoardErrorEvent { kind: "team_board_error"; ...ThreadEventBase; data: { incarnation: safeint; reason: "stale" | "unsupported" | "unavailable" | "invalid_response"; ...Closed } }
model CloseCommand { action: "close"; thread_id: string; ...Closed }
model DeleteCommand { action: "delete"; thread_id: ThreadId; ...Closed }
/** Read one saved session and return its Insights analysis. */
model InsightsCommand { action: "insights"; thread_id: ThreadId; ...Closed }

@oneOf
union HostCommand {
  ListAgentsCommand,
  LoadThreadHistoryCommand,
  ReconnectSessionCommand,
  WorkspaceCommand,
  LoadRoadmapCommand,
  AttachFilesCommand,
  ComposerCatalogCommand,
  SearchContextCommand,
  ResolveContextCommand,
  AuthenticateCommand,
  NewSessionCommand,
  PromptCommand,
  CancelCommand,
  PermissionCommand,
  AnswerUserQuestionsCommand,
  ModelCommand,
  ConfigureCommand,
  ReadTeamBoardCommand,
  CloseCommand,
  DeleteCommand,
  InsightsCommand,
}

// Local terminal lifecycle is independent from Agent history.
model TerminalSize {@minValue(1) @maxValue(1000) rows:uint16;@minValue(1) @maxValue(1000) cols:uint16;...Closed}
model OpenTerminal {method:"terminal";action:"open";id:uint32;cwd:string;size:TerminalSize;...Closed}
model WriteTerminal {method:"terminal";action:"write";id:uint32;bytes:uint8[];...Closed}
model ResizeTerminal {method:"terminal";action:"resize";id:uint32;size:TerminalSize;...Closed}
model CloseTerminal {method:"terminal";action:"close";id:uint32;...Closed}
@oneOf union TerminalRequest {OpenTerminal,WriteTerminal,ResizeTerminal,CloseTerminal}
model TerminalOpened {kind:"opened";id:uint32;cwd:string;...Closed}
model TerminalOutput {kind:"output";id:uint32;bytes:uint8[];...Closed}
model TerminalExited {kind:"exited";id:uint32;code:uint32;...Closed}
model TerminalError {kind:"error";id:uint32;message:string;...Closed}
@oneOf union TerminalData {TerminalOpened,TerminalOutput,TerminalExited,TerminalError}
model TerminalEvent {kind:"terminal";...EventBase;data:TerminalData}

@maxLength(4096) scalar EngramBinary extends string;
model EngramSettingsData { enabled: boolean; binary: EngramBinary; global: string; project: string; workspace: string; ...Closed; }
model GetEngramSettings { method: "settings.engram.get"; ...Closed; }
model SetEngramSettings { method: "settings.engram"; enabled: boolean; binary: EngramBinary; ...Closed; }
model SetEngramDocument { method: "settings.engram.document"; scope: string; text: string; ...Closed; }
@oneOf union EngramSettingsRequest { GetEngramSettings, SetEngramSettings, SetEngramDocument }
model EngramSettingsEvent { kind: "engram_settings"; ...EventBase; data: EngramSettingsData; }
model EngramSettingsErrorEvent { kind: "engram_settings_error"; ...EventBase; }

@oneOf
union HostInput {
  Pero.Automation.AutomationRequest,
  TerminalRequest,
  McpSettingsRequest, McpSessionRequest, McpMessageRequest,
  IconThemeRequest,
  McpSourceRequest,
  WorkspaceSessionRequest,
  FileDocumentRequest,
  WorkspaceFilesRequest,
  ArtifactRequest,
  ChangesRequest,PullRequestRequest,
  LocalWorkerRequest,
  EchoRequest,
  SetLocaleRequest,
  SetRemoteSettingsRequest,
  GetWorkbenchSettingsRequest,
  SetWorkbenchSettingsRequest,
  HostCommand,
  EngramSettingsRequest,
  Pero.Apps.AppRequest,
  Pero.Contributions.ContributionRequest,
}

// ---------- Host events: one JSON object per stdout line ----------

model EventBase {
  version: 1;
  request_id: string | null;
  text: string;
  ...Closed;
}

model SystemEventBase {
  ...EventBase;
  message_key?: MessageKey;
}

model ThreadEventBase {
  ...EventBase;
  thread_id: string;
}

/** `text` is the active locale tag. */
model SettingsEvent { kind: "settings"; ...EventBase }
model WorkbenchSettingsEvent { kind: "workbench_settings"; ...EventBase; data: WorkbenchPreferences }
/** Main-process acknowledgements contain no persisted connection payload. */
model RemoteSettingsSavedEvent { kind: "remote_settings_saved"; ...EventBase }
model RemoteSettingsErrorEvent { kind: "remote_settings_error"; ...EventBase }
model LocalWorkerState {
  status:"stopped"|"starting"|"idle"|"running"|"offline"|"stopping"|"needs_attention"|"unavailable";
  enabled:boolean; configuration:LocalWorkerSummary|null; worker_id:string; name:string; url:string;
  message:string; run_id:string|null; attempt:uint32; ...Closed
}
model LocalWorkerStateEvent {kind:"local_worker_state"; ...EventBase; data:LocalWorkerState}
model ReadyEvent { kind: "ready"; ...SystemEventBase }
/** Emitted by Electron when the Host child cannot start or exits. */
model DisconnectedEvent { kind: "disconnected"; ...SystemEventBase }
/** Emitted by Electron from the Workbench menu. */
model NoticeEvent { kind: "notice"; ...SystemEventBase }
model SessionHistoryStatus {
  read_failed: boolean;
  malformed_records: uint32;
  save_failure: "open" | "write" | null;
  ...Closed;
}
model SessionHistoryStatusEvent { kind: "session_history_status"; ...EventBase; data: SessionHistoryStatus }
model EchoEvent { kind: "echo"; ...EventBase }
model ErrorEvent { kind: "error"; ...SystemEventBase }

model AgentSummary {
  id: string;
  name: string;
  available: boolean;
  command: string;
  `model`: string | null;
  ...Closed;
}
/** `text` is the current workspace path. */
model AgentsEvent { kind: "agents"; ...EventBase; data: AgentSummary[] }
model DeferredThread {
  thread_id: ThreadId; has_messages: boolean; prompt_title?: string; reported_title?: string; ...Closed;
}
model ReplayData { events: ReplayThreadEvent[]; active: string[]; catalog?: DeferredThread[]; ...Closed }
model ReplayEvent { kind: "replay"; ...EventBase; data: ReplayData }
model ThreadHistoryData { events: ReplayThreadEvent[]; active: boolean; reconnectable?: boolean; ...Closed }
model ThreadHistoryEvent { kind: "thread_history"; ...ThreadEventBase; data: ThreadHistoryData }
model ThreadHistoryErrorEvent { kind: "thread_history_error"; ...ThreadEventBase }
/** `text` is the selected workspace path. */
model RepositoryIdentity { host: string; owner: string; name: string; ...Closed }
model WorkspaceIdentity { repository: RepositoryIdentity | null; ...Closed }
model WorkspaceEvent { kind: "workspace"; ...EventBase; data?: WorkspaceIdentity }
model RoadmapItem { line: uint32; parent_line: uint32 | null; title: string; text: string; checked: boolean; headings: string[]; ...Closed }
model LocalRoadmap { workspace: string; path: string; items: RoadmapItem[]; error: "not_found" | "read" | "invalid" | null; ...Closed }
model LocalRoadmapEvent { kind: "local_roadmap"; ...EventBase; data: LocalRoadmap }
model ContextFile { path: string; name: string; text: string; ...Closed }
model ComposerCatalogEvent { kind: "composer_catalog"; ...ThreadEventBase; data: ComposerCapability[] }
model ContextCandidatesEvent {kind: "context_candidates"; ...EventBase; data: ContextCandidate[]}
model ContextResolvedEvent {kind: "context_resolved"; ...EventBase; data: ContextReference}
model ContextErrorEvent {kind: "context_error"; ...EventBase}
model ContextFilesEvent { kind: "context_files"; ...EventBase; data: ContextFile[] }
/** Read-only Desktop result-file transport. It never starts an Agent turn. */
model ContentDocumentEvent {kind:"content_document";...ThreadEventBase;data:{tool_call_id:string;artifact_id:string;status:"ready"|"error";...Closed}}

/** Main-process HTTP adapter snapshot; validated by protocol/remote.tsp. */
model RemoteSnapshotPayload is Record<unknown>;
model RemoteStateEvent { kind: "remote_state"; ...EventBase; data: RemoteSnapshotPayload }
/** Open remote tasks from the native Workbench menu or keyboard. */
model RemoteOpenEvent { kind: "remote_open"; ...EventBase }
model AutomationOpenEvent { kind:"automation_open"; ...EventBase }
model AutomationResultEvent { kind:"automation_result"; ...EventBase; data:Pero.Automation.AutomationResult }
model AutomationErrorEvent { kind:"automation_error"; ...EventBase }
/** Private acknowledgements intercepted by Desktop main. */
model AppsPreparationEvent { kind: "apps_preparation"; ...EventBase; data: Pero.Apps.AppPreparation }
model AppsResultEvent { kind: "apps_result"; ...EventBase; data: Pero.Apps.AppResult }
model AppsCatalogEvent { kind: "apps_catalog"; ...EventBase; data: Pero.Apps.AppRecord[] }
model ProjectResourcesEvent { kind: "project_resources"; ...EventBase; data: Pero.Apps.ProjectResourceCatalog }
model ProjectMaterialsSavedEvent { kind: "project_materials_saved"; ...EventBase }
model AppsErrorEvent { kind: "apps_error"; ...EventBase }
model AppOpenedData { name: string; panel: string; url: string; ...Closed; }
model AppsOpenedEvent { kind: "apps_opened"; ...EventBase; data: AppOpenedData }

model AppAgentSessionOpenData {scope:AppChatScope;sessionId:string;...Closed}
model AppAgentSessionOpenEvent {kind:"app_agent_session_open";...EventBase;data:AppAgentSessionOpenData}
model AppAgentAttemptData {attempt:Pero.Apps.AgentRunAttempt;runTime?:string;...Closed}
model AppAgentAttemptEvent {kind:"app_agent_attempt";...ThreadEventBase;data:AppAgentAttemptData}
model AppAgentCancelData {runTime?:string;...Closed}
model AppAgentCancelEvent {kind:"app_agent_cancel";...ThreadEventBase;data:AppAgentCancelData}
model ProjectSessionBinding { project_id: string; parent_thread: ThreadId | null; label: string; ...Closed }
model SessionCreatedData { agent: string; workspace: string; scope?: AppChatScope; appBinding?: Pero.Apps.AppSessionBinding; appPlugin?: Pero.Apps.AppPluginAssembly; agentPlugins?: Pero.Apps.AgentPluginRevision[]; skillSelections?: Pero.Apps.SkillMarketSelection[]; projectAgent?: ProjectSessionBinding; projectPrompt?: string; ...Closed }
model SessionCreatedEvent { kind: "session_created"; ...ThreadEventBase; data: SessionCreatedData }
model UserMessageContext {contexts: ContextReference[]; ...Closed}
model UserMessageEvent { kind: "user_message"; ...ThreadEventBase; data?: UserMessageContext }
alias AcpPromptBlockSource = "user" | "user_selected" | "app_use" | "app_plugin"
  | "project_instructions" | "project_context" | "memory";
model AcpPromptBlockReceipt {
  source: AcpPromptBlockSource;
  kind: "text" | "image" | "resource";
  @pattern("^[a-f0-9]{64}$") sha256: string;
  @minValue(0) bytes: integer;
  ...Closed;
}
/** Ordered fingerprints of the final ACP session/prompt content blocks. */
model AcpPromptReceipt {
  promptId: string;
  acpSessionId: string;
  stage: "prepared";
  blocks: AcpPromptBlockReceipt[];
  suppressedSources: "app_use"[];
  ...Closed;
}
model AcpPromptReceiptEvent { kind: "acp_prompt_receipt"; ...ThreadEventBase; data: AcpPromptReceipt }
model SessionConnectingEvent { kind: "session_connecting"; ...ThreadEventBase }
/** `data` is the ACP InitializeResponse. */
model AgentInfoEvent { kind: "agent_info"; ...ThreadEventBase; data: AcpPayload }
model AuthRequiredData { authMethods: AcpPayload[]; ...Closed }
model SessionAuthRequiredEvent { kind: "session_auth_required"; ...ThreadEventBase; data: AuthRequiredData }
model AuthErrorData { methodId: string; ...Closed }
model SessionAuthErrorEvent { kind: "session_auth_error"; ...ThreadEventBase; data?: AuthErrorData }
model SessionAuthenticatedData { sessionId: string; ...Closed }
model SessionAuthenticatedEvent { kind: "session_authenticated"; ...ThreadEventBase; data: SessionAuthenticatedData }
/** `data` is the ACP NewSessionResponse, with configOptions refreshed after model selection. */
model SessionReadyEvent { kind: "session_ready"; ...ThreadEventBase; data: AcpPayload }
/** `data` is the ACP SessionUpdate. */
model SessionUpdateEvent { kind: "session_update"; ...ThreadEventBase; data: AcpPayload }
/** Provider measurements: context occupancy and cumulative session cost. */
model UsageCost { @minValue(0) amount: float64; @pattern("^[A-Z]{3}$") currency: string; ...Closed }
model SessionUsage {
  @minValue(0) context_used?: integer;
  @minValue(1) context_capacity?: integer;
  @minValue(0) input_tokens?: integer;
  @minValue(0) output_tokens?: integer;
  cost?: UsageCost;
  ...Closed;
}
model SessionUsageEvent { kind: "session_usage"; ...ThreadEventBase; data: SessionUsage }
/** The ACP RequestPermissionRequest plus the Host-issued `permission_id`. */
model PermissionData { ...Record<unknown>; permission_id: string }
model PermissionEvent { kind: "permission"; ...ThreadEventBase; data: PermissionData }
model PermissionResolvedData { permission_id: string; @minValue(0) pending: integer; ...Closed }
model PermissionResolvedEvent { kind: "permission_resolved"; ...ThreadEventBase; data: PermissionResolvedData }
model UserQuestionsData {
  request_id: string;
  sessionId: string;
  toolCallId: string;
  @minItems(1) @maxItems(4) questions: UserQuestion[];
  ...Closed;
}
model UserQuestionsEvent { kind: "user_questions"; ...ThreadEventBase; data: UserQuestionsData }
model QuestionsResolvedData { request_id: string; toolCallId: string; ...Closed }
model QuestionsResolvedEvent { kind: "user_questions_resolved"; ...ThreadEventBase; data: QuestionsResolvedData }
model QuestionsErrorData { request_id: string; error: string; ...Closed }
model QuestionsErrorEvent { kind: "user_questions_error"; ...ThreadEventBase; data: QuestionsErrorData }
model PromptQueuedData { position: int32; ...Closed }
model PromptQueuedEvent { kind: "prompt_queued"; ...ThreadEventBase; data: PromptQueuedData }
model CommandRejectedData { count: int32; ...Closed }
model CommandRejectedEvent { kind: "command_rejected"; ...ThreadEventBase; data?: CommandRejectedData }
model TurnStartedEvent { kind: "turn_started"; ...ThreadEventBase }
/** `text` is the stop reason; `data` is the ACP PromptResponse. */
model TurnFinishedEvent { kind: "turn_finished"; ...ThreadEventBase; data: AcpPayload }
/** `data` is the ACP SetSessionConfigOptionResponse. */
model ModelChangedEvent { kind: "model_changed"; ...ThreadEventBase; data: AcpPayload }
model SettingChoice { value: string; label: string; description: string; ...Closed }
model SessionSetting { id: string; name: string; category: string; current: string; choices: SettingChoice[]; confirm_team_disable?: boolean; ...Closed }
model SessionSettings { options: SessionSetting[]; ...Closed }
model ConfigurationChangedEvent { kind: "configuration_changed"; ...ThreadEventBase; data: SessionSettings }
model SessionErrorEvent { kind: "session_error"; ...ThreadEventBase }
model SessionClosedEvent { kind: "session_closed"; ...ThreadEventBase }
model SessionDeletedEvent { kind: "session_deleted"; ...ThreadEventBase }
/** Derived session analysis. Not written into the session journal. */
model InsightsSummary {
  turns: uint32;
  completed: uint32;
  failed: uint32;
  stopped: uint32;
  unfinished: uint32;
  unknown_turns: uint32;
  tool_calls: uint32;
  tool_errors: uint32;
  user_messages: uint32;
  request: string;
  response: string;
  `model`: string;
  git_branch: string;
  repository: string;
  resumed: boolean;
  ...Closed;
}
model InsightsEvent { kind: "insights"; ...ThreadEventBase; data: InsightsSummary }

/** Events persisted to the session journal and replayed to the UI. */
@oneOf
union ThreadEvent {
  TurnStartedEvent,
  AppAgentSessionOpenEvent,
  AppAgentAttemptEvent,
  AppAgentCancelEvent,
  SessionCreatedEvent,
  UserMessageEvent,
  AcpPromptReceiptEvent,
  SessionUpdateEvent,
  SessionUsageEvent,
  SessionReadyEvent,
  ModelChangedEvent,
  ConfigurationChangedEvent,
  TurnFinishedEvent,
  SessionErrorEvent,
  SessionClosedEvent,
  SessionDeletedEvent,
}

/** Replay can also include the current in-memory state of an active Session. */
@oneOf
union ReplayThreadEvent {
  ThreadEvent, WorkspaceChangesEvent, PermissionEvent, PermissionResolvedEvent,
  UserQuestionsEvent, QuestionsResolvedEvent, QuestionsErrorEvent,
  SessionAuthRequiredEvent, SessionAuthErrorEvent, SessionAuthenticatedEvent,
}

model ContributorStateEvent { kind: "contributor_state"; ...EventBase; data: RemoteSnapshotPayload }
model ContributorSessionData { task_id: string; workspace: string; agent_id?: string; ...Closed }
model ContributorSessionEvent { kind: "contributor_session"; ...ThreadEventBase; data: ContributorSessionData }

@oneOf
union HostEvent {
  TerminalEvent,
  McpSettingsEvent, McpSettingsErrorEvent, McpRuntimeEvent, McpSessionEvent, McpSessionErrorEvent, McpResourceSelectedEvent,
  TeamBoardEvent, TeamBoardErrorEvent, TeamBoardChangedEvent, TeamTaskDetailEvent,
  DocumentSaveChooseEvent,DocumentSavePathEvent,DocumentSaveCancelledEvent,
  WorkspaceRestoredEvent,WorkspaceSavedEvent,WorkspaceErrorEvent,WorkspaceSourceEvent,WorkspaceSourceErrorEvent,WorkspaceResetEvent,WorkspaceSourceStoredEvent,DraftStoredEvent,
  WebOpenedEvent,WebStateEvent,WebClosedEvent,WebErrorEvent,WebChooseEvent,WebFocusedEvent,IconThemesEvent,
  DocumentOpenEvent,
  McpPermittedEvent,McpSourcesEvent,McpErrorEvent,McpAppOpenedEvent,McpAppViewEvent,
  DocumentChooseEvent,
  FileDocumentEvent,
  WorkspaceFilesListEvent, WorkspaceFilesDocumentEvent, WorkspaceFilesErrorEvent,
  FileDocumentErrorEvent,
  PullRequestLoadedEvent,PullRequestErrorEvent,PullRequestDiscoveredEvent,PullRequestListedEvent,PullRequestDiscussionUpdatedEvent,PullRequestDiscussionPublishedEvent,
  WorkspaceChangesEvent,WorkspaceChangesCatalogEvent,WorkspaceChangeDiffEvent,WorkspaceChangesErrorEvent,
  ArtifactCatalogEvent,ArtifactRegisteredEvent,ArtifactPresentedEvent,ArtifactDocumentEvent,ArtifactContextEvent,ArtifactSnapshotResultEvent,ArtifactErrorEvent,
  ContentDocumentEvent,
  LocalWorkerStateEvent,
  ContributorStateEvent,
  ContributorSessionEvent,
  Pero.Contributions.ContributionResultEvent,
  Pero.Contributions.ContributionErrorEvent,
  SettingsEvent,
  EngramSettingsEvent,
  EngramSettingsErrorEvent,
  WorkbenchSettingsEvent,
  RemoteSettingsSavedEvent,
  RemoteSettingsErrorEvent,
  ReadyEvent,
  DisconnectedEvent,
  NoticeEvent,
  SessionHistoryStatusEvent,
  EchoEvent,
  ErrorEvent,
  AgentsEvent,
  ReplayEvent,
  ThreadHistoryEvent,
  ThreadHistoryErrorEvent,
  WorkspaceEvent,
  LocalRoadmapEvent,
  ContextFilesEvent,
  ComposerCatalogEvent,
  ContextCandidatesEvent,
  ContextResolvedEvent,
  ContextErrorEvent,
  RemoteStateEvent,
  RemoteOpenEvent,
  AutomationOpenEvent,
  AutomationResultEvent,
  AutomationErrorEvent,
  AppsResultEvent,
  AppsPreparationEvent,
  AppsCatalogEvent,
  ProjectResourcesEvent,
  ProjectMaterialsSavedEvent,
  AppsErrorEvent,
  AppsOpenedEvent,
  ThreadEvent,
  SessionConnectingEvent,
  AgentInfoEvent,
  SessionAuthRequiredEvent,
  SessionAuthErrorEvent,
  SessionAuthenticatedEvent,
  PermissionEvent,
  PermissionResolvedEvent,
  UserQuestionsEvent,
  QuestionsResolvedEvent,
  QuestionsErrorEvent,
  PromptQueuedEvent,
  CommandRejectedEvent,
  InsightsEvent,
}
