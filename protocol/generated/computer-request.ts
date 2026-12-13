/* Generated from protocol/computer-runtime.tsp by scripts/codegen/contracts.mjs. Do not edit. */

/**
 * Generated from protocol/computer-runtime.tsp. Do not edit.
 */
export type ComputerRequestContract =
  ComputerRequest | ComputerWorkerRequest | ComputerControl | ComputerSettingsRequest;
export type ComputerRequest =
  | ComputerStatusRequest
  | ComputerTargetsRequest
  | ComputerOpenRequest
  | ComputerObserveRequest
  | ComputerScreenshotRequest
  | ComputerReadOcrRequest
  | ComputerActRequest
  | ComputerStopRequest
  | ComputerReceiptRequest;
export type ComputerApplicationSelector = ComputerApplicationName | ComputerBundleSelector;
export type ComputerApplicationName = string;
/**
 * Host-issued references, never OS handles, paths, credentials or caller identities.
 */
export type ComputerRef = string;
/**
 * Host-issued references, never OS handles, paths, credentials or caller identities.
 */
export type ComputerRef1 = string;
export type ComputerDelivery = "background" | "foreground";
export type ComputerInput =
  | ComputerClick
  | ComputerTypeText
  | ComputerPressKey
  | ComputerScroll
  | ComputerDrag
  | ComputerSetValue
  | ComputerSelectText
  | ComputerPaste
  | ComputerPerformAction
  | ComputerMove
  | ComputerHover
  | ComputerHold
  | ComputerFocusWindow;
export type ComputerAnchor = ComputerElementAnchor | ComputerPixelAnchor;
export type ComputerMouseButton = "left" | "right" | "middle";
export type ComputerClickCount = number;
export type ComputerText = string;
export type ComputerKey = string;
/**
 * Replacement permits an empty value to clear the field.
 */
export type ComputerValue = string;
export type ComputerSelectionType = "text" | "cursor_before" | "cursor_after";
/**
 * Logical key names/chords (for example ["Control", "a"]), mapped by the adapter.
 */
export type ComputerPasteFormat = "text" | "md" | "html";
export type ComputerSemanticAction =
  "press" | "open" | "confirm" | "cancel" | "show-menu" | "scroll-to-visible" | "increment" | "decrement";
/**
 * Pointer pause after reaching the anchor, in milliseconds.
 */
export type ComputerDwellMs = number;
/**
 * Button press duration before release, in milliseconds.
 */
export type ComputerHoldMs = number;
export type ComputerWorkerOperation =
  ComputerRequest | ComputerAppshotRequest | ComputerPreviewRequest | InspectPickRequest | CapturePickRequest;
export type ComputerControl =
  | ComputerGetControl
  | ComputerSetControl
  | ComputerApplicationSetControl
  | ComputerPermissionsControl
  | ComputerStopControl;
export type ComputerSettingsRequest = GetComputerSettings | SetComputerSettings | SetComputerApplicationSettings;

export interface ComputerStatusRequest {
  operation: "status";
}
export interface ComputerTargetsRequest {
  operation: "targets";
}
export interface ComputerOpenRequest {
  operation: "open";
  application: ComputerApplicationSelector;
}
export interface ComputerBundleSelector {
  kind: "bundle_id";
  bundle_id: string;
}
export interface ComputerObserveRequest {
  operation: "observe";
  target: ComputerTargetRef;
  options?: ComputerObserveOptions;
}
export interface ComputerTargetRef {
  runtime_id: ComputerRef;
  target_id: ComputerRef;
}
export interface ComputerObserveOptions {
  want_image?: boolean;
  /**
   * Draw visible accessibility IDs on the macOS image.
   */
  annotated?: boolean;
  max_nodes?: number;
  max_depth?: number;
  root?: ComputerSubtree | null;
  /**
   * On macOS retain unlabeled layout containers in the returned tree.
   */
  include_containers?: boolean;
  since_observation_id?: ComputerRef1;
  /**
   * Return a full tree even when there is a compatible previous observation.
   */
  disable_diffing?: boolean;
}
export interface ComputerSubtree {
  observation_id: ComputerRef;
  element_id: ComputerRef;
  /**
   * First direct child to show when an earlier page of that element did not fit.
   */
  child_offset?: number;
}
export interface ComputerScreenshotRequest {
  operation: "screenshot";
  target: ComputerTargetRef;
  recognize_text?: boolean;
  annotated?: boolean;
}
export interface ComputerReadOcrRequest {
  operation: "read_ocr";
  screenshot_id: ComputerRef;
}
export interface ComputerActRequest {
  operation: "act";
  action: ComputerAction;
}
export interface ComputerAction {
  request_id: ComputerRef;
  target: ComputerTargetRef;
  observation_id: ComputerRef;
  delivery: ComputerDelivery;
  input: ComputerInput;
}
export interface ComputerClick {
  kind: "click";
  anchor: ComputerAnchor;
  button: ComputerMouseButton;
  count: ComputerClickCount;
}
export interface ComputerElementAnchor {
  kind: "element";
  element_id: ComputerRef;
}
export interface ComputerPixelAnchor {
  kind: "pixel";
  screenshot_id: ComputerRef;
  point: ComputerPoint;
}
/**
 * Zero-based pixels of the referenced screenshot, not global screen coordinates.
 */
