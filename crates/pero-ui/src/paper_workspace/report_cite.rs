//! Render `[label](evidence:N)` in a report section as a button for that evidence slot.
use gpui_kit::{prelude::*, *};
use pero_theme::{ActionKind, Chrome, SPACE_8, SPACE_12, TYPE_HEADING, action_button};

use super::super::model::ReportCitation;
use super::super::report_text::{report_pieces, ReportPiece};
use super::PaperWorkspace;

impl PaperWorkspace {
    pub(super) fn section_block(&self, index: usize, heading: String, content: String, quotes: &[ReportCitation], intent_id: &str, cx: &mut Context<Self>) -> AnyElement {
        let prose = (!content.is_empty()).then(|| self.cited_prose(index, &content, quotes, intent_id, cx));
        let chrome = Chrome::from_app(cx);
        div()
            .flex()
            .flex_col()
            .gap(chrome.geo(SPACE_8))
            .child(div().text_size(chrome.text(TYPE_HEADING)).whitespace_normal().child(heading))
            .when_some(prose, |el, prose| el.child(prose))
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
        let pieces = report_pieces(content);
        if !pieces.iter().any(|piece| matches!(piece, ReportPiece::Cite { .. })) {
            let text = match pieces.into_iter().next() {
                Some(ReportPiece::Text(text)) => text,
                _ => String::new(),
            };
            return self.paper_markdown(SharedString::from(format!("paper-report-{index}-{}", text.len())), &text, cx);
        }
        let mut children = Vec::new();
        for (piece_index, piece) in pieces.into_iter().enumerate() {
            match piece {
                ReportPiece::Text(text) if text.contains('\n') => children.push(div().w_full().whitespace_normal().child(text).into_any_element()),
                ReportPiece::Text(text) => {
                    for token in text_tokens(&text) {
                        children.push(div().child(token).into_any_element());
                    }
                }
                ReportPiece::Cite { index: cite, label } => children.push(self.cite_mark(index, piece_index, cite, &label, quotes, intent_id, cx)),
            }
        }
        div().flex().flex_wrap().items_center().children(children).into_any_element()
    }

    fn cite_mark(&self, index: usize, piece_index: usize, cite: usize, label: &str, quotes: &[ReportCitation], intent_id: &str, cx: &mut Context<Self>) -> AnyElement {
        let shown = if label.is_empty() { cite.to_string() } else { format!("{label} {cite}") };
        let citation = quotes.get(cite - 1);
        let open = citation.filter(|citation| !citation.paper_id.is_empty());
        if open.is_none() {
            let chrome = Chrome::from_app(cx);
            let missing = if citation.is_none() {
                if label.is_empty() { "[?]".to_string() } else { format!("{label} [?]") }
            } else {
                shown
            };
            return div().text_color(chrome.palette.text_muted).child(missing).into_any_element();
        }
        let citation = open.unwrap();
        let cited = citation.paper_id.clone();
        let text = citation.quote.clone();
        let passage = citation.passage_id.clone();
        let intent = intent_id.to_string();
        let chrome = Chrome::from_app(cx);
        action_button(("paper-report-cite", index * 1024 + piece_index), shown, ActionKind::Ghost, chrome, cx)
            .on_click(cx.listener(move |this, _, _, cx| this.open_cited_paper(cited.clone(), text.clone(), intent.clone(), passage.clone(), cx)))
            .into_any_element()
    }
}

fn text_tokens(text: &str) -> Vec<String> {
    let mut tokens = Vec::new();
    let mut current = String::new();
    for mark in text.chars() {
        current.push(mark);
        if mark.is_whitespace() {
            tokens.push(std::mem::take(&mut current));
        }
    }
    if !current.is_empty() {
        tokens.push(current);
    }
    tokens
}
