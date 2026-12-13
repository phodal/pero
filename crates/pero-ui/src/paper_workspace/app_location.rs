//! Route Paper sources opened from another App.
use super::{Context, PaperWorkspace, WorkspaceTab};
use crate::paper_workspace::model::{parse_location, AppPlace, ReportLocate};

impl PaperWorkspace {
    pub(crate) fn open_location(&mut self, location: &str, cx: &mut Context<Self>) {
        match parse_location(location) {
            AppPlace::Paper(id) => self.open_saved_paper(id, cx),
            AppPlace::Pinned(pin) => self.open_pinned_page(pin, cx), AppPlace::Citation { report, index } => self.open_report_location(report, ReportLocate::Index(index), cx), AppPlace::Passage { report, passage } => self.open_report_location(report, ReportLocate::Passage(passage), cx), AppPlace::Fisher { item, attempt, receipt } => self.open_fisher_receipt(item, attempt, receipt, cx),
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
