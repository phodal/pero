//! Window-scoped AX identities with observation-local input admission.
use crate::{bridge, capture};
use computer_core::{ControlId, Window, WindowImage};
use computer_runtime::{WindowObservation, error};
use pero_contracts::{computer_runtime::ComputerCaptureStatus, computer_use::*};
use point_computer_core::types::Frame;
use point_computer_macos::ffi::{self, CfRef};
use std::{
    collections::{HashMap, HashSet},
    hash::{Hash, Hasher},
    num::NonZeroU32,
    time::{Duration, Instant},
};

#[link(name = "CoreFoundation", kind = "framework")]
unsafe extern "C" {
    fn CFEqual(a: *const std::ffi::c_void, b: *const std::ffi::c_void) -> bool;
    fn CFHash(value: *const std::ffi::c_void) -> usize;
    fn CFGetTypeID(a: *const std::ffi::c_void) -> usize;
}
struct ElementIdentity(CfRef);
impl PartialEq for ElementIdentity {
    fn eq(&self, other: &Self) -> bool {
        unsafe { CFEqual(self.0.as_ptr(), other.0.as_ptr()) }
    }
}
impl Eq for ElementIdentity {}
impl Hash for ElementIdentity {
    fn hash<H: Hasher>(&self, state: &mut H) {
        unsafe { CFHash(self.0.as_ptr()) }.hash(state);
    }
}

#[derive(Default)]
pub struct ElementIds {
    next: u32,
    windows: HashMap<(i32, u32), HashMap<ElementIdentity, ControlId>>,
}
impl ElementIds {
    pub fn retain_windows(&mut self, windows: &[Window]) {
        self.windows.retain(|&(pid, id), _| {
            windows
                .iter()
                .any(|window| window.pid == pid && window.window_id == id)
        });
    }
}

const NATIVE_MAX_NODES: usize = 4096;
const SCAN_MAX_NODES: usize = 16_384;
const NATIVE_MAX_DEPTH: u16 = 64;

#[derive(Default)]
struct AxScan {
    incomplete: bool,
    secure: bool,
}
fn child_attributes(role: &str) -> &'static [&'static str] {
    if matches!(
        role,
        "AXTable" | "AXOutline" | "AXList" | "AXBrowser"
    ) {
        &["AXRows", "AXVisibleChildren", "AXChildren"]
    } else if role == "AXScrollArea" {
        // AppKit scroll areas describe their document view separately from scrollbars.
        &["AXContents", "AXChildren", "AXVisibleChildren", "AXRows"]
    } else {
        &["AXChildren", "AXVisibleChildren", "AXRows"]
    }
}

impl AxScan {
    fn inspect_role(
        &mut self,
        role: &str,
        subrole: Result<Option<String>, ffi::AxReadError>,
    ) -> Option<bool> {
        // Calendar advertises AXSubrole but returns kAXErrorFailure on some
        // buttons and groups. Neither role is a text field. Still visit every
        // descendant, including any secure field nested in a group.
        if role.is_empty() {
            self.incomplete = true;
            return None;
        }
        let secure = role.contains("Secure")
            || match subrole {
                Ok(value) => value.as_deref() == Some("AXSecureTextField"),
                Err(ffi::AxReadError::Native(-25200)) if matches!(role, "AXButton" | "AXGroup") => {
                    false
                }
                Err(_) => {
                    self.incomplete = true;
                    return None;
                }
            };
        self.secure |= secure;
        Some(secure)
    }

    fn add_children(
        &mut self,
        read: Result<Option<ffi::AxElementList>, ffi::AxReadError>,
        children: &mut Vec<CfRef>,
    ) {
        match read {
            Ok(Some(list)) => {
                self.incomplete |= !list.complete;
                children.extend(list.elements);
            }
            Ok(None) => {}
            Err(_) => self.incomplete = true,
        }
    }

