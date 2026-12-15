//! Draggable library and search column widths, matching web Split defaults.
use super::PaperWorkspace;
use gpui::{canvas, prelude::*, *};
use pero_contracts::workbench::PaperWorkspaceLayout;

pub(crate) struct PaperSplitPersist(pub PaperWorkspaceLayout);

pub(super) const LIBRARY_SPLIT_COLLAPSE: f32 = 940.;
pub(super) const LIBRARY_INSPECTOR_DEFAULT: f32 = 400.;
pub(super) const LIBRARY_INSPECTOR_MIN: f32 = 320.;
pub(super) const LIBRARY_LIST_MIN: f32 = 360.;

pub(super) const SEARCH_SPLIT_COLLAPSE: f32 = 640.;
pub(super) const SEARCH_PREVIEW_DEFAULT: f32 = 420.;
pub(super) const SEARCH_PREVIEW_MIN: f32 = 280.;
pub(super) const READING_SPLIT_COLLAPSE: f32 = 760.;
pub(super) const READING_COLUMN_MIN: f32 = 320.;
pub(super) const RESEARCH_RECORDS_DEFAULT: f32 = 384.;
pub(super) const RESEARCH_RECORDS_MIN: f32 = 300.;

const GRIP_PX: f32 = 4.;

#[derive(Clone, Copy, PartialEq, Eq)]
#[repr(u8)]
pub(super) enum PaperResizeSplit {
    LibraryInspector,
    SearchPreview,
    ResearchRecords,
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
    pub research_records: f32,
    pub drag: Option<PaperSplitDrag>,
}

impl Default for PaperSplitLayout {
    fn default() -> Self {
        Self::from_workbench(&PaperWorkspaceLayout::default())
    }
}

impl PaperSplitLayout {
    pub(super) fn from_workbench(layout: &PaperWorkspaceLayout) -> Self {
        let layout = layout.normalized();
        Self {
            library_inspector: f32::from(layout.library_inspector),
            search_preview: f32::from(layout.search_preview),
            research_records: f32::from(layout.research_records),
            drag: None,
        }
    }

