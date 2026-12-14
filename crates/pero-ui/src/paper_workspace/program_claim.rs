//! A saved research claim opens the report passage it cites, or the official HTML page.
use gpui_kit::{component::*, prelude::*, *};
use pero_theme::{ActionKind, Chrome, action_button};

use super::super::model::{open_link, parse_report, report_path, PaperLink, ProgramClaim};
use super::PaperWorkspace;

impl PaperWorkspace {
    pub(super) fn program_claim_button(&self, round: usize, index: usize, claim: &ProgramClaim, cx: &mut Context<Self>) -> Option<AnyElement> {
        let html = claim.source_kind == "html" && open_link(&claim.source_url);
        let cited = !html && !claim.report_id.is_empty() && !claim.paper_id.is_empty() && !claim.quote.trim().is_empty();
        let paper = !html && !cited && !claim.paper_id.is_empty();
        if !html && !cited && !paper {
            return None;
        }
        let chrome = Chrome::from_app(cx);
        let saved = claim.clone();
        let label = self.t(if html { "paper.html.original" } else { "paper.program.source" });
        Some(
            action_button(("paper-program-source", round * 64 + index), label, ActionKind::Ghost, chrome, cx)
                .disabled(self.programs.opening_claim && !html)
                .on_click(cx.listener(move |this, _, _, cx| {
                    if html {
                        cx.emit(PaperLink { url: saved.source_url.clone() });
                    } else if cited {
                        this.open_program_claim(saved.clone(), cx);
                    } else {
                        this.open_saved_paper(saved.paper_id.clone(), cx);
                    }
                }))
                .into_any_element(),
        )
    }

    pub(super) fn open_program_claim(&mut self, claim: ProgramClaim, cx: &mut Context<Self>) {
        if self.programs.opening_claim {
            return;
        }
        let Some(path) = report_path(&claim.report_id) else { return };
        self.programs.opening_claim = true;
        self.programs.action_error = None;
        self.programs.claim_ticket = self.programs.claim_ticket.wrapping_add(1);
        let ticket = self.programs.claim_ticket;
        let paper_id = claim.paper_id;
        let quote = claim.quote;
        let passage_id = claim.passage_id;
        let apps = crate::native::apps();
        cx.spawn(async move |this, cx| {
            let loaded = cx.background_executor().spawn(async move {
                let bytes = apps.app_api("paper-agent", "GET", &path, Vec::new()).map_err(|error| error.to_string())?;
                parse_report(&bytes).map(|report| report.intent_id)
            }).await;
            let _ = this.update(cx, |this, cx| {
                if this.programs.claim_ticket != ticket {
                    return;
                }
                this.programs.opening_claim = false;
                match loaded {
                    Ok(intent_id) => this.open_cited_paper(paper_id, quote, intent_id, passage_id, cx),
                    Err(error) => this.programs.action_error = Some(error),
                }
                cx.notify();
            });
        })
        .detach();
        cx.notify();
    }
}