    // Large tables can have thousands of non-visible controls. They must
    // still be checked for secure input but do not need actions or text.
    fn branch(&mut self, node: &CfRef) -> Option<Vec<CfRef>> {
        use std::ffi::{CStr, c_void};
        unsafe extern "C" {
            fn pero_ax_branch(
                node: *const c_void,
                role: *mut i8,
                subrole: *mut i8,
                children: *mut *mut c_void,
                capacity: usize,
                count: *mut usize,
            ) -> bool;
        }
        let mut role = [0; 128];
        let mut subrole = [0; 128];
        let mut items = [std::ptr::null_mut(); 64];
        let mut count = 0;
        // The bridge returns a bounded list of retained AX references on success.
        if !unsafe {
            pero_ax_branch(
                node.as_ptr(),
                role.as_mut_ptr(),
                subrole.as_mut_ptr(),
                items.as_mut_ptr(),
                items.len(),
                &mut count,
            )
        } {
            return None;
        }
        let role = unsafe { CStr::from_ptr(role.as_ptr()) }.to_string_lossy();
        let subrole = unsafe { CStr::from_ptr(subrole.as_ptr()) }.to_string_lossy();
        self.inspect_role(&role, Ok(Some(subrole.into_owned())));
        Some(
            items[..count]
                .iter()
                .map(|ptr| unsafe { CfRef::from_created(*ptr).expect("checked AX child") })
                .collect(),
        )
    }

    fn capture_block(&self) -> Option<ComputerCaptureStatus> {
        if self.secure {
            Some(ComputerCaptureStatus::SecureContent)
        } else if self.incomplete {
            Some(ComputerCaptureStatus::IncompleteScan)
        } else {
            None
        }
    }
}

fn project_tree(
    nodes: impl IntoIterator<Item = ComputerElement>,
    options: &ComputerObserveOptions,
) -> (Vec<ComputerElement>, bool) {
    let mut projected = Vec::new();
    let mut truncated = false;
    let mut depths = [0; NATIVE_MAX_DEPTH as usize + 2];
    for mut node in nodes {
        let raw_depth = usize::from(node.depth);
        let depth = depths[raw_depth];
        let wrapper = !options.include_containers
            && raw_depth != 0
            && matches!(node.role.as_str(), "AXGroup" | "AXGenericElement")
            && node.label.trim().is_empty()
            && node
                .value
                .as_ref()
                .is_none_or(|value| value.trim().is_empty())
            && node.semantic_actions.iter().all(|action| {
                matches!(
                    action,
                    ComputerSemanticAction::ShowMenu | ComputerSemanticAction::ScrollToVisible
                )
            })
            && node.state.as_ref().is_none_or(|state| {
                !state.focused
                    && !state.secure
                    && !state.value_settable
                    && state.selected != Some(true)
                    && state.expanded != Some(true)
            });
        depths[raw_depth + 1] = depth + u16::from(!wrapper);
        if wrapper {
            continue;
        }
        if depth > u16::from(options.max_depth) {
            truncated = true;
            continue;
        }
        if projected.len() == usize::from(u16::from(options.max_nodes)) {
            truncated = true;
            break;
        }
        node.depth = depth;
        projected.push(node);
    }
    (projected, truncated)
}

pub struct Control {
    pub handle: CfRef,
    pub public: ComputerElement,
    pub frame: Option<Frame>,
}
pub struct Snapshot {
    pub controls: Vec<Control>,
    pub window: CfRef,
    pub bounds: Option<Frame>,
    pub width: u32,
    pub height: u32,
    pub content_x: u32,
    pub content_y: u32,
    pub content_width: u32,
    pub content_height: u32,
}
impl Snapshot {
    pub fn canvas_point(&self, point: ComputerPoint) -> Option<(f64, f64)> {
        let content = if self.content_width == 0 || self.content_height == 0 {
            computer_core::Letterbox::identity(self.width, self.height)
        } else {
            computer_core::Letterbox {
                x: self.content_x,
                y: self.content_y,
                width: self.content_width,
                height: self.content_height,
            }
        };
        content.normalized(point.x, point.y)
    }
    pub fn control(&self, id: &ComputerRef) -> Result<&Control, ComputerError> {
        self.controls
            .iter()
            .find(|c| &c.public.id == id)
            .ok_or_else(|| {
                error(
                    ComputerErrorCode::StaleObservation,
                    "The control is absent from this observation",
                )
            })
    }
}

