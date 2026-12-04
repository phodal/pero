/* Generated from protocol/remote.tsp by scripts/codegen/contracts.mjs. Do not edit. */

/**
 * Generated from protocol/remote.tsp. Do not edit.
 */
export type RemoteProtocol = RemoteProtocol1;
export type RemoteProtocol1 =
  | TaskSpec
  | Task
  | Run
  | Worker
  | RunEvent
  | RemoteState
  | TaskPage
  | ArtifactFile
  | Artifact
  | ArtifactPage
  | EventReceipt
  | ProvisionWorker
  | EnrollWorker
  | WorkerCapability
  | WorkerMcpInventory
  | WorkerAgentAvailability
  | DisableWorkerResult
  | WorkerCredential
  | ClientCredential
  | Identity
  | GitHubStatus
  | GitHubSyncResult
  | Dispatch
  | Claim
  | ClaimResult
  | ProjectComputePolicy
  | LeaseIdentity
  | ProjectConversations
  | RunConversation
  | ConversationInput
  | ConversationPoll
  | ConversationDelivery
  | WorkerToolApprovalRequest
  | ToolApprovalReceipt
  | ToolApproval
  | ToolApprovalPage
  | ToolApprovalDecision
  | PendingToolRun
  | PendingToolRunPage
  | RenewResult
  | EventBatch
  | Complete
  | RuntimeBinding
  | SandboxDispatchResult
  | NotebookEntry
  | NotebookFindingReceipt
  | NotebookFindingRequest
  | ErrorResponse;
export type Id = string;
export type AcceleratorBackend = "cuda" | "metal" | "rocm";
export type DatasetSHA256 = string;
export type TaskStatus = "draft" | RunStatus;
export type RunStatus = "queued" | "running" | "cancel_requested" | "succeeded" | "failed" | "cancelled" | "reconcile";
export type ArtifactPhase = "reserved" | "collecting" | "committed";
export type ArtifactOutcome = "complete" | "partial";
export type ToolApprovalState = "pending" | "allowed" | "denied";
export type Outcome = "succeeded" | "failed" | "cancelled" | "reconcile";

