//! Draggable library and search column widths, matching web Split defaults.
use super::PaperWorkspace;
use gpui::{canvas, prelude::*, *};

pub(super) const LIBRARY_SPLIT_COLLAPSE: f32 = 940.;
pub(super) const LIBRARY_INSPECTOR_DEFAULT: f32 = 400.;
pub(super) const LIBRARY_INSPECTOR_MIN: f32 = 320.;
pub(super) const LIBRARY_LIST_MIN: f32 = 360.;

pub(super) const SEARCH_SPLIT_COLLAPSE: f32 = 640.;
pub(super) const SEARCH_PREVIEW_DEFAULT: f32 = 420.;
pub(super) const SEARCH_PREVIEW_MIN: f32 = 280.;
pub(super) const READING_COLUMN_MIN: f32 = 320.;
pub(super) const RESEARCH_RECORDS_MIN: f32 = 300.;

const GRIP_PX: f32 = 4.;

#[derive(Clone, Copy, PartialEq, Eq)]
#[repr(u8)]
pub(super) enum PaperResizeSplit {
    LibraryInspector,
    SearchPreview,
}

#[derive(Clone, Copy)]
pub(super) struct PaperSplitDrag {
    split: PaperResizeSplit,
    start_x: f32,
    start_width: f32,
}

#[derive(Clone, Copy)]
pub(super) struct PaperSplitLayout {
    pub library_inspector: f32,
    pub search_preview: f32,
    pub drag: Option<PaperSplitDrag>,
}

impl Default for PaperSplitLayout {
    fn default() -> Self {
        Self {
            library_inspector: LIBRARY_INSPECTOR_DEFAULT,
            search_preview: SEARCH_PREVIEW_DEFAULT,
            drag: None,
        }
    }
}

impl PaperWorkspace {
    pub(super) fn split_handle(&self, split: PaperResizeSplit, cx: &mut Context<Self>) -> AnyElement {
        let chrome = pero_theme::Chrome::from_app(cx);
        let (label, width, default) = match split {
            PaperResizeSplit::LibraryInspector => (
                self.t("paper.resize.library_inspector"),
                self.split.library_inspector,
                LIBRARY_INSPECTOR_DEFAULT,
            ),
            PaperResizeSplit::SearchPreview => (
                self.t("paper.resize.search_preview"),
                self.split.search_preview,
                SEARCH_PREVIEW_DEFAULT,
            ),
        };
        div()
            .id(match split {
                PaperResizeSplit::LibraryInspector => "paper-split-library",
                PaperResizeSplit::SearchPreview => "paper-split-search",
            })
            .flex_shrink_0()
            .w(px(GRIP_PX))
            .h_full()
            .cursor(CursorStyle::ResizeLeftRight)
            .role(Role::Splitter)
            .aria_label(label)
            .aria_numeric_value(width.into())
            .child(
                div()
                    .absolute()
                    .right_0()
                    .top_0()
                    .w(px(1.))
                    .h_full()
                    .bg(chrome.palette.border),
            )
            .on_mouse_down(MouseButton::Left, cx.listener(move |this, event: &MouseDownEvent, _, cx| {
                let x: f32 = event.position.x.into();
                let start_width = match split {
                    PaperResizeSplit::LibraryInspector => this.split.library_inspector,
                    PaperResizeSplit::SearchPreview => this.split.search_preview,
                };
                if event.click_count == 2 {
                    match split {
                        PaperResizeSplit::LibraryInspector => this.split.library_inspector = default,
                        PaperResizeSplit::SearchPreview => this.split.search_preview = default,
                    }
                    cx.notify();
                    return;
                }
                this.split.drag = Some(PaperSplitDrag { split, start_x: x, start_width });
                cx.stop_propagation();
                cx.notify();
            }))
            .into_any_element()
    }

    pub(super) fn split_drag_layer(&self, viewport_w: f32, records_beside: bool, cx: &mut Context<Self>) -> AnyElement {
        if self.split.drag.is_none() {
            return div().into_any_element();
        }
        let owner = cx.entity().downgrade();
        canvas(|_, _, _| (), move |_, _, window, _| {
            let move_owner = owner.clone();
            let viewport = viewport_w;
            let records = records_beside;
            window.on_mouse_event(move |event: &MouseMoveEvent, phase, _, cx| {
                if !phase.capture() {
                    return;
                }
                let _ = move_owner.update(cx, |this, cx| {
                    this.resize_split_at(f32::from(event.position.x), viewport, records, false, cx);
                    cx.stop_propagation();
                });
            });
            let up_owner = owner.clone();
            let records = records_beside;
            window.on_mouse_event(move |event: &MouseUpEvent, phase, _, cx| {
                if !phase.capture() || event.button != MouseButton::Left {
                    return;
                }
                let _ = up_owner.update(cx, |this, cx| {
                    this.resize_split_at(f32::from(event.position.x), viewport, records, true, cx);
                    cx.stop_propagation();
                });
            });
        })
        .absolute()
        .size_full()
        .into_any_element()
    }

    fn resize_split_at(&mut self, x: f32, viewport_w: f32, records_beside: bool, released: bool, cx: &mut Context<Self>) {
        let Some(drag) = self.split.drag else {
            return;
        };
        let delta = x - drag.start_x;
        match drag.split {
            PaperResizeSplit::LibraryInspector => {
                self.split.library_inspector = clamp_library_inspector(drag.start_width + delta, viewport_w);
            }
            PaperResizeSplit::SearchPreview => {
                self.split.search_preview = clamp_search_preview(drag.start_width + delta, viewport_w, records_beside);
            }
        }
        if released {
            self.split.drag = None;
        }
        cx.notify();
    }
}

pub(super) fn clamp_library_inspector(width: f32, viewport: f32) -> f32 {
    let max = (viewport - LIBRARY_LIST_MIN - GRIP_PX).max(LIBRARY_INSPECTOR_MIN);
    width.clamp(LIBRARY_INSPECTOR_MIN, max)
}

pub(super) fn clamp_search_preview(width: f32, viewport: f32, records_beside: bool) -> f32 {
    let reserved = READING_COLUMN_MIN
        + GRIP_PX
        + if records_beside { RESEARCH_RECORDS_MIN + GRIP_PX } else { 0. };
    let max = (viewport - reserved).max(SEARCH_PREVIEW_MIN);
    width.clamp(SEARCH_PREVIEW_MIN, max)
}