//! Open a chat figure link on its saved page, or show the original image and TeX.
use gpui_kit::{prelude::*, *};
use pero_theme::{feedback, feedback_actions, ActionKind, Chrome, SPACE_8, SPACE_12, SPACE_16, action_button};

use super::super::app_object::ObjectFigure;
use super::super::figure_source::{figure_excerpt_request, figure_failure, figure_reference_path, figure_retry, parse_figure_place, FigurePage, FigurePlace, FigureRetry};
use super::super::model::{parse_source_image, parse_source_page, source_image_request, PdfRegion, ReadingView};
use super::PaperWorkspace;

pub(super) struct FigureDesk {
    archive: String,
    member: String,
    place: Option<FigurePlace>,
    shown: bool,
    busy: bool,
    error: Option<String>,
    image: Option<Vec<u8>>,
    texts: Vec<String>,
    ticket: u64,
}

impl FigureDesk {
    pub(super) fn open() -> Self {
        Self {
            archive: String::new(),
            member: String::new(),
            place: None,
            shown: false,
            busy: false,
            error: None,
            image: None,
            texts: Vec::new(),
            ticket: 0,
        }
    }

    pub(super) fn clear(&mut self) {
        *self = Self { ticket: self.ticket.wrapping_add(1), ..Self::open() };
    }

    pub(super) fn object_mark(&self) -> Option<ObjectFigure> {
        let place = self.place.as_ref()?;
        Some(ObjectFigure {
            archive: place.archive.clone(),
            member: place.member.clone(),
            path: place.path.clone(),
            preview_document: place.preview.as_ref().map(|page| page.document_id.clone()).unwrap_or_default(),
            preview_page: place.preview.as_ref().map(|page| page.page).unwrap_or(0),
            pdf_document: place.pdf.as_ref().map(|page| page.document_id.clone()).unwrap_or_default(),
            pdf_page: place.pdf.as_ref().map(|page| page.page).unwrap_or(0),
        })
    }
}

impl PaperWorkspace {
    pub(super) fn open_figure(&mut self, archive: String, member: String, cx: &mut Context<Self>) {
        let paper = self.reading.as_ref().map(|reading| reading.id.clone());
        let Some(path) = figure_reference_path(&archive, &member, paper.as_deref()) else { return };
        self.figure.archive = archive;
        self.figure.member = member;
        self.figure.busy = true;
        self.figure.error = None;
        self.figure.shown = false;
        self.figure.place = None;
        self.figure.image = None;
        self.figure.texts.clear();
        self.figure.ticket = self.figure.ticket.wrapping_add(1);
        let ticket = self.figure.ticket;
        let apps = crate::native::apps();
        cx.spawn(async move |this, cx| {
            let loaded = cx.background_executor().spawn(async move {
                let bytes = apps.app_api("paper-agent", "GET", &path, Vec::new()).map_err(|error| error.to_string())?;
                parse_figure_place(&bytes).map_err(|key| key.to_string())
            }).await;
            let _ = this.update(cx, |this, cx| {
                if this.figure.ticket != ticket { return; }
                this.figure.busy = false;
                match loaded {
                    Ok(place) => this.show_figure(place, cx),
                    Err(error) => {
                        this.figure.error = Some(this.figure_note(error));
                        this.figure.shown = true;
                        cx.notify();
                    }
                }
            });
        }).detach();
        cx.notify();
    }

    fn show_figure(&mut self, place: FigurePlace, cx: &mut Context<Self>) {
        let target = place.preview.clone().or_else(|| place.pdf.clone());
        if let Some(target) = target {
            let FigurePage { paper_id, page, start, end, rects, tex, .. } = target;
            self.open_saved_paper(paper_id, cx);
            self.figure.place = Some(place);
            self.figure.shown = false;
            if let Some(reading) = self.reading.as_mut() {
                reading.pdf_page = page.max(1);
                reading.tex_preview = tex;
                reading.view = Some(if tex { ReadingView::Tex } else { ReadingView::Pdf });
                if end > start {
                    reading.focus_span = Some((page, start, end));
                    reading.focus_regions = rects;
                }
            }
        } else {
            self.figure.place = Some(place);
            self.figure.shown = true;
            self.load_figure_source(cx);
        }
        cx.notify();
    }

