//! The Library landing resumes a recorded local reading place or offers import.
use super::super::model::{PaperRow, WorkspacePlace, author_line};
use super::super::reader_place::latest_library_place;
use super::PaperWorkspace;
use super::reader_session::stored_places;
use gpui_kit::{
    component::{
        Disableable, Icon,
        menu::{DropdownMenu, PopupMenuItem},
    },
    prelude::*,
    *,
};
use pero_theme::{
    ActionKind, Chrome, SPACE_8, SPACE_12, SPACE_16, TYPE_BODY, TYPE_CAPTION, action_button,
    empty_state_icon,
};

impl PaperWorkspace {
    pub(super) fn library_home_nav(&self, cx: &mut Context<Self>) -> AnyElement {
        let chrome = Chrome::from_app(cx);
        let workspace = cx.entity().downgrade();
        let research = [
            (WorkspacePlace::Results, self.t("paper.results").to_string()),
            (
                WorkspacePlace::Programs,
                self.t("paper.programs").to_string(),
            ),
        ];
        let collections = self
            .library
            .bundles
            .iter()
            .map(|bundle| (bundle.id.clone(), bundle.title.clone()))
            .collect::<Vec<_>>();
        let collections_workspace = workspace.clone();
        div()
            .id("paper-home-nav")
            .flex()
            .flex_wrap()
            .items_center()
            .justify_center()
            .flex_shrink_0()
            .gap(chrome.geo(SPACE_8))
            .px(chrome.geo(SPACE_12))
            .pb(chrome.geo(SPACE_8))
            .child(
                action_button(
                    "paper-home-library",
                    self.t("paper.library"),
                    ActionKind::Ghost,
                    chrome,
                    cx,
                )
                .on_click(
                    cx.listener(|this, _, _, cx| this.choose_place(WorkspacePlace::Library, cx)),
                ),
            )
            .child(
                action_button(
                    "paper-home-discover",
                    self.t("paper.discover"),
                    ActionKind::Ghost,
                    chrome,
                    cx,
                )
                .on_click(
                    cx.listener(|this, _, _, cx| this.choose_place(WorkspacePlace::Discover, cx)),
                ),
            )
            .child(
                action_button(
                    "paper-home-research",
                    self.t("paper.home.research"),
                    ActionKind::Ghost,
                    chrome,
                    cx,
                )
                .dropdown_menu(move |menu, _, _| {
                    research
                        .clone()
                        .into_iter()
                        .fold(menu, |menu, (place, title)| {
                            let workspace = workspace.clone();
                            menu.item(PopupMenuItem::new(title).on_click(move |_, _, cx| {
                                let _ =
                                    workspace.update(cx, |this, cx| this.choose_place(place, cx));
                            }))
                        })
                }),
            )
            .when(!collections.is_empty(), |element| {
                element.child(
                    action_button(
                        "paper-home-collections",
                        self.t("paper.nav.collections"),
                        ActionKind::Ghost,
                        chrome,
                        cx,
                    )
                    .dropdown_menu(move |menu, _, _| {
                        collections.iter().fold(menu, |menu, (id, title)| {
                            let id = id.clone();
                            let workspace = collections_workspace.clone();
                            menu.item(PopupMenuItem::new(title.clone()).on_click(
                                move |_, _, cx| {
                                    let _ = workspace
                                        .update(cx, |this, cx| this.open_bundle(id.clone(), cx));
                                },
                            ))
                        })
                    }),
                )
            })
            .into_any_element()
    }

