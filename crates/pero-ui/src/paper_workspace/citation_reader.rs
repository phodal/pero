//! Reading a frozen PDF opened from an Ontology relationship.
use super::super::model::{PdfPageText, PdfRegion, PinnedPage, ReadingView};
use super::{OpenPaper, PaperWorkspace};
use gpui_kit::{component::{menu::{DropdownMenu, PopupMenuItem}, Disableable, Icon}, prelude::*, *};
use pero_chat_ui::assets::UiIcon;
use pero_theme::{action_button, ActionKind, Chrome, FeedbackKind, feedback, feedback_actions, SPACE_8, SPACE_12, SPACE_20, TYPE_BODY, TYPE_CAPTION};

#[derive(Clone, Debug)]
pub(crate) struct OntologyCitation {
    relation: String,
    quote: String,
}

impl OntologyCitation {
    pub(crate) fn from_input(value: &serde_json::Value) -> Option<Self> {
        let input = value.as_object()?;
        if input.len() != 2 { return None }
        let relation = input.get("relation")?.as_str()?.trim();
        let quote = input.get("quote")?.as_str()?.trim();
        if relation.is_empty() || relation.chars().count() > 640 || relation.chars().any(char::is_control)
            || quote.is_empty() || quote.chars().count() > 4000 { return None }
        Some(Self { relation: relation.to_owned(), quote: quote.to_owned() })
    }
}

#[derive(Clone, Debug)]
pub(super) struct CitationReading {
    pub pin: PinnedPage,
    pub origin: OntologyCitation,
    pub(super) tray_open: bool,
    pub(super) fit: bool,
    jump_open: bool,
    pub(super) regions: Vec<PdfRegion>,
}

impl CitationReading {
    pub(super) fn new(pin: PinnedPage, origin: OntologyCitation) -> Self {
        Self { pin, origin, tray_open: true, jump_open: false, fit: true, regions: Vec::new() }
    }

    /// The relation's quotation is a display hint, not a location or another source.
    /// Highlight only a unique literal passage on the already verified pinned page.
    pub(super) fn focus(&self, pages: &[PdfPageText]) -> Option<(u32, usize, usize)> {
        let page = pages.iter().find(|page| page.number == self.pin.page)?;
        let mut hits = page.text.match_indices(&self.origin.quote);
        let (start, quote) = hits.next()?;
        // Check overlapping occurrences too; a repeated substring is ambiguous.
        let step = quote.chars().next()?.len_utf8();
        if page.text[start + step..].contains(quote) { return None }
        let start = page.text[..start].chars().count();
        Some((page.number, start, start + quote.chars().count()))
    }
}

pub(crate) struct ReturnToOntology;
impl EventEmitter<ReturnToOntology> for PaperWorkspace {}

/// A citation response belongs to the Library only while both generations still match.
pub(super) fn citation_response_is_current(read: u64, focus: u64, current_read: u64, current_focus: u64) -> bool {
    read == current_read && focus == current_focus
}

/// Leaving a citation for Library starts a new read so an in-flight retry cannot reopen it.
pub(super) fn library_citation_generations(read: u64, focus: u64) -> (u64, u64) {
    (read.wrapping_add(1), focus.wrapping_add(1))
}

impl PaperWorkspace {
    pub(crate) fn ontology_citation_tray_visible(&self) -> bool {
        self.reading.as_ref().and_then(|paper| paper.ontology_citation.as_ref()).is_some_and(|citation| citation.tray_open)
    }

    /// Drop a previous unavailable-archive citation so a later route cannot retry it.
    pub(super) fn clear_failed_citation(&mut self) {
        if self.failed_citation.take().is_some() {
            self.pin_error = None;
        }
    }

