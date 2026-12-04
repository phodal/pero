// Operator and Worker HTTP protocol. Credentials never enter renderer snapshots.
import "@typespec/json-schema";
using JsonSchema;
@jsonSchema
namespace Pero.Remote;

model Closed { ...Record<never>; }
@minLength(1) @maxLength(128) scalar Id extends string;
union RunStatus { "queued", "running", "cancel_requested", "succeeded", "failed", "cancelled", "reconcile" }
union TaskStatus { "draft", RunStatus }
union Outcome { "succeeded", "failed", "cancelled", "reconcile" }
union ArtifactPhase { "reserved", "collecting", "committed" }
union ArtifactOutcome { "complete", "partial" }

model Source {
  kind: "github" | "roadmap";
  repository: string;
  issue_number?: safeint;
  url: string;
  revision: string;
  state: "open" | "closed" | "missing";
  updated_at?: string;
  issue_id?: string;
  repository_id: string;
  path?: string;
  item_id?: string;
  parent_item_id?: string;
  line?: safeint;
  depth?: safeint;
  headings?: string[];
  tags?: string[];
  commit_sha?: string;
  blob_sha?: string;
  missing_at_commit?: string;
  ...Closed;
}
model Claimant { id: Id; name: string; ...Closed }
model Identity { id: Id; name: string; role: "operator" | "client"; projects: string[]; ...Closed }
model GitHubRepositoryStatus {
  project_id: string; owner: string; repo: string; auto_dispatch: boolean; required_label: string;
  last_synced_at?: string; partial: boolean; error?: string;
  roadmap_path?: string;
  ...Closed;
}
model GitHubStatus {
  configured: boolean; repositories: GitHubRepositoryStatus[]; errors: string[]; running: boolean;
  ...Closed;
}
model GitHubSyncResult { imported: safeint; updated: safeint; dispatched: safeint; missing?: safeint; partial: boolean; errors: string[]; ...Closed }
model ClientCredential { client: Identity; token: string; ...Closed }

union AcceleratorBackend { "cuda", "metal", "rocm" }
model AcceleratorNeed {
  backend: AcceleratorBackend;
  @minValue(1) memory_mib: uint32;
  ...Closed;
}
model AcceleratorObservation {
  availability: "unknown" | "absent" | "present";
  backend: AcceleratorBackend | "none" | "unknown";
  memory_mib?: uint32 | null;
  `model`?: string | null;
  driver?: string | null;
  ...Closed;
}
@pattern("^[a-f0-9]{64}$") scalar DatasetSHA256 extends string;
model DataResidence { project: Id; version: Id; sha256?: DatasetSHA256; ...Closed }
model RunSharing { data?: DataResidence; ...Closed }
model DatasetPlacement { version: Id; worker_id: Id; workspace_key: Id; sha256?: DatasetSHA256; ...Closed }
model ProjectComputePolicy {
  @minValue(0) quota: int32;
  @maxItems(256) datasets?: DatasetPlacement[];
  ...Closed;
}
model ComputeAdmission {
  project_id: Id;
  @minValue(1) quota: int32;
  @minValue(0) active_before: safeint;
  worker_id: Id;
  dataset_version?: Id;
  ...Closed;
}

