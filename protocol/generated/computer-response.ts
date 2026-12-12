/* Generated from protocol/computer-runtime.tsp by scripts/codegen/contracts.mjs. Do not edit. */

/**
 * Generated from protocol/computer-runtime.tsp. Do not edit.
 */
export type ComputerResponseContract =
  ComputerWorkerResponse | ComputerUseState | ComputerSettingsEvent | ComputerSettingsErrorEvent | ComputerStateEvent;
export type ComputerWorkerResponse = ComputerWorkerSuccess | ComputerWorkerFailure;
/**
 * Host-issued references, never OS handles, paths, credentials or caller identities.
 */
export type ComputerRef = string;
export type ComputerWorkerValue =
  ComputerResponse | ComputerAppshotResponse | ComputerPreviewResponse | InspectPickResponse;
export type ComputerResponse =
  | ComputerStatusResponse
  | ComputerTargetsResponse
  | ComputerOpenedResponse
  | ComputerObservationResponse
  | ComputerOcrResponse
  | ComputerReceiptResponse
  | ComputerStoppedResponse;
export type ComputerPermissionState = "granted" | "not_detected" | "unsupported";
export type ComputerPlatform = "macos" | "windows" | "linux" | "other";
export type ComputerDisplay = "native" | "x11" | "xwayland" | "wayland" | "unavailable";
export type ComputerObservationKind = "accessibility" | "screenshot";
export type ComputerActionKind =
  | "click"
  | "type_text"
  | "press_key"
  | "scroll"
  | "drag"
  | "set_value"
  | "select_text"
  | "paste"
  | "perform_action"
  | "move"
  | "hover"
  | "hold"
  | "focus_window";
export type ComputerDelivery = "background" | "foreground";
export type ComputerAddressing = "element" | "pixel" | "target";
export type ComputerSemanticAction =
  "press" | "open" | "confirm" | "cancel" | "show-menu" | "scroll-to-visible" | "increment" | "decrement";
export type ComputerDimension = number;
export type ComputerCaptureStatus =
  | "captured"
  | "not_requested"
  | "subtree"
  | "screen_recording_required"
  | "incomplete_scan"
  | "secure_content"
  | "unavailable";
export type ComputerOcrStatus =
  "not_requested" | "no_image" | "unsupported" | "busy" | "pending" | "ready" | "no_text" | "failed";
export type ComputerActionOutcome = ComputerExecuted | ComputerRejected | ComputerUnknown;
/**
 * Execution acknowledgement only; it does not assert a verified task outcome.
 */
export type ComputerExecutionRoute = "semantic" | "window_event" | "foreground_event";
export type ComputerErrorCode =
  | "unsupported"
  | "permission_required"
  | "target_unavailable"
  | "stale_observation"
  | "invalid_request"
  | "busy"
  | "cancelled"
  | "timeout"
  | "failed";

export interface ComputerWorkerSuccess {
  id: ComputerRef;
  value: ComputerWorkerValue;
}
export interface ComputerStatusResponse {
  kind: "status";
  status: ComputerDriverStatus;
}
export interface ComputerDriverStatus {
  available: boolean;
  accessibility: ComputerPermissionState;
  screen_recording: ComputerPermissionState;
  message: string;
  environment?: ComputerEnvironment | null;
}
export interface ComputerEnvironment {
  platform: ComputerPlatform;
  display: ComputerDisplay;
  desktop?: string | null;
}
export interface ComputerTargetsResponse {
  kind: "targets";
  capabilities: ComputerCapabilities;
  targets: ComputerTarget[];
}
export interface ComputerCapabilities {
  protocol: "pero.computer-use.v1";
  runtime_id: ComputerRef;
  environment: ComputerEnvironment;
  observations: ComputerObservationKind[];
  actions: ComputerActionSupport[];
}
/**
 * Supported addressing for an action/delivery pair; target-specific refusals remain possible.
 */
