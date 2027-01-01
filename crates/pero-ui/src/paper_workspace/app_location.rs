//! Route Paper sources opened from another App.
use super::{Context, PaperWorkspace, WorkspaceTab};
use crate::paper_workspace::model::{evidence_request, frozen_evidence, parse_location, AppPlace, EvidencePlace, PinnedPage, ReadingView, ReportLocate};

impl PaperWorkspace {
    pub(super) fn open_verified_pdf(&mut self, pin: PinnedPage, cx: &mut Context<Self>) {
        self.pin_open = Some((pin.document_id, pin.page));
        self.open_saved_paper(pin.paper_id, cx);
        if let Some(reading) = self.reading.as_mut() { reading.pin_digest = Some(pin.digest); }
    }

    pub(super) fn open_frozen_citation(&mut self, id: String, quote: String, intent_id: String, passage_id: String, cx: &mut Context<Self>) {
        self.focus_generation = self.focus_generation.wrapping_add(1);
        let focus = self.focus_generation;
        let read = self.read_generation;
        let record = self.record_generation;
        let missing = self.t("paper.citation.unavailable").to_string();
        let Some(body) = evidence_request(&intent_id, &id, &quote, &passage_id) else {
            self.pin_error = Some(missing);
            cx.notify();
            return;
        };
        self.pin_error = None;
        let apps = crate::native::apps();
        cx.spawn(async move |this, cx| {
            let loaded = cx.background_executor().spawn(async move {
                let bytes = apps.app_api("paper-agent", "POST", "/api/evidence", body).ok()?;
                frozen_evidence(&bytes, &id, &quote)
            }).await;
            let _ = this.update(cx, |this, cx| {
                if !super::citation_reader::citation_response_is_current(read, focus, this.read_generation, this.focus_generation) || this.record_generation != record { return; }
                let Some((pin, located)) = loaded else {
                    this.pin_error = Some(missing);
                    cx.notify();
                    return;
                };
                let record = this.record.clone();
                this.open_verified_pdf(pin, cx);
                this.record = record;
                if let Some(reading) = this.reading.as_mut() { reading.view = Some(ReadingView::Pdf); }
                this.evidence_note = Some(located.context);
                match located.place {
                    EvidencePlace::One(focus) => {
                        if let Some(reading) = this.reading.as_mut() {
                            reading.focus_span = Some((focus.page, focus.start, focus.end));
                            reading.focus_regions = focus.rects;
                        }
                    }
                    EvidencePlace::Choices(choices) => {
                        this.evidence_total = choices.total;
                        this.evidence_choices = choices.places;
                    }
                }
                cx.notify();
            });
        }).detach();
        cx.notify();
    }

    pub(crate) fn open_location_with_citation(&mut self, location: &str, citation: Option<super::OntologyCitation>, cx: &mut Context<Self>) {
        self.clear_failed_citation();
        match parse_location(location) {
            AppPlace::Paper(id) => self.open_saved_paper(id, cx),
            AppPlace::Pinned(pin) => {
                if let Some(citation) = citation { self.open_pinned_citation(pin, citation, cx); }
                else { self.open_pinned_page(pin, false, cx); }
            }, AppPlace::Citation { report, index } => self.open_report_location(report, ReportLocate::Index(index), cx), AppPlace::Passage { report, passage } => self.open_report_location(report, ReportLocate::Passage(passage), cx), AppPlace::Fisher { item, attempt, receipt } => self.open_fisher_receipt(item, attempt, receipt, cx),
            AppPlace::Study(id) => { self.tab = WorkspaceTab::Programs; self.open_study(id, self.t("paper.loading").to_string(), cx); }
            AppPlace::Figure { archive, member } => self.open_figure(archive, member, cx),
            AppPlace::InvalidPinnedPage => {
                self.focus_generation = self.focus_generation.wrapping_add(1);
                self.pin_error = Some(self.t("paper.missing").to_string());
                cx.notify();
            }
            AppPlace::Unrecognized => {}
        }
    }
}