export interface TaskSpec {
  title: string;
  prompt: string;
  acceptance: string;
  project_id: Id;
  workspace_key: Id;
  agent_id: Id;
  source?: Source;
  parent_task_id?: string;
  tags?: string[];
  accelerator?: AcceleratorNeed;
  sharing?: RunSharing;
}
export interface Source {
  kind: "github" | "roadmap";
  repository: string;
  issue_number?: number;
  url: string;
  revision: string;
  state: "open" | "closed" | "missing";
  updated_at?: string;
  issue_id?: string;
  repository_id: string;
  path?: string;
  item_id?: string;
  parent_item_id?: string;
  line?: number;
  depth?: number;
  headings?: string[];
  tags?: string[];
  commit_sha?: string;
  blob_sha?: string;
  missing_at_commit?: string;
}
export interface AcceleratorNeed {
  backend: AcceleratorBackend;
  memory_mib: number;
}
export interface RunSharing {
  data?: DataResidence;
}
export interface DataResidence {
  project: Id;
  version: Id;
  sha256?: DatasetSHA256;
}
export interface Task {
  title: string;
  prompt: string;
  acceptance: string;
  project_id: Id;
  workspace_key: Id;
  agent_id: Id;
  source?: Source;
  parent_task_id?: string;
  tags?: string[];
  accelerator?: AcceleratorNeed;
  sharing?: RunSharing;
  id: Id;
  state: TaskStatus;
  current_run_id?: string;
  current_desktop_profile?: "blender";
  run?: Run | null;
  claimed_by?: Claimant;
  latest_source?: Source;
  created_at?: string;
  updated_at?: string;
  [k: string]:
    | {
        [k: string]: unknown | undefined;
      }
    | string
    | Source
    | string[]
    | AcceleratorNeed
    | RunSharing
    | TaskStatus
    | "blender"
    | Run
    | null
    | Claimant
    | undefined;
}
export interface Run {
  conversation?: boolean;
  id: Id;
  task_id: Id;
  generation: number;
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
}
export interface ComputeAdmission {
  project_id: Id;
  quota: number;
  active_before: number;
  worker_id: Id;
  dataset_version?: Id;
}
export interface RemoteExecution {
  session_id: Id;
  working_directory: "/workspace/repo";
}
export interface RunDesktopHandoff {
  request_id: Id;
  reason: string;
  state: "requested" | "returned";
}
export interface Claimant {
  id: Id;
  name: string;
}
export interface Worker {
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
}
export interface WorkerPresence {
  state: "unknown" | "online" | "offline";
  last_seen_at: string | null;
  observed_at: string;
}
export interface WorkerCapability {
  project_id: Id;
  workspace_key: Id;
  agent_id: Id;
}
export interface WorkerMcpInventory {
  project_id: Id;
  workspace_key: Id;
  agent_id: Id;
  mcp_servers: WorkerMcpServer[];
}
export interface WorkerMcpServer {
  name: Id;
  tools?: Id[];
}
export interface RunEvent {
  seq: number;
  kind: string;
  text: string;
  data?: unknown;
  created_at?: string;
}
export interface RemoteState {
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
}
export interface Detail {
  task: Task;
  run: Run | null;
  events: RunEvent[];
  events_truncated: boolean;
  events_first_seq: number | null;
  events_last_seq: number | null;
}
export interface Identity {
  id: Id;
  name: string;
  role: "operator" | "client";
  projects: string[];
}
export interface GitHubStatus {
  configured: boolean;
  repositories: GitHubRepositoryStatus[];
  errors: string[];
  running: boolean;
}
export interface GitHubRepositoryStatus {
  project_id: string;
  owner: string;
  repo: string;
  auto_dispatch: boolean;
  required_label: string;
  last_synced_at?: string;
  partial: boolean;
  error?: string;
  roadmap_path?: string;
}
export interface RemoteConnection {
  url: string;
  mode: "client" | "operator";
  credential_configured: boolean;
  persistence_available: boolean;
  authenticating?: boolean;
}
export interface TaskPage {
  tasks: Task[];
  has_more: boolean;
  next_cursor: string | null;
}
export interface ArtifactFile {
  id: Id;
  path: string;
  bytes: number;
  sha256: string;
}
export interface Artifact {
  id: Id;
  run_id: Id;
  generation: number;
  phase: ArtifactPhase;
  manifest_digest?: string;
  outcome?: ArtifactOutcome;
  files: ArtifactFile[];
  missing?: string[];
}
export interface ArtifactPage {
  artifacts: Artifact[];
}
export interface EventReceipt {
  accepted: number;
  last_seq: number;
}
export interface ProvisionWorker {
  name: string;
  projects: string[];
  labels?: string[];
}
export interface EnrollWorker {
  device_id: Id;
  request_id: Id;
  name: string;
  projects: string[];
  capabilities: WorkerCapability[];
  enrollment_secret: string;
}
export interface WorkerAgentAvailability {
  agents: WorkerAgent[];
}
export interface WorkerAgent {
  workspace_key: Id;
  agent_id: Id;
  mcp_servers?: WorkerMcpServer[];
}
export interface DisableWorkerResult {
  disabled: boolean;
}
export interface WorkerCredential {
  worker: Worker;
  token: string;
}
export interface ClientCredential {
  client: Identity;
  token: string;
}
export interface GitHubSyncResult {
  imported: number;
  updated: number;
  dispatched: number;
  missing?: number;
  partial: boolean;
  errors: string[];
}
export interface Dispatch {
  worker_id?: string;
  desktop_profile?: "blender";
}
export interface Claim {
  request_id: Id;
  instance_id: Id;
  runtime_pod_uid?: Id;
  accelerator?: AcceleratorObservation;
}
export interface AcceleratorObservation {
  availability: "unknown" | "absent" | "present";
  backend: AcceleratorBackend | "none" | "unknown";
  memory_mib?: number | null;
  model?: string | null;
  driver?: string | null;
}
export interface ClaimResult {
  run: Run | null;
}
export interface ProjectComputePolicy {
  quota: number;
  /**
   * @maxItems 256
   */
  datasets?: DatasetPlacement[];
}
export interface DatasetPlacement {
  version: Id;
  worker_id: Id;
  workspace_key: Id;
  sha256?: DatasetSHA256;
}
export interface LeaseIdentity {
  generation: number;
  instance_id: Id;
}
export interface ProjectConversations {
  runs: ConversationSummary[];
}
export interface ConversationSummary {
  run_id: Id;
  task_id: Id;
  title: string;
  status: RunStatus;
}
export interface RunConversation {
  session_id: string;
  turn: number;
  can_reply: boolean;
  messages: ConversationMessage[];
}
export interface ConversationMessage {
  request_id: Id;
  kind: "reply" | "finish";
  text: string;
  turn: number;
  delivery: "accepted" | "unknown" | "delivered";
  [k: string]:
    | {
        [k: string]: unknown | undefined;
      }
    | Id
    | "reply"
    | "finish"
    | number
    | "accepted"
    | "unknown"
    | "delivered"
    | undefined;
}
export interface ConversationInput {
  request_id: Id;
  kind: "reply" | "finish";
  text: string;
  session_id: Id;
  turn: number;
  [k: string]:
    | {
        [k: string]: unknown | undefined;
      }
    | Id
    | "reply"
    | "finish"
    | number
    | undefined;
}
export interface ConversationPoll {
  generation: number;
  instance_id: Id;
  session_id: Id;
  turn: number;
  previous_id?: Id;
  [k: string]:
    | {
        [k: string]: unknown | undefined;
      }
    | number
    | Id
    | undefined;
}
export interface ConversationDelivery {
  session_id: Id;
  turn: number;
  previous_id?: Id;
  action: ConversationAction | null;
  [k: string]:
    | {
        [k: string]: unknown | undefined;
      }
    | Id
    | number
    | ConversationAction
    | null
    | undefined;
}
export interface ConversationAction {
  request_id: Id;
  kind: "reply" | "finish";
  text: string;
}
export interface WorkerToolApprovalRequest {
  generation: number;
  instance_id: Id;
  session_id: string;
  tool_call_id: string;
  operation: "shell";
  workspace: Id;
  workdir: string;
  command: string;
  sandbox_mode: "read-only" | "workspace-write";
  enforcement: "required";
  network: "deny";
  [k: string]:
    | {
        [k: string]: unknown | undefined;
      }
    | number
    | Id
    | "shell"
    | "read-only"
    | "workspace-write"
    | "required"
    | "deny"
    | undefined;
}
export interface ToolApprovalReceipt {
  request_id: Id;
  state: ToolApprovalState;
}
export interface ToolApproval {
  session_id: string;
  tool_call_id: string;
  operation: "shell";
  workspace: Id;
  workdir: string;
  command: string;
  sandbox_mode: "read-only" | "workspace-write";
  enforcement: "required";
  network: "deny";
  request_id: Id;
  state: ToolApprovalState;
  generation: number;
  [k: string]:
    | {
        [k: string]: unknown | undefined;
      }
    | string
    | "shell"
    | "read-only"
    | "workspace-write"
    | "required"
    | "deny"
    | ToolApprovalState
    | number
    | undefined;
}
export interface ToolApprovalPage {
  approvals: ToolApproval[];
}
export interface ToolApprovalDecision {
  decision: "allowed" | "denied";
}
export interface PendingToolRun {
  run_id: Id;
  task_id: Id;
  title: string;
  generation: number;
  requests: Id[];
}
export interface PendingToolRunPage {
  runs: PendingToolRun[];
}
export interface RenewResult {
  cancel_requested: boolean;
  lease_expires_at: string;
}
export interface EventBatch {
  generation: number;
  instance_id: Id;
  events: RunEvent[];
  [k: string]:
    | {
        [k: string]: unknown | undefined;
      }
    | number
    | Id
    | RunEvent[]
    | undefined;
}
export interface Complete {
  generation: number;
  instance_id: Id;
  outcome: Outcome;
  summary: string;
  [k: string]:
    | {
        [k: string]: unknown | undefined;
      }
    | number
    | Id
    | Outcome
    | undefined;
}
export interface RuntimeBinding {
  run_id: Id;
  request_id: Id;
  version: number;
  config: SandboxConfig;
  phase: "pending" | "ready" | "reconcile" | "cleanup_pending" | "released";
  reason: string;
  created_at: string;
  resource?: RuntimeResource;
  snapshot?: RuntimeObservation;
  valid_until?: string;
  release_requested: boolean;
  volume?: RuntimeVolumeBinding;
  compute_receipt?: RuntimeReference;
  cleanup_receipt?: RuntimeReference;
  data_cleanup_receipt?: RuntimeReference;
}
export interface SandboxConfig {
  profile?: "trusted-worker-pod" | "isolated-agent-v1";
  runtime_class?: string;
  service_account?: string;
  service_account_uid?: string;
  audience?: string;
  control_url?: string;
  control_ca_file?: string;
  image_ref?: string;
  model?: string;
  storage_class?: string;
  storage_access_mode?: string;
  volume_size?: string;
  cluster_id: Id;
  namespace: string;
  warm_pool: string;
  worker_id: Id;
  project_id: Id;
  workspace_key: Id;
  agent_id: Id;
  image_digest: string;
  workspace_revision: string;
  template_digest: string;
  ttl_seconds: number;
}
export interface RuntimeResource {
  owner: RuntimeOwner;
  kind: string;
  scope: string;
  id: string;
  incarnation: string;
}
export interface RuntimeOwner {
  kind: string;
  id: string;
}
export interface RuntimeObservation {
  resource: RuntimeResource;
  runtime?: RuntimeReference;
  receipt: RuntimeReference;
  observedAt: string;
  ready: RuntimeCondition;
  states?: RuntimeReference[];
  artifacts?: RuntimeReference[];
  attributes?: RuntimeAttributes;
  leaseExpiresAt?: string;
}
export interface RuntimeReference {
  kind: string;
  id: string;
  revision?: string;
  digest?: string;
}
export interface RuntimeCondition {
  status: "True" | "False" | "Unknown";
  reason: string;
}
export interface RuntimeAttributes {
  [k: string]: string | undefined;
}
export interface RuntimeVolumeBinding {
  resource: RuntimeResource;
  volume_name?: string;
  provider_digest: string;
}
export interface SandboxDispatchResult {
  run: Run;
  runtime: RuntimeBinding;
}
export interface NotebookEntry {
  id: Id;
  title: string;
  revision: number;
  updatedAt: string;
  latestFinding?: string;
}
export interface NotebookFindingReceipt {
  id: Id;
  title: string;
  revision: number;
  updatedAt: string;
  latestFinding?: string;
  evidenceId: Id;
  findingId: Id;
  [k: string]:
    | {
        [k: string]: unknown | undefined;
      }
    | Id
    | number
    | undefined;
}
export interface NotebookFindingRequest {
  expectedEntry: Id;
  baseRevision: number;
  requestId: Id;
  claim: string;
  limitations: string;
  file: NotebookFilePin;
}
export interface NotebookFilePin {
  runId: Id;
  generation: number;
  artifactId: Id;
  fileId: Id;
  bytes: number;
  sha256: string;
  manifest: string;
}
export interface ErrorResponse {
  error: string;
}