    pub(super) fn figure_mark(&self, page: u32) -> Vec<PdfRegion> {
        let mut marks = Vec::new();
        if let Some(reading) = &self.reading {
            if let Some(preview) = self.figure.place.as_ref().and_then(|place| place.preview.as_ref()) {
                let loaded = reading.tex.as_ref().and_then(|tex| tex.preview.as_ref()).map(|item| item.id.as_str());
                if reading.tex_preview && reading.id == preview.paper_id && preview.page == page && loaded.is_none_or(|id| id == preview.preview_id.as_str()) {
                    marks.extend(preview.rects.clone());
                }
            }
        }
        if self.reading.as_ref().is_some_and(|reading| reading.tex_preview) {
            if let Some(nav) = &self.tex_nav {
                if nav.anchor_page == page {
                    marks.extend(nav.anchor.clone());
                }
            }
        }
        marks
    }

    pub(super) fn figure_panel(&self, cx: &mut Context<Self>) -> AnyElement {
        if self.figure.shown {
            if let Some(place) = self.figure.place.clone() {
                return self.figure_dialog(&place, cx);
            }
        }
        if self.figure.busy {
            let chrome = Chrome::from_app(cx);
            return div().px(chrome.geo(SPACE_16)).pb(chrome.geo(SPACE_12)).text_color(chrome.palette.text_muted).child(self.t("paper.figure.loading")).into_any_element();
        }
        if let Some(error) = self.figure.error.clone().filter(|_| figure_retry(self.figure.place.is_some()) == FigureRetry::Reference) {
            let chrome = Chrome::from_app(cx);
            let archive = self.figure.archive.clone();
            let member = self.figure.member.clone();
            return div().px(chrome.geo(SPACE_16)).pb(chrome.geo(SPACE_12)).child(
                feedback("paper-figure-error", self.t("paper.figure.title"), error, pero_theme::FeedbackKind::Error, chrome).child(feedback_actions(
                    [action_button("paper-figure-retry", self.t("paper.figure.retry"), ActionKind::Primary, chrome, cx).on_click(cx.listener(move |this, _, _, cx| this.open_figure(archive.clone(), member.clone(), cx))).into_any_element()],
                    chrome,
                )),
            ).into_any_element();
        }
        if self.figure.place.is_none() { return div().into_any_element() };
        if self.figure_placed() {
            return div().into_any_element();
        }
        let chrome = Chrome::from_app(cx);
        div()
            .px(chrome.geo(SPACE_16))
            .pb(chrome.geo(SPACE_12))
            .flex()
            .items_center()
            .gap(chrome.geo(SPACE_8))
            .child(div().text_color(chrome.palette.text_muted).child(self.t("paper.figure.unmatched")))
            .child(action_button("paper-figure-source", self.t("paper.figure.source"), ActionKind::Ghost, chrome, cx).on_click(cx.listener(|this, _, _, cx| {
                this.figure.shown = true;
                this.load_figure_source(cx);
            })))
            .into_any_element()
    }

    fn figure_placed(&self) -> bool {
        let Some(place) = &self.figure.place else { return false };
        let Some(reading) = &self.reading else { return false };
        if let Some(preview) = &place.preview {
            if !reading.tex_preview || reading.id != preview.paper_id || reading.pdf_page != preview.page { return false; }
            let loaded = reading.tex.as_ref().and_then(|tex| tex.preview.as_ref()).map(|item| item.id.as_str());
            return loaded.map(|id| id == preview.preview_id.as_str()).unwrap_or(true);
        }
        place.pdf.as_ref().is_some_and(|pdf| !reading.tex_preview && reading.id == pdf.paper_id && reading.pdf_page == pdf.page)
    }

