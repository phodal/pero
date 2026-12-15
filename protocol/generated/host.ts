/* Generated from protocol/host.tsp by scripts/codegen/contracts.mjs. Do not edit. */
import type { EnvironmentInspectionApp, EnvironmentInspectionReport, LocalEnvironmentApp, LocalEnvironmentRecord } from './host-environments';
export type * from './host-environments';

/**
 * Generated from protocol/host.tsp. Do not edit.
 */
export type HostProtocol = HostInput | HostEvent | WebCommand;
export type HostInput =
  | AutomationRequest
  | TerminalRequest
  | McpSettingsRequest
  | McpSessionRequest
  | McpMessageRequest
  | IconThemeRequest
  | McpSourceRequest
  | WorkspaceSessionRequest
  | FileDocumentRequest
  | WorkspaceFilesRequest
  | ArtifactRequest
  | ChangesRequest
  | PullRequestRequest
  | LocalWorkerRequest
  | EchoRequest
  | SetLocaleRequest
  | SetRemoteSettingsRequest
  | GetWorkbenchSettingsRequest
  | SetWorkbenchSettingsRequest
  | HostCommand
  | EngramSettingsRequest
  | AppRequest
  | ContributionRequest;
/**
 * Internal execution receipts, reservations and clock ticks are never client commands.
 */
export type AutomationCommand =
  | AutomationQuery
  | AutomationCreateLocal
  | AutomationPutDefinition
  | AutomationPutBinding
  | AutomationPublishInput
  | AutomationAccept
  | AutomationManualInput
  | AutomationCancel
  | AutomationSetControl
  | AutomationRevokeBinding
  | AutomationContinueOld
  | AutomationReconcile;
export type AutomationTrigger =
  AutomationManualTrigger | AutomationEventTrigger | AutomationTimeTrigger | AutomationCalendarTrigger;
export type AutomationCounter = number;
export type AutomationInputContract = "process_exact" | "recheck_latest";
export type AutomationMethod = AutomationAgentMethod | AutomationResearchWatch | AutomationProjectMaterials;
export type AutomationTarget = AutomationLocalTarget | AutomationUnsupportedTarget;
export type AutomationReconciliationDisposition = "not_started" | "completed" | "failed" | "cancelled";
export type TerminalRequest = OpenTerminal | WriteTerminal | ResizeTerminal | CloseTerminal;
export type McpSettingsRequest = GetMcpSettingsRequest | SetMcpSettingsRequest;
export type McpTransport = McpStdioTransport | McpHttpTransport;
export type McpToolDecision = "allow" | "ask" | "deny";
export type IconThemeRequest = GetIconThemes | InstallIconTheme | SelectIconTheme | RemoveIconTheme;
export type WorkspaceSessionRequest =
  | GetWorkspaceSession
  | SaveWorkspaceSession
  | ReadWorkspaceSource
  | ResetWorkspaceSession
  | BeginWorkspaceSource
  | AppendWorkspaceSource
  | StoreWorkspaceDraft;
export type ContentOrigin = ConversationOrigin | FileOrigin | AppOrigin | McpOrigin;
export type WorkspaceItem = WorkspaceSimpleItem | WorkspaceDocumentItem | WorkspaceAppItem | WorkspaceComputeItem;
export type WorkspaceRoute = WorkspacePageRoute | WorkspaceContentRoute;
export type PaneNode = PaneLeafNode | PaneSplitNode;
export type PaneItemKind = "primary" | "rendered_preview";
export type ContentFormat = PlainContentFormat | CodeContentFormat;
export type FileDocumentRequest =
  | OpenFileDocument
  | FollowFileDocument
  | SaveFileDocument
  | SaveAsFileDocument
  | SaveDraftFileDocument
  | SaveAsReferenceFileDocument
  | ReleaseFileDocument;
export type ThreadId = string;
export type ArtifactRequest =
  | ListArtifacts
  | RegisterTextArtifact
  | RegisterFileArtifact
  | ReadArtifact
  | ResolveArtifactSnapshot
  | ArtifactContextRequest
  | PresentArtifact;
export type ArtifactPresentation = "inline" | "below" | "side" | "expanded";
export type ArtifactRelationRole = "input" | "code" | "execution_log" | "environment" | "review" | "run_record";
export type ChangesRequest = ChangesList | ChangesCurrent | ChangesRead;
export type PullRequestRequest =
  | PullRequestLoad
  | PullRequestDiscover
  | PullRequestListRequest
  | PullRequestReply
  | PullRequestSetResolved
  | PullRequestAddDiscussion;
export type LocalWorkerRequest = LocalWorkerStartCommand | LocalWorkerStopCommand | LocalWorkerGetCommand;
export type KeySequence = string;
export type ProjectResourceRef =
  | PaperProjectResourceRef
  | ExperimentProjectResourceRef
  | NotebookEntryProjectResourceRef
  | DataDatasetProjectResourceRef;
/**
 * An App catalog observation; revisions do not claim complete experimental provenance.
 */
export type ProjectResourceId = string;
export type ProjectObservedRevision = string;
export type RemovedProjectSource = RemovedWorkspaceProjectSource | RemovedSharedProjectSource;
export type ArtifactView = "icons" | "list" | "gallery";
export type HostCommand =
  | ListAgentsCommand
  | LoadThreadHistoryCommand
  | ReconnectSessionCommand
  | WorkspaceCommand
  | LoadRoadmapCommand
  | AttachFilesCommand
  | ComposerCatalogCommand
  | SearchContextCommand
  | ResolveContextCommand
  | AuthenticateCommand
  | NewSessionCommand
  | PromptCommand
  | CancelCommand
  | PermissionCommand
  | AnswerUserQuestionsCommand
  | ModelCommand
  | ConfigureCommand
  | ReadTeamBoardCommand
  | CloseCommand
  | DeleteCommand
  | InsightsCommand;
export type ContextKind =
  | "file"
  | "directory"
  | "symbol"
  | "thread"
  | "skill"
  | "image"
  | "selection"
  | "branch_diff"
  | "fetch"
  | "app_object"
  | "capability";
export type ContextContent = TextContextContent | ImageContextContent | CapabilityContextContent;
export type CapabilitySelection =
  | BrowserSelection
  | BrowserTabSelection
  | ComputerSelection
  | RemoteDesktopSelection
  | AppDataSelection
  | AppPanelSelection
  | ConnectorSelection
  | DelegateSelection
  | ScienceSelection;
export type QuestionReply = AnsweredQuestions | CancelledQuestions;
export type EngramSettingsRequest = GetEngramSettings | SetEngramSettings | SetEngramDocument;
export type EngramBinary = string;
export type AppRequest =
  | NotebookProjectsApp
  | AppCanvasRequest
  | SkillMarketApp
  | LocalEnvironmentApp
  | EnvironmentInspectionApp
  | AppApiAccess
  | AppSdkRequest
  | ListApps
  | InstallApp
  | ListAgentPlugins
  | InstallAgentPlugin
  | EnableAgentPlugin
  | AgentRunCommand
  | AgentCatalogCommand
  | PrepareApp
  | EnableApp
  | DisableApp
  | UninstallApp
  | ResolveApp
  | ResolveStaticApp
  | ProjectResourcesApp
  | AgentApp
  | ConnectorsApp
  | AutomationApp
  | ResearchAssetsApp;
export type AppName = string;
export type NotebookProjectsOperation = NotebookProjectsList | NotebookProjectsChange;
export type NotebookRevision = number;
export type RequestId = string;
export type CanvasOperation =
  CanvasMount | CanvasRead | CanvasRelease | CanvasPrepare | CanvasDecide | CanvasStatus | CanvasCancel;
export type SkillMarketOperation =
  | SkillMarketRead
  | SkillHubSearch
  | SkillHubVersions
  | SkillHubInstall
  | SkillMarketEntryOperation
  | SkillMarketUpdateOperation
  | SkillMarketEnable
  | SkillMarketRollback
  | SkillMarketCancel;
export type SkillHubSort = "score" | "downloads" | "updated_at";
export type SkillHubSegment = string;
/**
 * User-managed inventory; skill instructions do not grant execution permissions.
 */
export type SkillMarketId = string;
export type SkillRevision = string;
export type SkillDigest = string;
export type AgentRunRequest =
  | AgentRunPrepare
  | AgentRunTerminal
  | AgentRunStart
  | AgentRunLookup
  | AgentRunStatus
  | AgentRunEvents
  | AgentRunCancel
  | AgentRunRetry
  | AgentRunOpen;
export type AgentRequest = AgentInfoRequest | AgentStartRequest | AgentEventsRequest | AgentCancelRequest;
export type ResearchAssetsRequest = ResearchAssetStart | ResearchAssetLookup;
/**
 * Paper may request only saved research identities; Host owns the fixed Data target.
 */
export type ResearchId = string;
export type ContributionRequest = ContributionPrepare | ContributionReview | ContributionPublish;
export type HostEvent =
  | TerminalEvent
  | McpSettingsEvent
  | McpSettingsErrorEvent
  | McpRuntimeEvent
  | McpSessionEvent
  | McpSessionErrorEvent
  | McpResourceSelectedEvent
  | TeamBoardEvent
  | TeamBoardErrorEvent
  | TeamBoardChangedEvent
  | TeamTaskDetailEvent
  | DocumentSaveChooseEvent
  | DocumentSavePathEvent
  | DocumentSaveCancelledEvent
  | WorkspaceRestoredEvent
  | WorkspaceSavedEvent
  | WorkspaceErrorEvent
  | WorkspaceSourceEvent
  | WorkspaceSourceErrorEvent
  | WorkspaceResetEvent
  | WorkspaceSourceStoredEvent
  | DraftStoredEvent
  | WebOpenedEvent
  | WebStateEvent
  | WebClosedEvent
  | WebErrorEvent
  | WebChooseEvent
  | WebFocusedEvent
  | IconThemesEvent
  | DocumentOpenEvent
  | McpPermittedEvent
  | McpSourcesEvent
  | McpErrorEvent
  | McpAppOpenedEvent
  | McpAppViewEvent
  | DocumentChooseEvent
  | FileDocumentEvent
  | WorkspaceFilesListEvent
  | WorkspaceFilesDocumentEvent
  | WorkspaceFilesErrorEvent
  | FileDocumentErrorEvent
  | PullRequestLoadedEvent
  | PullRequestErrorEvent
  | PullRequestDiscoveredEvent
  | PullRequestListedEvent
  | PullRequestDiscussionUpdatedEvent
  | PullRequestDiscussionPublishedEvent
  | WorkspaceChangesEvent
  | WorkspaceChangesCatalogEvent
  | WorkspaceChangeDiffEvent
  | WorkspaceChangesErrorEvent
  | ArtifactCatalogEvent
  | ArtifactRegisteredEvent
  | ArtifactPresentedEvent
  | ArtifactDocumentEvent
  | ArtifactContextEvent
  | ArtifactSnapshotResultEvent
  | ArtifactErrorEvent
  | ContentDocumentEvent
  | LocalWorkerStateEvent
  | ContributorStateEvent
  | ContributorSessionEvent
  | ContributionResultEvent
  | ContributionErrorEvent
  | SettingsEvent
  | EngramSettingsEvent
  | EngramSettingsErrorEvent
  | WorkbenchSettingsEvent
  | RemoteSettingsSavedEvent
  | RemoteSettingsErrorEvent
  | ReadyEvent
  | DisconnectedEvent
  | NoticeEvent
  | SessionHistoryStatusEvent
  | EchoEvent
  | ErrorEvent
  | AgentsEvent
  | ReplayEvent
  | ThreadHistoryEvent
  | ThreadHistoryErrorEvent
  | WorkspaceEvent
  | LocalRoadmapEvent
  | ContextFilesEvent
  | ComposerCatalogEvent
  | ContextCandidatesEvent
  | ContextResolvedEvent
  | ContextErrorEvent
  | RemoteStateEvent
  | RemoteOpenEvent
  | AutomationOpenEvent
  | AutomationResultEvent
  | AutomationErrorEvent
  | AppsResultEvent
  | AppsPreparationEvent
  | AppsCatalogEvent
  | ProjectResourcesEvent
  | ProjectMaterialsSavedEvent
  | AppsErrorEvent
  | AppsOpenedEvent
  | ThreadEvent
  | SessionConnectingEvent
  | AgentInfoEvent
  | SessionAuthRequiredEvent
  | SessionAuthErrorEvent
  | SessionAuthenticatedEvent
  | PermissionEvent
  | PermissionResolvedEvent
  | UserQuestionsEvent
  | QuestionsResolvedEvent
  | QuestionsErrorEvent
  | PromptQueuedEvent
  | CommandRejectedEvent
  | InsightsEvent;
export type TerminalData = TerminalOpened | TerminalOutput | TerminalExited | TerminalError;
export type WebLoad = WebLoading | WebReady | WebFailed;
export type FileComparison = ComparisonText | ComparisonBinary | ComparisonOversized;
export type ArtifactMedia = ArtifactDocumentMedia | ArtifactSimpleMedia | ArtifactImageMedia;
export type ArtifactImageType = "image/png" | "image/jpeg" | "image/gif" | "image/webp" | "image/svg+xml";
export type ArtifactSource = ArtifactTextSource | ArtifactFileSource | ArtifactResearchSource;
export type ArtifactSnapshotResult = ArtifactSnapshotSuccess | ArtifactSnapshotFailure;
/**
 * Catalog key resolved by the UI from locales/*.json.
 */
export type MessageKey = string;
/**
 * Replay can also include the current in-memory state of an active Session.
 */
export type ReplayThreadEvent =
  | ThreadEvent
  | WorkspaceChangesEvent
  | PermissionEvent
  | PermissionResolvedEvent
  | UserQuestionsEvent
  | QuestionsResolvedEvent
  | QuestionsErrorEvent
  | SessionAuthRequiredEvent
  | SessionAuthErrorEvent
  | SessionAuthenticatedEvent;
/**
 * Events persisted to the session journal and replayed to the UI.
 */
export type ThreadEvent =
  | TurnStartedEvent
  | AppAgentSessionOpenEvent
  | AppAgentAttemptEvent
  | AppAgentCancelEvent
  | SessionCreatedEvent
  | UserMessageEvent
  | AcpPromptReceiptEvent
  | SessionUpdateEvent
  | SessionUsageEvent
  | SessionReadyEvent
  | ModelChangedEvent
  | ConfigurationChangedEvent
  | TurnFinishedEvent
  | SessionErrorEvent
  | SessionClosedEvent
  | SessionDeletedEvent;
export type AutomationIntent = AutomationEventIntent | AutomationManualIntent | AutomationTimeIntent;
export type AutomationRequestStatus = AutomationSimpleRequestStatus | AutomationCoveredRequestStatus;
export type AutomationCapacityKind = "requests" | "events" | "snapshots" | "definitions" | "dispatches";
export type AutomationReceipt = AutomationUpdatedReceipt | AutomationAcceptanceReceipt | AutomationRequestReceipt;
export type AppResult = AppSuccess | AppFailure;
export type AppAgentStatus = "running" | "text" | "needs_input" | "completed" | "cancelled" | "failed";
/**
 * Private Desktop/native browser-engine commands, not Host stdin.
 */
