//! Render a report section as markdown. An evidence link opens that citation.
use gpui_kit::{prelude::*, *};
use pero_theme::{ActionKind, Chrome, SPACE_8, SPACE_12, TYPE_HEADING, action_button};

use super::super::matrix_correction::intent_path;
use super::super::model::{intent_identity, lookup_report_citation, open_link, report_intent_id, report_path, CitationLookup, PaperLink, ReadingView, ReportCitation, ReportLocate};
use super::super::report_text::{citation_rows, evidence_link, toggle_key};
use super::PaperWorkspace;

impl PaperWorkspace {
    pub(super) fn section_block(&self, index: usize, heading: String, content: String, quotes: &[ReportCitation], paper_ids: &[String], intent_id: &str, cx: &mut Context<Self>) -> AnyElement {
        let prose = (!content.is_empty()).then(|| self.cited_prose(index, &content, quotes, intent_id, cx));
        let cites = self.citation_bar(index, paper_ids, quotes, intent_id, cx);
        let chrome = Chrome::from_app(cx);
        div()
            .flex()
            .flex_col()
            .gap(chrome.geo(SPACE_8))
            .child(div().text_size(chrome.text(TYPE_HEADING)).whitespace_normal().child(heading))
            .when_some(prose, |el, prose| el.child(prose))
            .when_some(cites, |el, cites| el.child(cites))
            .children(quotes.iter().filter(|citation| !citation.quote.is_empty()).enumerate().map(|(quote_index, citation)| {
                let cited = citation.paper_id.clone();
                let text = citation.quote.clone();
                let intent = intent_id.to_string();
                let passage = citation.passage_id.clone();
                div()
                    .id(SharedString::from(format!("paper-report-section-{index}-{quote_index}")))
                    .pl(chrome.geo(SPACE_12))
                    .border_l_1()
                    .border_color(chrome.palette.border)
                    .text_color(chrome.palette.text_muted)
                    .whitespace_normal()
                    .child(citation.quote.clone())
                    .when(!cited.is_empty(), |el| el.cursor_pointer().on_click(cx.listener(move |this, _, _, cx| this.open_cited_paper(cited.clone(), text.clone(), intent.clone(), passage.clone(), cx))))
            }))
            .into_any_element()
    }

    fn cited_prose(&self, index: usize, content: &str, quotes: &[ReportCitation], intent_id: &str, cx: &mut Context<Self>) -> AnyElement {
        let quotes = quotes.to_vec();
        let intent = intent_id.to_string();
        let entity = cx.entity().downgrade();
        let links = entity.clone();
        gpui_kit::component::text::TextView::markdown(SharedString::from(format!("paper-report-{index}-{}", content.len())), content.to_string())
            .selectable(true)
            .plugin(pero_chat_ui::scientific_math::view::MathPlugin { block: false, actions: false })
            .plugin(pero_chat_ui::scientific_math::view::MathPlugin { block: true, actions: false })
            .on_link_click(move |url, _, _, cx| {
                let url = url.to_string();
                if let Some(cite) = evidence_link(&url) {
                    let Some(citation) = quotes.get(cite - 1) else { return };
                    if citation.paper_id.is_empty() {
                        return;
                    }
                    let cited = citation.paper_id.clone();
                    let text = citation.quote.clone();
                    let passage = citation.passage_id.clone();
                    let intent = intent.clone();
                    let _ = entity.update(cx, |this, cx| this.open_cited_paper(cited, text, intent, passage, cx));
                    return;
                }
                if open_link(&url) {
                    let _ = links.update(cx, |_, cx| cx.emit(PaperLink { url }));
                }
            })
            .into_any_element()
    }

    pub(super) fn citation_bar(&self, index: usize, paper_ids: &[String], quotes: &[ReportCitation], intent_id: &str, cx: &mut Context<Self>) -> Option<AnyElement> {
        if paper_ids.is_empty() {
            return None;
        }
        let order = self.record.as_ref().and_then(|record| record.question.as_ref().map(|question| question.paper_ids.clone()).filter(|ids| !ids.is_empty()).or_else(|| record.study.as_ref().map(|study| study.paper_ids.clone()))).unwrap_or_default();
        let titles = self.library.papers.iter().map(|paper| (paper.id.clone(), paper.title.clone())).collect::<Vec<_>>();
        let pages = self.record.as_ref().map(|record| record.passages.iter().map(|passage| (passage.id.clone(), passage.page)).collect::<Vec<_>>()).unwrap_or_default();
        let rows = citation_rows(paper_ids, quotes, &order, &titles, &pages);
        if rows.is_empty() {
            return None;
        }
        let chrome = Chrome::from_app(cx);
        let intent = intent_id.to_string();
        Some(
            div()
                .flex()
                .flex_wrap()
                .gap(chrome.geo(SPACE_8))
                .children(rows.into_iter().enumerate().map(|(row_index, row)| {
                    let label = if row.sole {
                        row.page.map(|page| self.t("paper.evidence.page").replace("{n}", &page.to_string())).unwrap_or(row.title.clone())
                    } else if let Some(page) = row.page {
                        format!("{} · {}", row.title, self.t("paper.evidence.page").replace("{n}", &page.to_string()))
                    } else {
                        row.title.clone()
                    };
                    let shown = if row.exact { format!("{} {label} ↗", row.number) } else { format!("{} {label}", row.number) };
                    let cited = row.paper_id.clone();
                    let text = row.quote.clone();
                    let passage = row.passage_id.clone();
                    let intent = intent.clone();
                    action_button(("paper-citation", index * 64 + row_index), shown, ActionKind::Ghost, chrome, cx)
                        .on_click(cx.listener(move |this, _, _, cx| this.open_cited_paper(cited.clone(), text.clone(), intent.clone(), passage.clone(), cx)))
                }))
                .into_any_element(),
        )
    }

