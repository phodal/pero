//! A report-cell correction chooses its status. Quote count does not decide it.
use super::model::{matrix_missing_request, matrix_value_request, ReportCellStatus};

pub(crate) fn matrix_correction(paper_id: &str, column_id: &str, value: &str, quotes: &[String], status: ReportCellStatus, reason: &str) -> Option<Vec<u8>> {
    match status {
        ReportCellStatus::Missing => matrix_missing_request(paper_id, column_id, reason),
        ReportCellStatus::Supported => matrix_value_request(paper_id, column_id, value, quotes, false, reason),
        ReportCellStatus::Conflict => matrix_value_request(paper_id, column_id, value, quotes, true, reason),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn id() -> String {
        "ab".repeat(32)
    }

    #[test]
    fn matrix_correction_keeps_status_apart_from_quote_count() {
        let paper = id();
        let supported = matrix_correction(&paper, "dose", "5 mg", &["Exact".into(), "Other".into()], ReportCellStatus::Supported, "").unwrap();
        let supported: serde_json::Value = serde_json::from_slice(&supported).unwrap();
        assert_eq!(supported["cell"]["status"], "supported");
        assert_eq!(supported["cell"]["evidence"].as_array().unwrap().len(), 2);

        let conflict = matrix_correction(&paper, "dose", "5 mg", &["Exact".into(), "Other".into()], ReportCellStatus::Conflict, "Checked").unwrap();
        let conflict: serde_json::Value = serde_json::from_slice(&conflict).unwrap();
        assert_eq!(conflict["cell"]["status"], "conflict");
        assert_eq!(conflict["cell"]["evidence"][1]["quote"], "Other");
        assert!(matrix_correction(&paper, "dose", "5 mg", &["Exact".into()], ReportCellStatus::Conflict, "").is_none());
        assert!(matrix_correction(&paper, "dose", "5 mg", &["Exact".into()], ReportCellStatus::Supported, "").is_some());

        let missing = matrix_correction(&paper, "dose", "5 mg", &["Exact".into()], ReportCellStatus::Missing, "No passage").unwrap();
        let missing: serde_json::Value = serde_json::from_slice(&missing).unwrap();
        assert_eq!(missing["cell"]["status"], "missing");
        assert_eq!(missing["cell"]["value"], "");
        assert!(missing["cell"]["evidence"].as_array().unwrap().is_empty());
    }
}