export type WebCommand =
  | WebOpenCommand
  | WebHtmlCommand
  | WebRestoreCommand
  | WebNavigateCommand
  | WebControlCommand
  | WebSurfaceCommand
  | WebSurfacesCommand;
export interface AutomationRequest {
  method: "automation";
  id: string;
  command: AutomationCommand;
}
export interface AutomationQuery {
  action: "query";
}
export interface AutomationCreateLocal {
  action: "create_local";
  id: string;
  trigger: AutomationTrigger;
  input: AutomationInputContract;
  agent_id: string;
  prompt: string;
}
export interface AutomationManualTrigger {
  kind: "manual";
}
export interface AutomationEventTrigger {
  kind: "event";
  binding_id: string;
  event_kind: string;
}
export interface AutomationTimeTrigger {
  kind: "time";
  subject: string;
  exact: AutomationExactRef | null;
  anchor: AutomationCounter;
  interval_seconds: AutomationCounter;
  max_lateness_seconds: AutomationCounter;
}
export interface AutomationExactRef {
  revision: string;
  digest: string;
}
export interface AutomationCalendarTrigger {
  kind: "calendar";
  schedule: CalendarSchedule;
  subject: string;
  exact: AutomationExactRef | null;
}
export interface CalendarSchedule {
  rule: string;
  timezone: string;
  first_slot: AutomationCounter;
  max_lateness_seconds: AutomationCounter;
}
export interface AutomationPutDefinition {
  action: "put_definition";
  definition: AutomationDefinition;
}
export interface AutomationDefinition {
  id: string;
  revision: AutomationCounter;
  owner: string;
  trigger: AutomationTrigger;
  input: AutomationInputContract;
  input_binding_id: string;
  method: AutomationMethod;
  target: AutomationTarget;
}
export interface AutomationAgentMethod {
  kind: "agent";
  agent_id: string;
  workspace: string;
  prompt: string;
}
export interface AutomationResearchWatch {
  kind: "research_watch";
  record_id: string;
}
export interface AutomationProjectMaterials {
  kind: "project_materials";
  project_id: string;
  agent_id: string;
  workspace: string;
}
export interface AutomationLocalTarget {
  kind: "local_host";
  owner: string;
}
export interface AutomationUnsupportedTarget {
  kind: "shared" | "worker";
}
export interface AutomationPutBinding {
  action: "put_binding";
  binding: AutomationSourceBinding;
}
export interface AutomationSourceBinding {
  id: string;
  owner: string;
  authority: string;
  event_kinds: string[];
}
export interface AutomationPublishInput {
  action: "publish_input";
  binding_id: string;
  subject: string;
  revision: string;
  content: string;
  latest: boolean;
}
export interface AutomationAccept {
  action: "accept";
  event: AutomationEventAssertion;
}
export interface AutomationEventAssertion {
  binding_id: string;
  producer_id: string;
  event_kind: string;
  subject: string;
  exact: AutomationExactRef | null;
}
export interface AutomationManualInput {
  action: "manual_input";
  definition_id: string;
  intent_id: string;
  subject: string;
  content: string;
}
export interface AutomationCancel {
  action: "cancel";
  request_id: string;
}
export interface AutomationSetControl {
  action: "control";
  definition_id: string;
  paused: boolean;
  revoked: boolean;
}
export interface AutomationRevokeBinding {
  action: "revoke_binding";
  binding_id: string;
}
export interface AutomationContinueOld {
  action: "continue_old";
  request_id: string;
}
export interface AutomationReconcile {
  action: "reconcile";
  request_id: string;
  expected_execution_id: string;
  disposition: AutomationReconciliationDisposition;
  evidence: string;
  execution_stopped: true;
  effects_checked: true;
}
export interface OpenTerminal {
  method: "terminal";
  action: "open";
  id: number;
  cwd: string;
  size: TerminalSize;
}
export interface TerminalSize {
  rows: number;
  cols: number;
}
export interface WriteTerminal {
  method: "terminal";
  action: "write";
  id: number;
  bytes: number[];
}
export interface ResizeTerminal {
  method: "terminal";
  action: "resize";
  id: number;
  size: TerminalSize;
}
export interface CloseTerminal {
  method: "terminal";
  action: "close";
  id: number;
}
export interface GetMcpSettingsRequest {
  method: "settings.mcp.get";
  request_id: string;
  agent_id: string;
}
export interface SetMcpSettingsRequest {
  method: "settings.mcp.set";
  request_id: string;
  agent_id: string;
  revision: number;
  servers: McpServerConfig[];
}
export interface McpServerConfig {
  name: string;
  enabled?: boolean;
  transport: McpTransport;
  tool_policy?: McpToolPolicy | null;
}
export interface McpStdioTransport {
  type: "stdio";
  command: string;
  args?: string[];
}
export interface McpHttpTransport {
  type: "http";
  url: string;
}
export interface McpToolPolicy {
  default: McpToolDecision;
  tools?: McpToolRules;
}
export interface McpToolRules {
  [k: string]: McpToolDecision | undefined;
}
export interface McpSessionRequest {
  method: "mcp.session";
  request_id: string;
  thread_id: string;
  incarnation: number;
  revision: number;
  action: "list" | "resources" | "templates" | "read" | "prepare" | "adopt" | "tool" | "resource" | "close";
  server?: string;
  generation?: number;
  name?: string;
  uri?: string;
  cursor?: string;
  arguments?: McpSessionArguments;
  binding?: string;
  tool_call?: string;
}
export interface McpSessionArguments {
  [k: string]: unknown | undefined;
}
export interface McpMessageRequest {
  method: "mcp.message";
  request_id: string;
  thread_id: string;
  incarnation: number;
  revision: number;
  text: string;
}
export interface GetIconThemes {
  method: "icons";
  action: "get";
  request_id: string;
}
export interface InstallIconTheme {
  method: "icons";
  action: "install";
  request_id: string;
  path: string;
}
export interface SelectIconTheme {
  method: "icons";
  action: "select";
  request_id: string;
  id: string | null;
}
export interface RemoveIconTheme {
  method: "icons";
  action: "remove";
  request_id: string;
  id: string;
}
export interface McpSourceRequest {
  method: "mcp";
  action: "open" | "adopt";
  request_id: string;
  thread_id?: string | null;
  mode?: "standalone" | "session";
  server?: string;
  generation?: number;
  tool_call?: string;
}
export interface GetWorkspaceSession {
  method: "workspace";
  action: "get";
}
export interface SaveWorkspaceSession {
  method: "workspace";
  action: "save";
  request_id: string;
  refresh: SourceKey[];
  session: WorkspaceSession;
  sources: WorkspaceSource[];
}
export interface SourceKey {
  origin: ContentOrigin;
  source: string;
  revision: number;
}
export interface ConversationOrigin {
  kind: "conversation";
  thread_id: string;
}
export interface FileOrigin {
  kind: "file";
  path: string;
}
export interface AppOrigin {
  kind: "app";
  app: string;
  panel: string;
}
export interface McpOrigin {
  kind: "mcp";
  server: string;
  thread_id: string;
}
export interface WorkspaceSession {
  version: 1;
  workspace: string;
  navigation: WorkspaceSnapshot;
  documents: SavedDocument[];
  web: SavedWeb[];
  pull_requests?: PullRequestReading[];
}
export interface WorkspaceSnapshot {
  items: WorkspaceItem[];
  route: WorkspaceRoute;
  other: WorkspaceRoute | null;
  focused: "left" | "right";
  panes: PaneLayout;
  reading: ReaderState | null;
  preview?: boolean;
  view_kind?: PaneItemKind;
  back: HistoryEntry[];
  forward: HistoryEntry[];
}
export interface WorkspaceSimpleItem {
  kind: "conversation" | "web" | "project" | "task" | "pull_request";
  value: string;
}
export interface WorkspaceDocumentItem {
  kind: "document";
  value: {
    origin: ContentOrigin;
    source: string;
  };
}
export interface WorkspaceAppItem {
  kind: "app";
  value: {
    name: string;
    panel: string;
  };
}
export interface WorkspaceComputeItem {
  kind: "compute";
}
export interface WorkspacePageRoute {
  kind: "page";
  value:
    | "conversation"
    | "document"
    | "web"
    | "projects"
    | "agents"
    | "tasks"
    | "workers"
    | "apps"
    | "insights"
    | "connections";
}
export interface WorkspaceContentRoute {
  kind: "content";
  value: WorkspaceItem;
}
export interface PaneLayout {
  root: PaneNode | null;
  focused: number | null;
  next_id: number;
  next_view_id: number;
}
export interface PaneLeafNode {
  kind: "leaf";
  view: PaneLeaf;
}
export interface PaneLeaf {
  id: number;
  tabs: PaneTabSet;
}
export interface PaneTabSet {
  items: PaneItem[];
  active: number | null;
  preview: number | null;
  pinned_count: number;
  activation_history: number[];
  history: WorkspaceHistory;
  closed: HistoryEntry[];
}
export interface PaneItem {
  id: number;
  route: WorkspaceRoute;
  kind?: PaneItemKind;
  reading?: ReaderState | null;
}
export interface ReaderState {
  source_revision?: number | null;
  source: boolean;
  selection: ReaderRange;
  /**
   * @minItems 2
   * @maxItems 2
   */
  scroll: [unknown, unknown];
  /**
   * @minItems 2
   * @maxItems 2
   */
  preview_scroll: [unknown, unknown];
  preview_reveal?: ReaderRange | null;
  query: string;
  search_open: boolean;
  search: ReaderSearch;
  folded_lines: number[];
  path: ReaderRange[];
}
export interface ReaderRange {
  start: number;
  end: number;
}
export interface ReaderSearch {
  case_insensitive: boolean;
  regex: boolean;
  whole_word: boolean;
}
export interface WorkspaceHistory {
  reading: ReaderState | null;
  preview?: boolean;
  view_kind?: PaneItemKind;
  back: HistoryEntry[];
  forward: HistoryEntry[];
}
export interface HistoryEntry {
  route: WorkspaceRoute;
  reading?: ReaderState | null;
  preview?: boolean;
  view_kind?: PaneItemKind;
}
export interface PaneSplitNode {
  kind: "split";
  id: number;
  axis: "horizontal" | "vertical";
  ratio: number;
  first: PaneNode;
  second: PaneNode;
}
export interface SavedDocument {
  header: DocumentHeader;
  reading: ReaderState;
  draft: string | null;
  draft_ref?: DraftRef | null;
  legacy_draft?: boolean;
}
export interface DocumentHeader {
  source: DocumentSource;
  revision: number;
  format: ContentFormat;
}
export interface DocumentSource {
  id: string;
  title: string;
  origin: ContentOrigin;
}
export interface PlainContentFormat {
  kind: "json" | "json_lines" | "text" | "markdown";
}
export interface CodeContentFormat {
  kind: "code";
  language: string;
}
export interface DraftRef {
  source: SourceKey;
  version: number;
}
export interface SavedWeb {
  id: string;
  url: string;
  html?: InlineHtml;
}
export interface InlineHtml {
  id: string;
  title: string;
  html: string;
}
export interface PullRequestReading {
  reference: string;
  tab: "changes" | "description" | "commits" | "checks" | "reviews";
  selected_file: string | null;
  viewed: ViewedFile[];
}
export interface ViewedFile {
  path: string;
  head: string;
}
export interface WorkspaceSource {
  header: DocumentHeader;
  text: string;
}
export interface ReadWorkspaceSource {
  method: "workspace";
  action: "read";
  request_id: string;
  key: SourceKey;
}
export interface ResetWorkspaceSession {
  method: "workspace";
  action: "reset";
  request_id: string;
}
export interface BeginWorkspaceSource {
  method: "workspace";
  action: "source_begin";
  request_id: string;
  header: DocumentHeader;
  total_bytes: number;
}
export interface AppendWorkspaceSource {
  method: "workspace";
  action: "source_chunk";
  request_id: string;
  chunk: SourceChunk;
}
export interface SourceChunk {
  offset: number;
  text: string;
  done: boolean;
}
export interface StoreWorkspaceDraft {
  method: "workspace";
  action: "store_draft";
  request_id: string;
  base: DraftRef | null;
  draft: DraftRef;
  edits: DraftEdit[];
}
export interface DraftEdit {
  old: ReaderRange;
  inserted: string;
}
export interface OpenFileDocument {
  method: "documents";
  action: "open";
  request_id: string;
  path: string;
}
export interface FollowFileDocument {
  method: "documents";
  action: "follow";
  request_id: string;
  source: string;
  href: string;
}
export interface SaveFileDocument {
  method: "documents";
  action: "save";
  request_id: string;
  source: string;
  revision: number;
  text: string;
}
export interface SaveAsFileDocument {
  method: "documents";
  action: "save_as";
  request_id: string;
  copy: FileCopy;
}
export interface FileCopy {
  path: string;
  text: string;
  protected_sources: string[];
}
export interface SaveDraftFileDocument {
  method: "documents";
  action: "save_draft";
  request_id: string;
  draft: DraftRef;
}
export interface SaveAsReferenceFileDocument {
  method: "documents";
  action: "save_as_reference";
  request_id: string;
  path: string;
  source: SourceKey;
  draft: DraftRef | null;
  protected_sources: string[];
}
export interface ReleaseFileDocument {
  method: "documents";
  action: "release";
  source: string;
}
export interface WorkspaceFilesRequest {
  method: "workspace_files";
  action: "list" | "read";
  request_id: string;
  thread_id: ThreadId;
  path: string;
}
export interface ListArtifacts {
  action: "list";
  method: "artifacts";
  request_id: string;
  thread_id: ThreadId;
}
export interface RegisterTextArtifact {
  action: "register_text";
  method: "artifacts";
  request_id: string;
  thread_id: ThreadId;
  artifact_id?: string | null;
  source_message_id?: string | null;
  source_tool_call_id?: string | null;
  title: string;
  text: string;
  format?: ContentFormat | null;
}
export interface RegisterFileArtifact {
  action: "register_file";
  method: "artifacts";
  request_id: string;
  thread_id: ThreadId;
  artifact_id?: string | null;
  source_message_id?: string | null;
  source_tool_call_id?: string | null;
  title?: string | null;
  path: string;
  presentation?: ArtifactPresentation;
  /**
   * @maxItems 16
   */
  related?:
    | []
    | [ArtifactRelation]
    | [ArtifactRelation, ArtifactRelation]
    | [ArtifactRelation, ArtifactRelation, ArtifactRelation]
    | [ArtifactRelation, ArtifactRelation, ArtifactRelation, ArtifactRelation]
    | [ArtifactRelation, ArtifactRelation, ArtifactRelation, ArtifactRelation, ArtifactRelation]
    | [ArtifactRelation, ArtifactRelation, ArtifactRelation, ArtifactRelation, ArtifactRelation, ArtifactRelation]
    | [
        ArtifactRelation,
        ArtifactRelation,
        ArtifactRelation,
        ArtifactRelation,
        ArtifactRelation,
        ArtifactRelation,
        ArtifactRelation
      ]
    | [
        ArtifactRelation,
        ArtifactRelation,
        ArtifactRelation,
        ArtifactRelation,
        ArtifactRelation,
        ArtifactRelation,
        ArtifactRelation,
        ArtifactRelation
      ]
    | [
        ArtifactRelation,
        ArtifactRelation,
        ArtifactRelation,
        ArtifactRelation,
        ArtifactRelation,
        ArtifactRelation,
        ArtifactRelation,
        ArtifactRelation,
        ArtifactRelation
      ]
    | [
        ArtifactRelation,
        ArtifactRelation,
        ArtifactRelation,
        ArtifactRelation,
        ArtifactRelation,
        ArtifactRelation,
        ArtifactRelation,
        ArtifactRelation,
        ArtifactRelation,
        ArtifactRelation
      ]
    | [
        ArtifactRelation,
        ArtifactRelation,
        ArtifactRelation,
        ArtifactRelation,
        ArtifactRelation,
        ArtifactRelation,
        ArtifactRelation,
        ArtifactRelation,
        ArtifactRelation,
        ArtifactRelation,
        ArtifactRelation
      ]
    | [
        ArtifactRelation,
        ArtifactRelation,
        ArtifactRelation,
        ArtifactRelation,
        ArtifactRelation,
        ArtifactRelation,
        ArtifactRelation,
        ArtifactRelation,
        ArtifactRelation,
        ArtifactRelation,
        ArtifactRelation,
        ArtifactRelation
      ]
    | [
        ArtifactRelation,
        ArtifactRelation,
        ArtifactRelation,
        ArtifactRelation,
        ArtifactRelation,
        ArtifactRelation,
        ArtifactRelation,
        ArtifactRelation,
        ArtifactRelation,
        ArtifactRelation,
        ArtifactRelation,
        ArtifactRelation,
        ArtifactRelation
      ]
    | [
        ArtifactRelation,
        ArtifactRelation,
        ArtifactRelation,
        ArtifactRelation,
        ArtifactRelation,
        ArtifactRelation,
        ArtifactRelation,
        ArtifactRelation,
        ArtifactRelation,
        ArtifactRelation,
        ArtifactRelation,
        ArtifactRelation,
        ArtifactRelation,
        ArtifactRelation
      ]
    | [
        ArtifactRelation,
        ArtifactRelation,
        ArtifactRelation,
        ArtifactRelation,
        ArtifactRelation,
        ArtifactRelation,
        ArtifactRelation,
        ArtifactRelation,
        ArtifactRelation,
        ArtifactRelation,
        ArtifactRelation,
        ArtifactRelation,
        ArtifactRelation,
        ArtifactRelation,
        ArtifactRelation
      ]
    | [
        ArtifactRelation,
        ArtifactRelation,
        ArtifactRelation,
        ArtifactRelation,
        ArtifactRelation,
        ArtifactRelation,
        ArtifactRelation,
        ArtifactRelation,
        ArtifactRelation,
        ArtifactRelation,
        ArtifactRelation,
        ArtifactRelation,
        ArtifactRelation,
        ArtifactRelation,
        ArtifactRelation,
        ArtifactRelation
      ];
}
export interface ArtifactRelation {
  artifact_id: string;
  version: number;
  role: ArtifactRelationRole;
}
export interface ReadArtifact {
  action: "read";
  method: "artifacts";
  request_id: string;
  thread_id: ThreadId;
  artifact_id: string;
  version?: number | null;
}
export interface ResolveArtifactSnapshot {
  action: "resolve_snapshot";
  method: "artifacts";
  request_id: string;
  thread_id: ThreadId;
  artifact_id: string;
  version: number;
}
export interface ArtifactContextRequest {
  action: "context";
  method: "artifacts";
  request_id: string;
  thread_id: ThreadId;
  artifact_id: string;
  version: number;
}
export interface PresentArtifact {
  action: "present";
  method: "artifacts";
  request_id: string;
  thread_id: ThreadId;
  artifact_id: string;
  version: number;
  presentation: ArtifactPresentation;
}
export interface ChangesList {
  action: "list";
  method: "workspace_changes";
  request_id: string;
  thread_id: ThreadId;
}
export interface ChangesCurrent {
  action: "current";
  method: "workspace_changes";
  request_id: string;
  thread_id: ThreadId;
}
export interface ChangesRead {
  action: "read";
  id: string;
  index: number;
  method: "workspace_changes";
  request_id: string;
  thread_id: ThreadId;
}
export interface PullRequestLoad {
  method: "pull_requests";
  action: "load";
  request_id: string;
  reference: string;
}
export interface PullRequestDiscover {
  method: "pull_requests";
  action: "discover";
  request_id: string;
  thread_id: ThreadId;
}
export interface PullRequestListRequest {
  method: "pull_requests";
  action: "list";
  request_id: string;
  repository: string;
  state: "open" | "closed" | "all";
}
export interface PullRequestReply {
  method: "pull_requests";
  action: "reply";
  request_id: string;
  reference: string;
  discussion_id: string;
  body: string;
}
export interface PullRequestSetResolved {
  method: "pull_requests";
  action: "set_resolved";
  request_id: string;
  reference: string;
  discussion_id: string;
  resolved: boolean;
}
export interface PullRequestAddDiscussion {
  method: "pull_requests";
  action: "add_discussion";
  request_id: string;
  reference: string;
  head_sha: string;
  path: string;
  side: "left" | "right";
  line: number;
  start_line?: number | null;
  start_side?: "left" | "right" | null;
  body: string;
}
export interface LocalWorkerStartCommand {
  action: "local_worker_start";
  request_id: string;
  worker: LocalWorkerConfig;
}
export interface LocalWorkerConfig {
  id: string;
  name: string;
  url: string;
  token: string;
  bindings: LocalWorkerBinding[];
}
export interface LocalWorkerBinding {
  project_id: string;
  workspace_key: string;
  path: string;
  agent_ids: string[];
}
export interface LocalWorkerStopCommand {
  action: "local_worker_stop";
  request_id: string;
}
export interface LocalWorkerGetCommand {
  action: "local_worker_get";
  request_id: string;
}
/**
 * Bootstrap transport probe.
 */