export interface ComputerPoint {
  x: number;
  y: number;
}
export interface ComputerTypeText {
  kind: "type_text";
  anchor: ComputerAnchor;
  text: ComputerText;
}
export interface ComputerPressKey {
  kind: "press_key";
  anchor: ComputerAnchor;
  /**
   * @minItems 1
   * @maxItems 8
   */
  keys:
    | [ComputerKey]
    | [ComputerKey, ComputerKey]
    | [ComputerKey, ComputerKey, ComputerKey]
    | [ComputerKey, ComputerKey, ComputerKey, ComputerKey]
    | [ComputerKey, ComputerKey, ComputerKey, ComputerKey, ComputerKey]
    | [ComputerKey, ComputerKey, ComputerKey, ComputerKey, ComputerKey, ComputerKey]
    | [ComputerKey, ComputerKey, ComputerKey, ComputerKey, ComputerKey, ComputerKey, ComputerKey]
    | [ComputerKey, ComputerKey, ComputerKey, ComputerKey, ComputerKey, ComputerKey, ComputerKey, ComputerKey];
}
/**
 * Logical content pixels: positive right/down. An adapter must refuse unsupported units.
 */
export interface ComputerScroll {
  kind: "scroll";
  anchor: ComputerAnchor;
  delta_x: number;
  delta_y: number;
}
export interface ComputerDrag {
  kind: "drag";
  screenshot_id: ComputerRef;
  from: ComputerPoint;
  to: ComputerPoint;
}
export interface ComputerSetValue {
  kind: "set_value";
  element_id: ComputerRef;
  value: ComputerValue;
}
export interface ComputerSelectText {
  kind: "select_text";
  element_id: ComputerRef;
  selection: ComputerTextSelection;
}
export interface ComputerTextSelection {
  text: ComputerText;
  prefix?: ComputerText | null;
  suffix?: ComputerText | null;
  selection_type?: ComputerSelectionType;
}
export interface ComputerPaste {
  kind: "paste";
  anchor: ComputerAnchor;
  text: ComputerText;
  format?: ComputerPasteFormat;
}
export interface ComputerPerformAction {
  kind: "perform_action";
  element_id: ComputerRef;
  action: ComputerSemanticAction;
}
/**
 * Foreground moves the real pointer; background posts a window-directed move.
 */
export interface ComputerMove {
  kind: "move";
  anchor: ComputerAnchor;
}
/**
 * Moves the pointer to the anchor, then waits `dwell_ms` without button or key events.
 */
export interface ComputerHover {
  kind: "hover";
  anchor: ComputerAnchor;
  dwell_ms: ComputerDwellMs;
}
/**
 * Presses one button at the anchor, keeps it down for `hold_ms`, then always releases it.
 */
export interface ComputerHold {
  kind: "hold";
  anchor: ComputerAnchor;
  button: ComputerMouseButton;
  hold_ms: ComputerHoldMs;
}
/**
 * Explicit foreground focus; never implicit in a background input.
 */
export interface ComputerFocusWindow {
  kind: "focus_window";
}
export interface ComputerStopRequest {
  operation: "stop";
}
export interface ComputerReceiptRequest {
  operation: "receipt";
  request_id: ComputerRef;
}
/**
 * Private Desktop-to-worker envelope. The model only sees ComputerRequest.
 */
export interface ComputerWorkerRequest {
  id: ComputerRef;
  thread: ComputerRef;
  request: ComputerWorkerOperation;
  allowed_applications?: ComputerRef[];
}
export interface ComputerAppshotRequest {
  operation: "appshot";
  foreground_pid: number;
}
export interface ComputerPreviewRequest {
  operation: "preview_frame";
  target: ComputerTargetRef;
}
export interface InspectPickRequest {
  operation: "inspect_pick";
  point: number[];
}
export interface CapturePickRequest {
  operation: "capture_pick";
  hit: PickHit;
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
export interface ComputerGetControl {
  action: "computer_get";
}
export interface ComputerSetControl {
  action: "computer_set";
  enabled: boolean;
}
export interface ComputerApplicationSetControl {
  action: "computer_application_set";
  application_id: ComputerRef;
  allowed: boolean;
}
export interface ComputerPermissionsControl {
  action: "computer_permissions";
}
export interface ComputerStopControl {
  action: "computer_stop";
}
export interface GetComputerSettings {
  method: "settings.computer.get";
}
export interface SetComputerSettings {
  method: "settings.computer";
  id: ComputerRef;
  enabled: boolean;
}
export interface SetComputerApplicationSettings {
  method: "settings.computer.application";
  id: ComputerRef;
  application_id: ComputerRef;
  allowed: boolean;
}