    pub(super) fn library_continue(
        &self,
        rows: &[PaperRow<'_>],
        cx: &mut Context<Self>,
    ) -> Option<AnyElement> {
        let pin = latest_library_place(&stored_places(), |id| {
            rows.iter().any(|row| row.paper.id == id)
        })?;
        let paper = rows.iter().find(|row| row.paper.id == pin.paper_id)?.paper;
        let chrome = Chrome::from_app(cx);
        let authors = author_line(&paper.authors, self.t("paper.authors.et_al"));
        let page = self
            .t("paper.home.page")
            .replace("{n}", &pin.page.to_string());
        let description = if authors.is_empty() {
            page
        } else {
            format!("{authors} · {page}")
        };
        #[cfg(feature = "native-probe")]
        let probe = Some(self.probe_bounds.probe("library-resume".into()));
        #[cfg(not(feature = "native-probe"))]
        let probe = None::<AnyElement>;
        Some(
            div()
                .relative()
                .children(probe)
                .id("paper-home-continue")
                .flex()
                .flex_wrap()
                .flex_shrink_0()
                .items_center()
                .justify_between()
                .gap(chrome.geo(SPACE_12))
                .mx(chrome.geo(SPACE_16))
                .mb(chrome.geo(SPACE_12))
                .p(chrome.geo(SPACE_16))
                .rounded(px(8.))
                .border_1()
                .border_color(chrome.palette.border)
                .bg(chrome.palette.surface_muted)
                .child(
                    Icon::default()
                        .path(pero_chat_ui::assets::UiIcon::File.path())
                        .text_color(chrome.palette.accent_text),
                )
                .child(
                    div()
                        .flex_1()
                        .min_w(px(140.))
                        .flex()
                        .flex_col()
                        .gap(chrome.geo(SPACE_8))
                        .child(
                            div()
                                .text_size(chrome.text(TYPE_CAPTION))
                                .text_color(chrome.palette.text_muted)
                                .child(self.t("paper.home.last_read")),
                        )
                        .child(
                            div()
                                .text_size(chrome.text(TYPE_BODY))
                                .font_weight(FontWeight::SEMIBOLD)
                                .whitespace_normal()
                                .child(paper.title.clone()),
                        )
                        .child(
                            div()
                                .text_size(chrome.text(TYPE_CAPTION))
                                .text_color(chrome.palette.text_muted)
                                .whitespace_normal()
                                .child(description),
                        ),
                )
                .child(
                    action_button(
                        "paper-home-resume",
                        self.t("paper.home.continue"),
                        ActionKind::Primary,
                        chrome,
                        cx,
                    )
                    .on_click(cx.listener(move |this, _, _, cx| {
                        this.open_pinned_page(pin.clone(), true, cx)
                    })),
                )
                .into_any_element(),
        )
    }

    pub(super) fn library_first_import(&self, cx: &mut Context<Self>) -> AnyElement {
        let chrome = Chrome::from_app(cx);
        #[cfg(feature = "native-probe")]
        let probe = Some(self.probe_bounds.probe("library-first-import".into()));
        #[cfg(not(feature = "native-probe"))]
        let probe = None::<AnyElement>;
        div()
            .relative()
            .children(probe)
            .id("paper-home-first-import")
            .flex()
            .flex_col()
            .items_center()
            .mx(chrome.geo(SPACE_16))
            .pb(chrome.geo(SPACE_16))
            .rounded(px(8.))
            .border_1()
            .border_color(chrome.palette.border)
            .bg(chrome.palette.surface_muted)
            .child(empty_state_icon(
                "icons/file.svg",
                self.t("paper.home.first_paper"),
                Some(self.t("paper.home.import_hint").into()),
                chrome,
            ))
            .child(
                div()
                    .flex()
                    .flex_wrap()
                    .items_center()
                    .justify_center()
                    .gap(chrome.geo(SPACE_8))
                    .child(
                        action_button(
                            "paper-home-choose-pdf",
                            self.t("paper.home.choose_pdf"),
                            ActionKind::Primary,
                            chrome,
                            cx,
                        )
                        .disabled(self.importing)
                        .on_click(cx.listener(|this, _, _, cx| this.choose_pdf(cx))),
                    )
                    .child(
                        action_button(
                            "paper-home-paste-link",
                            self.t("paper.home.paste_link"),
                            ActionKind::Ghost,
                            chrome,
                            cx,
                        )
                        .disabled(self.importing)
                        .on_click(cx.listener(|this, _, _, cx| {
                            this.import_error = None;
                            this.enter_link_import(cx);
                            cx.notify();
                        })),
                    ),
            )
            .into_any_element()
    }
}