export interface EchoRequest {
  id: string;
  text: string;
}
export interface SetLocaleRequest {
  method: "settings.locale";
  locale: "en" | "zh-CN";
}
export interface SetRemoteSettingsRequest {
  method: "settings.remote";
  id: string;
  connection: RemoteConnectionSettings | null;
}
/**
 * Internal main-process/runtime preferences; never exposed in renderer snapshots.
 */
export interface RemoteConnectionSettings {
  url: string;
  mode: "client" | "operator";
  encrypted_token: string;
}
export interface GetWorkbenchSettingsRequest {
  method: "settings.workbench.get";
}
export interface SetWorkbenchSettingsRequest {
  method: "settings.workbench";
  preferences: WorkbenchPreferences;
}
export interface WorkbenchPreferences {
  shortcuts?: ShortcutOverrides;
  accent?: "teal" | "blue" | "neutral";
  typography?: TypographyPreferences;
  appearance: "light" | "dark" | "system";
  /**
   * @maxItems 128
   */
  projects: ProjectBinding[];
  /**
   * @maxItems 128
   */
  research_projects?: ResearchProject[];
  removed_project_sources?: RemovedProjectSource[];
  layout?: LayoutPreferences;
  paper_workspace?: PaperWorkspaceLayout;
}
export interface ShortcutOverrides {
  macos?: PlatformOverrides;
  other?: PlatformOverrides;
}
export interface PlatformOverrides {
  /**
   * @maxItems 4
   */
  new_chat?:
    | []
    | [KeySequence]
    | [KeySequence, KeySequence]
    | [KeySequence, KeySequence, KeySequence]
    | [KeySequence, KeySequence, KeySequence, KeySequence];
  /**
   * @maxItems 4
   */
  settings?:
    | []
    | [KeySequence]
    | [KeySequence, KeySequence]
    | [KeySequence, KeySequence, KeySequence]
    | [KeySequence, KeySequence, KeySequence, KeySequence];
  /**
   * @maxItems 4
   */
  keyboard_shortcuts?:
    | []
    | [KeySequence]
    | [KeySequence, KeySequence]
    | [KeySequence, KeySequence, KeySequence]
    | [KeySequence, KeySequence, KeySequence, KeySequence];
  /**
   * @maxItems 4
   */
  command_palette?:
    | []
    | [KeySequence]
    | [KeySequence, KeySequence]
    | [KeySequence, KeySequence, KeySequence]
    | [KeySequence, KeySequence, KeySequence, KeySequence];
  /**
   * @maxItems 4
   */
  toggle_sidebar?:
    | []
    | [KeySequence]
    | [KeySequence, KeySequence]
    | [KeySequence, KeySequence, KeySequence]
    | [KeySequence, KeySequence, KeySequence, KeySequence];
  /**
   * @maxItems 4
   */
  toggle_chat?:
    | []
    | [KeySequence]
    | [KeySequence, KeySequence]
    | [KeySequence, KeySequence, KeySequence]
    | [KeySequence, KeySequence, KeySequence, KeySequence];
  /**
   * @maxItems 4
   */
  toggle_terminal?:
    | []
    | [KeySequence]
    | [KeySequence, KeySequence]
    | [KeySequence, KeySequence, KeySequence]
    | [KeySequence, KeySequence, KeySequence, KeySequence];
  /**
   * @maxItems 4
   */
  open_recent?:
    | []
    | [KeySequence]
    | [KeySequence, KeySequence]
    | [KeySequence, KeySequence, KeySequence]
    | [KeySequence, KeySequence, KeySequence, KeySequence];
  /**
   * @maxItems 4
   */
  search_workspace?:
    | []
    | [KeySequence]
    | [KeySequence, KeySequence]
    | [KeySequence, KeySequence, KeySequence]
    | [KeySequence, KeySequence, KeySequence, KeySequence];
  /**
   * @maxItems 4
   */
  open_web?:
    | []
    | [KeySequence]
    | [KeySequence, KeySequence]
    | [KeySequence, KeySequence, KeySequence]
    | [KeySequence, KeySequence, KeySequence, KeySequence];
  /**
   * @maxItems 4
   */
  close_tab?:
    | []
    | [KeySequence]
    | [KeySequence, KeySequence]
    | [KeySequence, KeySequence, KeySequence]
    | [KeySequence, KeySequence, KeySequence, KeySequence];
  /**
   * @maxItems 4
   */
  reopen_tab?:
    | []
    | [KeySequence]
    | [KeySequence, KeySequence]
    | [KeySequence, KeySequence, KeySequence]
    | [KeySequence, KeySequence, KeySequence, KeySequence];
  /**
   * @maxItems 4
   */
  preview_to_side?:
    | []
    | [KeySequence]
    | [KeySequence, KeySequence]
    | [KeySequence, KeySequence, KeySequence]
    | [KeySequence, KeySequence, KeySequence, KeySequence];
  /**
   * @maxItems 4
   */
  next_tab?:
    | []
    | [KeySequence]
    | [KeySequence, KeySequence]
    | [KeySequence, KeySequence, KeySequence]
    | [KeySequence, KeySequence, KeySequence, KeySequence];
  /**
   * @maxItems 4
   */
  previous_tab?:
    | []
    | [KeySequence]
    | [KeySequence, KeySequence]
    | [KeySequence, KeySequence, KeySequence]
    | [KeySequence, KeySequence, KeySequence, KeySequence];
  /**
   * @maxItems 4
   */
  next_content?:
    | []
    | [KeySequence]
    | [KeySequence, KeySequence]
    | [KeySequence, KeySequence, KeySequence]
    | [KeySequence, KeySequence, KeySequence, KeySequence];
  /**
   * @maxItems 4
   */
  previous_content?:
    | []
    | [KeySequence]
    | [KeySequence, KeySequence]
    | [KeySequence, KeySequence, KeySequence]
    | [KeySequence, KeySequence, KeySequence, KeySequence];
  /**
   * @maxItems 4
   */
  back?:
    | []
    | [KeySequence]
    | [KeySequence, KeySequence]
    | [KeySequence, KeySequence, KeySequence]
    | [KeySequence, KeySequence, KeySequence, KeySequence];
  /**
   * @maxItems 4
   */
  forward?:
    | []
    | [KeySequence]
    | [KeySequence, KeySequence]
    | [KeySequence, KeySequence, KeySequence]
    | [KeySequence, KeySequence, KeySequence, KeySequence];
  /**
   * @maxItems 4
   */
  split_left?:
    | []
    | [KeySequence]
    | [KeySequence, KeySequence]
    | [KeySequence, KeySequence, KeySequence]
    | [KeySequence, KeySequence, KeySequence, KeySequence];
  /**
   * @maxItems 4
   */
  split_right?:
    | []
    | [KeySequence]
    | [KeySequence, KeySequence]
    | [KeySequence, KeySequence, KeySequence]
    | [KeySequence, KeySequence, KeySequence, KeySequence];
  /**
   * @maxItems 4
   */
  split_up?:
    | []
    | [KeySequence]
    | [KeySequence, KeySequence]
    | [KeySequence, KeySequence, KeySequence]
    | [KeySequence, KeySequence, KeySequence, KeySequence];
  /**
   * @maxItems 4
   */
  split_down?:
    | []
    | [KeySequence]
    | [KeySequence, KeySequence]
    | [KeySequence, KeySequence, KeySequence]
    | [KeySequence, KeySequence, KeySequence, KeySequence];
  /**
   * @maxItems 4
   */
  focus_left?:
    | []
    | [KeySequence]
    | [KeySequence, KeySequence]
    | [KeySequence, KeySequence, KeySequence]
    | [KeySequence, KeySequence, KeySequence, KeySequence];
  /**
   * @maxItems 4
   */
  focus_right?:
    | []
    | [KeySequence]
    | [KeySequence, KeySequence]
    | [KeySequence, KeySequence, KeySequence]
    | [KeySequence, KeySequence, KeySequence, KeySequence];
  /**
   * @maxItems 4
   */
  focus_up?:
    | []
    | [KeySequence]
    | [KeySequence, KeySequence]
    | [KeySequence, KeySequence, KeySequence]
    | [KeySequence, KeySequence, KeySequence, KeySequence];
  /**
   * @maxItems 4
   */
  focus_down?:
    | []
    | [KeySequence]
    | [KeySequence, KeySequence]
    | [KeySequence, KeySequence, KeySequence]
    | [KeySequence, KeySequence, KeySequence, KeySequence];
  /**
   * @maxItems 4
   */
  close_pane?:
    | []
    | [KeySequence]
    | [KeySequence, KeySequence]
    | [KeySequence, KeySequence, KeySequence]
    | [KeySequence, KeySequence, KeySequence, KeySequence];
  /**
   * @maxItems 4
   */
  automation?:
    | []
    | [KeySequence]
    | [KeySequence, KeySequence]
    | [KeySequence, KeySequence, KeySequence]
    | [KeySequence, KeySequence, KeySequence, KeySequence];
  /**
   * @maxItems 4
   */
  remote_tasks?:
    | []
    | [KeySequence]
    | [KeySequence, KeySequence]
    | [KeySequence, KeySequence, KeySequence]
    | [KeySequence, KeySequence, KeySequence, KeySequence];
  /**
   * @maxItems 4
   */
  settings_search?:
    | []
    | [KeySequence]
    | [KeySequence, KeySequence]
    | [KeySequence, KeySequence, KeySequence]
    | [KeySequence, KeySequence, KeySequence, KeySequence];
  /**
   * @maxItems 4
   */
  settings_navigation?:
    | []
    | [KeySequence]
    | [KeySequence, KeySequence]
    | [KeySequence, KeySequence, KeySequence]
    | [KeySequence, KeySequence, KeySequence, KeySequence];
  /**
   * @maxItems 4
   */
  focus_pane1?:
    | []
    | [KeySequence]
    | [KeySequence, KeySequence]
    | [KeySequence, KeySequence, KeySequence]
    | [KeySequence, KeySequence, KeySequence, KeySequence];
  /**
   * @maxItems 4
   */
  focus_pane2?:
    | []
    | [KeySequence]
    | [KeySequence, KeySequence]
    | [KeySequence, KeySequence, KeySequence]
    | [KeySequence, KeySequence, KeySequence, KeySequence];
  /**
   * @maxItems 4
   */
  focus_pane3?:
    | []
    | [KeySequence]
    | [KeySequence, KeySequence]
    | [KeySequence, KeySequence, KeySequence]
    | [KeySequence, KeySequence, KeySequence, KeySequence];
  /**
   * @maxItems 4
   */
  focus_pane4?:
    | []
    | [KeySequence]
    | [KeySequence, KeySequence]
    | [KeySequence, KeySequence, KeySequence]
    | [KeySequence, KeySequence, KeySequence, KeySequence];
  /**
   * @maxItems 4
   */
  focus_pane5?:
    | []
    | [KeySequence]
    | [KeySequence, KeySequence]
    | [KeySequence, KeySequence, KeySequence]
    | [KeySequence, KeySequence, KeySequence, KeySequence];
  /**
   * @maxItems 4
   */
  focus_pane6?:
    | []
    | [KeySequence]
    | [KeySequence, KeySequence]
    | [KeySequence, KeySequence, KeySequence]
    | [KeySequence, KeySequence, KeySequence, KeySequence];
  /**
   * @maxItems 4
   */
  focus_pane7?:
    | []
    | [KeySequence]
    | [KeySequence, KeySequence]
    | [KeySequence, KeySequence, KeySequence]
    | [KeySequence, KeySequence, KeySequence, KeySequence];
  /**
   * @maxItems 4
   */
  focus_pane8?:
    | []
    | [KeySequence]
    | [KeySequence, KeySequence]
    | [KeySequence, KeySequence, KeySequence]
    | [KeySequence, KeySequence, KeySequence, KeySequence];
  /**
   * @maxItems 4
   */
  focus_pane9?:
    | []
    | [KeySequence]
    | [KeySequence, KeySequence]
    | [KeySequence, KeySequence, KeySequence]
    | [KeySequence, KeySequence, KeySequence, KeySequence];
}
export interface TypographyPreferences {
  ui_size?: number;
  chat_size?: number | null;
  code_size?: number | null;
}
export interface ProjectBinding {
  workspace: string;
  project_id: string;
}
export interface ResearchProject {
  id: string;
  title: string;
  goal: string;
  workspace: string | null;
  /**
   * @maxItems 256
   */
  resources: ProjectResourceRef[];
}
export interface PaperProjectResourceRef {
  app: "paper-agent";
  kind: "paper" | "study";
  id: ProjectResourceId;
  revision: ProjectObservedRevision;
}
export interface ExperimentProjectResourceRef {
  app: "control-lab" | "lab";
  kind: "experiment";
  id: ProjectResourceId;
  revision: ProjectObservedRevision;
}
export interface NotebookEntryProjectResourceRef {
  app: "notebook";
  kind: "entry";
  id: string;
  revision: string;
}
export interface DataDatasetProjectResourceRef {
  app: "data";
  kind: "dataset";
  id: string;
  revision: string;
}
export interface RemovedWorkspaceProjectSource {
  kind: "workspace";
  value: string;
}
export interface RemovedSharedProjectSource {
  kind: "shared";
  value: string;
}
export interface LayoutPreferences {
  chat_width?: number;
  chat_open?: boolean;
  sidebar_width?: number;
  artifact_pane_width?: number;
  sessions_width?: number;
  sessions_open?: boolean;
  artifact_view?: ArtifactView;
  resource_tab?: "files" | "artifacts";
  link_surface?: "in_app" | "external_browser";
  diff_soft_wrap?: boolean;
}
export interface PaperWorkspaceLayout {
  library_inspector?: number;
  search_preview?: number;
  research_records?: number;
}
export interface ListAgentsCommand {
  action: "list_agents";
  history?: "catalog";
}
export interface LoadThreadHistoryCommand {
  action: "load_thread_history";
  thread_id: ThreadId;
  request_id: string;
}
export interface ReconnectSessionCommand {
  action: "reconnect_session";
  thread_id: ThreadId;
}
export interface WorkspaceCommand {
  action: "workspace";
  path: string;
}
export interface LoadRoadmapCommand {
  action: "load_roadmap";
}
export interface AttachFilesCommand {
  action: "attach_files";
  paths: string[];
}
export interface ComposerCatalogCommand {
  action: "composer_catalog";
  thread_id: string;
  request_id: string;
}
export interface SearchContextCommand {
  action: "search_context";
  request_id: string;
  kind: ContextKind;
  query: string;
  project_id?: string | null;
}
export interface ResolveContextCommand {
  action: "resolve_context";
  request_id: string;
  kind: ContextKind;
  source: string;
  start_line?: number | null;
  end_line?: number | null;
  project_id?: string | null;
}
export interface AuthenticateCommand {
  action: "authenticate";
  thread_id: string;
  method_id: string;
}
export interface NewSessionCommand {
  action: "new_session";
  thread_id: ThreadId;
  agent_id: string;
  scope?: AppChatScope;
}
export interface AppChatScope {
  app: string;
  panel: string;
}
export interface PromptCommand {
  action: "prompt";
  thread_id: string;
  text: string;
  contexts?: ContextReference[];
}
export interface ContextReference {
  id: string;
  kind: ContextKind;
  label: string;
  source: string;
  content: ContextContent;
}
export interface TextContextContent {
  type: "text";
  text: string;
}
export interface ImageContextContent {
  type: "image";
  data: string;
  mime_type: "image/png" | "image/jpeg" | "image/gif" | "image/webp";
}
export interface CapabilityContextContent {
  type: "capability";
  selection: CapabilitySelection;
}
export interface BrowserSelection {
  kind: "browser";
}
export interface BrowserTabSelection {
  kind: "browser_tab";
  tab_id: string;
  origin: string;
}
export interface ComputerSelection {
  kind: "computer";
}
export interface RemoteDesktopSelection {
  kind: "remote_desktop";
  attachment: string;
}
export interface AppDataSelection {
  kind: "app_data";
  app: string;
  panel: string;
}
export interface AppPanelSelection {
  kind: "app_panel";
  app: string;
  panel: string;
  surface_id: string;
  instance: string;
}
export interface ConnectorSelection {
  kind: "connector";
  connector_id: string;
}
export interface DelegateSelection {
  kind: "project_delegate";
}
export interface ScienceSelection {
  kind: "science";
  language: "python" | "r";
}
export interface CancelCommand {
  action: "cancel";
  thread_id: string;
}
export interface PermissionCommand {
  action: "permission";
  thread_id: string;
  request_id: string;
  option_id?: string | null;
}
export interface AnswerUserQuestionsCommand {
  action: "answer_user_questions";
  thread_id: string;
  request_id: string;
  reply: QuestionReply;
}
export interface AnsweredQuestions {
  outcome: "answered";
  answers: QuestionAnswer[];
}
export interface QuestionAnswer {
  questionIndex: number;
  selectedOptions?: number[];
  text?: string;
}
export interface CancelledQuestions {
  outcome: "cancelled";
}
export interface ModelCommand {
  action: "model";
  thread_id: string;
  model_id: string;
}
export interface ConfigureCommand {
  action: "configure";
  thread_id: ThreadId;
  config_id: string;
  value: string;
}
export interface ReadTeamBoardCommand {
  action: "read_team_board";
  request_id: string;
  thread_id: ThreadId;
  incarnation: number;
  task?: TeamTaskRef;
}
export interface TeamTaskRef {
  id: string;
  revision: number;
}
export interface CloseCommand {
  action: "close";
  thread_id: string;
}
export interface DeleteCommand {
  action: "delete";
  thread_id: ThreadId;
}
/**
 * Read one saved session and return its Insights analysis.
 */