    pub(super) fn ontology_citation_failure(&self, cx: &mut Context<Self>) -> Option<AnyElement> {
        let (pin, origin) = self.failed_citation.clone()?;
        self.pin_error.as_ref()?;
        let chrome = Chrome::from_app(cx);
        let panel = feedback("paper-citation-unavailable", self.t("paper.pdf.unavailable"), self.t("paper.missing"), FeedbackKind::Error, chrome)
            .child(feedback_actions([
                action_button("paper-citation-unavailable-return", self.t("paper.citation.back"), ActionKind::Ghost, chrome, cx)
                    .on_click(cx.listener(|_, _, _, cx| cx.emit(ReturnToOntology))).into_any_element(),
                action_button("paper-citation-unavailable-retry", self.t("paper.retry"), ActionKind::Primary, chrome, cx)
                    .on_click(cx.listener(move |this, _, _, cx| this.open_pinned_citation(pin.clone(), origin.clone(), cx))).into_any_element(),
            ], chrome));
        Some(div().p(chrome.geo(SPACE_20)).child(panel).into_any_element())
    }

    pub(super) fn citation_toggle(&mut self, cx: &mut Context<Self>) {
        if let Some(citation) = self.reading.as_mut().and_then(|reading| reading.ontology_citation.as_mut()) {
            citation.tray_open = !citation.tray_open;
        }
        cx.notify();
    }

    pub(super) fn ontology_citation_header(&self, reading: &OpenPaper, citation: &CitationReading, cx: &mut Context<Self>) -> AnyElement {
        let title = reading.record.as_ref().map(|paper| paper.title.clone()).unwrap_or_else(|| self.t("paper.loading").to_string());
        let view = reading.view.unwrap_or(ReadingView::Pdf);
        let pages = if matches!(view, ReadingView::Pdf | ReadingView::Tex) { self.visible_pdf_pages() as u32 } else { 0 };
        let current = reading.pdf_page;
        let fitted = citation.fit;
        let zoom = if fitted { self.t("paper.citation.fit").to_string() }
            else { self.t("paper.pdf.zoom_level").replace("{n}", &reading.pdf_zoom.to_string()) };
        let fit_label = self.t("paper.citation.fit").to_owned();
        let shrink = self.t("paper.pdf.zoom_out").to_owned();
        let grow = self.t("paper.pdf.zoom_in").to_owned();
        let owner = cx.entity().downgrade();
        let menu = self.ontology_reader_menu(view, pages > 0, cx);
        let chrome = Chrome::from_app(cx);
        div().id("paper-citation-header").flex().items_center().w_full().min_w_0().flex_shrink_0()
            .px(chrome.geo(SPACE_12)).py(chrome.geo(SPACE_8)).gap(chrome.geo(SPACE_8))
            .bg(chrome.palette.surface).border_b_1().border_color(chrome.palette.border)
            .child(action_button("paper-citation-back", "←",
                ActionKind::Ghost, chrome, cx).accessibility_label(self.t("paper.citation.back").to_owned())
                .on_click(cx.listener(|_, _, _, cx| cx.emit(ReturnToOntology))))
            .child(div().flex_shrink_1().min_w_0().overflow_hidden().text_ellipsis().whitespace_nowrap()
                .text_size(chrome.text(TYPE_BODY)).font_weight(FontWeight::SEMIBOLD).child(title))
            .child(action_button("paper-citation-context", self.t(view.key()), ActionKind::Ghost, chrome, cx)
                .border_color(chrome.palette.border)
                .accessibility_label(self.t("paper.citation.context").to_owned())
                .on_click(cx.listener(|this, _, _, cx| this.citation_toggle(cx))))
            .child(div().flex_1())
            .when(pages > 0, |el| el
                .child(action_button("paper-citation-prev", self.t("paper.pdf.previous"), ActionKind::Ghost, chrome, cx)
                    .bg(chrome.palette.surface_muted).disabled(current <= 1)
                    .on_click(cx.listener(move |this, _, _, cx| this.show_pdf_page(current.saturating_sub(1), cx))))
                .child(action_button("paper-citation-page", format!("{current} / {pages}"), ActionKind::Ghost, chrome, cx)
                    .accessibility_label(self.t("paper.pdf.jump").to_owned())
                    .on_click(cx.listener(|this, _, _, cx| {
                        if let Some(citation) = this.reading.as_mut().and_then(|reading| reading.ontology_citation.as_mut()) {
                            citation.jump_open = !citation.jump_open;
                        }
                        cx.notify();
                    })))
                .child(action_button("paper-citation-next", self.t("paper.pdf.next"), ActionKind::Ghost, chrome, cx)
                    .bg(chrome.palette.surface_muted).disabled(current >= pages)
                    .on_click(cx.listener(move |this, _, _, cx| this.show_pdf_page(current + 1, cx))))
                .child(action_button("paper-citation-zoom", zoom, ActionKind::Ghost, chrome, cx)
                    .border_color(chrome.palette.border)
                    .icon(Icon::default().path(UiIcon::ChevronDown.path()))
                    .dropdown_menu(move |menu, _, _| {
                        let a = owner.clone(); let b = owner.clone(); let c = owner.clone();
                        menu.item(PopupMenuItem::new(fit_label.clone()).on_click(move |_, _, cx| {
                            let _ = a.update(cx, |this, cx| this.fit_pdf_zoom(cx));
                        })).item(PopupMenuItem::new(shrink.clone()).on_click(move |_, _, cx| {
                            let _ = b.update(cx, |this, cx| this.step_pdf_zoom(-1, cx));
                        })).item(PopupMenuItem::new(grow.clone()).on_click(move |_, _, cx| {
                            let _ = c.update(cx, |this, cx| this.step_pdf_zoom(1, cx));
                        }))
                    })))
            .child(menu).into_any_element()
    }

