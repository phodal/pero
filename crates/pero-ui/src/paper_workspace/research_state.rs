//! Applies report matrix receipts to the currently open record.
use super::{OpenRecord, ReportView, StudyView};
use super::super::super::model::ReportMatrixState;
impl OpenRecord {
    fn primary_report(&self) -> Option<&ReportView> {
        main_or_study_report(self.report.as_ref(), self.study.as_ref())
    }

    pub(super) fn apply_matrix_read(&mut self, id: &str, write_generation: u64, state: ReportMatrixState) {
        if self.matrix_write_generation == write_generation && self.primary_report().is_some_and(|report| report.id == id) {
            self.corrected = state.matrix;
            self.revisions = state.revisions;
        }
    }

    pub(super) fn apply_matrix_write(&mut self, id: &str, state: ReportMatrixState) -> bool {
        if self.primary_report().is_some_and(|report| report.id == id) {
            self.matrix_write_generation += 1;
            self.corrected = state.matrix;
            self.revisions = state.revisions;
        } else if let Some(answer) = self.answers.iter_mut().find(|answer| answer.report.id == id) {
            answer.report.matrix = state.matrix;
            answer.revisions = state.revisions;
        } else {
            return false;
        }
        self.edit = None;
        self.edit_report = None;
        true
    }
}

pub(super) fn main_or_study_report<'a>(report: Option<&'a ReportView>, study: Option<&'a StudyView>) -> Option<&'a ReportView> {
    report.or_else(|| study.and_then(|study| study.report.as_ref()))
}


#[cfg(test)]
mod tests {
    use super::*;
    use super::super::{ReportCellStatus, ReportMatrix, ReportRevision};

    #[test]
    fn study_correction_restores_and_stale_matrix_read_cannot_revert_it() {
        let report = ReportView {
            id: "report".into(), title: "Answer".into(), limitations: String::new(), sections: Vec::new(),
            matrix: None, experiments: Vec::new(), intent_id: String::new(), pages: false,
        };
        let study = StudyView {
            id: "study".into(), question: String::new(), gaps: Vec::new(), findings: Vec::new(),
            report: Some(report), paper_ids: Vec::new(), intent_id: String::new(), steps: Vec::new(),
            budget: super::super::super::super::model::StudyBudget { used: 0, limit: 0 },
        };
        let mut record = OpenRecord {
            title: String::new(), generation: 1, error: None, report: None, study: Some(study), question: None,
            export_note: None, export_failed: false, corrected: None, revisions: Vec::new(), matrix_write_generation: 0, edit: None,
            passages: Vec::new(), finding: None, gaps: Vec::new(), discussed: None, open_details: Vec::new(),
            answers: Vec::new(), answers_pending: false, answers_error: None, answer_findings: Vec::new(), edit_report: Some("report".into()),
        };
        let state = |version| ReportMatrixState {
            matrix: Some(ReportMatrix { columns: Vec::new(), cells: Vec::new() }),
            revisions: vec![ReportRevision { version, reason: String::new(), value: String::new(), status: ReportCellStatus::Missing }],
        };
        record.apply_matrix_read("report", 0, state(1));
        assert_eq!(record.revisions[0].version, 1);
        assert!(record.apply_matrix_write("report", state(2)));
        assert!(record.edit_report.is_none());
        record.apply_matrix_read("report", 0, state(1));
        assert_eq!(record.revisions[0].version, 2);
        record.apply_matrix_read("unrelated-report", 1, state(3));
        assert_eq!(record.revisions[0].version, 2);
    }
}