export interface InsightsCommand {
  action: "insights";
  thread_id: ThreadId;
}
export interface GetEngramSettings {
  method: "settings.engram.get";
}
export interface SetEngramSettings {
  method: "settings.engram";
  enabled: boolean;
  binary: EngramBinary;
}
export interface SetEngramDocument {
  method: "settings.engram.document";
  scope: string;
  text: string;
}
export interface NotebookProjectsApp {
  action: "notebook-projects";
  name: AppName;
  request: NotebookProjectsOperation;
  method: "apps";
  id: RequestId;
}
export interface NotebookProjectsList {
  operation: "list";
}
export interface NotebookProjectsChange {
  operation: "review" | "apply";
  change: NotebookProjectLink;
}
export interface NotebookProjectLink {
  projectId: string;
  entryId: string;
  revision: NotebookRevision;
  expectedRevision: string | null;
  linked: boolean;
  readOnly: boolean;
}
export interface AppCanvasRequest {
  action: "canvas";
  name: AppName;
  request: CanvasOperation;
  method: "apps";
  id: RequestId;
}
export interface CanvasMount {
  operation: "mount";
  source: CanvasSource;
}
export interface CanvasSource {
  entryId: string;
  revision: NotebookRevision;
  blockId: string;
  binding: CanvasBinding;
  readOnly: boolean;
}
export interface CanvasBinding {
  id: string;
  app: AppName;
  panel: AppName;
  view: AppName;
  declaration: string;
  inputs: AppDocumentSchema;
}
/**
 * Public catalog: no local paths or backend credentials.
 */
export interface AppDocumentSchema {
  [k: string]: unknown | undefined;
}
export interface CanvasRead {
  operation: "read";
  instance: string;
}
export interface CanvasRelease {
  operation: "release";
  instance: string;
}
export interface CanvasPrepare {
  operation: "prepare";
  instance: string;
  operationId: string;
  action: AppName;
  params: AppDocumentSchema;
}
export interface CanvasDecide {
  operation: "decide";
  instance: string;
  operationId: string;
  ticket: string;
  allow: boolean;
}
export interface CanvasStatus {
  operation: "status";
  instance: string;
  operationId: string;
}
export interface CanvasCancel {
  operation: "cancel";
  instance: string;
  operationId: string;
}
export interface SkillMarketApp {
  action: "skillsmarket";
  name: AppName;
  request: SkillMarketOperation;
  method: "apps";
  id: RequestId;
}
export interface SkillMarketRead {
  operation: "catalog" | "installed";
}
export interface SkillHubSearch {
  operation: "skillhub-search";
  keyword: string;
  page: number;
  sort: SkillHubSort;
}
export interface SkillHubVersions {
  operation: "skillhub-versions";
  publisher: SkillHubSegment;
  slug: SkillHubSegment;
}
export interface SkillHubInstall {
  operation: "skillhub-install";
  publisher: SkillHubSegment;
  slug: SkillHubSegment;
  versionId: number;
}
export interface SkillMarketEntryOperation {
  operation: "install" | "remove" | "check-update";
  id: SkillMarketId;
}
/**
 * Update installs exactly the revision and content digest returned by check-update.
 */
export interface SkillMarketUpdateOperation {
  operation: "update";
  id: SkillMarketId;
  revision: SkillRevision;
  sha256: SkillDigest;
}
export interface SkillMarketEnable {
  operation: "enable";
  id: SkillMarketId;
  enabled: boolean;
}
export interface SkillMarketRollback {
  operation: "rollback";
  id: SkillMarketId;
  revision?: string;
}
export interface SkillMarketCancel {
  operation: "cancel";
  id: SkillMarketId;
}
export interface AppApiAccess {
  action: "apiaccess";
  name: AppName;
  path: string;
  method: "apps";
  id: RequestId;
}
export interface AppSdkRequest {
  action: "sdkcontext";
  name: AppName;
  method: "apps";
  id: RequestId;
}
export interface ListApps {
  action: "list";
  method: "apps";
  id: RequestId;
}
export interface InstallApp {
  action: "install";
  path: string;
  method: "apps";
  id: RequestId;
}
export interface ListAgentPlugins {
  action: "pluginlist";
  method: "apps";
  id: RequestId;
}
export interface InstallAgentPlugin {
  action: "plugininstall";
  path: string;
  method: "apps";
  id: RequestId;
}
export interface EnableAgentPlugin {
  action: "pluginenable";
  name: AppName;
  enabled: boolean;
  method: "apps";
  id: RequestId;
}
export interface AgentRunCommand {
  action: "agentrun";
  name: AppName;
  request: AgentRunRequest;
  method: "apps";
  id: RequestId;
}
export interface AgentRunPrepare {
  operation: "prepare";
  scope: AgentScope;
  input: AppDocumentSchema;
}
export interface AgentScope {
  workspaceId: string;
}
export interface AgentRunTerminal {
  operation: "terminal";
  scope: AgentScope;
  runId: string;
  terminalId?: string;
  offset?: number;
  count?: number;
}
export interface AgentRunStart {
  operation: "start";
  scope: AgentScope;
  requestId: string;
  text: string;
  harnessId?: string;
  context?: AppDocumentSchema;
}
export interface AgentRunLookup {
  operation: "lookup";
  scope: AgentScope;
  requestId: string;
}
export interface AgentRunStatus {
  operation: "status";
  scope: AgentScope;
  runId: string;
}
export interface AgentRunEvents {
  operation: "events";
  scope: AgentScope;
  runId: string;
  after?: string;
}
export interface AgentRunCancel {
  operation: "cancel";
  scope: AgentScope;
  runId: string;
}
export interface AgentRunRetry {
  operation: "retry";
  scope: AgentScope;
  runId: string;
  requestId: string;
  text?: string;
}
export interface AgentRunOpen {
  operation: "open";
  sessionId: string;
}
export interface AgentCatalogCommand {
  action: "agentcatalog";
  name: AppName;
  path: "/api/workspaces" | "/api/harnesses";
  method: "apps";
  id: RequestId;
}
export interface PrepareApp {
  action: "prepare";
  name: AppName;
  method: "apps";
  id: RequestId;
}
export interface EnableApp {
  action: "enable";
  name: AppName;
  method: "apps";
  id: RequestId;
}
export interface DisableApp {
  action: "disable";
  name: AppName;
  method: "apps";
  id: RequestId;
}
export interface UninstallApp {
  action: "uninstall";
  name: AppName;
  method: "apps";
  id: RequestId;
}
export interface ResolveApp {
  action: "resolve";
  name: AppName;
  method: "apps";
  id: RequestId;
}
/**
 * Static UI access without dependency preparation or backend startup.
 */
