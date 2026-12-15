use super::*;
use serde_json::json;

#[test]
fn saved_report_keeps_sections_and_exact_quotes() {
    let id = "ab".repeat(32);
    let payload = json!({
        "id": id,
        "intentId": id,
        "title": "Notes",
        "limitations": "Unverified",
        "acceptance": "unverified",
        "sections": [{
            "heading": "Method",
            "content": "The source says this.",
            "paperIds": [id, "short", id],
            "evidence": [{"paperId": id, "passageId": id, "quote": "Exact sentence"}]
        }, {
            "heading": "Indexed",
            "content": "See [cell](evidence:2).",
            "evidence": [{"quote": "  "}, {"paperId": id, "quote": " Second cell\n"}, {"paperId": id, "quote": "Ninth"}, {"paperId": id, "quote": "Tenth"}, {"paperId": id, "quote": "Eleventh"}, {"paperId": id, "quote": "Twelfth"}, {"paperId": id, "quote": "Thirteenth"}, {"paperId": id, "quote": "Fourteenth"}, {"paperId": id, "quote": "Dropped"}]
        }],
        "experiments": [
            {"title": "Rerun", "status": "passed", "expected": "Same table", "observed": "Same table", "limitations": "One seed", "paperIds": [id], "evidence": [{"paperId": id, "quote": "Exact sentence"}], "commands": ["python check.py"], "files": [{"path": "check.py", "content": "print(1)"}]},
            {"title": "Dropped", "status": "other"}
        ],
        "matrix": {
            "columns": [{"id": "dose", "label": "Dose"}, {"id": "dose", "label": "Duplicate"}, {"id": "", "label": "Dropped"}],
            "cells": [
                {"paperId": id, "columnId": "dose", "value": "10 mg", "status": "supported", "evidence": [{"quote": "Exact sentence"}]},
                {"paperId": id, "columnId": "dose", "value": "again", "status": "supported", "evidence": [{"quote": "Second"}]},
                {"paperId": id, "columnId": "missing-column", "value": "no", "status": "supported", "evidence": [{"quote": "No"}]},
                {"paperId": "short", "columnId": "dose", "value": "no", "status": "conflict", "evidence": [{"quote": "A"}, {"quote": "B"}]}
            ]
        }
    });
    let report = parse_report(payload.to_string().as_bytes()).unwrap();
    assert_eq!(report.sections[0].quotes[0].quote, "Exact sentence");
    assert!(report.sections[1].quotes[0].quote.is_empty());
    assert_eq!(report.sections[1].quotes[1].quote, " Second cell\n");
    assert_eq!(report.sections[1].quotes[1].paper_id, id);
    assert_eq!(report.sections[1].quotes.len(), 8);
    assert_eq!(report.sections[0].quotes[0].paper_id, id);
    assert_eq!(report.sections[0].quotes[0].passage_id, id);
    assert_eq!(report.sections[0].paper_ids, vec![id.clone()]);
    assert_eq!(report.experiments[0].paper_ids, vec![id.clone()]);
    assert!(!report.pages);
    let paged = parse_report(json!({"id": id, "title": "Notes", "presentation": "pages", "sections": [{"heading": "Method", "content": ""}]}).to_string().as_bytes()).unwrap();
    assert!(paged.pages);
    let plain = parse_report(json!({"id": id, "title": "Notes", "presentation": "html", "sections": [{"heading": "Method", "content": ""}]}).to_string().as_bytes()).unwrap();
    assert!(!plain.pages);
    assert_eq!(report.intent_id, id);
    assert_eq!(report.experiments.len(), 1);
    assert_eq!(report.experiments[0].title, "Rerun");
    assert_eq!(report.experiments[0].status, ExperimentStatus::Passed);
    assert_eq!(report.experiments[0].commands, vec!["python check.py".to_string()]);
    assert_eq!(report.experiments[0].quotes[0].quote, "Exact sentence");
    assert_eq!(report.experiments[0].files[0].path, "check.py");
    assert!(evidence_request(&id, &id, "Exact sentence", &id).is_some());
    assert!(evidence_request(&id, &id, "  ", "").is_none());
    let raw = "  Exact source\n";
    let body: serde_json::Value = serde_json::from_slice(&evidence_request(&id, &id, raw, &id).unwrap()).unwrap();
    assert_eq!(body["quote"], raw);
    let digest = "cd".repeat(32);
    let mut response = json!({"paperId": id, "quote": raw, "pdf": {
        "documentId": id, "fileDigest": digest, "verification": "pdf-text-match", "pages": [3],
        "anchor": {"page": 3, "start": 2, "end": 17}}});
    let (pin, _) = frozen_evidence(response.to_string().as_bytes(), &id, raw).unwrap();
    assert_eq!((pin.document_id, pin.digest, pin.page), (id.clone(), digest.clone(), 3));
    assert!(frozen_evidence(response.to_string().as_bytes(), &id, raw.trim()).is_none());
    assert!(frozen_evidence(response.to_string().as_bytes(), &digest, raw).is_none());
    response["pdf"]["verification"] = json!("page-text-match");
    assert!(frozen_evidence(response.to_string().as_bytes(), &id, raw).is_none());
    response["pdf"]["verification"] = json!("pdf-text-match");
    response["pdf"]["fileDigest"] = serde_json::Value::Null;
    assert!(frozen_evidence(response.to_string().as_bytes(), &id, raw).is_none());
    let located = parse_evidence_place(json!({"quote": "Exact line", "heading": "Page 3", "before": "See ", "after": " here", "pdf": {"pages": [3], "rects": [{"x": 2.0, "y": 0.0, "width": 0.1, "height": 0.1}], "anchor": {"page": 3, "start": 4, "end": 14, "rects": [{"x": 0.25, "y": 0.5, "width": 0.25, "height": 0.125}]}}}).to_string().as_bytes()).unwrap();
    assert!(matches!(located.place, EvidencePlace::One(focus) if (focus.page, focus.start, focus.end) == (3, 4, 14) && focus.rects == vec![PdfRegion { x: 0.25, y: 0.5, width: 0.25, height: 0.125 }]));
    assert_eq!(located.context.quote, "Exact line");
    assert_eq!(located.context.heading, "Page 3");
    assert_eq!(located.context.before, "See ");
    assert!(!located.context.page_only);
    let pages_only = parse_evidence_place(json!({"pdf": {"pages": [2], "verification": "page-text-match"}}).to_string().as_bytes()).unwrap();
    assert!(matches!(pages_only.place, EvidencePlace::One(ref focus) if focus.end == 0 && focus.rects.is_empty() && !evidence_match(focus)));
    let marked = parse_evidence_place(json!({"pdf": {"pages": [4], "rects": [{"x": 0.5, "y": 0.25, "width": 0.25, "height": 0.25}]}}).to_string().as_bytes()).unwrap();
    assert!(matches!(marked.place, EvidencePlace::One(focus) if focus.page == 4 && focus.rects == vec![PdfRegion { x: 0.5, y: 0.25, width: 0.25, height: 0.25 }]));
    assert!(pages_only.context.page_only);
    let choices = parse_evidence_place(json!({"pdf": {"pages": [2], "candidateCount": 8, "candidates": [{"page": 2, "start": 1, "end": 4, "rects": [{"x": 0.25, "y": 0.25, "width": 0.25, "height": 0.25}]}, {"page": 5, "start": 8, "end": 11}]}}).to_string().as_bytes()).unwrap();
    assert!(matches!(choices.place, EvidencePlace::Choices(items) if items.places.len() == 2 && items.total == 8 && items.places[1].page == 5 && items.places[0].rects.len() == 1 && items.places[1].rects.is_empty() && items.places.iter().all(evidence_match)));
    let found = read_evidence(Ok(json!({"quote": "Exact line", "pdf": {"pages": [3]}}).to_string().as_bytes()));
    assert!(matches!(found, EvidenceRead::Located(_)));
    assert!(matches!(read_evidence(Ok(json!({"quote": "Exact line"}).to_string().as_bytes())), EvidenceRead::Missing));
    assert!(matches!(read_evidence(Ok(b"not-json")), EvidenceRead::Failed));
    let absent = format!("400 {}", json!({"code": "research_invalid", "detail": "Evidence quotation is absent from the frozen source"}));
    assert!(matches!(read_evidence(Err(absent.as_str())), EvidenceRead::Missing));
    let mismatch = format!("400 {}", json!({"detail": "quote 'Exact' does not exactly match passage ab"}));
    assert!(matches!(read_evidence(Err(mismatch.as_str())), EvidenceRead::Missing));
    assert!(matches!(read_evidence(Err(r#"400 {"detail":"Evidence is outside the cited sources"}"#)), EvidenceRead::Failed));
    assert!(matches!(read_evidence(Err(r#"500 {"detail":"Cannot read or write the research data directory"}"#)), EvidenceRead::Failed));
    assert!(matches!(read_evidence(Err("connection refused")), EvidenceRead::Failed));
    let matrix = report.matrix.unwrap();
    assert_eq!(matrix.columns.len(), 1);
    assert_eq!(matrix.columns[0].label, "Dose");
    assert_eq!(matrix.cells.len(), 1);
    assert_eq!(matrix.cells[0].status, ReportCellStatus::Supported);
    assert_eq!(matrix.cells[0].value, "10 mg");
    assert_eq!(matrix.cells[0].quotes, vec!["Exact sentence".to_string()]);
    assert_eq!(matrix.cells[0].passage_ids, vec!["".to_string()]);
    let corrected = parse_report_matrix_state(json!({"matrix": payload["matrix"], "revisions": [{"version": 2, "reason": "Checked the table", "cell": {"value": "5 mg", "status": "supported"}}, {"version": 0, "cell": {"status": "supported"}}]}).to_string().as_bytes()).unwrap();
    assert_eq!(corrected.revisions.len(), 1);
    assert_eq!(corrected.revisions[0].value, "5 mg");
    assert_eq!(report_matrix_path(&id).as_deref(), Some(format!("/api/reports/{id}/matrix").as_str()));
    assert!(matrix_missing_request(&id, "dose", "Checked the table").is_some());
    assert!(matrix_missing_request(&id, "dose", &"n".repeat(2001)).is_none());
    assert!(matrix_missing_request("short", "dose", "").is_none());
    assert!(matrix_value_request(&id, "dose", "5 mg", &["Exact sentence".into()], &[], false, "Checked").is_some());
    assert!(matrix_value_request(&id, "dose", "5 mg", &["A".into(), "A".into()], &[], true, "").is_none());
    assert!(matrix_value_request(&id, "dose", "  ", &["Exact sentence".into()], &[], false, "").is_none());
    let replaced = matrix_quote_request(&id, "dose", "5 mg", &["Old".into(), "Other".into()], "New", true, "").unwrap();
    let replaced: serde_json::Value = serde_json::from_slice(&replaced).unwrap();
    assert_eq!(replaced["cell"]["evidence"][0]["quote"], "New");
    assert_eq!(replaced["cell"]["status"], "conflict");
    assert!(matrix_quote_request(&id, "dose", "5 mg", &["Old".into()], "  ", false, "").is_none());
    assert_eq!(report_path(&id).as_deref(), Some(format!("/api/reports/{id}").as_str()));
    let exported = parse_report_export(json!({"filename": "research-abc.md", "content": "# Notes", "mime": "text/markdown"}).to_string().as_bytes()).unwrap();
    assert_eq!(exported.content, "# Notes");
    assert_eq!(report_export_path(&id, "json").as_deref(), Some(format!("/api/reports/{id}/export?format=json").as_str()));
    assert!(report_export_path(&id, "pdf").is_none());
    assert!(parse_report_export(br#"{"filename":"../x.md","content":"","mime":"text/markdown"}"#).is_err());
    let figure = "12".repeat(32);
    let cells = parse_matrix(json!({"cells": [{"id": id, "column": "Evidence", "annotation": {"paperId": id, "page": 2, "kind": "highlight", "quote": "Exact", "note": ""}}, {"id": figure, "column": "Figure", "annotation": {"id": figure, "paperId": id, "page": 3, "kind": "figure", "quote": "", "note": "Plot"}}, {"id": "short", "column": "Evidence", "annotation": {"paperId": id, "page": 1, "kind": "highlight", "quote": "Dropped"}}]}).to_string().as_bytes()).unwrap();
    assert_eq!(cells.len(), 2);
    assert_eq!(cells[0].column, "Evidence");
    assert_eq!(cells[0].page, 2);
    assert_eq!(cells[0].quote, "Exact");
    assert_eq!(cells[1].kind, "figure");
    assert_eq!(cells[1].annotation_id, figure);
    assert_eq!(annotation_image_path(&figure).as_deref(), Some(format!("/api/annotations/{figure}/image").as_str()));
    let png = base64::Engine::decode(&base64::engine::general_purpose::STANDARD, "iVBORw0KGgoAAAANSUhEUgAAAAEAAAABCAYAAAAfFcSJAAAADUlEQVR42mP8z8BQDwAEhQGAhKmMIQAAAABJRU5ErkJggg==").unwrap();
    assert_eq!(parse_png(&png).unwrap(), png);
    assert!(parse_png(b"\x89PNG").is_err());
    assert_eq!(figure_download_name(3).as_deref(), Some("figure-3.png"));
    assert!(figure_download_name(0).is_none());
    assert!(matrix_add_request(&id, "Evidence").is_some());
    assert!(matrix_add_request(&id, "  ").is_none());
    let study = parse_study(json!({"id": id, "intentId": id, "question": "What changed?", "paperIds": [id, "short", id], "gaps": ["scale"], "budget": {"used": 2, "limit": 24, "remaining": 22}, "steps": [{"action": "read", "page": 3}, {"action": "search", "query": " dose "}, {"action": "recall"}, {"action": "note"}, {"action": "finalize", "page": 0}], "findings": [{"text": "A finding", "evidence": [{"paperId": id, "passageId": id, "quote": "Exact sentence"}]}, {"text": "  "}], "report": payload}).to_string().as_bytes()).unwrap();
    assert_eq!(study.findings.len(), 1);
    assert_eq!(study.findings[0].text, "A finding");
    assert_eq!(study.findings[0].quotes[0].quote, "Exact sentence");
    assert_eq!(study.intent_id, id);
    assert_eq!(study.paper_ids, vec![id.clone()]);
    assert_eq!(study.budget, StudyBudget { used: 2, limit: 24 });
    assert_eq!(study.steps.len(), 4);
    assert_eq!(study.steps[0].action, StudyAction::Read);
    assert_eq!(study.steps[0].page, Some(3));
    assert_eq!(study.steps[1].query, "dose");
    assert!(study.steps[3].page.is_none());
    assert_eq!(study_step_line("Read source", Some("Page 3"), ""), "Read source — Page 3");
    assert_eq!(study_step_line("Search source", None, "dose"), "Search source: dose");
    let open = parse_study(json!({"id": id, "question": "What changed?", "budget": {"used": 30, "limit": 0}}).to_string().as_bytes()).unwrap();
    assert_eq!(open.budget, StudyBudget { used: 0, limit: 24 });
    assert_eq!(study_continuation(&study)["studyId"], id);
    assert_eq!(study_continuation(&study)["fullText"], true);
    assert_eq!(study.report.unwrap().title, "Notes");
    assert!(parse_report(br#"{"title":"Missing id"}"#).is_err());
}
