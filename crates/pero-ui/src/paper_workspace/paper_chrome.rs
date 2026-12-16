//! Shared Paper page frame and the destinations exposed to the Workbench sidebar.
use super::super::model::{WorkspacePlace, WorkspaceTab};
use super::PaperWorkspace;
use gpui_kit::{prelude::*, *};
use pero_theme::Chrome;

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
                .px(px(if wide { 32. } else { 16. }))
                .child(
                    div()
                        .w_full()
                        .max_w(px(1100.))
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