export interface ResolveStaticApp {
  action: "resolve_static";
  name: AppName;
  method: "apps";
  id: RequestId;
}
export interface ProjectResourcesApp {
  action: "projectresources";
  name: AppName;
  method: "apps";
  id: RequestId;
}
export interface AgentApp {
  action: "agent";
  name: AppName;
  request: AgentRequest;
  method: "apps";
  id: RequestId;
}
export interface AgentInfoRequest {
  operation: "info";
}
export interface AgentStartRequest {
  operation: "start";
  requestId: string;
  prompt: string;
  agentId: string;
}
export interface AgentEventsRequest {
  operation: "events";
  sessionId: string;
  after: number;
}
export interface AgentCancelRequest {
  operation: "cancel";
  sessionId: string;
}
export interface ConnectorsApp {
  action: "connectors";
  name: AppName;
  method: "apps";
  id: RequestId;
}
export interface AutomationApp {
  action: "automation";
  name: AppName;
  request: AutomationApiRequest;
  method: "apps";
  id: RequestId;
}
export interface AutomationApiRequest {
  method: "GET" | "POST" | "PUT" | "DELETE";
  path: string;
  body?: unknown;
}
export interface ResearchAssetsApp {
  action: "research-assets";
  name: AppName;
  request: ResearchAssetsRequest;
  method: "apps";
  id: RequestId;
}
export interface ResearchAssetStart {
  operation: "start";
  bundleId: ResearchId;
  assetId: ResearchId;
}
export interface ResearchAssetLookup {
  operation: "status" | "cancel";
  bundleId: ResearchId;
  assetId?: ResearchId;
}
export interface ContributionPrepare {
  method: "contribution";
  id: string;
  task_id: string;
  operation: "prepare";
  repository: string;
  parent: string;
  title: string;
  source_url: string;
  source_revision: string;
}
export interface ContributionReview {
  method: "contribution";
  id: string;
  task_id: string;
  operation: "review" | "status";
  workspace: string;
}
export interface ContributionPublish {
  method: "contribution";
  id: string;
  task_id: string;
  operation: "publish";
  workspace: string;
  review_token: string;
}
export interface TerminalEvent {
  kind: "terminal";
  version: 1;
  request_id: string | null;
  text: string;
  data: TerminalData;
}
export interface TerminalOpened {
  kind: "opened";
  id: number;
  cwd: string;
}
export interface TerminalOutput {
  kind: "output";
  id: number;
  bytes: number[];
}
export interface TerminalExited {
  kind: "exited";
  id: number;
  code: number;
}
export interface TerminalError {
  kind: "error";
  id: number;
  message: string;
}
export interface McpSettingsEvent {
  kind: "mcp_settings";
  version: 1;
  request_id: string | null;
  text: string;
  data: {
    agent_id: string;
    revision: number;
    servers: McpServerConfig[];
    sessions: McpRuntimeSession[];
  };
}
export interface McpRuntimeSession {
  incarnation: number;
  agent_id: string;
  thread_id: string;
  session_id: string | null;
  revision: number;
  observable: boolean;
  closed: boolean;
  servers: McpRuntimeServer[];
}
export interface McpRuntimeServer {
  server: string;
  generation: number;
  status: "connecting" | "connected" | "disconnected" | "error" | "closed";
  tools: string[];
}
export interface McpSettingsErrorEvent {
  kind: "mcp_settings_error";
  version: 1;
  request_id: string | null;
  text: string;
  data: {
    agent_id: string;
    reason: "conflict" | "invalid" | "unavailable" | "read_write";
  };
}
export interface McpRuntimeEvent {
  kind: "mcp_runtime";
  version: 1;
  request_id: string | null;
  text: string;
  thread_id: string;
  data: McpRuntimeSession;
}
export interface McpSessionEvent {
  kind: "mcp_session";
  version: 1;
  request_id: string | null;
  text: string;
  thread_id: string;
  data: {
    incarnation: number;
    revision: number;
    result: unknown;
  };
}
export interface McpSessionErrorEvent {
  kind: "mcp_session_error";
  version: 1;
  request_id: string | null;
  text: string;
  thread_id: string;
  data: {
    incarnation: number;
    revision: number;
    reason: "invalid" | "unavailable" | "stale" | "unsupported" | "denied";
  };
}
export interface McpResourceSelectedEvent {
  kind: "mcp_resource_selected";
  version: 1;
  request_id: string | null;
  text: string;
  thread_id: string;
  data: {
    incarnation: number;
    revision: number;
    server: string;
    generation: number;
    uri: string;
    tool_call?: string;
    contents: McpResourceText[];
  };
}
export interface McpResourceText {
  uri: string;
  text: string;
  mimeType?: string;
}
export interface TeamBoardEvent {
  kind: "team_board";
  version: 1;
  request_id: string | null;
  text: string;
  thread_id: string;
  data: {
    incarnation: number;
    board: TeamBoard;
  };
}
export interface TeamBoard {
  revision: number;
  enabled: boolean;
  tasks: TeamBoardTask[];
}
export interface TeamBoardTask {
  id: string;
  subject: string;
  revision: number;
  status: "pending" | "in_progress" | "completed";
  ready: boolean;
  owner?: string;
  ownerName?: string;
}
export interface TeamBoardErrorEvent {
  kind: "team_board_error";
  version: 1;
  request_id: string | null;
  text: string;
  thread_id: string;
  data: {
    incarnation: number;
    reason: "stale" | "unsupported" | "unavailable" | "invalid_response";
  };
}
export interface TeamBoardChangedEvent {
  kind: "team_board_changed";
  version: 1;
  request_id: string | null;
  text: string;
  thread_id: string;
  data: {
    incarnation: number;
    revision: number;
  };
}
export interface TeamTaskDetailEvent {
  kind: "team_task_detail";
  version: 1;
  request_id: string | null;
  text: string;
  thread_id: string;
  data: {
    incarnation: number;
    task: TeamTaskDetail;
  };
}
export interface TeamTaskDetail {
  id: string;
  revision: number;
  description: string;
  [k: string]:
    | {
        [k: string]: unknown | undefined;
      }
    | string
    | number
    | undefined;
}
export interface DocumentSaveChooseEvent {
  kind: "document_save_choose";
  version: 1;
  request_id: string | null;
  text: string;
}
export interface DocumentSavePathEvent {
  kind: "document_save_path";
  version: 1;
  request_id: string | null;
  text: string;
  data: {
    path: string;
  };
}
export interface DocumentSaveCancelledEvent {
  kind: "document_save_cancelled";
  version: 1;
  request_id: string | null;
  text: string;
}
export interface WorkspaceRestoredEvent {
  kind: "workspace_restored";
  version: 1;
  request_id: string | null;
  text: string;
  data: WorkspaceRestore;
}
export interface WorkspaceRestore {
  session: WorkspaceSession | null;
  sources: WorkspaceSource[];
  conflicts: string[];
  unavailable: SourceKey[];
}
export interface WorkspaceSavedEvent {
  kind: "workspace_saved";
  version: 1;
  request_id: string | null;
  text: string;
}
export interface WorkspaceErrorEvent {
  kind: "workspace_error";
  version: 1;
  request_id: string | null;
  text: string;
}
export interface WorkspaceSourceEvent {
  kind: "workspace_source";
  version: 1;
  request_id: string | null;
  text: string;
  data: {
    source: WorkspaceSource;
    conflict: boolean;
    draft?: string | null;
  };
}
export interface WorkspaceSourceErrorEvent {
  kind: "workspace_source_error";
  version: 1;
  request_id: string | null;
  text: string;
  data: {
    key: SourceKey;
    draft?: string | null;
  };
}
export interface WorkspaceResetEvent {
  kind: "workspace_reset";
  version: 1;
  request_id: string | null;
  text: string;
}
export interface WorkspaceSourceStoredEvent {
  kind: "workspace_source_stored";
  version: 1;
  request_id: string | null;
  text: string;
}
export interface DraftStoredEvent {
  kind: "draft_stored";
  version: 1;
  request_id: string | null;
  text: string;
  data: DraftRef;
}
export interface WebOpenedEvent {
  kind: "web_opened";
  version: 1;
  request_id: string | null;
  text: string;
  data: WebDocument;
}
export interface WebDocument {
  id: string;
  observation: WebObservation;
  html?: InlineHtml;
}
export interface WebObservation {
  url: string;
  title: string;
  load: WebLoad;
  can_back: boolean;
  can_forward: boolean;
  notice?: string;
}
export interface WebLoading {
  kind: "loading";
}
export interface WebReady {
  kind: "ready";
}
export interface WebFailed {
  kind: "failed";
  message: string;
}
export interface WebStateEvent {
  kind: "web_state";
  version: 1;
  request_id: string | null;
  text: string;
  data: WebDocument;
}
export interface WebClosedEvent {
  kind: "web_closed";
  version: 1;
  request_id: string | null;
  text: string;
  data: {
    id: string;
  };
}
export interface WebErrorEvent {
  kind: "web_error";
  version: 1;
  request_id: string | null;
  text: string;
}
export interface WebChooseEvent {
  kind: "web_choose";
  version: 1;
  request_id: string | null;
  text: string;
}
export interface WebFocusedEvent {
  kind: "web_focused";
  version: 1;
  request_id: string | null;
  text: string;
  data: {
    id: string;
  };
}
export interface IconThemesEvent {
  kind: "icon_themes" | "icon_themes_error";
  version: 1;
  request_id: string | null;
  text: string;
  data: IconThemeState;
}
export interface IconThemeState {
  installed: IconThemeInfo[];
  selected: string | null;
  theme: IconThemePackage | null;
}
export interface IconThemeInfo {
  id: string;
  name: string;
}
export interface IconThemePackage {
  version: 1;
  id: string;
  name: string;
  icons: IconGlyphMap;
  associations: IconThemeAssociations;
}
export interface IconGlyphMap {
  [k: string]: IconVariants | undefined;
}
export interface IconVariants {
  light: string;
  dark?: string;
}
export interface IconThemeAssociations {
  kinds?: IconAssociationMap;
  languages?: IconAssociationMap;
  filenames?: IconAssociationMap;
  extensions?: IconAssociationMap;
  apps?: IconAssociationMap;
}
export interface IconAssociationMap {
  [k: string]: string | undefined;
}
export interface DocumentOpenEvent {
  kind: "document_open";
  version: 1;
  request_id: string | null;
  text: string;
  data: DocumentHeader | LocatedDocumentHeader;
}
export interface LocatedDocumentHeader {
  header: DocumentHeader;
  location: ReaderLocation;
}
export interface ReaderLocation {
  record: number;
}
export interface McpPermittedEvent {
  kind: "mcp_permitted";
  version: 1;
  request_id: string | null;
  text: string;
  thread_id?: string;
  data: {
    locale: string;
    mode?: "standalone" | "session";
    session?: McpSourceSession | null;
    action?: "open" | "adopt";
    server?: string;
    generation?: number;
    tool_call?: string;
  };
}
export interface McpSourceSession {
  thread_id: string;
  incarnation: number;
  revision: number;
}
export interface McpSourcesEvent {
  kind: "mcp_sources";
  version: 1;
  request_id: string | null;
  text: string;
  thread_id?: string;
  data: {
    url: string;
  };
}
export interface McpErrorEvent {
  kind: "mcp_error";
  version: 1;
  request_id: string | null;
  text: string;
  thread_id?: string;
}
export interface McpAppOpenedEvent {
  kind: "mcp_app_opened";
  version: 1;
  request_id: string | null;
  text: string;
  thread_id: string;
  data: McpAppBinding;
}
export interface McpAppBinding {
  id: string;
  server: string;
  resource_uri: string;
  tool: string;
  tool_call: string;
  thread_id: string;
}
export interface McpAppViewEvent {
  kind: "mcp_app_view";
  version: 1;
  request_id: string | null;
  text: string;
  thread_id: string;
  data: {
    tool_call: string;
    url: string;
  };
}
export interface DocumentChooseEvent {
  kind: "document_choose";
  version: 1;
  request_id: string | null;
  text: string;
}
export interface FileDocumentEvent {
  kind: "document_file";
  version: 1;
  request_id: string | null;
  text: string;
  data: DocumentHeader;
}
export interface WorkspaceFilesListEvent {
  kind: "workspace_files_list";
  version: 1;
  request_id: string | null;
  text: string;
  thread_id: string;
  data: DirectoryListing;
}
export interface DirectoryListing {
  workspace: string;
  path: string;
  entries: WorkspaceEntry[];
  truncated: boolean;
}
export interface WorkspaceEntry {
  name: string;
  kind: "directory" | "file" | "symlink" | "other";
}
export interface WorkspaceFilesDocumentEvent {
  kind: "workspace_files_document";
  version: 1;
  request_id: string | null;
  text: string;
  thread_id: string;
  data: DocumentHeader;
}
export interface WorkspaceFilesErrorEvent {
  kind: "workspace_files_error";
  version: 1;
  request_id: string | null;
  text: string;
  thread_id: string;
}
export interface FileDocumentErrorEvent {
  kind: "document_error";
  version: 1;
  request_id: string | null;
  text: string;
  data: {
    source: string;
    reason: "conflict" | "unsupported" | "unavailable" | "read_write";
  };
}
export interface PullRequestLoadedEvent {
  kind: "pull_request_loaded";
  version: 1;
  request_id: string | null;
  text: string;
  data: PullRequestSnapshot;
}
export interface PullRequestSnapshot {
  reference: string;
  title: string;
  body: string;
  status: "open" | "draft" | "closed" | "merged";
  author: string;
  base: string;
  head: string;
  head_sha: string;
  base_sha?: string;
  additions: number;
  deletions: number;
  changed_files: number;
  opened_at?: string;
  mergeable_state?: string;
  files: PullRequestSectionPullRequestFile;
  commits: PullRequestSectionPullRequestCommit;
  checks: PullRequestSectionPullRequestCheck;
  reviews: PullRequestSectionPullRequestReview;
  discussions?: PullRequestSectionPullRequestDiscussion;
}
export interface PullRequestSectionPullRequestFile {
  items: PullRequestFile[];
  error: string | null;
}
export interface PullRequestFile {
  filename: string;
  previous_filename: string | null;
  status: string;
  additions: number;
  deletions: number;
  patch: string | null;
}
export interface PullRequestSectionPullRequestCommit {
  items: PullRequestCommit[];
  error: string | null;
}
export interface PullRequestCommit {
  sha: string;
  message: string;
  author: string;
}
export interface PullRequestSectionPullRequestCheck {
  items: PullRequestCheck[];
  error: string | null;
}
export interface PullRequestCheck {
  name: string;
  status: string;
  conclusion: string | null;
  url: string | null;
}
export interface PullRequestSectionPullRequestReview {
  items: PullRequestReview[];
  error: string | null;
}
export interface PullRequestReview {
  author: string;
  state: string;
  body: string;
}
export interface PullRequestSectionPullRequestDiscussion {
  items: PullRequestDiscussion[];
  error: string | null;
}
export interface PullRequestDiscussion {
  id: string;
  path: string;
  line: number | null;
  original_line: number | null;
  start_line: number | null;
  original_start_line: number | null;
  side: "left" | "right";
  start_side: "left" | "right" | null;
  outdated: boolean;
  resolved: boolean;
  can_reply: boolean;
  can_resolve: boolean;
  can_unresolve: boolean;
  comments: PullRequestDiscussionComment[];
}
export interface PullRequestDiscussionComment {
  id: string;
  author: string;
  body: string;
  url: string;
  created_at: string;
  updated_at: string;
  diff_hunk: string;
  commit_sha: string | null;
  original_commit_sha: string | null;
}
export interface PullRequestErrorEvent {
  kind: "pull_request_error";
  version: 1;
  request_id: string | null;
  text: string;
  thread_id?: string;
}
export interface PullRequestDiscoveredEvent {
  kind: "pull_request_discovered";
  version: 1;
  request_id: string | null;
  text: string;
  thread_id: string;
  data: {
    reference: string;
  };
}
export interface PullRequestListedEvent {
  kind: "pull_request_listed";
  version: 1;
  request_id: string | null;
  text: string;
  data: PullRequestListed;
}
export interface PullRequestListed {
  repository: string;
  state: "open" | "closed" | "all";
  items: PullRequestSummary[];
}
export interface PullRequestSummary {
  reference: string;
  title: string;
  status: "open" | "draft" | "closed" | "merged";
  author: string;
  additions: number;
  deletions: number;
  opened_at?: string;
  review?: "none" | "approved" | "changes_requested" | "review_required";
  blocked?: boolean;
}
export interface PullRequestDiscussionUpdatedEvent {
  kind: "pull_request_discussion_updated";
  version: 1;
  request_id: string | null;
  text: string;
  data: {
    reference: string;
    discussion: PullRequestDiscussion;
  };
}
export interface PullRequestDiscussionPublishedEvent {
  kind: "pull_request_discussion_published";
  version: 1;
  request_id: string | null;
  text: string;
  data: {
    reference: string;
  };
}
export interface WorkspaceChangesEvent {
  kind: "workspace_changes";
  version: 1;
  request_id: string | null;
  text: string;
  thread_id: string;
  data: {
    changes: WorkspaceChanges;
  };
}
export interface WorkspaceChanges {
  id: string;
  scope: "turn" | "worktree";
  files: ChangedFile[];
  total: number;
  added: number;
  deleted: number;
  created_at: number;
}
export interface ChangedFile {
  path: string;
  old_path: string | null;
  added: number;
  deleted: number;
  binary: boolean;
}
export interface WorkspaceChangesCatalogEvent {
  kind: "workspace_changes_catalog";
  version: 1;
  request_id: string | null;
  text: string;
  thread_id: string;
  data: {
    changes: WorkspaceChanges[];
  };
}
export interface WorkspaceChangeDiffEvent {
  kind: "workspace_change_diff";
  version: 1;
  request_id: string | null;
  text: string;
  thread_id: string;
  data: {
    id: string;
    index: number;
    comparison: FileComparison;
  };
}
export interface ComparisonText {
  kind: "text";
  patch: string;
}
export interface ComparisonBinary {
  kind: "binary";
}
export interface ComparisonOversized {
  kind: "oversized";
}
export interface WorkspaceChangesErrorEvent {
  kind: "workspace_changes_error";
  version: 1;
  request_id: string | null;
  text: string;
  thread_id?: string;
  data?: AcpPayload;
}
/**
 * ACP payload forwarded unchanged; its shape is owned by the ACP schema.
 */