    fn to_workbench_layout(self) -> PaperWorkspaceLayout {
        PaperWorkspaceLayout {
            library_inspector: self.library_inspector.round() as u16,
            search_preview: self.search_preview.round() as u16,
            research_records: self.research_records.round() as u16,
        }
        .normalized()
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
            PaperResizeSplit::ResearchRecords => (
                self.t("paper.resize.research_records"),
                self.split.research_records,
                RESEARCH_RECORDS_DEFAULT,
            ),
        };
        div()
            .id(match split {
                PaperResizeSplit::LibraryInspector => "paper-split-library",
                PaperResizeSplit::SearchPreview => "paper-split-search",
                PaperResizeSplit::ResearchRecords => "paper-split-records",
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
                    PaperResizeSplit::ResearchRecords => this.split.research_records,
                };
                if event.click_count == 2 {
                    match split {
                        PaperResizeSplit::LibraryInspector => this.split.library_inspector = default,
                        PaperResizeSplit::SearchPreview => this.split.search_preview = default,
                        PaperResizeSplit::ResearchRecords => this.split.research_records = default,
                    }
                    this.persist_split(cx);
                    cx.notify();
                    return;
                }
                this.split.drag = Some(PaperSplitDrag { split, start_x: x, start_width });
                cx.stop_propagation();
                cx.notify();
            }))
            .into_any_element()
    }

    pub(super) fn split_drag_layer(&self, viewport_w: f32, _records_beside: bool, cx: &mut Context<Self>) -> AnyElement {
        if self.split.drag.is_none() {
            return div().into_any_element();
        }
        let owner = cx.entity().downgrade();
        canvas(|_, _, _| (), move |_, _, window, _| {
            let move_owner = owner.clone();
            let viewport = viewport_w;
            window.on_mouse_event(move |event: &MouseMoveEvent, phase, _, cx| {
                if !phase.capture() {
                    return;
                }
                let _ = move_owner.update(cx, |this, cx| {
                    this.resize_split_at(f32::from(event.position.x), viewport, false, cx);
                    cx.stop_propagation();
                });
            });
            let up_owner = owner.clone();
            window.on_mouse_event(move |event: &MouseUpEvent, phase, _, cx| {
                if !phase.capture() || event.button != MouseButton::Left {
                    return;
                }
                let _ = up_owner.update(cx, |this, cx| {
                    this.resize_split_at(f32::from(event.position.x), viewport, true, cx);
                    cx.stop_propagation();
                });
            });
        })
        .absolute()
        .size_full()
        .into_any_element()
    }

    fn resize_split_at(&mut self, x: f32, viewport_w: f32, released: bool, cx: &mut Context<Self>) {
        let Some(drag) = self.split.drag else {
            return;
        };
        let delta = x - drag.start_x;
        let search_beside = self.search_split_beside(viewport_w);
        let records_beside = self.records_split_beside(viewport_w);
        match drag.split {
            PaperResizeSplit::LibraryInspector => {
                self.split.library_inspector = clamp_library_inspector(drag.start_width + delta, viewport_w);
            }
            PaperResizeSplit::SearchPreview => {
                let records = if records_beside { self.split.research_records + GRIP_PX } else { 0. };
                self.split.search_preview = clamp_search_preview(drag.start_width + delta, viewport_w, records);
            }
            PaperResizeSplit::ResearchRecords => {
                let search = if search_beside { self.split.search_preview + GRIP_PX } else { 0. };
                self.split.research_records = clamp_research_records(drag.start_width - delta, viewport_w, search);
            }
        }
        if released {
            self.split.drag = None;
            self.persist_split(cx);
        }
        cx.notify();
    }

    pub(super) fn sync_split_viewport(&mut self, viewport_w: f32, cx: &mut Context<Self>) {
        if self.split.drag.is_some() {
            return;
        }
        let records_beside = self.records_split_beside(viewport_w);
        let search_beside = self.search_split_beside(viewport_w);
        let records = if records_beside {
            self.split.research_records + GRIP_PX
        } else {
            0.
        };
        let search = if search_beside {
            self.split.search_preview + GRIP_PX
        } else {
            0.
        };
        let library = clamp_library_inspector(self.split.library_inspector, viewport_w);
        let search_preview = clamp_search_preview(self.split.search_preview, viewport_w, records);
        let research_records = clamp_research_records(self.split.research_records, viewport_w, search);
        if library == self.split.library_inspector
            && search_preview == self.split.search_preview
            && research_records == self.split.research_records
        {
            return;
        }
        self.split.library_inspector = library;
        self.split.search_preview = search_preview;
        self.split.research_records = research_records;
        cx.notify();
    }

    fn persist_split(&self, cx: &mut Context<Self>) {
        cx.emit(PaperSplitPersist(self.split.to_workbench_layout()));
    }

    fn search_split_beside(&self, viewport_w: f32) -> bool {
        viewport_w >= SEARCH_SPLIT_COLLAPSE && self.hit_preview && self.hits.is_some()
    }

    fn records_split_beside(&self, viewport_w: f32) -> bool {
        viewport_w >= READING_SPLIT_COLLAPSE && self.records_open
    }
}

pub(super) fn clamp_library_inspector(width: f32, viewport: f32) -> f32 {
    let max = (viewport - LIBRARY_LIST_MIN - GRIP_PX).max(LIBRARY_INSPECTOR_MIN);
    width.clamp(LIBRARY_INSPECTOR_MIN, max)
}

pub(super) fn clamp_search_preview(width: f32, viewport: f32, records_reserved: f32) -> f32 {
    let reserved = READING_COLUMN_MIN + GRIP_PX + records_reserved;
    let max = (viewport - reserved).max(SEARCH_PREVIEW_MIN);
    width.clamp(SEARCH_PREVIEW_MIN, max)
}

pub(super) fn clamp_research_records(width: f32, viewport: f32, search_reserved: f32) -> f32 {
    let reserved = READING_COLUMN_MIN + GRIP_PX + search_reserved;
    let max = (viewport - reserved).max(RESEARCH_RECORDS_MIN);
    width.clamp(RESEARCH_RECORDS_MIN, max)
}