    fn ontology_reader_menu(&self, view: ReadingView, pages: bool, cx: &mut Context<Self>) -> AnyElement {
        type MenuAction = fn(&mut PaperWorkspace, &mut Context<PaperWorkspace>);
        let entries: [(&str, MenuAction); 8] = [
            ("paper.pdf.notes", Self::toggle_notes), ("paper.pdf.page_text", Self::toggle_page_text),
            ("paper.pdf.discuss_page", Self::discuss_page), ("paper.pdf.capture", Self::toggle_figure_capture),
            ("paper.pdf.file", Self::save_original_pdf), ("paper.programs", Self::research_from_reading),
            ("paper.notes.record", Self::toggle_records), ("paper.ask", Self::ask_open_paper),
        ];
        let entries: Vec<_> = entries.into_iter().enumerate().filter(|(i, _)| *i >= 5 || (pages && view == ReadingView::Pdf))
            .map(|(_, (key, action))| (self.t(key).to_owned(), action)).collect();
        let modes = [ReadingView::Text, ReadingView::Pdf, ReadingView::Tex, ReadingView::Source]
            .map(|mode| (self.t(mode.key()).to_owned(), mode));
        let owner = cx.entity().downgrade();
        let chrome = Chrome::from_app(cx);
        action_button("paper-citation-menu", "…", ActionKind::Ghost, chrome, cx)
            .accessibility_label(self.t("paper.citation.more").to_owned())
            .dropdown_menu(move |mut menu, _, _| {
                for (label, mode) in &modes {
                    let owner = owner.clone();
                    let mode = *mode;
                    menu = menu.item(PopupMenuItem::new(label.clone()).checked(view == mode)
                        .on_click(move |_, _, cx| { let _ = owner.update(cx, |this, cx| this.choose_reading(mode, cx)); }));
                }
                for (label, action) in &entries {
                    let owner = owner.clone();
                    let action = *action;
                    menu = menu.item(PopupMenuItem::new(label.clone())
                        .on_click(move |_, _, cx| { let _ = owner.update(cx, action); }));
                }
                menu
            }).into_any_element()
    }

    pub(super) fn ontology_citation_jump(&self, reading: &OpenPaper, cx: &mut Context<Self>) -> Option<AnyElement> {
        let citation = reading.ontology_citation.as_ref()?;
        let count = self.visible_pdf_pages() as u32;
        (citation.jump_open && count > 0).then(|| self.pdf_jump(count, cx))
    }