export interface AcpPayload {
  [k: string]: unknown | undefined;
}
export interface ArtifactCatalogEvent {
  kind: "artifact_catalog";
  version: 1;
  request_id: string | null;
  text: string;
  thread_id: string;
  data: {
    artifacts: SessionArtifact[];
  };
}
export interface SessionArtifact {
  id: string;
  thread_id: ThreadId;
  title: string;
  /**
   * @minItems 1
   */
  versions: [SessionArtifactVersion, ...SessionArtifactVersion[]];
}
export interface SessionArtifactVersion {
  version: number;
  sha256: string;
  bytes: number;
  format: ContentFormat;
  media?: ArtifactMedia;
  filename?: string;
  source: ArtifactSource;
  source_message_id?: string;
  source_tool_call_id?: string;
  /**
   * @maxItems 16
   */
  related?:
    | []
    | [ArtifactRelation]
    | [ArtifactRelation, ArtifactRelation]
    | [ArtifactRelation, ArtifactRelation, ArtifactRelation]
    | [ArtifactRelation, ArtifactRelation, ArtifactRelation, ArtifactRelation]
    | [ArtifactRelation, ArtifactRelation, ArtifactRelation, ArtifactRelation, ArtifactRelation]
    | [ArtifactRelation, ArtifactRelation, ArtifactRelation, ArtifactRelation, ArtifactRelation, ArtifactRelation]
    | [
        ArtifactRelation,
        ArtifactRelation,
        ArtifactRelation,
        ArtifactRelation,
        ArtifactRelation,
        ArtifactRelation,
        ArtifactRelation
      ]
    | [
        ArtifactRelation,
        ArtifactRelation,
        ArtifactRelation,
        ArtifactRelation,
        ArtifactRelation,
        ArtifactRelation,
        ArtifactRelation,
        ArtifactRelation
      ]
    | [
        ArtifactRelation,
        ArtifactRelation,
        ArtifactRelation,
        ArtifactRelation,
        ArtifactRelation,
        ArtifactRelation,
        ArtifactRelation,
        ArtifactRelation,
        ArtifactRelation
      ]
    | [
        ArtifactRelation,
        ArtifactRelation,
        ArtifactRelation,
        ArtifactRelation,
        ArtifactRelation,
        ArtifactRelation,
        ArtifactRelation,
        ArtifactRelation,
        ArtifactRelation,
        ArtifactRelation
      ]
    | [
        ArtifactRelation,
        ArtifactRelation,
        ArtifactRelation,
        ArtifactRelation,
        ArtifactRelation,
        ArtifactRelation,
        ArtifactRelation,
        ArtifactRelation,
        ArtifactRelation,
        ArtifactRelation,
        ArtifactRelation
      ]
    | [
        ArtifactRelation,
        ArtifactRelation,
        ArtifactRelation,
        ArtifactRelation,
        ArtifactRelation,
        ArtifactRelation,
        ArtifactRelation,
        ArtifactRelation,
        ArtifactRelation,
        ArtifactRelation,
        ArtifactRelation,
        ArtifactRelation
      ]
    | [
        ArtifactRelation,
        ArtifactRelation,
        ArtifactRelation,
        ArtifactRelation,
        ArtifactRelation,
        ArtifactRelation,
        ArtifactRelation,
        ArtifactRelation,
        ArtifactRelation,
        ArtifactRelation,
        ArtifactRelation,
        ArtifactRelation,
        ArtifactRelation
      ]
    | [
        ArtifactRelation,
        ArtifactRelation,
        ArtifactRelation,
        ArtifactRelation,
        ArtifactRelation,
        ArtifactRelation,
        ArtifactRelation,
        ArtifactRelation,
        ArtifactRelation,
        ArtifactRelation,
        ArtifactRelation,
        ArtifactRelation,
        ArtifactRelation,
        ArtifactRelation
      ]
    | [
        ArtifactRelation,
        ArtifactRelation,
        ArtifactRelation,
        ArtifactRelation,
        ArtifactRelation,
        ArtifactRelation,
        ArtifactRelation,
        ArtifactRelation,
        ArtifactRelation,
        ArtifactRelation,
        ArtifactRelation,
        ArtifactRelation,
        ArtifactRelation,
        ArtifactRelation,
        ArtifactRelation
      ]
    | [
        ArtifactRelation,
        ArtifactRelation,
        ArtifactRelation,
        ArtifactRelation,
        ArtifactRelation,
        ArtifactRelation,
        ArtifactRelation,
        ArtifactRelation,
        ArtifactRelation,
        ArtifactRelation,
        ArtifactRelation,
        ArtifactRelation,
        ArtifactRelation,
        ArtifactRelation,
        ArtifactRelation,
        ArtifactRelation
      ];
  created_at: number;
}
export interface ArtifactDocumentMedia {
  kind: "document";
  format: ContentFormat;
}
export interface ArtifactSimpleMedia {
  kind: "csv" | "tsv" | "pdf" | "html" | "notebook";
}
export interface ArtifactImageMedia {
  kind: "image";
  mime_type: ArtifactImageType;
}
export interface ArtifactTextSource {
  kind: "text";
}
export interface ArtifactFileSource {
  kind: "file";
  path: string;
}
export interface ArtifactResearchSource {
  kind: "research";
  provenance: ResearchArtifactSource;
}
export interface ResearchArtifactSource {
  program_id: string;
  checkpoint_id: string;
  slot: string;
  export_digest: string;
}
export interface ArtifactRegisteredEvent {
  kind: "artifact_registered";
  version: 1;
  request_id: string | null;
  text: string;
  thread_id: string;
  data: {
    artifact: SessionArtifact;
    presentation?: ArtifactPresentation;
  };
}
export interface ArtifactPresentedEvent {
  kind: "artifact_presented";
  version: 1;
  request_id: string | null;
  text: string;
  thread_id: string;
  data: {
    target: ArtifactPreviewTarget;
    presentation: ArtifactPresentation;
  };
}
export interface ArtifactPreviewTarget {
  thread_id: ThreadId;
  artifact_id: string;
  version: number;
}
export interface ArtifactDocumentEvent {
  kind: "artifact_document";
  version: 1;
  request_id: string | null;
  text: string;
  thread_id: string;
  data: DocumentHeader;
}
export interface ArtifactContextEvent {
  kind: "artifact_context";
  version: 1;
  request_id: string | null;
  text: string;
  thread_id: string;
  data: ContextReference;
}
/**
 * Main/Native-only descriptor response. Shells consume it before forwarding public events.
 */
export interface ArtifactSnapshotResultEvent {
  kind: "artifact_snapshot_result";
  version: 1;
  request_id: string | null;
  text: string;
  thread_id?: string;
  data: ArtifactSnapshotResult;
}
export interface ArtifactSnapshotSuccess {
  ok: true;
  value: ArtifactSnapshot;
}
/**
 * Shell-private verified snapshot. The local path never enters the App or Wasm event stream.
 */
export interface ArtifactSnapshot {
  thread_id: ThreadId;
  artifact_id: string;
  version: number;
  filename: string;
  media: ArtifactMedia;
  sha256: string;
  bytes: number;
  path: string;
}
export interface ArtifactSnapshotFailure {
  ok: false;
  error: string;
}
export interface ArtifactErrorEvent {
  kind: "artifact_error";
  version: 1;
  request_id: string | null;
  text: string;
  thread_id?: string;
  data: {
    thread_id: string | null;
    artifact_id: string | null;
    reason: "invalid" | "integrity" | "unavailable" | "unsupported" | "outside_workspace" | "read_write";
  };
}
/**
 * Read-only Desktop result-file transport. It never starts an Agent turn.
 */
export interface ContentDocumentEvent {
  kind: "content_document";
  version: 1;
  request_id: string | null;
  text: string;
  thread_id: string;
  data: {
    tool_call_id: string;
    artifact_id: string;
    status: "ready" | "error";
  };
}
export interface LocalWorkerStateEvent {
  kind: "local_worker_state";
  version: 1;
  request_id: string | null;
  text: string;
  data: LocalWorkerState;
}
export interface LocalWorkerState {
  status: "stopped" | "starting" | "idle" | "running" | "offline" | "stopping" | "needs_attention" | "unavailable";
  enabled: boolean;
  configuration: LocalWorkerSummary | null;
  worker_id: string;
  name: string;
  url: string;
  message: string;
  run_id: string | null;
  attempt: number;
}
export interface LocalWorkerSummary {
  id: string;
  name: string;
  url: string;
  bindings: LocalWorkerBinding[];
}
export interface ContributorStateEvent {
  kind: "contributor_state";
  version: 1;
  request_id: string | null;
  text: string;
  data: RemoteSnapshotPayload;
}
/**
 * Main-process HTTP adapter snapshot; validated by protocol/remote.tsp.
 */
export interface RemoteSnapshotPayload {
  [k: string]: unknown | undefined;
}
export interface ContributorSessionEvent {
  kind: "contributor_session";
  version: 1;
  request_id: string | null;
  text: string;
  thread_id: string;
  data: ContributorSessionData;
}
export interface ContributorSessionData {
  task_id: string;
  workspace: string;
  agent_id?: string;
}
export interface ContributionResultEvent {
  version: 1;
  kind: "contribution_result";
  request_id: string | null;
  text: string;
  data: ContributionSnapshot;
}
export interface ContributionSnapshot {
  task_id: string;
  repository: string;
  workspace: string;
  branch: string;
  base: string;
  base_head: string;
  title: string;
  source_url: string;
  source_revision: string;
  pr_url: string | null;
  head: string;
  review_token: string;
  diff: string;
  changed_files: string[];
  status: string;
  gh_available: boolean;
  gh_authenticated: boolean;
}
export interface ContributionErrorEvent {
  version: 1;
  kind: "contribution_error";
  request_id: string | null;
  text: string;
  data: ContributionErrorData;
}
export interface ContributionErrorData {
  code: string;
  message: string;
  task_id: string;
}
/**
 * `text` is the active locale tag.
 */
export interface SettingsEvent {
  kind: "settings";
  version: 1;
  request_id: string | null;
  text: string;
}
export interface EngramSettingsEvent {
  kind: "engram_settings";
  version: 1;
  request_id: string | null;
  text: string;
  data: EngramSettingsData;
}
export interface EngramSettingsData {
  enabled: boolean;
  binary: EngramBinary;
  global: string;
  project: string;
  workspace: string;
}
export interface EngramSettingsErrorEvent {
  kind: "engram_settings_error";
  version: 1;
  request_id: string | null;
  text: string;
}
export interface WorkbenchSettingsEvent {
  kind: "workbench_settings";
  version: 1;
  request_id: string | null;
  text: string;
  data: WorkbenchPreferences;
}
/**
 * Main-process acknowledgements contain no persisted connection payload.
 */
export interface RemoteSettingsSavedEvent {
  kind: "remote_settings_saved";
  version: 1;
  request_id: string | null;
  text: string;
}
export interface RemoteSettingsErrorEvent {
  kind: "remote_settings_error";
  version: 1;
  request_id: string | null;
  text: string;
}
export interface ReadyEvent {
  kind: "ready";
  version: 1;
  request_id: string | null;
  text: string;
  message_key?: MessageKey;
}
/**
 * Emitted by Electron when the Host child cannot start or exits.
 */
export interface DisconnectedEvent {
  kind: "disconnected";
  version: 1;
  request_id: string | null;
  text: string;
  message_key?: MessageKey;
}
/**
 * Emitted by Electron from the Workbench menu.
 */
export interface NoticeEvent {
  kind: "notice";
  version: 1;
  request_id: string | null;
  text: string;
  message_key?: MessageKey;
}
export interface SessionHistoryStatusEvent {
  kind: "session_history_status";
  version: 1;
  request_id: string | null;
  text: string;
  data: SessionHistoryStatus;
}
export interface SessionHistoryStatus {
  read_failed: boolean;
  malformed_records: number;
  save_failure: "open" | "write" | null;
}
export interface EchoEvent {
  kind: "echo";
  version: 1;
  request_id: string | null;
  text: string;
}
export interface ErrorEvent {
  kind: "error";
  version: 1;
  request_id: string | null;
  text: string;
  message_key?: MessageKey;
}
/**
 * `text` is the current workspace path.
 */