model TaskSpec {
  @minLength(1) @maxLength(240) title: string;
  @minLength(1) @maxLength(64000) prompt: string;
  @minLength(1) @maxLength(16000) acceptance: string;
  project_id: Id;
  workspace_key: Id;
  agent_id: Id;
  source?: Source;
  parent_task_id?: string;
  tags?: string[];
  accelerator?: AcceleratorNeed;
  sharing?: RunSharing;
  ...Closed;
}
// Selected by the trusted control plane, never accepted in TaskSpec.
model RemoteExecution { session_id: Id; working_directory: "/workspace/repo"; ...Closed }
model RunDesktopHandoff {
  request_id: Id;
  @minLength(1) @maxLength(300) reason: string;
  state: "requested" | "returned";
  ...Closed;
}
model Run {
  conversation?: boolean;
  id: Id;
  task_id: Id;
  generation: safeint;
  worker_id?: string;
  instance_id?: string;
  status: RunStatus;
  lease_expires_at?: string | null;
  spec: TaskSpec;
  compute_admission?: ComputeAdmission;
  remote_execution?: RemoteExecution;
  desktop_profile?: "blender";
  desktop_handoff?: RunDesktopHandoff;
  summary?: string;
  created_at?: string;
  updated_at?: string;
  ...Closed;
}
model Task {
  ...TaskSpec;
  id: Id;
  state: TaskStatus;
  current_run_id?: string;
  current_desktop_profile?: "blender";
  run?: Run | null;
  claimed_by?: Claimant;
  latest_source?: Source;
  created_at?: string;
  updated_at?: string;
  ...Closed;
}
model WorkerPresence {
  state: "unknown" | "online" | "offline";
  last_seen_at: string | null;
  observed_at: string;
  ...Closed;
}
model Worker {
  presence?: WorkerPresence;
  enabled?: boolean;
  occupied?: boolean;
  capabilities?: WorkerCapability[];
  available_capabilities?: WorkerCapability[];
  mcp_inventory?: WorkerMcpInventory[];
  current_run_id?: string;
  current_task_id?: string;
  current_run_status?: RunStatus;
  id: Id;
  name: string;
  projects: string[];
  labels?: string[];
  last_seen_at?: string | null;
  created_at?: string;
  ...Closed;
}
model RunEvent {
  seq: safeint;
  kind: string;
  text: string;
  data?: unknown;
  created_at?: string;
  ...Closed;
}
model Detail {
  task: Task;
  run: Run | null;
  events: RunEvent[];
  events_truncated: boolean;
  events_first_seq: safeint | null;
  events_last_seq: safeint | null;
  ...Closed;
}
model TaskPage { tasks: Task[]; has_more: boolean; next_cursor: string | null; ...Closed }
// HTTP projection of GET /runs/{id}/artifacts. Not Host SessionArtifact.
model ArtifactFile {
  id: Id;
  @minLength(1) path: string;
  @minValue(0) bytes: safeint;
  sha256: string;
  ...Closed;
}
model Artifact {
  id: Id;
  run_id: Id;
  generation: safeint;
  phase: ArtifactPhase;
  manifest_digest?: string;
  outcome?: ArtifactOutcome;
  files: ArtifactFile[];
  missing?: string[];
  ...Closed;
}
model NotebookFilePin {
  runId: Id; generation: safeint; artifactId: Id; fileId: Id; bytes: safeint;
  sha256: string; manifest: string;
  ...Closed;
}
model NotebookFindingRequest {
  expectedEntry: Id; baseRevision: safeint; requestId: Id; claim: string; limitations: string; file: NotebookFilePin;
  ...Closed;
}
model NotebookEntry {
  id: Id; title: string; revision: safeint; updatedAt: string; latestFinding?: string;
  ...Closed;
}
model NotebookFindingReceipt {
  ...NotebookEntry; evidenceId: Id; findingId: Id;
  ...Closed;
}
model ArtifactPage { artifacts: Artifact[]; ...Closed }
model EventReceipt { accepted: safeint; last_seq: safeint; ...Closed }
model RemoteState {
  configured: boolean;
  loading: boolean;
  error: string | null;
  tasks: Task[];
  has_more: boolean;
  workers: Worker[];
  selected_task_id: string | null;
  detail: Detail | null;
  identity?: Identity | null;
  github?: GitHubStatus | null;
  connection?: RemoteConnection;
  source_kind?: "" | "github" | "roadmap";
  tag?: string;
  ...Closed;
}
model RemoteConnection {
  url: string;
  mode: "client" | "operator";
  credential_configured: boolean;
  persistence_available: boolean;
  authenticating?: boolean;
  ...Closed;
}
model ProvisionWorker { name: string; projects: string[]; labels?: string[]; ...Closed }
model WorkerCapability { project_id: Id; workspace_key: Id; agent_id: Id; ...Closed }
model WorkerMcpServer { name: Id; tools?: Id[]; ...Closed }
model WorkerMcpInventory {
  project_id: Id;
  workspace_key: Id;
  agent_id: Id;
  mcp_servers: WorkerMcpServer[];
  ...Closed;
}
model WorkerAgent { workspace_key: Id; agent_id: Id; mcp_servers?: WorkerMcpServer[]; ...Closed }
model WorkerAgentAvailability { agents: WorkerAgent[]; ...Closed }
model EnrollWorker { device_id: Id; request_id: Id; name: string; projects: string[]; capabilities: WorkerCapability[]; @minLength(64) @maxLength(64) enrollment_secret: string; ...Closed }
model DisableWorkerResult { disabled: boolean; ...Closed }
model WorkerCredential { worker: Worker; token: string; ...Closed }
model Dispatch { worker_id?: string; desktop_profile?: "blender"; ...Closed }
model Claim { request_id: Id; instance_id: Id; runtime_pod_uid?: Id; accelerator?: AcceleratorObservation; ...Closed }
model ClaimResult { run: Run | null; ...Closed }
model LeaseIdentity { generation: safeint; instance_id: Id; ...Closed }
model ToolApprovalScope {
  @minLength(1) @maxLength(256) session_id: string;
  @minLength(1) @maxLength(256) tool_call_id: string;
  operation: "shell";
  workspace: Id;
  @minLength(1) @maxLength(1024) workdir: string;
  @minLength(1) @maxLength(8192) command: string;
  sandbox_mode: "read-only" | "workspace-write";
  enforcement: "required";
  network: "deny";
  ...Closed;
}
union ToolApprovalState { "pending", "allowed", "denied" }
model WorkerToolApprovalRequest { ...LeaseIdentity; ...ToolApprovalScope; ...Closed }
model ToolApprovalReceipt { request_id: Id; state: ToolApprovalState; ...Closed }
model ToolApproval { ...ToolApprovalScope; ...ToolApprovalReceipt; generation: safeint; ...Closed }
model PendingToolRun { run_id: Id; task_id: Id; title: string; generation: safeint; requests: Id[]; ...Closed }
model PendingToolRunPage { runs: PendingToolRun[]; ...Closed }
model ToolApprovalPage { approvals: ToolApproval[]; ...Closed }
model ToolApprovalDecision { decision: "allowed" | "denied"; ...Closed }

