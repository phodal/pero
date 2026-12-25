//! Shared Paper page frame and the destinations exposed to the Workbench sidebar.
use super::super::model::{WorkspacePlace, WorkspaceTab};
use super::PaperWorkspace;
use gpui_kit::{prelude::*, *};
use pero_theme::{ActionKind, Chrome, action_button};

const PAPER_PAGE_GUTTER: f32 = 32.;
const PAPER_PAGE_MAX: f32 = 1100.;
pub(super) const LIBRARY_INSPECTOR_MAX_FRACTION: f32 = 0.59;
// The grip is 4pt wide and the Library places 12pt on each side.
const LIBRARY_SPLIT_GAP: f32 = 28.;

fn fits_library_split(panel_width: f32, preferred_inspector: f32) -> bool {
    use super::layout_split::{LIBRARY_INSPECTOR_MIN, LIBRARY_LIST_MIN};
    let content = (panel_width - PAPER_PAGE_GUTTER * 2.).min(PAPER_PAGE_MAX);
    let inspector = preferred_inspector
        .min(content * LIBRARY_INSPECTOR_MAX_FRACTION)
        .max(LIBRARY_INSPECTOR_MIN);
    content >= LIBRARY_LIST_MIN + LIBRARY_SPLIT_GAP + inspector
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) enum PaperDestination {
    Library,
    Discover,
    Results,
    Programs,
    Bundle(String),
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct PaperSidebarItem {
    pub destination: PaperDestination,
    pub title: String,
    pub selected: bool,
}

impl PaperWorkspace {
    /// The native panel reports its visible bounds after Workbench/sidebar/pane layout.
    pub(crate) fn set_panel_size(&mut self, width: f32, height: f32, cx: &mut Context<Self>) {
        let was_split = self.library_split_fits();
        let resized = self.library_panel_width != width || self.reading_panel_height != height;
        self.library_panel_width = width;
        self.reading_panel_height = height;
        if (self.reading.is_none() && self.library_split_fits() != was_split)
            || (resized && self.reading.as_ref().is_some_and(|reading| reading.ontology_citation.is_some())) {
            cx.notify();
        }
    }

    pub(super) fn library_split_fits(&self) -> bool {
        fits_library_split(self.library_panel_width, self.split.library_inspector)
    }

    pub(super) fn paper_body(
        &self,
        beside: bool,
        search_beside: bool,
        library_split: bool,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        if let Some(failure) = self.ontology_citation_failure(cx) { return failure; }
        if let Some(reading) = &self.reading {
            return self.reading_with_hits(reading, beside, search_beside, cx);
        }
        let content =
            if let Some(record) = self.record.as_ref().filter(|_| !self.results_keep_list()) {
                let title = if let Some(report) = &record.report {
                    report.title.clone()
                } else if let Some(study) = &record.study {
                    study.question.clone()
                } else {
                    record.title.clone()
                };
                let chrome = Chrome::from_app(cx);
                let back = action_button(
                    "paper-back",
                    self.t(if self.return_results {
                        "paper.results"
                    } else {
                        "paper.back"
                    }),
                    ActionKind::Ghost,
                    chrome,
                    cx,
                )
                .on_click(cx.listener(|this, _, _, cx| this.close_focus(cx)));
                let header = paper_page_header(
                    "paper-record-heading",
                    title,
                    [back.into_any_element()],
                    chrome,
                );
                div()
                    .flex()
                    .flex_col()
                    .flex_1()
                    .min_h_0()
                    .min_w_0()
                    .child(header)
                    .child(self.record_body(cx))
                    .into_any_element()
            } else {
                let content = if self.is_library_home()
                    && self.loading
                    && self.library.papers.is_empty()
                    && self.error.is_none()
                {
                    self.library_skeleton(cx)
                } else {
                    match self.tab {
                        WorkspaceTab::Library => self.library_body(library_split, cx),
                        WorkspaceTab::Discover => self.discover_body(cx),
                        WorkspaceTab::Results => self.results_body(beside, cx),
                        WorkspaceTab::Programs => self.programs_body(beside, cx),
                    }
                };
                if self.is_library_home() || self.comparing {
                    let heading = if self.comparing {
                        let chrome = Chrome::from_app(cx);
                        let back = action_button(
                            "paper-back",
                            self.t("paper.back"),
                            ActionKind::Ghost,
                            chrome,
                            cx,
                        )
                        .on_click(cx.listener(|this, _, _, cx| this.close_focus(cx)));
                        paper_page_header(
                            "paper-compare-heading",
                            self.t("paper.compare.title"),
                            [back.into_any_element()],
                            chrome,
                        )
                    } else {
                        self.library_home_header(cx)
                    };
                    div()
                        .flex()
                        .flex_col()
                        .flex_1()
                        .min_h_0()
                        .min_w_0()
                        .child(heading)
                        .child(content)
                        .into_any_element()
                } else {
                    content
                }
            };
        paper_page_frame(content, beside, Chrome::from_app(cx))
    }

    pub(crate) fn sidebar_items(&self) -> Vec<PaperSidebarItem> {
        let active = if let Some(bundle) = &self.bundle {
            PaperDestination::Bundle(bundle.id.clone())
        } else if self.return_results {
            PaperDestination::Results
        } else {
            match self.tab {
                WorkspaceTab::Library => PaperDestination::Library,
                WorkspaceTab::Discover => PaperDestination::Discover,
                WorkspaceTab::Results => PaperDestination::Results,
                WorkspaceTab::Programs => PaperDestination::Programs,
            }
        };
        [
            (
                PaperDestination::Library,
                self.t("paper.home.library").to_string(),
            ),
            (
                PaperDestination::Discover,
                self.t("paper.discover").to_string(),
            ),
            (
                PaperDestination::Results,
                self.t("paper.results").to_string(),
            ),
            (
                PaperDestination::Programs,
                self.t("paper.programs").to_string(),
            ),
        ]
        .into_iter()
        .chain(self.library.bundles.iter().map(|bundle| {
            (
                PaperDestination::Bundle(bundle.id.clone()),
                bundle.title.clone(),
            )
        }))
        .map(|(destination, title)| PaperSidebarItem {
            selected: active == destination,
            destination,
            title,
        })
        .collect()
    }

    pub(crate) fn open_sidebar_destination(
        &mut self,
        destination: PaperDestination,
        cx: &mut Context<Self>,
    ) {
        let place = match destination {
            PaperDestination::Library => WorkspacePlace::Library,
            PaperDestination::Discover => WorkspacePlace::Discover,
            PaperDestination::Results => WorkspacePlace::Results,
            PaperDestination::Programs => WorkspacePlace::Programs,
            PaperDestination::Bundle(id) => {
                self.open_bundle(id, cx);
                return;
            }
        };
        if self.import_open {
            self.leave_import(cx);
            self.interrupt_link();
        }
        self.choose_place(place, cx);
    }
}

/// One title and optional page-specific actions. Shared paper destinations are
/// already present in the Workbench sidebar, never repeated in this header.
pub(super) fn paper_page_header(
    id: &'static str,
    title: impl Into<SharedString>,
    actions: impl IntoIterator<Item = AnyElement>,
    chrome: Chrome,
) -> AnyElement {
    let title = title.into();
    let actions = actions.into_iter().collect::<Vec<_>>();
    div()
        .id(id)
        .flex()
        .flex_wrap()
        .flex_shrink_0()
        .items_center()
        .justify_between()
        .gap(px(12.))
        .min_h(px(47.))
        .mb(px(22.))
        .child(
            div()
                .id("title")
                .role(Role::Heading)
                .aria_level(1)
                .aria_label(title.clone())
                .text_size(chrome.text(32.))
                .font_weight(FontWeight::SEMIBOLD)
                .child(title),
        )
        .when(!actions.is_empty(), |el| {
            el.child(
                div()
                    .flex()
                    .flex_wrap()
                    .items_center()
                    .gap(px(8.))
                    .children(actions),
            )
        })
        .into_any_element()
}

/// Constrain the document list, not the Workbench sidebar or PDF reader.
pub(super) fn paper_page_frame(content: AnyElement, wide: bool, chrome: Chrome) -> AnyElement {
    div()
        .flex()
        .flex_col()
        .flex_1()
        .min_h_0()
        .min_w_0()
        .items_center()
        .bg(chrome.palette.surface)
        .child(
            div()
                .w_full()
                .flex()
                .flex_col()
                .flex_1()
                .min_h_0()
                .min_w_0()
                .items_center()
                .px(px(if wide { PAPER_PAGE_GUTTER } else { 16. }))
                .child(
                    div()
                        .w_full()
                        .max_w(px(PAPER_PAGE_MAX))
                        .flex()
                        .flex_col()
                        .flex_1()
                        .min_h_0()
                        .min_w_0()
                        .pt(px(if wide { 32. } else { 22. }))
                        .child(content),
                ),
        )
        .into_any_element()
}

#[cfg(test)]
mod tests {
    use super::fits_library_split;

    #[test]
    fn library_preview_fits_the_real_panel_not_the_full_window() {
        // Default Workbench sidebar leaves 740pt of a 1,000pt window.
        assert!(!fits_library_split(740., 400.));
        // Default Preview needs its list, gutter and its own 400pt.
        assert!(!fits_library_split(851., 400.));
        assert!(fits_library_split(852., 400.));
        // Larger saved Preview widths fit only if the cap leaves room for the list.
        assert!(!fits_library_split(1000., 800.));
        assert!(fits_library_split(1180., 800.));
    }
}