export interface AgentsEvent {
  kind: "agents";
  version: 1;
  request_id: string | null;
  text: string;
  data: AgentSummary[];
}
export interface AgentSummary {
  id: string;
  name: string;
  available: boolean;
  command: string;
  model: string | null;
}
export interface ReplayEvent {
  kind: "replay";
  version: 1;
  request_id: string | null;
  text: string;
  data: ReplayData;
}
export interface ReplayData {
  events: ReplayThreadEvent[];
  active: string[];
  catalog?: DeferredThread[];
}
export interface TurnStartedEvent {
  kind: "turn_started";
  version: 1;
  request_id: string | null;
  text: string;
  thread_id: string;
}
export interface AppAgentSessionOpenEvent {
  kind: "app_agent_session_open";
  version: 1;
  request_id: string | null;
  text: string;
  data: AppAgentSessionOpenData;
}
export interface AppAgentSessionOpenData {
  scope: AppChatScope;
  sessionId: string;
}
export interface AppAgentAttemptEvent {
  kind: "app_agent_attempt";
  version: 1;
  request_id: string | null;
  text: string;
  thread_id: string;
  data: AppAgentAttemptData;
}
export interface AppAgentAttemptData {
  attempt: AgentRunAttempt;
  runTime?: string;
}
export interface AgentRunAttempt {
  requestId: string;
  text: string;
  attempt: number;
  updatedAt: string;
}
export interface AppAgentCancelEvent {
  kind: "app_agent_cancel";
  version: 1;
  request_id: string | null;
  text: string;
  thread_id: string;
  data: AppAgentCancelData;
}
export interface AppAgentCancelData {
  runTime?: string;
}
export interface SessionCreatedEvent {
  kind: "session_created";
  version: 1;
  request_id: string | null;
  text: string;
  thread_id: string;
  data: SessionCreatedData;
}
export interface SessionCreatedData {
  agent: string;
  workspace: string;
  scope?: AppChatScope;
  appBinding?: AppSessionBinding;
  appPlugin?: AppPluginAssembly;
  agentPlugins?: AgentPluginRevision[];
  skillSelections?: SkillMarketSelection[];
  projectAgent?: ProjectSessionBinding;
  projectPrompt?: string;
}
export interface AppSessionBinding {
  app: AppName;
  requestId: string;
  agentId: string;
  prompt: string;
  run?: AgentRunBinding;
}
export interface AgentRunBinding {
  scope: AgentScope;
  requestId: string;
  harnessId: string;
  panel: string;
  runtimeDigest: string;
  appRevision?: string;
  createdAt: string;
  context?: AppDocumentSchema;
}
export interface AppPluginAssembly {
  app: AppName;
  revision: string;
  instructions: string;
  tools: AppWriteRoute[];
  maxCalls: number;
  hostBudgeted?: boolean;
}
export interface AppWriteRoute {
  name: AppName;
  description: string;
  path: string;
  schema: AppDocumentSchema;
}
export interface AgentPluginRevision {
  name: AppName;
  version: string;
  revision: string;
}
export interface SkillMarketSelection {
  id: string;
  revision: string;
}
export interface ProjectSessionBinding {
  project_id: string;
  parent_thread: ThreadId | null;
  label: string;
}
export interface UserMessageEvent {
  kind: "user_message";
  version: 1;
  request_id: string | null;
  text: string;
  thread_id: string;
  data?: UserMessageContext;
}
export interface UserMessageContext {
  contexts: ContextReference[];
}
export interface AcpPromptReceiptEvent {
  kind: "acp_prompt_receipt";
  version: 1;
  request_id: string | null;
  text: string;
  thread_id: string;
  data: AcpPromptReceipt;
}
/**
 * Ordered fingerprints of the final ACP session/prompt content blocks.
 */
export interface AcpPromptReceipt {
  promptId: string;
  acpSessionId: string;
  stage: "prepared";
  blocks: AcpPromptBlockReceipt[];
  suppressedSources: "app_use"[];
}
export interface AcpPromptBlockReceipt {
  source: "user" | "user_selected" | "app_use" | "app_plugin" | "project_instructions" | "project_context" | "memory";
  kind: "text" | "image" | "resource";
  sha256: string;
  bytes: number;
}
/**
 * `data` is the ACP SessionUpdate.
 */
export interface SessionUpdateEvent {
  kind: "session_update";
  version: 1;
  request_id: string | null;
  text: string;
  thread_id: string;
  data: AcpPayload;
}
export interface SessionUsageEvent {
  kind: "session_usage";
  version: 1;
  request_id: string | null;
  text: string;
  thread_id: string;
  data: SessionUsage;
}
export interface SessionUsage {
  context_used?: number;
  context_capacity?: number;
  input_tokens?: number;
  output_tokens?: number;
  cost?: UsageCost;
}
/**
 * Provider measurements: context occupancy and cumulative session cost.
 */
export interface UsageCost {
  amount: number;
  currency: string;
}
/**
 * `data` is the ACP NewSessionResponse, with configOptions refreshed after model selection.
 */
export interface SessionReadyEvent {
  kind: "session_ready";
  version: 1;
  request_id: string | null;
  text: string;
  thread_id: string;
  data: AcpPayload;
}
/**
 * `data` is the ACP SetSessionConfigOptionResponse.
 */
export interface ModelChangedEvent {
  kind: "model_changed";
  version: 1;
  request_id: string | null;
  text: string;
  thread_id: string;
  data: AcpPayload;
}
export interface ConfigurationChangedEvent {
  kind: "configuration_changed";
  version: 1;
  request_id: string | null;
  text: string;
  thread_id: string;
  data: SessionSettings;
}
export interface SessionSettings {
  options: SessionSetting[];
}
export interface SessionSetting {
  id: string;
  name: string;
  category: string;
  current: string;
  choices: SettingChoice[];
  confirm_team_disable?: boolean;
}
export interface SettingChoice {
  value: string;
  label: string;
  description: string;
}
/**
 * `text` is the stop reason; `data` is the ACP PromptResponse.
 */
export interface TurnFinishedEvent {
  kind: "turn_finished";
  version: 1;
  request_id: string | null;
  text: string;
  thread_id: string;
  data: AcpPayload;
}
export interface SessionErrorEvent {
  kind: "session_error";
  version: 1;
  request_id: string | null;
  text: string;
  thread_id: string;
}
export interface SessionClosedEvent {
  kind: "session_closed";
  version: 1;
  request_id: string | null;
  text: string;
  thread_id: string;
}
export interface SessionDeletedEvent {
  kind: "session_deleted";
  version: 1;
  request_id: string | null;
  text: string;
  thread_id: string;
}
export interface PermissionEvent {
  kind: "permission";
  version: 1;
  request_id: string | null;
  text: string;
  thread_id: string;
  data: PermissionData;
}
/**
 * The ACP RequestPermissionRequest plus the Host-issued `permission_id`.
 */
export interface PermissionData {
  permission_id: string;
  [k: string]: unknown | undefined;
}
export interface PermissionResolvedEvent {
  kind: "permission_resolved";
  version: 1;
  request_id: string | null;
  text: string;
  thread_id: string;
  data: PermissionResolvedData;
}
export interface PermissionResolvedData {
  permission_id: string;
  pending: number;
}
export interface UserQuestionsEvent {
  kind: "user_questions";
  version: 1;
  request_id: string | null;
  text: string;
  thread_id: string;
  data: UserQuestionsData;
}
export interface UserQuestionsData {
  request_id: string;
  sessionId: string;
  toolCallId: string;
  /**
   * @minItems 1
   * @maxItems 4
   */
  questions:
    | [UserQuestion]
    | [UserQuestion, UserQuestion]
    | [UserQuestion, UserQuestion, UserQuestion]
    | [UserQuestion, UserQuestion, UserQuestion, UserQuestion];
}
export interface UserQuestion {
  question: string;
  header: string;
  /**
   * @minItems 2
   * @maxItems 4
   */
  options:
    | [QuestionOption, QuestionOption]
    | [QuestionOption, QuestionOption, QuestionOption]
    | [QuestionOption, QuestionOption, QuestionOption, QuestionOption];
  multiSelect?: boolean;
}
export interface QuestionOption {
  label: string;
  description: string;
  preview?: string;
}
export interface QuestionsResolvedEvent {
  kind: "user_questions_resolved";
  version: 1;
  request_id: string | null;
  text: string;
  thread_id: string;
  data: QuestionsResolvedData;
}
export interface QuestionsResolvedData {
  request_id: string;
  toolCallId: string;
}
export interface QuestionsErrorEvent {
  kind: "user_questions_error";
  version: 1;
  request_id: string | null;
  text: string;
  thread_id: string;
  data: QuestionsErrorData;
}
export interface QuestionsErrorData {
  request_id: string;
  error: string;
}
export interface SessionAuthRequiredEvent {
  kind: "session_auth_required";
  version: 1;
  request_id: string | null;
  text: string;
  thread_id: string;
  data: AuthRequiredData;
}
export interface AuthRequiredData {
  authMethods: AcpPayload[];
}
export interface SessionAuthErrorEvent {
  kind: "session_auth_error";
  version: 1;
  request_id: string | null;
  text: string;
  thread_id: string;
  data?: AuthErrorData;
}
export interface AuthErrorData {
  methodId: string;
}
export interface SessionAuthenticatedEvent {
  kind: "session_authenticated";
  version: 1;
  request_id: string | null;
  text: string;
  thread_id: string;
  data: SessionAuthenticatedData;
}
export interface SessionAuthenticatedData {
  sessionId: string;
}
export interface DeferredThread {
  thread_id: ThreadId;
  has_messages: boolean;
  prompt_title?: string;
  reported_title?: string;
}
export interface ThreadHistoryEvent {
  kind: "thread_history";
  version: 1;
  request_id: string | null;
  text: string;
  thread_id: string;
  data: ThreadHistoryData;
}
export interface ThreadHistoryData {
  events: ReplayThreadEvent[];
  active: boolean;
  reconnectable?: boolean;
}
export interface ThreadHistoryErrorEvent {
  kind: "thread_history_error";
  version: 1;
  request_id: string | null;
  text: string;
  thread_id: string;
}
export interface WorkspaceEvent {
  kind: "workspace";
  version: 1;
  request_id: string | null;
  text: string;
  data?: WorkspaceIdentity;
}
export interface WorkspaceIdentity {
  repository: RepositoryIdentity | null;
}
/**
 * `text` is the selected workspace path.
 */
export interface RepositoryIdentity {
  host: string;
  owner: string;
  name: string;
}
export interface LocalRoadmapEvent {
  kind: "local_roadmap";
  version: 1;
  request_id: string | null;
  text: string;
  data: LocalRoadmap;
}
export interface LocalRoadmap {
  workspace: string;
  path: string;
  items: RoadmapItem[];
  error: "not_found" | "read" | "invalid" | null;
}
export interface RoadmapItem {
  line: number;
  parent_line: number | null;
  title: string;
  text: string;
  checked: boolean;
  headings: string[];
}
export interface ContextFilesEvent {
  kind: "context_files";
  version: 1;
  request_id: string | null;
  text: string;
  data: ContextFile[];
}
export interface ContextFile {
  path: string;
  name: string;
  text: string;
}
export interface ComposerCatalogEvent {
  kind: "composer_catalog";
  version: 1;
  request_id: string | null;
  text: string;
  thread_id: string;
  data: ComposerCapability[];
}
export interface ComposerCapability {
  selection: CapabilitySelection;
  target?: string;
  needs?: "tab_grant" | "computer_enabled" | "panel_visible";
}
export interface ContextCandidatesEvent {
  kind: "context_candidates";
  version: 1;
  request_id: string | null;
  text: string;
  data: ContextCandidate[];
}
export interface ContextCandidate {
  kind: ContextKind;
  label: string;
  source: string;
  detail: string;
}
export interface ContextResolvedEvent {
  kind: "context_resolved";
  version: 1;
  request_id: string | null;
  text: string;
  data: ContextReference;
}
export interface ContextErrorEvent {
  kind: "context_error";
  version: 1;
  request_id: string | null;
  text: string;
}
export interface RemoteStateEvent {
  kind: "remote_state";
  version: 1;
  request_id: string | null;
  text: string;
  data: RemoteSnapshotPayload;
}
/**
 * Open remote tasks from the native Workbench menu or keyboard.
 */
