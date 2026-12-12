//! Persistent native session; platform snapshots remain opaque to this owner.
use crate::{DesktopDriver, WindowObservation, access::ApplicationAccess, error, ocr::WindowOcr};
use base64::{Engine, engine::general_purpose::STANDARD};
use computer_core::{Window, WindowBounds};
use pero_contracts::{computer_runtime::*, computer_use::*};
use std::{
    collections::{HashMap, HashSet},
    sync::Arc,
};
use uuid::Uuid;

fn reference() -> ComputerRef {
    Uuid::new_v4().to_string().try_into().unwrap()
}
struct Observation<S> {
    public: Arc<ComputerObservation>,
    native: S,
    bounds: Option<WindowBounds>,
}
#[derive(PartialEq, Eq)]
struct TreeProjection {
    max_nodes: ComputerNodeBudget,
    max_depth: ComputerDepthBudget,
    include_containers: bool,
}
struct WholeWindowBaseline {
    public: Arc<ComputerObservation>,
    projection: TreeProjection,
}
impl WholeWindowBaseline {
    fn delta(
        &self,
        base: &ComputerRef,
        projection: &TreeProjection,
        next: &mut ComputerObservation,
    ) -> Option<ComputerObservationDelta> {
        let old = &self.public;
        if old.id != *base
            || old.target != next.target
            || &self.projection != projection
            || old.truncated
            || next.truncated
        {
            return None;
        }
        let current_ids: HashSet<_> = next.elements.iter().map(|node| &node.id).collect();
        let element_order = old
            .elements
            .iter()
            .map(|node| &node.id)
            .ne(next.elements.iter().map(|node| &node.id))
            .then(|| next.elements.iter().map(|node| node.id.clone()).collect());
        let removed_element_ids = old
            .elements
            .iter()
            .filter(|node| !current_ids.contains(&node.id))
            .map(|node| node.id.clone())
            .collect();
        let previous: HashMap<_, _> = old.elements.iter().map(|node| (&node.id, node)).collect();
        next.elements
            .retain(|node| previous.get(&node.id).is_none_or(|old| *old != node));
        Some(ComputerObservationDelta {
            base_observation_id: base.clone(),
            removed_element_ids,
            element_order,
        })
    }
}
struct Observations<S> {
    window: Observation<S>,
    /// Expansions share the window observation id. Newer drills are last.
    drills: Vec<Observation<S>>,
}
impl<S> Observations<S> {
    fn basis(&self, target: &ComputerTargetRef, root: &ComputerSubtree) -> Option<&S> {
        self.drills
            .iter()
            .rev()
            .chain(std::iter::once(&self.window))
            .find(|observation| {
                observation.public.id == root.observation_id
                    && &observation.public.target == target
                    && observation
                        .public
                        .elements
                        .iter()
                        .any(|element| element.id == root.element_id)
            })
            .map(|observation| &observation.native)
    }
}
fn addressed_element(action: &ComputerAction) -> Option<&ComputerRef> {
    match &action.input {
        ComputerInput::SetValue { element_id, .. }
        | ComputerInput::SelectText { element_id, .. }
        | ComputerInput::PerformAction { element_id, .. } => Some(element_id),
        ComputerInput::Click { anchor, .. }
        | ComputerInput::TypeText { anchor, .. }
        | ComputerInput::Paste { anchor, .. }
        | ComputerInput::PressKey { anchor, .. }
        | ComputerInput::Scroll { anchor, .. }
        | ComputerInput::Move { anchor, .. }
        | ComputerInput::Hover { anchor, .. }
        | ComputerInput::Hold { anchor, .. } => match anchor {
            ComputerAnchor::Element { element_id } => Some(element_id),
            ComputerAnchor::Pixel { .. } => None,
        },
        ComputerInput::FocusWindow {} | ComputerInput::Drag { .. } => None,
    }
}
fn contains_element(observation: &ComputerObservation, id: &ComputerRef) -> bool {
    observation.elements.iter().any(|element| &element.id == id)
}
enum ObservationMode {
    Tree,
    Screenshot { recognize_text: bool },
}
pub struct ComputerRuntime<D: DesktopDriver> {
    driver: D,
    capabilities: ComputerCapabilities,
    targets: HashMap<ComputerRef, Window>,
    observations: HashMap<ComputerRef, Observations<D::Snapshot>>,
    // Public state remains available for a diff after a changed tree drops native handles.
    last_windows: HashMap<ComputerRef, WholeWindowBaseline>,
    ocr: WindowOcr,
    host_pid: i32,
    pub(crate) cancellation: crate::Cancellation,
}
impl<D: DesktopDriver> ComputerRuntime<D> {
    pub(crate) fn preview_frame(
        &self,
        target: &ComputerTargetRef,
        access: ApplicationAccess<'_>,
    ) -> Result<ComputerPreviewResponse, ComputerError> {
        let window = self.target(target, access)?;
        // A presentation frame uses the full-window capture policy and carries no input anchor.
        let frame = self
            .driver
            .observe(&window, &ComputerObserveOptions::default(), None)?;
        Ok(ComputerPreviewResponse::PreviewFrame {
            image: frame.image.ok().map(|image| ComputerImageContent {
                media_type: image.media_type,
                data: STANDARD.encode(image.bytes),
            }),
        })
    }

