//! Agent UI components shared by the Gallery and product surfaces.

#[cfg(any(target_family = "wasm", feature = "native"))]
extern crate gpui_kit as gpui;

#[cfg(any(target_family = "wasm", feature = "native"))]
#[path = "components/activity_count.rs"]
mod activity_count;

#[cfg(any(target_family = "wasm", feature = "native"))]
#[path = "components/decision_option.rs"]
mod decision_option;

#[cfg(any(target_family = "wasm", feature = "native"))]
#[path = "components/permission_request_heading.rs"]
mod permission_request_heading;

#[cfg(any(target_family = "wasm", feature = "native"))]
#[path = "components/permission_request_layout.rs"]
mod permission_request_layout;

#[cfg(any(target_family = "wasm", feature = "native"))]
#[path = "components/permission_request_style.rs"]
mod permission_request_style;

#[cfg(any(target_family = "wasm", feature = "native"))]
#[path = "components/plan_step_marker.rs"]
mod plan_step_marker;

#[cfg(any(target_family = "wasm", feature = "native"))]
#[path = "components/prompt_bubble.rs"]
mod prompt_bubble;

#[cfg(any(target_family = "wasm", feature = "native"))]
#[path = "components/stop_glyph.rs"]
mod stop_glyph;

#[cfg(any(target_family = "wasm", feature = "native"))]
#[path = "components/tool_call_heading.rs"]
mod tool_call_heading;

#[cfg(any(target_family = "wasm", feature = "native"))]
pub use activity_count::{ActivityCount, ActivityMarker};

#[cfg(any(target_family = "wasm", feature = "native"))]
pub use decision_option::{DecisionOptionContent, DecisionOptionLayout};

#[cfg(any(target_family = "wasm", feature = "native"))]
pub use permission_request_heading::PermissionRequestHeading;

#[cfg(any(target_family = "wasm", feature = "native"))]
pub use permission_request_layout::PermissionRequestLayout;

#[cfg(any(target_family = "wasm", feature = "native"))]
pub use permission_request_style::{
    PERMISSION_ACTION_HEIGHT, PERMISSION_ACTION_RADIUS, PERMISSION_CARD_RADIUS,
    PERMISSION_CARD_WIDTH, PermissionSurface, permission_action_face,
};

#[cfg(any(target_family = "wasm", feature = "native"))]
pub use plan_step_marker::{PlanStepMark, PlanStepMarker};

#[cfg(any(target_family = "wasm", feature = "native"))]
pub use prompt_bubble::{PromptBubble, PromptBubbleStyle};

#[cfg(any(target_family = "wasm", feature = "native"))]
pub use stop_glyph::StopGlyph;

#[cfg(any(target_family = "wasm", feature = "native"))]
pub use tool_call_heading::{ToolCallHeading, ToolCallText};