    pub(super) fn ontology_citation_tray(&self, reading: &OpenPaper, cx: &mut Context<Self>) -> Option<AnyElement> {
        let citation = reading.ontology_citation.as_ref().filter(|citation| citation.tray_open)?;
        let chrome = Chrome::from_app(cx);
        let pinned = self.t("paper.citation.pinned_page").replace("{page}", &citation.pin.page.to_string());
        let quote: String = citation.origin.quote.chars().take(240).collect();
        let quote = if quote.len() < citation.origin.quote.len() { format!("{quote}…") } else { quote };
        Some(div().id("paper-citation-tray").flex().items_center().flex_shrink_0().min_w_0()
            .px(chrome.geo(SPACE_20)).py(chrome.geo(SPACE_12)).gap(chrome.geo(SPACE_12))
            .bg(chrome.palette.surface).border_t_1().border_color(chrome.palette.border)
            .child(div().flex().flex_col().w(px(216.)).min_w_0().flex_shrink_1()
                .child(div().text_ellipsis().overflow_hidden().whitespace_nowrap().font_weight(FontWeight::SEMIBOLD)
                    .text_size(chrome.text(TYPE_BODY)).child(citation.origin.relation.clone()))
                .child(div().flex().items_center().gap(chrome.geo(SPACE_8)).text_size(chrome.text(TYPE_CAPTION))
                    .text_color(chrome.palette.text_muted)
                    .child(Icon::default().path(UiIcon::BookOpenText.path())).child(pinned)))
            .child(div().flex_1().min_w_0().overflow_hidden().text_ellipsis().whitespace_nowrap()
                .border_l_1().border_color(chrome.palette.border).pl(chrome.geo(SPACE_12))
                .text_size(chrome.text(TYPE_BODY)).flex().items_center().child(div().max_w_full().min_w_0().overflow_hidden().text_ellipsis()
                    .bg(chrome.palette.warning_bg).px(chrome.geo(SPACE_8)).child(format!("“{quote}”"))))
            .child(action_button("paper-citation-return", self.t("paper.citation.back"), ActionKind::Ghost, chrome, cx)
                .text_color(chrome.palette.link)
                .on_click(cx.listener(|_, _, _, cx| cx.emit(ReturnToOntology))))
            .child(action_button("paper-citation-close", "×", ActionKind::Ghost, chrome, cx)
                .accessibility_label(self.t("paper.citation.hide").to_owned())
                .on_click(cx.listener(|this, _, _, cx| this.citation_toggle(cx))))
            .into_any_element())
    }
}

#[cfg(test)]
mod tests {
    use super::{CitationReading, OntologyCitation, PdfPageText, PinnedPage};
    use serde_json::json;

    #[test]
    fn only_an_unambiguous_exact_quote_on_the_pinned_page_can_be_highlighted() {
        let source = OntologyCitation::from_input(&json!({"relation":"A compares B","quote":"测试"})).unwrap();
        let pin = PinnedPage { paper_id: "paper".into(), document_id: "pdf".into(), digest: "digest".into(), page: 4 };
        let citation = CitationReading::new(pin, source);
        for (text, expected) in [("甲测试乙", Some((4, 1, 3))), ("测试和测试", None), ("测 试", None), ("elsewhere", None)] {
            let pages = [PdfPageText { number: 1, text: "测试".into() }, PdfPageText { number: 4, text: text.into() }];
            assert_eq!(citation.focus(&pages), expected);
        }
    }

    #[test]
    fn library_switch_ignores_an_in_flight_citation_or_retry() {
        use super::{citation_response_is_current, library_citation_generations};
        let (read, focus) = (3, 7);
        assert!(citation_response_is_current(read, focus, read, focus));
        let (next_read, next_focus) = library_citation_generations(read, focus);
        assert!(!citation_response_is_current(read, focus, next_read, next_focus));
        assert!(citation_response_is_current(next_read, next_focus, next_read, next_focus));
    }
}