pub fn semantic_name(action: ComputerSemanticAction) -> &'static str {
    use ComputerSemanticAction::*;
    match action {
        Press => "AXPress",
        Open => "AXOpen",
        Confirm => "AXConfirm",
        Cancel => "AXCancel",
        ShowMenu => "AXShowMenu",
        ScrollToVisible => "AXScrollToVisible",
        Increment => "AXIncrement",
        Decrement => "AXDecrement",
    }
}
const SEMANTIC_ACTIONS: [ComputerSemanticAction; 8] = {
    use ComputerSemanticAction::*;
    [
        Press,
        Open,
        Confirm,
        Cancel,
        ShowMenu,
        ScrollToVisible,
        Increment,
        Decrement,
    ]
};

pub fn window_of(element: &CfRef) -> Option<CfRef> {
    if ffi::ax_str(element, "AXRole") == "AXWindow" {
        return Some(element.retain());
    }
    element_attribute(element, "AXWindow")
}
pub(crate) fn element_attribute(element: &CfRef, attribute: &str) -> Option<CfRef> {
    read_element_attribute(element, attribute).ok().flatten()
}
pub(crate) fn read_element_attribute(
    element: &CfRef,
    attribute: &str,
) -> Result<Option<CfRef>, i32> {
    Ok(ffi::ax_attr(element, attribute)?
        .filter(|value| unsafe { CFGetTypeID(value.as_ptr()) == ffi::type_ids().ax_element }))
}
pub(crate) fn accessibility_required() -> ComputerError {
    error(
        ComputerErrorCode::PermissionRequired,
        "macOS withheld accessible windows. Allow Pero Computer Use in System Settings → Privacy & Security → Accessibility, then reopen Pero.",
    )
}
pub fn belongs(element: &CfRef, window: &Window) -> bool {
    ffi::ax_pid(element) == Some(window.pid)
        && window_of(element).is_some_and(|w| ffi::ax_window_id(&w) == window.window_id)
}
pub fn bounds(window: &Window) -> Option<computer_core::WindowBounds> {
    let app = ffi::ax_app_element(window.pid)?;
    let native = ffi::ax_retained_elements(&app, "AXWindows", 128)
        .into_iter()
        .find(|w| ffi::ax_window_id(w) == window.window_id)?;
    let (x, y, w, h) = ffi::ax_frame(&native)?;
    Some(computer_core::WindowBounds { x, y, w, h })
}
// Reminders has a broken AXUnknown header in its left outline. Only admit
// the other pane when the containing split and clipping view are identifiable.
fn sidebar(node: &CfRef, window: Frame) -> Option<(CfRef, Frame)> {
    let mut view = ffi::ax_parent(node)?;
    for _ in 0..8 {
        if ffi::ax_str(&view, "AXRole") == "AXScrollArea" {
            if ffi::ax_str(&ffi::ax_parent(&view)?, "AXRole") != "AXSplitGroup" {
                return None;
            }
            let (x, y, w, h) = ffi::ax_frame(&view)?;
            return ((x - window.x).abs() <= 2. && w > 0. && h > 0. && w < window.w * 0.75)
                .then_some((view, Frame { x, y, w, h }));
        }
        view = ffi::ax_parent(&view)?;
    }
    None
}

