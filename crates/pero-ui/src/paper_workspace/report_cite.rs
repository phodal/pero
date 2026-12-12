//! Render a report section as markdown. An evidence link opens that citation.
use gpui_kit::{prelude::*, *};
use pero_theme::{Chrome, SPACE_8, SPACE_12, TYPE_HEADING};

use super::super::model::{open_link, PaperLink, ReportCitation};
use super::super::report_text::evidence_link;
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
}
