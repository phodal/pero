//! Paper's Library landing: one real saved place, then the catalog or first import.
use super::super::model::{
    PaperRow, PinnedPage, WorkspacePlace, WorkspaceTab, author_line, parse_png, pdf_document_path,
    pinned_document_matches,
};
use super::super::pdf_page::pdf_page_image_path;
use super::super::reader_place::latest_library_place;
use super::PaperWorkspace;
use super::{import::ImportMode, reader_session::stored_places};
use gpui_kit::{
    component::{
        Disableable, Icon,
        button::{Button, ButtonCustomVariant, ButtonVariants},
        menu::{DropdownMenu, PopupMenuItem},
    },
    prelude::*,
    *,
};
use pero_chat_ui::assets::UiIcon;
use pero_theme::{ActionKind, Chrome, TYPE_CAPTION, action_button, segmented_option};
use std::sync::Arc;

pub(super) struct LibraryThumb {
    pin: PinnedPage,
    image: Option<Arc<Image>>,
}

impl PaperWorkspace {
    pub(crate) fn is_library_home(&self) -> bool {
        self.tab == WorkspaceTab::Library
            && self.reading.is_none()
            && self.record.is_none()
            && !self.import_open
            && !self.comparing
            && self.bundle.is_none()
    }

    pub(super) fn ensure_library_thumb(&mut self, cx: &mut Context<Self>) {
        if !self.is_library_home()
            || self.preview.is_some()
            || self.searching
            || self.hits.is_some()
        {
            return;
        }
        let pin = latest_library_place(&stored_places(), |id| {
            self.library.papers.iter().any(|paper| paper.id == id)
        });
        if self.library_thumb.as_ref().map(|thumb| &thumb.pin) == pin.as_ref() {
            return;
        }
        let Some(pin) = pin else {
            self.library_thumb = None;
            return;
        };
        let Some(document_path) = pdf_document_path(&pin.document_id) else {
            return;
        };
        let Some(page_path) = pdf_page_image_path(&pin.document_id, pin.page) else {
            return;
        };
        self.library_thumb = Some(LibraryThumb {
            pin: pin.clone(),
            image: None,
        });
        let apps = crate::native::apps();
        cx.spawn(async move |this, cx| {
            let requested = pin.clone();
            let image = cx
                .background_executor()
                .spawn(async move {
                    let document = apps
                        .app_api("paper-agent", "GET", &document_path, Vec::new())
                        .ok()?;
                    if !pinned_document_matches(&document, &requested) {
                        return None;
                    }
                    let bytes = apps
                        .app_api("paper-agent", "GET", &page_path, Vec::new())
                        .ok()?;
                    let png = parse_png(&bytes).ok()?;
                    Some(Arc::new(Image::from_bytes(ImageFormat::Png, png)))
                })
                .await;
            let _ = this.update(cx, |this, cx| {
                if let Some(thumb) = this.library_thumb.as_mut().filter(|thumb| thumb.pin == pin) {
                    thumb.image = image;
                    cx.notify();
                }
            });
        })
        .detach();
    }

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
        let refresh = self.t("paper.refresh");
        let selected_fill = if chrome.dark {
            chrome.palette.accent_soft
        } else {
            rgb(0xe6f1f2).into()
        };
        let selected_ink = if chrome.dark {
            chrome.palette.accent_text
        } else {
            rgb(0x00696f).into()
        };
        #[cfg(all(feature = "native-shell", target_os = "macos"))]
        let shared_workspace = self.t("nav.research_workspace").to_string();
        #[cfg(all(feature = "native-shell", target_os = "macos"))]
        let open_workspace = self.t("paper.library.open_research_workspace");
        div()
            .id("paper-home-nav")
            .flex()
            .items_center()
            .justify_center()
            .flex_shrink_0()
            .w_full()
            .h(px(51.))
            .gap(px(8.))
            .px(px(12.))
            .border_b_1()
            .border_color(chrome.palette.border.opacity(0.55))
            .bg(chrome.palette.bg)
            .child(
                segmented_option(
                    "paper-home-library",
                    self.t("paper.home.library"),
                    true,
                    chrome,
                    cx,
                )
                .custom(
                    ButtonCustomVariant::new(cx)
                        .color(selected_fill)
                        .foreground(selected_ink)
                        .hover(selected_fill)
                        .active(selected_fill),
                )
                .icon(Icon::default().path(UiIcon::BookOpenText.path()))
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
                .icon(Icon::default().path(UiIcon::Search.path()))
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
                .icon(Icon::default().path(UiIcon::FlaskConical.path()))
                .dropdown_menu(move |menu, _, _| {
                    let menu = research
                        .clone()
                        .into_iter()
                        .fold(menu, |menu, (place, title)| {
                            let workspace = workspace.clone();
                            menu.item(PopupMenuItem::new(title).on_click(move |_, _, cx| {
                                let _ =
                                    workspace.update(cx, |this, cx| this.choose_place(place, cx));
                            }))
                        });
                    let menu = collections.iter().fold(menu, |menu, (id, title)| {
                        let workspace = workspace.clone();
                        let id = id.clone();
                        menu.item(PopupMenuItem::new(title.clone()).on_click(move |_, _, cx| {
                            let _ =
                                workspace.update(cx, |this, cx| this.open_bundle(id.clone(), cx));
                        }))
                    });
                    #[cfg(all(feature = "native-shell", target_os = "macos"))]
                    let menu = {
                        let title = shared_workspace.clone();
                        menu.item(PopupMenuItem::new(open_workspace).on_click(
                            move |_, window, cx| {
                                crate::native_shell::open(title.clone(), window, cx);
                            },
                        ))
                    };
                    let workspace = workspace.clone();
                    menu.separator()
                        .item(PopupMenuItem::new(refresh).on_click(move |_, _, cx| {
                            let _ = workspace.update(cx, |this, cx| this.refresh(cx));
                        }))
                }),
            )
            .into_any_element()
    }

    pub(super) fn library_home_header(&self, cx: &mut Context<Self>) -> AnyElement {
        let chrome = Chrome::from_app(cx);
        div()
            .flex()
            .items_center()
            .justify_between()
            .gap(px(12.))
            .min_h(px(47.))
            .mb(px(22.))
            .child(
                div()
                    .text_size(px(32.))
                    .font_weight(FontWeight::SEMIBOLD)
                    .child(self.t("paper.home.library")),
            )
            .when(
                !self.library_loaded || !self.library.papers.is_empty(),
                |el| {
                    el.child(
                        action_button(
                            "paper-home-import",
                            self.t("paper.home.import"),
                            ActionKind::Ghost,
                            chrome,
                            cx,
                        )
                        .h(px(35.))
                        .border_color(chrome.palette.border.opacity(0.75))
                        .icon(Icon::default().path(UiIcon::Plus.path()))
                        .on_click(cx.listener(|this, _, _, cx| {
                            this.enter_import(cx);
                            this.import_mode = ImportMode::Find;
                            this.import_error = None;
                            cx.notify();
                        })),
                    )
                },
            )
            .into_any_element()
    }

    pub(super) fn library_continue(
        &self,
        rows: &[PaperRow<'_>],
        cx: &mut Context<Self>,
    ) -> Option<AnyElement> {
        let thumb = self.library_thumb.as_ref()?;
        let pin = thumb.pin.clone();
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
                .min_h(px(149.))
                .gap(px(21.))
                .mb(px(30.))
                .px(px(21.))
                .py(px(17.))
                .rounded(px(11.))
                .border_1()
                .border_color(chrome.palette.border.opacity(0.56))
                .bg(chrome.palette.accent_soft.opacity(0.42))
                .child(
                    div()
                        .w(px(90.))
                        .h(px(113.))
                        .flex_shrink_0()
                        .rounded(px(3.))
                        .border_1()
                        .border_color(chrome.palette.border.opacity(0.72))
                        .bg(chrome.palette.surface)
                        .overflow_hidden()
                        .flex()
                        .items_center()
                        .justify_center()
                        .when_some(thumb.image.clone(), |el, image| {
                            el.child(img(image).size_full().object_fit(ObjectFit::Contain))
                        })
                        .when(thumb.image.is_none(), |el| {
                            el.child(
                                Icon::default()
                                    .path(UiIcon::File.path())
                                    .text_color(chrome.palette.accent_text),
                            )
                        }),
                )
                .child(
                    div()
                        .flex_1()
                        .min_w(px(126.))
                        .flex()
                        .flex_col()
                        .gap(px(7.))
                        .child(
                            div()
                                .flex()
                                .items_center()
                                .gap(px(6.))
                                .text_size(px(13.))
                                .text_color(chrome.palette.accent_text)
                                .child(Icon::default().path(UiIcon::Clock.path()).size(px(15.)))
                                .child(self.t("paper.home.last_read")),
                        )
                        .child(
                            div()
                                .text_size(px(21.))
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
                    library_primary(
                        "paper-home-resume",
                        self.t("paper.home.continue"),
                        chrome,
                        cx,
                    )
                    .h(px(37.))
                    .child(Icon::default().path(UiIcon::ArrowRight.path()))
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
            .justify_center()
            .min_h(px(332.))
            .gap(px(10.))
            .p(px(12.))
            .rounded(px(12.))
            .border_1()
            .border_dashed()
            .border_color(chrome.palette.border)
            .bg(chrome.palette.bg.opacity(0.54))
            .child(
                img(first_import_illustration(chrome.dark))
                    .size(px(64.))
                    .mb(px(9.)),
            )
            .child(
                div()
                    .text_size(px(20.))
                    .font_weight(FontWeight::SEMIBOLD)
                    .child(self.t("paper.home.first_paper")),
            )
            .child(
                div()
                    .text_size(px(14.))
                    .text_color(chrome.palette.text_muted)
                    .text_center()
                    .whitespace_normal()
                    .mb(px(7.))
                    .child(self.t("paper.home.import_hint")),
            )
            .child(
                div()
                    .flex()
                    .flex_wrap()
                    .items_center()
                    .justify_center()
                    .gap(px(10.))
                    .child(
                        library_primary(
                            "paper-home-choose-pdf",
                            self.t("paper.home.choose_pdf"),
                            chrome,
                            cx,
                        )
                        .h(px(37.))
                        .icon(Icon::default().path(UiIcon::File.path()))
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
                        .h(px(37.))
                        .border_color(chrome.palette.border.opacity(0.75))
                        .icon(Icon::default().path(UiIcon::ExternalLink.path()))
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

/// The reviewed light Paper landing uses one primary action; dark continues to use Workbench contrast tokens.
fn library_primary(id: &'static str, label: &'static str, chrome: Chrome, cx: &App) -> Button {
    let action = action_button(id, label, ActionKind::Primary, chrome, cx).h(px(37.));
    if chrome.dark {
        return action;
    }
    let fill = rgb(0x0a7980).into();
    action
        .custom(
            ButtonCustomVariant::new(cx)
                .color(fill)
                .foreground(rgb(0xffffff).into())
                .hover(chrome.palette.action_hover)
                .active(chrome.palette.action_hover),
        )
        .border_color(fill)
}

/// The two-page empty-state illustration intentionally has no focus or action.
fn first_import_illustration(dark: bool) -> Arc<Image> {
    use std::sync::OnceLock;
    static LIGHT: OnceLock<Arc<Image>> = OnceLock::new();
    static DARK: OnceLock<Arc<Image>> = OnceLock::new();
    let (cache, back, front, line, glyph) = if dark {
        (&DARK, "#213b49", "#274551", "#547882", "#7bd0d4")
    } else {
        (&LIGHT, "#e7f0f2", "#f4faf9", "#aac5cb", "#267e85")
    };
    cache.get_or_init(|| Arc::new(Image::from_bytes(ImageFormat::Svg, format!(
        r#"<svg xmlns="http://www.w3.org/2000/svg" width="64" height="64" viewBox="0 0 64 64">
  <rect x="7" y="3" width="44" height="54" rx="7" fill="{back}" stroke="{line}" transform="rotate(-12 29 30)"/>
  <g transform="rotate(8 38 34)">
    <rect x="16" y="7" width="44" height="54" rx="7" fill="{front}" stroke="{line}"/>
    <path d="M42 20H31a2 2 0 0 0-2 2v22a2 2 0 0 0 2 2h15a2 2 0 0 0 2-2V26Zm0 0v7h6m-9 14V30m-5 5 5-5 5 5" fill="none" stroke="{glyph}" stroke-width="1.7" stroke-linecap="round" stroke-linejoin="round"/>
  </g>
</svg>"#).into_bytes()))).clone()
}