export interface ComputerActionSupport {
  action: ComputerActionKind;
  delivery: ComputerDelivery;
  addressing: ComputerAddressing[];
}
export interface ComputerTarget {
  reference: ComputerTargetRef;
  kind: "window" | "desktop";
  title: string;
  application?: string | null;
  application_id?: string | null;
}
export interface ComputerTargetRef {
  runtime_id: ComputerRef;
  target_id: ComputerRef;
}
export interface ComputerOpenedResponse {
  kind: "opened";
  target?: ComputerTarget | null;
  message: string;
}
export interface ComputerObservationResponse {
  kind: "observation";
  observation: ComputerObservation;
  image?: ComputerImageContent | null;
  capture_status?: ComputerCaptureStatus;
  ocr_status?: ComputerOcrStatus;
  /**
   * Unverified OCR of the same window image, when available.
   */
  recognized_text?: string;
  delta?: ComputerObservationDelta;
  /**
   * Model-facing accessibility annotation written by the computer helper.
   */
  annotation?: string;
}
export interface ComputerObservation {
  id: ComputerRef;
  target: ComputerTargetRef;
  elements: ComputerElement[];
  screenshot?: ComputerScreenshot | null;
  truncated: boolean;
}
export interface ComputerElement {
  id: ComputerRef;
  role: string;
  label: string;
  value?: string | null;
  depth: number;
  actions: ComputerActionKind[];
  state?: ComputerElementState | null;
  semantic_actions?: ComputerSemanticAction[];
}
export interface ComputerElementState {
  enabled: boolean;
  secure: boolean;
  focused: boolean;
  value_settable: boolean;
  selected?: boolean | null;
  expanded?: boolean | null;
}
/**
 * The Host resolves this immutable image reference to bytes; no local path is exposed.
 */
export interface ComputerScreenshot {
  id: ComputerRef;
  media_type: "image/png" | "image/jpeg";
  width: ComputerDimension;
  height: ComputerDimension;
}
export interface ComputerImageContent {
  media_type: "image/png" | "image/jpeg";
  data: string;
}
/**
 * When present, observation.elements contains only added or changed nodes.
 */
export interface ComputerObservationDelta {
  base_observation_id: ComputerRef;
  removed_element_ids: ComputerRef[];
  /**
   * Present when the incoming tree has a different element order or membership.
   */
  element_order?: ComputerRef[];
}
export interface ComputerOcrResponse {
  kind: "ocr";
  screenshot_id: ComputerRef;
  ocr_status: ComputerOcrStatus;
  recognized_text?: string;
}
export interface ComputerReceiptResponse {
  kind: "receipt";
  receipt: ComputerActionReceipt;
}
export interface ComputerActionReceipt {
  request_id: ComputerRef;
  target: ComputerTargetRef;
  observation_id: ComputerRef;
  outcome: ComputerActionOutcome;
}
export interface ComputerExecuted {
  status: "executed";
  execution?: ComputerExecution | null;
}
export interface ComputerExecution {
  route: ComputerExecutionRoute;
  semantic_action?: ComputerSemanticAction | null;
}
export interface ComputerRejected {
  status: "rejected";
  error: ComputerError;
}
export interface ComputerError {
  code: ComputerErrorCode;
  message: string;
}
/**
 * Effects may have happened. Observe again; never silently replay the input.
 */
export interface ComputerUnknown {
  status: "unknown";
  error: ComputerError;
}
export interface ComputerStoppedResponse {
  kind: "stopped";
}
export interface ComputerAppshotResponse {
  surface?: PickSurface;
  kind: "appshot";
  id: ComputerRef;
  title: string;
  image: ComputerImageContent;
  text: string;
}
export interface PickSurface {
  window: number[];
  content: number[];
  regions: PickRegion[];
}
export interface PickRegion {
  rect: number[];
  label: string;
}
export interface ComputerPreviewResponse {
  kind: "preview_frame";
  image: ComputerImageContent | null;
}
export interface InspectPickResponse {
  kind: "pick_hit";
  hit: PickHit | null;
}
/**
 * Desktop-only pointer inspection. No screenshot or input authority.
 */
export interface PickHit {
  pid: number;
  window_id: number;
  window: number[];
  point: number[];
  rect?: number[];
}
export interface ComputerWorkerFailure {
  id: ComputerRef;
  error: ComputerError;
}
export interface ComputerUseState {
  enabled: boolean;
  running: boolean;
  status: ComputerDriverStatus;
  applications?: ComputerApplicationAccess[];
  error?: string | null;
}
export interface ComputerApplicationAccess {
  application_id: ComputerRef;
  name: string;
  allowed: boolean;
}
export interface ComputerSettingsEvent {
  version: 1;
  kind: "computer_settings";
  request_id: ComputerRef | null;
  text: "";
  data: ComputerSettingsData;
}
export interface ComputerSettingsData {
  enabled: boolean;
  allowed_applications?: ComputerRef[];
}
export interface ComputerSettingsErrorEvent {
  version: 1;
  kind: "computer_settings_error";
  request_id: string | null;
  text: "";
}
export interface ComputerStateEvent {
  version: 1;
  kind: "computer_state";
  request_id: null;
  text: "";
  data: ComputerUseState;
}