    fn figure_dialog(&self, place: &FigurePlace, cx: &mut Context<Self>) -> AnyElement {
        let chrome = Chrome::from_app(cx);
        let image = self.figure.image.clone();
        let texts = self.figure.texts.clone();
        let ready = self.figure.error.is_none() && !self.figure.busy;
        let missing_page = place.preview.is_none() && place.pdf.is_none();
        div()
            .id("paper-figure-dialog")
            .max_h(px(420.))
            .overflow_y_scroll()
            .px(chrome.geo(SPACE_16))
            .pb(chrome.geo(SPACE_12))
            .flex()
            .flex_col()
            .gap(chrome.geo(SPACE_8))
            .child(div().flex().items_center().justify_between().child(div().child(self.t("paper.figure.title"))).child(action_button("paper-figure-close", self.t("paper.figure.close"), ActionKind::Ghost, chrome, cx).on_click(cx.listener(|this, _, _, cx| this.dismiss_figure(cx)))))
            .child(div().whitespace_normal().child(place.path.clone()))
            .when(missing_page, |el| el.child(div().text_color(chrome.palette.text_muted).child(self.t("paper.figure.no_page"))))
            .when(self.figure.busy, |el| el.child(div().text_color(chrome.palette.text_muted).child(self.t("paper.figure.loading"))))
            .when_some(self.figure.error.clone(), |el, error| el.child(feedback("paper-figure-source-error", self.t("paper.figure.title"), error, pero_theme::FeedbackKind::Error, chrome)).child(action_button("paper-figure-source-retry", self.t("paper.figure.retry"), ActionKind::Primary, chrome, cx).on_click(cx.listener(|this, _, _, cx| { if figure_retry(this.figure.place.is_some()) == FigureRetry::Source { this.load_figure_source(cx); } }))))
            .when(ready && place.sources.is_empty(), |el| el.child(div().text_color(chrome.palette.text_muted).child(self.t("paper.figure.no_source"))))
            .when(ready, |el| el.when_some(image, |el, bytes| el.child(img(std::sync::Arc::new(gpui_kit::Image::from_bytes(gpui_kit::ImageFormat::Png, bytes))).max_w_full().max_h(px(280.)).object_fit(gpui_kit::ObjectFit::Contain))))
            .when(ready, |el| el.children(place.sources.iter().enumerate().map(|(index, source)| {
                let text = texts.get(index).cloned().unwrap_or_default();
                let lines = self.t("paper.figure.lines").replace("{start}", &source.start_line.to_string()).replace("{end}", &source.end_line.to_string());
                div()
                    .flex()
                    .flex_col()
                    .gap(chrome.geo(SPACE_8))
                    .when(!source.caption.is_empty(), |el| el.child(div().whitespace_normal().child(source.caption.clone())))
                    .child(div().text_color(chrome.palette.text_muted).child(format!("{} / {lines}", source.path)))
                    .when(!text.is_empty(), |el| el.child(div().whitespace_normal().child(text)))
            })))
            .into_any_element()
    }

    fn load_figure_source(&mut self, cx: &mut Context<Self>) {
        let Some(place) = self.figure.place.clone() else { return };
        self.figure.busy = true;
        self.figure.error = None;
        self.figure.image = None;
        self.figure.texts.clear();
        self.figure.ticket = self.figure.ticket.wrapping_add(1);
        let ticket = self.figure.ticket;
        let apps = crate::native::apps();
        cx.spawn(async move |this, cx| {
            let loaded = cx.background_executor().spawn(async move {
                let image_body = source_image_request(&place.bundle_id, &place.resource_id, &place.member).ok_or_else(|| "paper.figure.invalid".to_string())?;
                let image_bytes = apps.app_api("paper-agent", "POST", "/api/research/source-read", image_body).map_err(|error| error.to_string())?;
                let image = parse_source_image(&image_bytes).map_err(|_| "paper.figure.invalid".to_string())?.bytes;
                let mut texts = Vec::new();
                for source in &place.sources {
                    let Some(body) = figure_excerpt_request(&place.bundle_id, &place.resource_id, &source.member_id, source.start_line, source.end_line) else {
                        texts.push(String::new());
                        continue;
                    };
                    let bytes = apps.app_api("paper-agent", "POST", "/api/research/source-read", body).map_err(|error| error.to_string())?;
                    let page = parse_source_page(&bytes).map_err(|_| "paper.figure.invalid".to_string())?;
                    texts.push(page.content);
                }
                Ok::<_, String>((image, texts))
            }).await;
            let _ = this.update(cx, |this, cx| {
                if this.figure.ticket != ticket { return; }
                this.figure.busy = false;
                match loaded {
                    Ok((image, texts)) => {
                        this.figure.image = Some(image);
                        this.figure.texts = texts;
                        this.figure.error = None;
                    }
                    Err(error) => this.figure.error = Some(this.figure_note(error)),
                }
                cx.notify();
            });
        }).detach();
    }

    fn dismiss_figure(&mut self, cx: &mut Context<Self>) {
        let keep = self.figure.place.as_ref().is_some_and(|place| place.preview.is_some() || place.pdf.is_some());
        self.figure.shown = false;
        self.figure.image = None;
        self.figure.texts.clear();
        self.figure.error = None;
        self.figure.busy = false;
        self.figure.ticket = self.figure.ticket.wrapping_add(1);
        if !keep {
            self.figure.place = None;
            self.figure.archive.clear();
            self.figure.member.clear();
        }
        cx.notify();
    }

    fn figure_note(&self, error: String) -> String {
        let translated = self.t(&error);
        if translated == "[missing translation]" { figure_failure(&error) } else { translated.to_string() }
    }
}