    pub(super) fn finding_filter(&self, headings: &[String], chosen: Option<usize>, cx: &mut Context<Self>) -> AnyElement {
        let chrome = Chrome::from_app(cx);
        let mut buttons = vec![action_button("paper-report-all", self.t("paper.report.all"), if chosen.is_none() { ActionKind::Primary } else { ActionKind::Ghost }, chrome, cx).on_click(cx.listener(|this, _, _, cx| this.choose_finding(None, cx))).into_any_element()];
        for (index, heading) in headings.iter().enumerate() {
            let kind = if chosen == Some(index) { ActionKind::Primary } else { ActionKind::Ghost };
            buttons.push(action_button(("paper-report-finding", index), heading.clone(), kind, chrome, cx).on_click(cx.listener(move |this, _, _, cx| this.choose_finding(Some(index), cx))).into_any_element());
        }
        div().flex().flex_wrap().gap(chrome.geo(SPACE_8)).children(buttons).into_any_element()
    }

    pub(super) fn experiment_detail(&self, slot: usize, key: String, label: String, body: String, cx: &mut Context<Self>) -> AnyElement {
        let open = self.record.as_ref().is_some_and(|record| record.open_details.iter().any(|saved| saved == &key));
        let chrome = Chrome::from_app(cx);
        div()
            .flex()
            .flex_col()
            .gap(chrome.geo(SPACE_8))
            .child(action_button(("paper-experiment-detail", slot), label, if open { ActionKind::Primary } else { ActionKind::Ghost }, chrome, cx).on_click(cx.listener(move |this, _, _, cx| {
                if let Some(record) = this.record.as_mut() {
                    record.open_details = toggle_key(&record.open_details, &key);
                }
                cx.notify();
            })))
            .when(open && !body.is_empty(), |el| el.child(div().whitespace_normal().child(body)))
            .into_any_element()
    }

    pub(super) fn discussed_button(&self, cx: &mut Context<Self>) -> Option<AnyElement> {
        let discussed = self.record.as_ref().and_then(|record| record.discussed.clone())?;
        let chrome = Chrome::from_app(cx);
        let label = if discussed.rects.is_empty() { self.t("paper.context.page") } else { self.t("paper.context.region") };
        Some(action_button("paper-discussed", label, ActionKind::Ghost, chrome, cx).on_click(cx.listener(|this, _, _, cx| this.open_discussed(cx))).into_any_element())
    }

    pub(super) fn open_discussed(&mut self, cx: &mut Context<Self>) {
        let Some(discussed) = self.record.as_ref().and_then(|record| record.discussed.clone()) else { return };
        let record = self.record.clone();
        self.open_saved_paper(discussed.paper_id.clone(), cx);
        self.record = record;
        if let Some(reading) = self.reading.as_mut() {
            reading.pdf_page = discussed.page;
            reading.view = Some(ReadingView::Pdf);
            reading.focus_regions = discussed.rects;
            reading.focus_span = None;
            reading.focus_quote = None;
        }
        cx.notify();
    }

    pub(super) fn choose_finding(&mut self, index: Option<usize>, cx: &mut Context<Self>) {
        if let Some(record) = self.record.as_mut() {
            record.finding = index;
        }
        cx.notify();
    }

    pub(super) fn open_report_location(&mut self, report: String, locate: ReportLocate, cx: &mut Context<Self>) {
        self.focus_generation = self.focus_generation.wrapping_add(1);
        let focus = self.focus_generation;
        let read = self.read_generation;
        self.clear_failed_citation();
        self.pin_error = None;
        let Some(path) = report_path(&report) else { return };
        let unavailable = self.t("paper.citation.unavailable").to_string();
        let ambiguous = self.t("paper.citation.ambiguous").to_string();
        let apps = crate::native::apps();
        cx.spawn(async move |this, cx| {
            let loaded = cx.background_executor().spawn(async move {
                let report_bytes = apps.app_api("paper-agent", "GET", &path, Vec::new()).map_err(|error| error.to_string())?;
                if intent_identity(&report_bytes).as_deref() != Some(report.as_str()) { return Err(unavailable.clone()); }
                let Some(intent) = report_intent_id(&report_bytes) else { return Err(unavailable.clone()); };
                let Some(intent_path) = intent_path(&intent) else { return Err(unavailable.clone()); };
                let intent_bytes = apps.app_api("paper-agent", "GET", &intent_path, Vec::new()).map_err(|error| error.to_string())?;
                if intent_identity(&intent_bytes).as_deref() != Some(intent.as_str()) { return Err(unavailable.clone()); }
                match lookup_report_citation(&report_bytes, &locate) {
                    CitationLookup::Found(citation) => Ok((citation, intent)),
                    CitationLookup::Ambiguous => Err(ambiguous),
                    CitationLookup::Unavailable => Err(unavailable),
                }
            }).await;
            let _ = this.update(cx, |this, cx| {
                if !super::citation_reader::citation_response_is_current(read, focus, this.read_generation, this.focus_generation) { return; }
                match loaded {
                    Ok((citation, intent_id)) => this.open_cited_paper(citation.paper_id, citation.quote, intent_id, citation.passage_id, cx),
                    Err(error) => this.pin_error = Some(error),
                }
                cx.notify();
            });
        }).detach();
    }
}