export interface RemoteOpenEvent {
  kind: "remote_open";
  version: 1;
  request_id: string | null;
  text: string;
}
export interface AutomationOpenEvent {
  kind: "automation_open";
  version: 1;
  request_id: string | null;
  text: string;
}
export interface AutomationResultEvent {
  kind: "automation_result";
  version: 1;
  request_id: string | null;
  text: string;
  data: AutomationResult;
}
export interface AutomationResult {
  state: AutomationState;
  capacity: AutomationCapacityStatus;
  capabilities: AutomationCapabilities;
  receipt?: AutomationReceipt;
  attention: AutomationAttention;
  fault: string | null;
  evidence: AutomationEvidence;
}
export interface AutomationState {
  owner: string;
  limits: AutomationLimits;
  bindings: AutomationSourceBinding[];
  definitions: AutomationDefinition[];
  controls: AutomationControls;
  revoked_bindings: string[];
  snapshots: AutomationCandidateRef[];
  latest: AutomationCandidateRef[];
  events: AutomationAcceptedEvent[];
  decisions: AutomationDecision[];
  requests: AutomationRunRequest[];
  dispatch_count: AutomationCounter;
  calendar_slots?: AutomationCalendarSlots;
}
export interface AutomationLimits {
  max_events: number;
  max_requests: number;
  max_snapshots: number;
  max_definitions: number;
  max_fanout: number;
  max_event_bytes: number;
  max_active: number;
  max_dispatches: AutomationCounter;
}
export interface AutomationControls {
  [k: string]: AutomationControl | undefined;
}
export interface AutomationControl {
  paused: boolean;
  revoked: boolean;
}
export interface AutomationCandidateRef {
  binding_id: string;
  subject: string;
  revision: string;
  digest: string;
  content_ref: string;
}
export interface AutomationAcceptedEvent {
  id: string;
  input: AutomationEventInput;
  position: AutomationCounter;
  accepted_at: AutomationCounter;
}
export interface AutomationEventInput {
  binding_id: string;
  producer_id: string;
  event_kind: string;
  subject: string;
  exact: AutomationExactRef | null;
  digest: string;
}
export interface AutomationDecision {
  acceptance_id: string;
  definition_id: string;
  revision: AutomationCounter;
  request_id: string;
}
export interface AutomationRunRequest {
  id: string;
  definition: AutomationDefinition;
  intent: AutomationIntent;
  subject: string;
  exact: AutomationExactRef | null;
  created_at: AutomationCounter;
  through_position: AutomationCounter;
  snapshot: AutomationCandidateRef | null;
  execution_id: string | null;
  reprocess_of: string | null;
  operator_reconciliation: AutomationOperatorReconciliation | null;
  status: AutomationRequestStatus;
  continued_revision: boolean;
  cancel_requested: boolean;
}
export interface AutomationEventIntent {
  kind: "event";
}
export interface AutomationManualIntent {
  kind: "manual";
  id: string;
}
export interface AutomationTimeIntent {
  kind: "time";
  slot: AutomationCounter;
}
export interface AutomationOperatorReconciliation {
  execution_id: string;
  disposition: AutomationReconciliationDisposition;
  evidence: string;
  recorded_at: AutomationCounter;
  previous_status: AutomationRequestStatus;
  authority: "local_operator";
}
export interface AutomationSimpleRequestStatus {
  kind:
    | "pending"
    | "input_unavailable"
    | "definition_changed"
    | "reserved"
    | "running"
    | "cancel_requested"
    | "reconcile"
    | "completed"
    | "failed"
    | "cancelled"
    | "expired"
    | "reconciled"
    | "not_started";
}
export interface AutomationCoveredRequestStatus {
  kind: "covered";
  request_id: string;
}
export interface AutomationCalendarSlots {
  [k: string]: AutomationCounter | undefined;
}
export interface AutomationCapacityStatus {
  requests: AutomationCapacityCount;
  events: AutomationCapacityCount;
  snapshots: AutomationCapacityCount;
  definitions: AutomationCapacityCount;
  dispatches: AutomationCapacityCount;
  exhausted: AutomationCapacityKind[];
}
export interface AutomationCapacityCount {
  used: AutomationCounter;
  limit: AutomationCounter;
}
export interface AutomationCapabilities {
  owner: string;
  workspace: string;
  agents: AutomationAgentSummary[];
  supportedTargets: "local_host"[];
  supportedMethods: ("agent" | "research_watch" | "project_materials")[];
  sourceBindingId: string;
  sourceKind: "local_published_registry";
  maxInputBytes: number;
  available: boolean;
  unsupported: string[];
}
export interface AutomationAgentSummary {
  id: string;
  name: string;
  available: boolean;
}
export interface AutomationUpdatedReceipt {
  kind: "updated";
}
export interface AutomationAcceptanceReceipt {
  kind: "acceptance";
  id: string;
  duplicate: boolean;
  matched: number;
}
export interface AutomationRequestReceipt {
  kind: "request";
  id: string;
  duplicate: boolean;
}
export interface AutomationAttention {
  [k: string]: string | undefined;
}
export interface AutomationEvidence {
  admissions: AutomationAdmissionEntry[];
  observations: AutomationObservationEntry[];
}
export interface AutomationAdmissionEntry {
  execution_id: string;
  record: AutomationAdmission;
}
export interface AutomationAdmission {
  admittedAt: AutomationCounter;
  authority: AutomationAuthority;
  candidate: AutomationCandidateRef;
}
export interface AutomationAuthority {
  agentId: string;
  workspace: string;
  configurationDigest: string;
  model: string | null;
  permissionPolicy: string;
  appUse: boolean;
}
export interface AutomationObservationEntry {
  execution_id: string;
  record: AutomationObservation | AutomationAdmissionFailure;
}
export interface AutomationObservation {
  kind: string;
  observedAt: AutomationCounter;
  materialAnalysis?: AutomationMaterialAnalysisResult;
}
export interface AutomationMaterialAnalysisResult {
  assertionIds?: string[];
  rejected?: string[];
  error?: string;
}
export interface AutomationAdmissionFailure {
  admissionFailure: string;
}
export interface AutomationErrorEvent {
  kind: "automation_error";
  version: 1;
  request_id: string | null;
  text: string;
}
export interface AppsResultEvent {
  kind: "apps_result";
  version: 1;
  request_id: string | null;
  text: string;
  data: AppResult;
}
export interface AppSuccess {
  ok: true;
  value:
    | NotebookProjectsReply
    | CanvasReply
    | SkillMarketCatalog
    | SkillMarketInstalled
    | SkillMarketUpdate
    | SkillMarketCancelled
    | SkillHubPage
    | SkillHubHistory
    | LocalEnvironmentRecord[]
    | EnvironmentProposal
    | EnvironmentInspectionReport
    | AgentPreparedContext
    | AgentTerminalList
    | AppSdkContext
    | AgentRun
    | AgentRunTranscript
    | AgentRunLookupReply
    | AgentRunOpenReply
    | AgentCatalogReply
    | AutomationApiReply
    | AppRecord[]
    | AgentPluginSummary[]
    | AgentPluginSummary
    | AppAccess
    | ProjectResourceCatalog
    | AppAgentInfo
    | AppAgentStarted
    | AppAgentTranscript
    | AppAgentCancelled
    | AppGrant
    | ResearchAssetReply
    | ResearchBundleReply;
}
export interface NotebookProjectsReply {
  state?: string;
  summary?: string;
  projects?: NotebookProjectSummary[];
  entries?: NotebookSavedEntry[];
}
export interface NotebookProjectSummary {
  id: string;
  title: string;
  entries: NotebookProjectEntryRef[];
}
export interface NotebookProjectEntryRef {
  id: string;
  revision: string;
}
export interface NotebookSavedEntry {
  id: string;
  title: string;
  revision: string;
}
export interface CanvasReply {
  history?: CanvasHistoryItem[];
  state?: string;
  instance?: string;
  source?: CanvasSource;
  projection?: CanvasProjection;
  ticket?: string;
  summary?: string;
  message?: string;
  receipt?: AppDocumentSchema;
}
export interface CanvasHistoryItem {
  operationId: string;
  action: AppName;
  state: string;
}
export interface CanvasProjection {
  title: string;
  fields: CanvasField[];
  columns: string[];
  rows: string[][];
  notice: string;
  actions: CanvasAction[];
}
export interface CanvasField {
  label: string;
  value: string;
}
export interface CanvasAction {
  name: AppName;
  label: string;
  params: AppDocumentSchema;
  inputs?: CanvasActionInput[];
}
export interface CanvasActionInput {
  name: string;
  label: string;
  maxLength: number;
}
export interface SkillMarketCatalog {
  schema_version: number;
  generated_at: string;
  issue_url: string;
  source_document: unknown;
  collection_status?: "collecting" | "complete";
  categories?: SkillMarketCategories;
  sources: AppDocumentSchema[];
  skills: AppDocumentSchema[];
  resources: AppDocumentSchema[];
  exclusions: AppDocumentSchema[];
  stats: AppDocumentSchema;
}
export interface SkillMarketCategories {
  [k: string]: string | undefined;
}
export interface SkillMarketInstalled {
  items: InstalledMarketSkill[];
  supportedAgent: "pero";
}
export interface InstalledMarketSkill {
  id: string;
  revision: string;
  enabled: boolean;
  selected: boolean;
  invocation: string;
  previousRevision?: string;
  versions: string[];
  releaseNames?: SkillMarketReleaseNames;
  entry?: AppDocumentSchema;
}
export interface SkillMarketReleaseNames {
  [k: string]: string | undefined;
}
export interface SkillMarketUpdate {
  id: string;
  currentRevision: SkillRevision;
  latestRevision: SkillRevision;
  latestSha256: SkillDigest;
  updateAvailable: boolean;
}
export interface SkillMarketCancelled {
  cancelled: true;
}
export interface SkillHubPage {
  items: SkillHubEntry[];
  total: number;
}
export interface SkillHubEntry {
  publisher: string;
  slug: string;
  name: string;
  description: string;
  descriptionZh: string;
  version: string;
  downloads: number;
}
export interface SkillHubHistory {
  versions: SkillHubRelease[];
}
export interface SkillHubRelease {
  versionId: number;
  version: string;
  changelog?: string;
  createdAt: number;
}
export interface PreparationFailure {
  stage: "bootstrap" | "resolve" | "install" | "observe" | "cancelled" | "interrupted";
  detail: string;
}
export interface EnvironmentProposal {
  source: string;
  declarations: EnvironmentDeclaration[];
  python_requests: string[];
  dependencies: string[];
  locked_packages: number;
  warnings: string[];
  status: "review_required";
  digest: string;
}
export interface EnvironmentDeclaration {
  name: string;
  sha256: string;
}
export interface AgentPreparedContext {
  context: AppDocumentSchema;
}
export interface AgentTerminalList {
  terminals: AgentTerminal[];
}
export interface AgentTerminal {
  sessionId: string;
  name?: string;
  type: string;
  status: AgentTerminalStatus;
}
export interface AgentTerminalStatus {
  kind: string;
  exitCode?: number;
  signal?: string;
}
export interface AppSdkContext {
  name: AppName;
  version: string;
  permissions: AppSdkPermissions;
  appViews?: InstalledAppViews[];
}
export interface AppSdkPermissions {
  api: string[];
  events: string[];
  host: string[];
}
export interface InstalledAppViews {
  canvases?: DeclaredCanvasView[];
  app: AppName;
  title: string;
  version: string;
  revision: string;
  enabled: boolean;
  panels: DeclaredAppPanel[];
  actions: DeclaredAppAction[];
}
export interface DeclaredCanvasView {
  id: AppName;
  title: string;
  inputs: AppDocumentSchema;
}
export interface DeclaredAppPanel {
  id: AppName;
  title: string;
}
export interface DeclaredAppAction {
  name: AppName;
  description: string;
}
export interface AgentRun {
  id: string;
  sessionId: string;
  scope: AgentScope;
  status: "running" | "needs_input" | "cancelling" | "completed" | "failed" | "cancelled" | "interrupted";
  attempt: number;
  requestId: string;
  updatedAt: string;
  error?: string;
  stopReason?: string;
}
export interface AgentRunTranscript {
  run: AgentRun;
  events: AgentRunEvent[];
  cursor: string;
}
export interface AgentRunEvent {
  seq: string;
  type: string;
  data: unknown;
}
export interface AgentRunLookupReply {
  requestId: string;
  run: AgentRun | null;
}
export interface AgentRunOpenReply {
  sessionId: string;
}
export interface AgentCatalogReply {
  items: (AgentWorkspace | AgentHarness)[];
}
export interface AgentWorkspace {
  workspaceId: string;
  title: string;
  path: string;
}
export interface AgentHarness {
  id: string;
  name: string;
  available: boolean;
}
export interface AutomationApiReply {
  status: number;
  body: unknown;
}
export interface AppRecord {
  name: AppName;
  version: string;
  revision: string;
  displayName: string;
  description: string;
  enabled: boolean;
  tenure: "optional" | "required";
  panels: AppPanel[];
  writes?: AppWriteRoute[];
}
export interface AppPanel {
  id: AppName;
  title: string;
  entry: string;
}
export interface AgentPluginSummary {
  name: AppName;
  version: string;
  revision: string;
  enabled: boolean;
  [k: string]:
    | {
        [k: string]: unknown | undefined;
      }
    | AppName
    | boolean
    | undefined;
}
export interface AppAccess {
  root: string;
  entry: string;
  frameOrigins?: string[];
  backend?: BackendAccess;
}
/**
 * Host-to-main-process descriptor. Never forwarded to App or Workbench renderers.
 */
export interface BackendAccess {
  url: string;
  token: string;
}
export interface ProjectResourceCatalog {
  app: string;
  resources: ProjectResourceSummary[];
  error?: string | null;
}
export interface ProjectResourceSummary {
  reference: ProjectResourceRef;
  title: string;
  summary: string;
  status: string;
  verification?: string | null;
  location: string;
}
export interface AppAgentInfo {
  available: boolean;
  workspace: string;
  agents: AppAgentSummary[];
}
export interface AppAgentSummary {
  id: string;
  name: string;
  available: boolean;
}
export interface AppAgentStarted {
  sessionId: string;
}
export interface AppAgentTranscript {
  events: AppAgentEvent[];
  cursor: number;
  status: AppAgentStatus;
  text: string;
}
export interface AppAgentEvent {
  kind: AppAgentStatus;
  text: string;
}
export interface AppAgentCancelled {
  cancelled: true;
}
export interface AppGrant {
  permitted: true;
}
/**
 * Data owns the domain source/job/catalog documents. The handoff has no private paths or tokens.
 */
export interface ResearchAssetReply {
  source: AppDocumentSchema | null;
  download: AppDocumentSchema | null;
  asset: AppDocumentSchema | null;
  receipt: AppDocumentSchema;
}
export interface ResearchBundleReply {
  bundleId: ResearchId;
  assets: ResearchAssetReply[];
}
export interface AppFailure {
  ok: false;
  error: string;
}
/**
 * Private acknowledgements intercepted by Desktop main.
 */
export interface AppsPreparationEvent {
  kind: "apps_preparation";
  version: 1;
  request_id: string | null;
  text: string;
  data: AppPreparation;
}
/**
 * Dependency preparation is separate from backend startup.
 */
export interface AppPreparation {
  name: AppName;
  phase: "required" | "checking" | "creating" | "installing" | "ready" | "failed";
  message: string;
}
export interface AppsCatalogEvent {
  kind: "apps_catalog";
  version: 1;
  request_id: string | null;
  text: string;
  data: AppRecord[];
}
export interface ProjectResourcesEvent {
  kind: "project_resources";
  version: 1;
  request_id: string | null;
  text: string;
  data: ProjectResourceCatalog;
}
export interface ProjectMaterialsSavedEvent {
  kind: "project_materials_saved";
  version: 1;
  request_id: string | null;
  text: string;
}
export interface AppsErrorEvent {
  kind: "apps_error";
  version: 1;
  request_id: string | null;
  text: string;
}
export interface AppsOpenedEvent {
  kind: "apps_opened";
  version: 1;
  request_id: string | null;
  text: string;
  data: AppOpenedData;
}
export interface AppOpenedData {
  name: string;
  panel: string;
  url: string;
}
export interface SessionConnectingEvent {
  kind: "session_connecting";
  version: 1;
  request_id: string | null;
  text: string;
  thread_id: string;
}
/**
 * `data` is the ACP InitializeResponse.
 */
export interface AgentInfoEvent {
  kind: "agent_info";
  version: 1;
  request_id: string | null;
  text: string;
  thread_id: string;
  data: AcpPayload;
}
export interface PromptQueuedEvent {
  kind: "prompt_queued";
  version: 1;
  request_id: string | null;
  text: string;
  thread_id: string;
  data: PromptQueuedData;
}
export interface PromptQueuedData {
  position: number;
}
export interface CommandRejectedEvent {
  kind: "command_rejected";
  version: 1;
  request_id: string | null;
  text: string;
  thread_id: string;
  data?: CommandRejectedData;
}
export interface CommandRejectedData {
  count: number;
}
export interface InsightsEvent {
  kind: "insights";
  version: 1;
  request_id: string | null;
  text: string;
  thread_id: string;
  data: InsightsSummary;
}
/**
 * Derived session analysis. Not written into the session journal.
 */
export interface InsightsSummary {
  turns: number;
  completed: number;
  failed: number;
  stopped: number;
  unfinished: number;
  unknown_turns: number;
  tool_calls: number;
  tool_errors: number;
  user_messages: number;
  request: string;
  response: string;
  model: string;
  git_branch: string;
  repository: string;
  resumed: boolean;
}
export interface WebOpenCommand {
  action: "web_open";
  url: string;
}
export interface WebHtmlCommand {
  action: "web_html";
  source: InlineHtml;
}
export interface WebRestoreCommand {
  action: "web_restore";
  id: string;
  url: string;
  html?: InlineHtml | null;
}
export interface WebNavigateCommand {
  action: "web_navigate";
  id: string;
  url: string;
}
export interface WebControlCommand {
  action: "web_back" | "web_forward" | "web_reload" | "web_close";
  id: string;
}
export interface WebSurfaceCommand {
  action: "web_surface";
  id: string | null;
  bounds?: SurfaceBounds;
}
export interface SurfaceBounds {
  x: number;
  y: number;
  width: number;
  height: number;
}
export interface WebSurfacesCommand {
  action: "web_surfaces";
  surfaces: WebSurfaceSlot[];
}
export interface WebSurfaceSlot {
  id: string;
  bounds: SurfaceBounds;
  focused: boolean;
}