model ConversationSummary { run_id: Id; task_id: Id; title: string; status: RunStatus; ...Closed }
model ProjectConversations { runs: ConversationSummary[]; ...Closed }
model ConversationAction { request_id: Id; kind: "reply" | "finish"; @maxLength(8192) text: string; ...Closed }
model ConversationMessage { ...ConversationAction; turn: safeint; delivery: "accepted" | "unknown" | "delivered"; ...Closed }
model RunConversation { session_id: string; turn: safeint; can_reply: boolean; messages: ConversationMessage[]; ...Closed }
model ConversationInput { ...ConversationAction; session_id: Id; turn: safeint; ...Closed }
model ConversationReview { session_id: Id; turn: safeint; previous_id?: Id; ...Closed }
model ConversationPoll { ...LeaseIdentity; ...ConversationReview; ...Closed }
model ConversationDelivery { ...ConversationReview; action: ConversationAction | null; ...Closed }

model RenewResult { cancel_requested: boolean; lease_expires_at: string; ...Closed }
model EventBatch { ...LeaseIdentity; events: RunEvent[]; ...Closed }
model Complete { ...LeaseIdentity; outcome: Outcome; @maxLength(16000) summary: string; ...Closed }
model ErrorResponse { error: string; ...Closed }


// Operator-only resource bindings are audit evidence, never execution grants.
model RuntimeReference { kind: string; id: string; revision?: string; digest?: string; ...Closed }
model RuntimeOwner { kind: string; id: string; ...Closed }
model RuntimeResource { owner: RuntimeOwner; kind: string; scope: string; id: string; incarnation: string; ...Closed }
model RuntimeCondition { status: "True" | "False" | "Unknown"; reason: string; ...Closed }
model RuntimeAttributes { ...Record<string>; }
model RuntimeObservation {
  resource: RuntimeResource; runtime?: RuntimeReference; receipt: RuntimeReference;
  observedAt: string; ready: RuntimeCondition; states?: RuntimeReference[];
  artifacts?: RuntimeReference[]; attributes?: RuntimeAttributes; leaseExpiresAt?: string;
  ...Closed;
}
model SandboxConfig {
  profile?: "trusted-worker-pod" | "isolated-agent-v1";
  runtime_class?: string; service_account?: string; service_account_uid?: string;
  audience?: string; control_url?: string; control_ca_file?: string; image_ref?: string;
  `model`?: string; storage_class?: string; storage_access_mode?: string; volume_size?: string;
  cluster_id: Id; `namespace`: string; warm_pool: string; worker_id: Id; project_id: Id;
  workspace_key: Id; agent_id: Id; image_digest: string; workspace_revision: string;
  template_digest: string; ttl_seconds: safeint;
  ...Closed;
}
model RuntimeVolumeBinding { resource: RuntimeResource; volume_name?: string; provider_digest: string; ...Closed }
model RuntimeBinding {
  run_id: Id; request_id: Id; version: safeint; config: SandboxConfig;
  phase: "pending" | "ready" | "reconcile" | "cleanup_pending" | "released";
  reason: string; created_at: string; resource?: RuntimeResource;
  snapshot?: RuntimeObservation; valid_until?: string; release_requested: boolean;
  volume?: RuntimeVolumeBinding; compute_receipt?: RuntimeReference;
  cleanup_receipt?: RuntimeReference; data_cleanup_receipt?: RuntimeReference;
  ...Closed;
}
model SandboxDispatchResult { run: Run; runtime: RuntimeBinding; ...Closed }

@oneOf
union RemoteProtocol { TaskSpec, Task, Run, Worker, RunEvent, RemoteState, TaskPage, ArtifactFile, Artifact, ArtifactPage, EventReceipt, ProvisionWorker, EnrollWorker, WorkerCapability, WorkerMcpInventory, WorkerAgentAvailability, DisableWorkerResult, WorkerCredential, ClientCredential, Identity, GitHubStatus, GitHubSyncResult, Dispatch, Claim, ClaimResult, ProjectComputePolicy, LeaseIdentity, ProjectConversations, RunConversation, ConversationInput, ConversationPoll, ConversationDelivery, WorkerToolApprovalRequest, ToolApprovalReceipt, ToolApproval, ToolApprovalPage, ToolApprovalDecision, PendingToolRun, PendingToolRunPage, RenewResult, EventBatch, Complete, RuntimeBinding, SandboxDispatchResult, NotebookEntry, NotebookFindingReceipt, NotebookFindingRequest, ErrorResponse }