    pub(crate) fn inspect_pick(&self, point: [f64; 2]) -> Result<Option<PickHit>, ComputerError> {
        Ok(self.driver.inspect_pick(point)?.filter(|hit| hit.pid != self.host_pid))
    }

    /// Capture the window of a local user gesture without creating an agent target or anchor.
    pub(crate) fn appshot(&self, pid: i32, hit: Option<PickHit>) -> Result<ComputerAppshotResponse, ComputerError> {
        let resolve = || {
            let Some(hit) = hit else { return self.driver.focused_window(pid) };
            let stale = || error(ComputerErrorCode::TargetUnavailable,
                "The selected item moved. Point at it again.");
            if self.inspect_pick(hit.point)? != Some(hit) {
                return Err(stale());
            }
            self.driver.targets()?.into_iter()
                .find(|w| w.pid == pid && w.window_id == hit.window_id)
                .ok_or_else(stale)
        };
        let window = resolve()?;
        let observation = self
            .driver
            .observe(&window, &ComputerObserveOptions::default(), None)?;
        let image = observation.image.map_err(|status| {
            let (code, message) = match status {
                ComputerCaptureStatus::ScreenRecordingRequired => (
                    ComputerErrorCode::PermissionRequired,
                    "Allow Pero Computer Use in System Settings → Privacy & Security → Screen & System Audio Recording, then reopen Pero.",
                ),
                ComputerCaptureStatus::IncompleteScan => (
                    ComputerErrorCode::Failed,
                    "The window could not be checked for secure input. Open the item in its own window and select it again.",
                ),
                ComputerCaptureStatus::SecureContent => (
                    ComputerErrorCode::PermissionRequired,
                    "Appshot could not capture a window containing secure input.",
                ),
                _ => (ComputerErrorCode::TargetUnavailable, "Appshot could not capture this window."),
            };
            error(code, message)
        })?;
        if resolve()?.identity() != window.identity() {
            return Err(error(
                ComputerErrorCode::TargetUnavailable,
                "The focused window changed during Appshot. Try again.",
            ));
        }
        let mut seen = HashSet::new();
        let text: String = observation
            .elements
            .into_iter()
            .flat_map(|element| [Some(element.label), element.value].into_iter().flatten())
            .filter_map(|line| {
                let line = line.replace('\0', "");
                (!line.trim().is_empty() && seen.insert(line.clone())).then_some(line)
            })
            .collect::<Vec<_>>()
            .join("\n")
            .chars()
            .take(6000)
            .collect();
        Ok(ComputerAppshotResponse::Appshot {
            surface: self.driver.pick_surface(&observation.source),
            id: reference(),
            title: if window.title.is_empty() {
                window.name
            } else {
                window.title
            },
            image: ComputerImageContent {
                media_type: image.media_type,
                data: STANDARD.encode(image.bytes),
            },
            text,
        })
    }
    pub fn new(driver: D, host_pid: i32) -> Self {
        let actions = driver.actions();
        let observations = driver.observations();
        let environment = driver.environment();
        Self {
            driver,
            capabilities: ComputerCapabilities {
                protocol: ComputerProtocol::V1,
                runtime_id: reference(),
                environment,
                observations,
                actions,
            },
            targets: HashMap::new(),
            observations: HashMap::new(),
            last_windows: HashMap::new(),
            ocr: WindowOcr::default(),
            host_pid,
            cancellation: crate::Cancellation::default(),
        }
    }
    pub fn call(
        &mut self,
        thread: ComputerRef,
        request: ComputerRequest,
    ) -> Result<ComputerResponse, ComputerError> {
        self.call_with_access(thread, request, ApplicationAccess::Unrestricted)
    }