pub fn observe(
    window: &Window,
    options: &ComputerObserveOptions,
    basis: Option<&Snapshot>,
    ids: &mut ElementIds,
) -> Result<WindowObservation<Snapshot>, ComputerError> {
    let app = ffi::ax_app_element(window.pid).ok_or_else(|| {
        error(
            ComputerErrorCode::TargetUnavailable,
            "Cannot connect to the selected application",
        )
    })?;
    // Electron exposes its content tree only after this explicit AX opt-in.
    ffi::ax_set_true(&app, "AXManualAccessibility");
    let windows = ffi::ax_element_list(&app, "AXWindows", 128)
        .map_err(|failure| match failure {
            ffi::AxReadError::Native(ffi::AX_ERR_API_DISABLED) => accessibility_required(),
            _ => error(
                ComputerErrorCode::Failed,
                format!("Unable to read macOS AX windows: {failure:?}"),
            ),
        })?
        .map(|list| list.elements)
        .unwrap_or_default();
    let withheld = windows.is_empty()
        || windows
            .iter()
            .all(|w| ffi::ax_str(w, "AXRole") == "AXApplication");
    let native_window = windows
        .into_iter()
        .find(|w| ffi::ax_window_id(w) == window.window_id)
        .ok_or_else(|| {
            if withheld {
                accessibility_required()
            } else {
                error(
                    ComputerErrorCode::Unsupported,
                    "Cannot correlate the selected window with its native accessibility identity",
                )
            }
        })?;
    let bounds = ffi::ax_frame(&native_window).map(|(x, y, w, h)| Frame { x, y, w, h });
    let root = if let Some(root) = &options.root {
        let control = basis
            .ok_or_else(|| {
                error(
                    ComputerErrorCode::StaleObservation,
                    "The subtree observation expired",
                )
            })?
            .control(&root.element_id)?;
        if !belongs(&control.handle, window) {
            return Err(error(
                ComputerErrorCode::StaleObservation,
                "The subtree no longer belongs to the selected window",
            ));
        }
        control.handle.retain()
    } else {
        native_window.retain()
    };
    let mut text_remaining = 250_000usize;
    let mut text = |value: String| {
        let clipped: String = value.chars().take(text_remaining.min(2000)).collect();
        text_remaining -= clipped.chars().count();
        clipped
    };
    let mut stack = vec![(root, 0u16, false)];
    let mut deferred = Vec::new();
    let mut checked = HashSet::new();
    let mut unprojected = HashSet::new();
    let previous = ids
        .windows
        .entry((window.pid, window.window_id))
        .or_default();
    let mut seen = HashMap::new();
    let mut controls: Vec<Control> = Vec::new();
    let mut omitted = None;
    let mut scan = AxScan::default();
    let start = Instant::now();
    while let Some((element, depth, hidden)) = stack.pop().or_else(|| deferred.pop()) {
        let identity = ElementIdentity(element.retain());
        if seen.contains_key(&identity) || checked.contains(&identity) {
            continue;
        }
        if controls.len() >= NATIVE_MAX_NODES
            || checked.len() >= SCAN_MAX_NODES
            || start.elapsed() > Duration::from_secs(10)
        {
            scan.incomplete = true;
            break;
        }
        ffi::ax_set_messaging_timeout(&element);
        if hidden {
            let children = if let Some(batch) = scan.branch(&element) {
                batch
            } else {
                // Overflow of the batched read still requires a secure-input
                // scan. Never project hidden text, including on this slow path.
                let Ok(Some(role)) = ffi::ax_optional_string(&element, "AXRole") else {
                    scan.incomplete = true;
                    continue;
                };
                scan.inspect_role(&role, ffi::ax_optional_string(&element, "AXSubrole"));
                let mut children = Vec::new();
                for attr in child_attributes(&role) {
                    scan.add_children(
                        ffi::ax_element_list(&element, attr, NATIVE_MAX_NODES),
                        &mut children,
                    );
                }
                children
            };
            checked.insert(identity);
            if depth >= NATIVE_MAX_DEPTH && !children.is_empty() {
                scan.incomplete = true;
            } else {
                stack.extend(children.into_iter().map(|child| (child, depth + 1, true)));
            }
            continue;
        }
        let role = ffi::ax_optional_string(&element, "AXRole");
        let subrole = ffi::ax_optional_string(&element, "AXSubrole");
        let Ok(Some(role)) = role else {
            scan.incomplete = true;
            continue;
        };
        let Some(secure) = scan.inspect_role(&role, subrole) else {
            continue;
        };
        let control_id = previous.get(&identity).copied().unwrap_or_else(|| {
            ids.next += 1;
            ControlId(ids.next)
        });
        seen.insert(identity, control_id);
        let enabled = ffi::ax_bool(&element, "AXEnabled", true);
        let value_settable = !secure && enabled && ffi::ax_is_settable(&element, "AXValue");
        let native_actions = ffi::ax_actions(&element, 32);
        let semantic_actions: Vec<_> = SEMANTIC_ACTIONS
            .into_iter()
            .filter(|a| enabled && !secure && native_actions.iter().any(|s| s == semantic_name(*a)))
            .collect();
        let mut actions = Vec::new();
        let frame = ffi::ax_frame(&element).map(|(x, y, w, h)| Frame { x, y, w, h });
        if enabled && !secure {
            if frame.is_some() {
                actions.extend([
                    ComputerActionKind::Click,
                    ComputerActionKind::Move,
                    ComputerActionKind::Hover,
                    ComputerActionKind::Hold,
                ]);
            }
            if value_settable {
                actions.push(ComputerActionKind::SetValue);
            }
            if !semantic_actions.is_empty() {
                actions.push(ComputerActionKind::PerformAction);
            }
            let text_control = value_settable
                || matches!(role.as_str(), "AXTextField" | "AXTextArea" | "AXComboBox");
            if text_control && ffi::ax_is_settable(&element, "AXSelectedTextRange") {
                actions.push(ComputerActionKind::SelectText);
            }
            if text_control && ffi::ax_is_settable(&element, "AXFocused") {
                actions.extend([
                    ComputerActionKind::TypeText,
                    ComputerActionKind::PressKey,
                    ComputerActionKind::Paste,
                ]);
            }
            if role.contains("Scroll") && frame.is_some() {
                actions.push(ComputerActionKind::Scroll);
            }
        }
        let label = ["AXTitle", "AXDescription", "AXHelp"]
            .into_iter()
            .map(|name| ffi::ax_str(&element, name))
            .find(|s| !s.is_empty())
            .unwrap_or_default();
        let public = ComputerElement {
            id: control_id.reference(),
            role: role.clone(),
            label: text(label),
            value: (!secure).then(|| text(ffi::ax_str(&element, "AXValue"))),
            depth,
            actions,
            state: Some(ComputerElementState {
                enabled,
                secure,
                focused: ffi::ax_bool(&element, "AXFocused", false),
                value_settable,
                selected: ffi::ax_bool_opt(&element, "AXSelected"),
                expanded: ffi::ax_bool_opt(&element, "AXExpanded"),
            }),
            semantic_actions,
        };
        let mut children = Vec::new();
        let attrs = child_attributes(&role);
        let table = matches!(role.as_str(), "AXTable" | "AXOutline");
        for attr in attrs {
            let read = ffi::ax_element_list(
                &element,
                attr,
                if table || role == "AXColumn" {
                    NATIVE_MAX_NODES
                } else {
                    512
                },
            );
            if *attr == "AXRows"
                && table
                && let Ok(Some(rows)) = &read
                && rows.elements.len() > 128
                && let Ok(Some(visible)) =
                    ffi::ax_element_list(&element, "AXVisibleRows", NATIVE_MAX_NODES)
                && visible.complete
                && !visible.elements.is_empty()
            {
                unprojected.extend(rows.elements.iter().map(|r| ElementIdentity(r.retain())));
                for row in visible.elements {
                    unprojected.remove(&ElementIdentity(row));
                }
            }
            if role == "AXUnknown"
                && *attr == "AXChildren"
                && matches!(read, Err(ffi::AxReadError::Native(-25200)))
                && window.application_id == "com.apple.reminders"
                && let Some(pane) = bounds.and_then(|w| sidebar(&element, w))
                && omitted.as_ref().is_none_or(|(_, f)| *f == pane.1)
            {
                omitted = Some(pane);
                continue;
            }
            scan.add_children(read, &mut children);
        }
        if depth >= NATIVE_MAX_DEPTH && !children.is_empty() {
            scan.incomplete = true;
        } else {
            for child in children.into_iter().rev() {
                if (role == "AXColumn" && !unprojected.is_empty())
                    || unprojected.contains(&ElementIdentity(child.retain()))
                {
                    deferred.push((child, depth + 1, true));
                } else {
                    stack.push((child, depth + 1, hidden));
                }
            }
        }
        controls.push(Control {
            handle: element,
            public,
            frame,
        });
    }
    if options.root.is_none() && !scan.incomplete {
        *previous = seen;
    } else {
        for (identity, id) in seen {
            if previous.len() >= NATIVE_MAX_NODES {
                break;
            }
            previous.entry(identity).or_insert(id);
        }
    }
    let mut omit_left = 0.;
    if let (Some((_, pane)), Some(w)) = (&omitted, bounds) {
        omit_left = (pane.x + pane.w + 8. - w.x) / w.w;
        // Retain window coordinates for the visible pane and suppress all
        // references and annotations that could overlap the missing region.
        let mut depths = [0; NATIVE_MAX_DEPTH as usize + 2];
        controls.retain_mut(|c| {
            let raw = usize::from(c.public.depth);
            let keep = raw == 0 || c.frame.is_some_and(|f| f.x >= w.x + omit_left * w.w);
            c.public.depth = depths[raw];
            depths[raw + 1] = c.public.depth + u16::from(keep);
            keep
        });
    }
    // A subtree cannot establish that the rest of the window is free of secure fields.
    let image = if !options.want_image {
        Err(ComputerCaptureStatus::NotRequested)
    } else if options.root.is_some() {
        Err(ComputerCaptureStatus::Subtree)
    } else if let Some(reason) = scan.capture_block() {
        Err(reason)
    } else if !ffi::preflight_screen_capture() {
        Err(ComputerCaptureStatus::ScreenRecordingRequired)
    } else {
        capture::window(window.window_id, omit_left)
            .filter(|_| {
                ffi::ax_frame(&native_window) == bounds.map(|b| (b.x, b.y, b.w, b.h))
                    && omitted.as_ref().is_none_or(|(view, f)| {
                        ffi::ax_frame(view) == Some((f.x, f.y, f.w, f.h))
                    })
            })
            .and_then(|image| {
                Some((
                    WindowImage {
                        width: NonZeroU32::new(image.width)?,
                        height: NonZeroU32::new(image.height)?,
                        bytes: image.jpeg,
                        media_type: ComputerImageType::Jpeg,
                    },
                    (
                        image.content_x,
                        image.content_y,
                        image.content_width,
                        image.content_height,
                    ),
                ))
            })
            .ok_or(ComputerCaptureStatus::Unavailable)
    };
    let (content_x, content_y, content_width, content_height) =
        image.as_ref().map_or((0, 0, 0, 0), |(_, content)| *content);
    let image = image.map(|(image, _)| image);
    let snapshot = Snapshot {
        window: native_window,
        width: image.as_ref().map_or(0, |i| i.width.get()),
        height: image.as_ref().map_or(0, |i| i.height.get()),
        content_x,
        content_y,
        content_width,
        content_height,
        controls,
        bounds,
    };
    let (elements, projection_truncated) =
        project_tree(snapshot.controls.iter().map(|c| c.public.clone()), options);
    Ok(WindowObservation {
        elements,
        bounds: bounds.map(bridge::bounds),
        image,
        truncated: omitted.is_some()
            || scan.incomplete
            || !checked.is_empty()
            || projection_truncated,
        source: snapshot,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn capture_requires_readable_input_roles() {
        use ComputerCaptureStatus::{IncompleteScan, SecureContent};
        for (role, code, expected) in [
            ("AXGroup", -25200, None),
            ("AXButton", -25200, None),
            (
                "AXButton",
                ffi::AX_ERR_CANNOT_COMPLETE,
                Some(IncompleteScan),
            ),
            ("AXTextField", -25200, Some(IncompleteScan)),
            ("AXSecureTextField", -25200, Some(SecureContent)),
        ] {
            let mut scan = AxScan::default();
            scan.inspect_role(role, Err(ffi::AxReadError::Native(code)));
            assert_eq!(scan.capture_block(), expected);
            scan.inspect_role("AXTextField", Ok(Some("AXSecureTextField".into())));
            assert_eq!(scan.capture_block(), Some(SecureContent));
        }
    }

    #[test]
    fn screenshot_admission_distinguishes_empty_children_from_incomplete_reads() {
        for (read, allowed) in [
            (Ok(None), true),
            (
                Ok(Some(ffi::AxElementList {
                    elements: vec![],
                    complete: true,
                })),
                true,
            ),
            (
                Ok(Some(ffi::AxElementList {
                    elements: vec![],
                    complete: false,
                })),
                false,
            ),
            (
                Err(ffi::AxReadError::Native(ffi::AX_ERR_CANNOT_COMPLETE)),
                false,
            ),
            (Err(ffi::AxReadError::InvalidType), false),
        ] {
            let mut scan = AxScan::default();
            let mut children = Vec::new();
            scan.add_children(read, &mut children);
            scan.add_children(Ok(None), &mut children);
            assert_eq!(
                scan.capture_block(),
                (!allowed).then_some(ComputerCaptureStatus::IncompleteScan)
            );
        }
    }
}
