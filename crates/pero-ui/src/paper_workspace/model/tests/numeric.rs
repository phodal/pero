use super::*;

fn numeric_candidate(metric: &str, condition: &str, series: &str, statistic: &str, unit: &str) -> NumericValue {
    NumericValue { id: String::new(), metric: metric.into(), condition: condition.into(), series: series.into(), statistic: statistic.into(), detail: String::new(), unit: unit.into(), raw_text: String::new(), value: "1".into(), source: String::new(), method: String::new(), extraction_id: String::new(), ticks: String::new(), scale: String::new(), multiplier: String::new(), pixel: String::new() }
}

fn numeric_check(id: &str, candidate: NumericValue) -> NumericAssessment {
    NumericAssessment { id: id.into(), status: "needs_review".into(), issues: Vec::new(), candidates: vec![candidate], cross_check: String::new(), caption_axis: String::new(), grade: String::new(), extraction_id: String::new() }
}

#[test]
fn numeric_history_keeps_the_latest_assessment() {
    let assessments: Vec<_> = (1..=17)
        .map(|id| serde_json::json!({"id": format!("{id:064x}"), "assessment": {"status": "observed"}}))
        .collect();
    let snapshot = parse_numeric_snapshot(&serde_json::to_vec(&serde_json::json!({"assessments": assessments})).unwrap()).unwrap();
    assert_eq!(snapshot.assessments.len(), 16);
    assert_eq!(snapshot.assessments[0].id, format!("{:064x}", 2));
    assert_eq!(snapshot.assessment_id, format!("{:064x}", 17));
}

#[test]
fn numeric_results_keep_the_latest_matching_identity() {
    let auc = numeric_candidate("AUC", "test", "A", "mean", "1");
    let later = numeric_candidate("AUC", "test", "A", "mean", "1");
    let other = numeric_candidate("F1", "test", "B", "mean", "1");
    let partial = numeric_candidate("AUC", "", "", "", "1");
    let checks = vec![numeric_check("one", auc), numeric_check("two", later), numeric_check("three", other), numeric_check("four", partial.clone()), numeric_check("five", partial)];
    assert_eq!(numeric_result_indexes(&checks), vec![1, 2, 3, 4]);
    assert_eq!(numeric_result_indexes(&[numeric_check("", numeric_candidate("AUC", "", "", "", ""))]), vec![0]);
    assert_eq!(kept_record_index(Some(2), Some(0), 4, true), Some(2));
    assert_eq!(kept_record_index(None, Some(0), 3, true), None);
    assert_eq!(kept_record_index(None, Some(1), 3, false), Some(1));
    assert_eq!(kept_record_index(None, Some(5), 3, false), None);
}