    pub(crate) fn call_with_access(
        &mut self,
        thread: ComputerRef,
        request: ComputerRequest,
        access: ApplicationAccess<'_>,
    ) -> Result<ComputerResponse, ComputerError> {
        match request {
            ComputerRequest::Status {} => Ok(ComputerResponse::Status {
                status: self.driver.status(),
            }),
            ComputerRequest::Targets {} => {
                let apps = self.driver.targets()?;
                let host_pid = self.host_pid;
                let targets = apps
                    .into_iter()
                    .filter(|app| {
                        app.pid != host_pid
                            && app.window_id != 0
                            && access.allows(&app.application_id)
                    })
                    .map(|app| self.remember(app))
                    .collect();
                Ok(ComputerResponse::Targets {
                    capabilities: self.capabilities.clone(),
                    targets,
                })
            }
            ComputerRequest::Open { application } => {
                access.require_open(&application)?;
                let (app, message) = self.driver.open(&application)?;
                let target = app
                    .filter(|app| app.pid != self.host_pid && access.allows(&app.application_id))
                    .map(|app| self.remember(app));
                Ok(ComputerResponse::Opened { target, message })
            }
            ComputerRequest::Observe { target, options } => {
                self.observe(thread, target, options, ObservationMode::Tree, access)
            }
            ComputerRequest::Screenshot {
                target,
                recognize_text,
                annotated,
            } => self.observe(
                thread,
                target,
                ComputerObserveOptions { annotated, ..Default::default() },
                ObservationMode::Screenshot { recognize_text },
                access,
            ),
            ComputerRequest::ReadOcr { screenshot_id } => {
                self.ocr.read(&thread, screenshot_id, access)
            }
            ComputerRequest::Act { action } => Ok(ComputerResponse::Receipt {
                receipt: self.act(&thread, action, access),
            }),
            ComputerRequest::Stop {} => {
                self.observations.remove(&thread);
                self.last_windows.remove(&thread);
                self.ocr.stop(&thread);
                Ok(ComputerResponse::Stopped {})
            }
            ComputerRequest::Receipt { .. } => Err(error(
                ComputerErrorCode::Unsupported,
                "Execution receipts are owned by the Desktop",
            )),
        }
    }
    fn remember(&mut self, app: Window) -> ComputerTarget {
        let id = self
            .targets
            .iter()
            .find(|(_, previous)| previous.identity() == app.identity())
            .map(|(id, _)| id.clone())
            .unwrap_or_else(reference);
        let target = ComputerTarget {
            reference: ComputerTargetRef {
                runtime_id: self.capabilities.runtime_id.clone(),
                target_id: id.clone(),
            },
            kind: ComputerTargetKind::Window,
            title: app.title.clone(),
            application: Some(app.name.clone()),
            application_id: (!app.application_id.is_empty()).then(|| app.application_id.clone()),
        };
        self.targets.insert(id, app);
        target
    }
    fn target(
        &self,
        target: &ComputerTargetRef,
        access: ApplicationAccess<'_>,
    ) -> Result<Window, ComputerError> {
        if target.runtime_id != self.capabilities.runtime_id {
            return Err(error(
                ComputerErrorCode::TargetUnavailable,
                "The native runtime restarted; list targets again",
            ));
        }
        let app = self.targets.get(&target.target_id).ok_or_else(|| {
            error(
                ComputerErrorCode::TargetUnavailable,
                "List and select a current target",
            )
        })?;
        access.require(&app.application_id)?;
        if app.pid == self.host_pid
            || !self
                .driver
                .targets()?
                .iter()
                .any(|live| live.identity() == app.identity())
        {
            return Err(error(
                ComputerErrorCode::TargetUnavailable,
                "The target window no longer belongs to this application",
            ));
        }
        Ok(app.clone())
    }
    fn observe(
        &mut self,
        thread: ComputerRef,
        target: ComputerTargetRef,
        options: ComputerObserveOptions,
        mode: ObservationMode,
        access: ApplicationAccess<'_>,
    ) -> Result<ComputerResponse, ComputerError> {
        let app = self.target(&target, access)?;
        if let Some(root) = &options.root
            && let Some(offset) = root.child_offset
            && matches!(mode, ObservationMode::Tree)
        {
            return self.page(&thread, &target, root, offset);
        }
        let basis = if let Some(root) = &options.root {
            Some(
                self.observations
                    .get(&thread)
                    .and_then(|current| current.basis(&target, root))
                    .ok_or_else(|| {
                        error(
                            ComputerErrorCode::StaleObservation,
                            "Expand a control from the latest observation or the current whole-window observation",
                        )
                    })?,
            )
        } else {
            None
        };
        let WindowObservation {
            source,
            bounds,
            elements,
            image,
            truncated,
        } = self.driver.observe(&app, &options, basis)?;
        let screenshot_only = !options.annotated && matches!(mode, ObservationMode::Screenshot { .. });
        let recognize_text = !matches!(
            mode,
            ObservationMode::Screenshot {
                recognize_text: false
            }
        ) && options.want_image
            && options.root.is_none();
        let capture_status = image
            .as_ref()
            .err()
            .copied()
            .unwrap_or(ComputerCaptureStatus::Captured);
        let image = image.ok();
        let screenshot = image.as_ref().map(|image| ComputerScreenshot {
            id: reference(),
            media_type: image.media_type,
            width: image.width,
            height: image.height,
        });
        let (ocr_status, recognized_text) = if !recognize_text {
            (ComputerOcrStatus::NotRequested, None)
        } else if let (Some(image), Some(screenshot)) = (&image, &screenshot) {
            if let Some(recognize) = self.driver.text_recognizer() {
                self.ocr.start(
                    &thread,
                    &screenshot.id,
                    &app.application_id,
                    recognize,
                    &image.bytes,
                )
            } else {
                (ComputerOcrStatus::Unsupported, None)
            }
        } else {
            (ComputerOcrStatus::NoImage, None)
        };
        // OCR and input coordinates always use the unmarked capture.
        let mut image = image;
        if options.annotated && let Some(frame) = image.as_mut() {
            frame.bytes = self.driver.annotate(&source, &elements, &frame.bytes)?;
        }
        let image = image.map(|image| ComputerImageContent {
            media_type: image.media_type,
            data: STANDARD.encode(image.bytes),
        });
        // A fresh tree keeps its annotation. The new frame updates the pixel token
        // and reuses that snapshot id instead of discarding the labeled controls.
        let reuse_id = screenshot_only
            .then(|| {
                self.observations.get(&thread).and_then(|current| {
                    (current.window.public.target == target
                        && current.window.bounds == bounds
                        && current.window.public.elements == elements
                        && !elements.is_empty())
                    .then(|| current.window.public.id.clone())
                })
            })
            .flatten();
        let mut observation = ComputerObservation {
            id: reuse_id.clone().unwrap_or_else(reference),
            target,
            elements: if screenshot_only && reuse_id.is_none() {
                Vec::new()
            } else {
                elements
            },
            screenshot,
            truncated,
        };
        if let Some(root) = &options.root
            && !screenshot_only
        {
            observation.id = root.observation_id.clone();
        }
        let public = Arc::new(observation.clone());
        let snapshot = Observation {
            public: public.clone(),
            native: source,
            bounds,
        };
        let delta = if screenshot_only {
            if reuse_id.is_some() {
                let mut current = self.observations.remove(&thread).unwrap();
                current.window = snapshot;
                self.observations.insert(thread, current);
            } else {
                self.observations.insert(
                    thread,
                    Observations {
                        window: snapshot,
                        drills: Vec::new(),
                    },
                );
            }
            None
        } else if options.root.is_some() {
            self.observations
                .get_mut(&thread)
                .unwrap()
                .drills
                .push(snapshot);
            None
        } else {
            let projection = TreeProjection {
                max_nodes: options.max_nodes,
                max_depth: options.max_depth,
                include_containers: options.include_containers,
            };
            let delta = self
                .last_windows
                .get(&thread)
                .filter(|_| !options.disable_diffing && !options.annotated)
                .and_then(|previous| {
                    let base = options
                        .since_observation_id
                        .as_ref()
                        .unwrap_or(&previous.public.id);
                    previous.delta(base, &projection, &mut observation)
                });
            self.last_windows
                .insert(thread.clone(), WholeWindowBaseline { public, projection });
            self.observations.insert(
                thread,
                Observations {
                    window: snapshot,
                    drills: Vec::new(),
                },
            );
            delta
        };
        let annotation = (!observation.elements.is_empty()).then(|| {
            computer_core::annotate_observation(
                &observation,
                computer_core::ObservationAnnotation {
                    delta_base: delta.as_ref().map(|delta| delta.base_observation_id.as_str()),
                    capture: Some(capture_status),
                    ocr: Some(ocr_status),
                    focus: None,
                    budget: computer_core::DEFAULT_BUDGET,
                },
            )
        });
        Ok(ComputerResponse::Observation {
            observation,
            image,
            capture_status: Some(capture_status),
            ocr_status: Some(ocr_status),
            recognized_text,
            delta,
            annotation,
        })
    }
    fn page(
        &self,
        thread: &ComputerRef,
        target: &ComputerTargetRef,
        root: &ComputerSubtree,
        offset: u32,
    ) -> Result<ComputerResponse, ComputerError> {
        let stored = self
            .observations
            .get(thread)
            .and_then(|current| {
                current
                    .drills
                    .iter()
                    .rev()
                    .chain(std::iter::once(&current.window))
                    .find(|observation| {
                        observation.public.id == root.observation_id
                            && observation.public.target == *target
                            && observation
                                .public
                                .elements
                                .iter()
                                .any(|element| element.id == root.element_id)
                    })
                    .map(|observation| observation.public.clone())
            })
            .ok_or_else(|| {
                error(
                    ComputerErrorCode::StaleObservation,
                    "Expand a control from the latest observation or the current whole-window observation",
                )
            })?;
        let annotation = computer_core::annotate_observation(
            &stored,
            computer_core::ObservationAnnotation {
                delta_base: None,
                capture: Some(ComputerCaptureStatus::NotRequested),
                ocr: Some(ComputerOcrStatus::NotRequested),
                focus: Some(computer_core::Focus {
                    element_id: root.element_id.as_str(),
                    child_offset: offset,
                }),
                budget: computer_core::DEFAULT_BUDGET,
            },
        );
        Ok(ComputerResponse::Observation {
            observation: (*stored).clone(),
            image: None,
            capture_status: Some(ComputerCaptureStatus::NotRequested),
            ocr_status: Some(ComputerOcrStatus::NotRequested),
            recognized_text: None,
            delta: None,
            annotation: Some(annotation),
        })
    }
    fn unchanged_tree(
        &mut self,
        thread: &ComputerRef,
        app: &Window,
        elements: &[ComputerElement],
        bounds: Option<WindowBounds>,
    ) -> bool {
        if elements.is_empty() {
            return self.driver.bounds(app) == bounds;
        }
        let mut options = ComputerObserveOptions::default();
        options.want_image = false;
        if let Some(previous) = self.last_windows.get(thread) {
            options.max_nodes = previous.projection.max_nodes;
            options.max_depth = previous.projection.max_depth;
            options.include_containers = previous.projection.include_containers;
        }
        self.driver
            .observe(app, &options, None)
            .is_ok_and(|live| live.elements == elements && live.bounds == bounds)
    }
    fn act(
        &mut self,
        thread: &ComputerRef,
        action: ComputerAction,
        access: ApplicationAccess<'_>,
    ) -> ComputerActionReceipt {
        let mut receipt = ComputerActionReceipt {
            request_id: action.request_id.clone(),
            target: action.target.clone(),
            observation_id: action.observation_id.clone(),
            outcome: ComputerActionOutcome::Executed { execution: None },
        };
        let Some(observations) = self.observations.remove(thread) else {
            receipt.outcome = ComputerActionOutcome::Rejected {
                error: error(
                    ComputerErrorCode::StaleObservation,
                    "Observe this target in the current conversation first",
                ),
            };
            return receipt;
        };
        let app = match self.target(&action.target, access) {
            Ok(app) => app,
            Err(error) => {
                self.observations.insert(thread.clone(), observations);
                receipt.outcome = ComputerActionOutcome::Rejected { error };
                return receipt;
            }
        };
        // Drill-ins share the window snapshot id. A new element uses the newest
        // expansion that contains it; every earlier element stays on that same id.
        let drill = addressed_element(&action).and_then(|id| {
            observations.drills.iter().rposition(|drill| {
                drill.public.id == action.observation_id && contains_element(&drill.public, id)
            })
        });
        if drill.is_none() && observations.window.public.id != action.observation_id {
            self.observations.insert(thread.clone(), observations);
            receipt.outcome = ComputerActionOutcome::Rejected {
                error: error(
                    ComputerErrorCode::StaleObservation,
                    "Observe the current target before acting",
                ),
            };
            return receipt;
        }
        let observation = drill
            .map(|index| &observations.drills[index])
            .unwrap_or(&observations.window);
        let action = match action
            .prepare(&observation.public, &self.capabilities)
            .map(|prepared| prepared.into_action())
        {
            Ok(action) => action,
            Err(error) => {
                self.observations.insert(thread.clone(), observations);
                receipt.outcome = ComputerActionOutcome::Rejected { error };
                return receipt;
            }
        };
        let current = self.driver.bounds(&app);
        if current != observation.bounds {
            receipt.outcome = ComputerActionOutcome::Rejected {
                error: error(
                    ComputerErrorCode::StaleObservation,
                    format!(
                        "The window moved or resized; observe again (observed {:?}, current {:?})",
                        observation.bounds, current
                    ),
                ),
            };
            return receipt;
        }
        let elements = observations.window.public.elements.clone();
        let bounds = observations.window.bounds;
        if !self.unchanged_tree(thread, &app, &elements, bounds) {
            receipt.outcome = ComputerActionOutcome::Rejected {
                error: error(
                    ComputerErrorCode::StaleObservation,
                    "The accessibility tree changed. Observe again before using element ids.",
                ),
            };
            return receipt;
        }
        let native = drill
            .map(|index| &observations.drills[index].native)
            .unwrap_or(&observations.window.native);
        if let Err(error) = self.driver.admit(native, &action) {
            self.observations.insert(thread.clone(), observations);
            receipt.outcome = ComputerActionOutcome::Rejected { error };
            return receipt;
        }
        let native = drill
            .map(|index| &observations.drills[index].native)
            .unwrap_or(&observations.window.native);
        // Input dispatch has begun. Any native failure is conservatively unknown.
        receipt.outcome = match self.driver.input(&app, native, action, &self.cancellation) {
            Ok(execution) => ComputerActionOutcome::Executed { execution },
            Err(error) => ComputerActionOutcome::Unknown { error },
        };
        if self.unchanged_tree(thread, &app, &elements, bounds) {
            self.observations.insert(thread.clone(), observations);
        }
        receipt
    }
}
