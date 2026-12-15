use super::*;
use serde_json::json;

#[test]
fn saved_pdf_keeps_page_text_in_order() {
    let id = "ef".repeat(32);
    let note = "ab".repeat(32);
    let payload = json!({
        "document": {
            "id": id,
            "fileDigest": id,
            "sourceUrl": "https://cdn.example/file.pdf",
            "pages": [
                {"number": 2, "text": "Second"},
                {"number": 2, "text": "Duplicate"},
                {"number": 1, "text": "First"}
            ]
        },
        "annotations": [
            {"id": note, "documentId": id, "page": 2, "kind": "highlight", "quote": "Exact line", "note": "Check this", "rects": [{"x": 0.1, "y": 0.2, "width": 0.3, "height": 0.05}, {"x": 2.0, "y": 0.0, "width": 0.1, "height": 0.1}]},
            {"id": "12".repeat(32), "documentId": id, "page": 1, "kind": "highlight", "quote": "First line"},
            {"id": "34".repeat(32), "documentId": id, "page": 3, "kind": "figure", "quote": "", "note": "", "rects": [{"x": 0.4, "y": 0.5, "width": 0.2, "height": 0.2}]},
            {"id": note, "documentId": id, "page": 1, "kind": "other", "quote": "Dropped"},
            {"id": "cd".repeat(32), "documentId": "11".repeat(32), "page": 1, "kind": "highlight", "quote": "Other document"}
        ],
        "originalUrl": "https://publisher.example/original.pdf"
    });
    let pdf = parse_pdf(payload.to_string().as_bytes()).unwrap().unwrap();
    assert_eq!(pdf.source_url, "https://cdn.example/file.pdf");
    assert_eq!(pdf.original_url, "https://publisher.example/original.pdf");
    assert_eq!(original_page("https://arxiv.org/html/1", "https://arxiv.org/abs/1", "https://publisher.example/full", "https://doi.org/10.1/x", false, &pdf.original_url, &pdf.source_url, "https://example.invalid/p"), "https://arxiv.org/html/1");
    assert_eq!(original_page("", "", "https://publisher.example/full", "https://doi.org/10.1/x", false, "", "", "https://example.invalid/p"), "https://publisher.example/full");
    assert_eq!(original_page("", "", "", "", true, &pdf.original_url, &pdf.source_url, "urn:sha256:ab"), "https://publisher.example/original.pdf");
    assert_eq!(original_page("", "", "", "", true, "", &pdf.source_url, "urn:sha256:ab"), "https://cdn.example/file.pdf");
    assert_eq!(original_page("", "", "", "", false, "", "", "http://example.invalid/p"), "");
    assert_eq!(original_page("http://example.invalid/html", "https://arxiv.org/abs/1", "", "", false, "", "", "https://example.invalid/p"), "");
    assert_eq!(shown_reading(None, false, false, false), ReadingView::Text);
    assert_eq!(shown_reading(None, false, true, false), ReadingView::Pdf);
    assert_eq!(shown_reading(None, true, true, false), ReadingView::Tex);
    assert_eq!(shown_reading(Some(ReadingView::Text), true, true, false), ReadingView::Text);
    assert_eq!(shown_reading(Some(ReadingView::Pdf), true, true, true), ReadingView::Text);
    assert_eq!(shown_reading(Some(ReadingView::Source), false, true, false), ReadingView::Source);
    assert!(pdf_view_ready(true, false, false));
    assert!(pdf_view_ready(false, true, false));
    assert!(pdf_view_ready(false, false, true));
    assert!(!pdf_view_ready(false, false, false));
    assert!(notes_beside_page(true, ReadingView::Pdf));
    assert!(!notes_beside_page(false, ReadingView::Pdf));
    assert!(!notes_beside_page(true, ReadingView::Text));
    assert!(!notes_beside_page(true, ReadingView::Tex));
    assert!(!notes_beside_page(true, ReadingView::Source));
    assert!(reader_control_on_bar(ReaderControl::Page));
    assert!(reader_control_on_bar(ReaderControl::Zoom));
    assert!(reader_control_on_bar(ReaderControl::Notes));
    assert!(!reader_control_on_bar(ReaderControl::PageAction));
    assert!(pins_reader_tools(ReadingView::Pdf, 2));
    assert!(pins_reader_tools(ReadingView::Tex, 1));
    assert!(!pins_reader_tools(ReadingView::Pdf, 0));
    assert!(!pins_reader_tools(ReadingView::Text, 4));
    assert!(!pins_reader_tools(ReadingView::Source, 4));
    assert_eq!([ReadingView::Text, ReadingView::Pdf, ReadingView::Tex, ReadingView::Source].map(ReadingView::key), ["paper.reader.text", "paper.pdf.title", "paper.texfile.tex", "paper.reader.source"]);
    assert_eq!(pdf_jump_page(" 12 ", 20), Some(12));
    assert_eq!(pdf_jump_page("03", 20), Some(3));
    assert_eq!(pdf_jump_page("0", 20), None);
    assert_eq!(pdf_jump_page("21", 20), None);
    assert_eq!(pdf_jump_page("", 20), None);
    assert_eq!(pdf_jump_page("1e2", 20), None);
    assert_eq!(pdf_jump_page("1", 0), None);
    assert_eq!(pdf_jump_page(&"9".repeat(7), 20), None);
    assert_eq!(pdf.pages.iter().map(|page| page.number).collect::<Vec<_>>(), vec![1, 2]);
    assert_eq!(pdf.file_digest, id);
    assert_eq!(pdf.pages[0].text, "First");
    assert_eq!(pdf.pages[1].text, "Second");
    let focus = quote_focus(&pdf.pages, "Second").unwrap();
    assert_eq!((focus.page, focus.start, focus.end), (2, 0, 6));
    assert!(quote_focus(&pdf.pages, "  ").is_none());
    let marked = quote_focus(&[PdfPageText { number: 3, text: "See Exact line here".into() }], "Exact line").unwrap();
    assert_eq!((marked.page, marked.start, marked.end), (3, 4, 14));
    assert_eq!(pdf.notes.iter().map(|item| item.page).collect::<Vec<_>>(), vec![1, 2, 3]);
    assert_eq!(pdf.notes[1].quote, "Exact line");
    assert_eq!(pdf.notes[1].rects, vec![PdfRegion { x: 0.1, y: 0.2, width: 0.3, height: 0.05 }]);
    assert_eq!(pdf.notes[2].kind, "figure");
    assert_eq!(saved_page_marks(&pdf.notes, 2), vec![(false, PdfRegion { x: 0.1, y: 0.2, width: 0.3, height: 0.05 })]);
    assert_eq!(saved_page_marks(&pdf.notes, 3), vec![(true, PdfRegion { x: 0.4, y: 0.5, width: 0.2, height: 0.2 })]);
    assert!(saved_page_marks(&pdf.notes, 1).is_empty());
    assert_eq!(focused_note_rects(&pdf.notes, 2, &pdf.notes[1].id), pdf.notes[1].rects);
    assert!(focused_note_rects(&pdf.notes, 1, &pdf.notes[1].id).is_empty());
    assert!(focused_note_rects(&pdf.notes, 2, "missing").is_empty());
    let figure = "34".repeat(32);
    assert_eq!(numeric_path(&figure).as_deref(), Some(format!("/api/numeric?annotationId={figure}").as_str()));
    assert_eq!(extraction_image_path(&figure).as_deref(), Some(format!("/api/numeric/extractions/{figure}/image").as_str()));
    assert!(extraction_image_path("short").is_none());
    let extract: serde_json::Value = serde_json::from_slice(&numeric_extract_request(&figure).unwrap()).unwrap();
    assert_eq!(extract["annotationId"], figure);
    assert!(numeric_extract_request("short").is_none());
    let frozen: serde_json::Value = serde_json::from_slice(&numeric_freeze_request(&figure).unwrap()).unwrap();
    assert_eq!(frozen["assessmentId"], figure);
    assert!(numeric_freeze_request("short").is_none());
    assert_eq!(numeric_report_path(&figure).as_deref(), Some(format!("/api/numeric/assessments/{figure}/report").as_str()));
    assert_eq!(numeric_reference_report_path(&figure).as_deref(), Some(format!("/api/numeric/references/{figure}/report").as_str()));
    assert!(numeric_reference_report_path("short").is_none());
    let report = parse_numeric_report(json!({"title": "Numeric reference: Attention", "sections": [{"heading": "Checks", "content": "No blockers."}, {"heading": "  "}]}).to_string().as_bytes()).unwrap();
    assert_eq!(report.title, "Numeric reference: Attention");
    assert_eq!(report.sections, vec![("Checks".to_string(), "No blockers.".to_string())]);
    assert!(parse_numeric_report(br#"{"sections":[]}"#).is_err());
    let values = parse_numeric_snapshot(json!({
        "assessments": [{"id": note, "evidence": [{"id": "early", "identity": {"metric": "F1", "unit": "1"}, "value": 0.5, "rawText": "0.50"}], "assessment": {"status": "numeric_ready", "issues": ["unit_missing"]}}, {"id": figure, "evidence": [
            {"id": "old", "identity": {"metric": "AUC", "condition": "test", "unit": "1"}, "value": 0.8, "rawText": "0.80"},
            {"id": id, "identity": {"metric": "AUC", "condition": "test", "series": "A", "statistic": "mean", "unit": "1"}, "value": 0.91, "rawText": "0.91", "sourceKind": "figure", "method": "visual", "extractionId": note, "axis": {"ticks": [{"pixel": 0, "rawText": "0"}, {"pixel": 100, "rawText": "10"}], "scale": "linear", "multiplier": 1, "pixel": 40}}
        ], "assessment": {"status": "needs_review", "supersededIds": ["old"], "issues": ["unit_missing", "not_a_code", "unit_missing"], "crossCheck": {"status": "no_conflict"}, "captionAxisCrossCheck": {"status": "conflict"}, "confidence": {"level": "low"}}, "extractionId": note}],
        "extractions": [
            {"result": {"classification": "native", "nativeRegionText": "old"}},
            {"id": note, "result": {"classification": "image_based", "status": "needs-review", "nativeRegionText": "12 N", "nativePageText": "See 12 N on the page.", "ocr": {"status": "observed", "text": "12 N"}, "anchor": {"id": id, "documentId": id, "fileDigest": id, "page": 4, "verification": "pdf-region", "rects": [{"x": 0.1, "y": 0.2, "width": 0.3, "height": 0.05}]}}}
        ],
        "references": [{"id": figure, "reference": {"identity": {"metric": "AUC", "unit": "1"}, "value": 1}}, {"id": "short", "reference": {"identity": {"metric": "F1", "unit": "1"}, "value": 2}}]
    }).to_string().as_bytes()).unwrap();
    assert_eq!(values.assessment_id, figure);
    assert_eq!(values.issues, vec!["unit_missing".to_string()]);
    assert_eq!(numeric_issue_key("unit_missing"), Some("paper.numeric.issue.unit_missing"));
    assert!(numeric_issue_key("not_a_code").is_none());
    assert_eq!(values.status, "needs_review");
    assert_eq!(numeric_status_key(&values.status), Some("paper.numeric.review"));
    assert_eq!(values.candidates.len(), 1);
    assert_eq!(values.candidates[0].metric, "AUC");
    assert_eq!(values.candidates[0].value, "0.91");
    assert_eq!(values.candidates[0].detail, "test · A · mean");
    assert_eq!(values.candidates[0].id, id);
    assert_eq!(values.candidates[0].condition, "test");
    assert_eq!(values.candidates[0].series, "A");
    assert_eq!(values.candidates[0].statistic, "mean");
    assert_eq!(values.candidates[0].source, "figure");
    assert_eq!(values.candidates[0].method, "visual");
    assert_eq!(numeric_source_key(&values.candidates[0].source), Some("paper.numeric.figure"));
    assert_eq!(numeric_method_key(&values.candidates[0].method), Some("paper.numeric.visual"));
    assert!(numeric_source_key("scan").is_none());
    assert!(numeric_method_key("guess").is_none());
    assert_eq!(values.candidates[0].extraction_id, note);
    assert_eq!(values.candidates[0].ticks, "0,0\n100,10");
    assert_eq!(values.candidates[0].scale, "linear");
    assert_eq!(values.candidates[0].multiplier, "1");
    assert_eq!(values.candidates[0].pixel, "40");
    assert_eq!(values.assessments[1].extraction_id, note);
    assert!(values.assessments[0].candidates[0].id.is_empty());
    assert_eq!(values.assessments.len(), 2);
    assert_eq!(values.assessments[0].id, note);
    assert_eq!(values.assessments[0].status, "numeric_ready");
    assert_eq!(values.assessments[0].candidates[0].metric, "F1");
    assert_eq!(values.assessments[1].id, figure);
    assert!(values.assessments[0].cross_check.is_empty());
    assert!(values.assessments[0].grade.is_empty());
    assert_eq!(values.assessments[1].cross_check, "no_conflict");
    assert_eq!(values.assessments[1].caption_axis, "conflict");
    assert_eq!(values.assessments[1].grade, "low");
    assert_eq!(numeric_check_key("no_conflict"), Some("paper.numeric.check.clear"));
    assert!(numeric_check_key("other").is_none());
    assert_eq!(numeric_grade_key("medium"), Some("paper.numeric.grade.medium"));
    assert_eq!(values.references[0].id, figure);
    assert_eq!(values.references[0].value.value, "1");
    assert!(values.references[1].id.is_empty());
    assert_eq!(values.references[1].value.value, "2");
    assert_eq!(values.classification, "image_based");
    assert_eq!(numeric_classification_key(&values.classification), Some("paper.numeric.image"));
    assert_eq!(values.region_text, "12 N");
    assert_eq!(values.page_text, "See 12 N on the page.");
    assert_eq!(values.ocr_text, "12 N");
    assert_eq!(values.extractions.len(), 2);
    assert_eq!(values.extractions[0].region_text, "old");
    assert_eq!(values.extractions[1].status, "needs-review");
    assert_eq!(values.extractions[1].ocr_status, "observed");
    assert!(values.extractions[0].id.is_empty());
    assert_eq!(values.extractions[1].id, note);
    assert_eq!(values.extractions[1].source.as_ref().map(|source| source.page), Some(4));
    assert_eq!(values.extractions[1].source.as_ref().map(|source| source.document_id.as_str()), Some(id.as_str()));
    assert_eq!(values.extractions[1].source.as_ref().map(|source| source.rects.len()), Some(1));
    assert!(parse_numeric_snapshot(br#"{"assessments":[]}"#).unwrap().candidates.is_empty());
    assert!(parse_pdf(br#"{"document":null}"#).unwrap().is_none());
    let regions = parse_highlight_regions(json!({"rects": [{"x": 0.1, "y": 0.2, "width": 0.3, "height": 0.05}]}).to_string().as_bytes()).unwrap();
    assert_eq!(regions[0].x, 0.1);
    assert!(parse_highlight_regions(json!({"rects": [{"x": 0.0, "y": 0.0, "width": 0.0, "height": 0.1}]}).to_string().as_bytes()).is_err());
    assert!(highlight_locate_request(&id, &id, 2, 0, 5).is_some());
    assert!(highlight_locate_request(&id, &id, 2, 0, 4001).is_none());
    assert!(highlight_request(&id, &id, 2, "Exact", &regions, "Check this").is_some());
    assert!(highlight_request(&id, &id, 2, "", &regions, "").is_none());
    assert!(highlight_request(&id, &id, 2, "Exact", &regions, &"n".repeat(4001)).is_none());
    assert!(context_request(&id, &id, &id, 2, "Exact", &regions).is_some());
    assert!(context_request(&id, &id, &id, 2, "", &regions).is_none());
    assert_eq!(parse_context_id(json!({"id": id}).to_string().as_bytes()).as_deref(), Ok(id.as_str()));
    assert_eq!(discuss_selection(&id, &id).unwrap()["contextId"], id);
    let page_context = page_context_request(&id, &id, &id, 2, &"P".repeat(4001), "").unwrap();
    let page_context: serde_json::Value = serde_json::from_slice(&page_context).unwrap();
    assert_eq!(page_context["page"], 2);
    assert!(page_context.get("rects").is_none());
    assert!(page_context.get("texPreviewId").is_none());
    let preview_context = page_context_request(&id, &id, &id, 2, "Typeset", &id).unwrap();
    let preview_context: serde_json::Value = serde_json::from_slice(&preview_context).unwrap();
    assert_eq!(preview_context["texPreviewId"], id);
    assert!(page_context_request(&id, &id, &id, 2, "  ", "").is_none());
    let tex = parse_tex(json!({"engineAvailable": true, "sourceNavigationAvailable": true, "sources": [{"available": true, "bundleId": id, "resourceId": id, "entries": [{"id": id, "path": "main.tex"}, {"id": "cd".repeat(32), "path": "appendix.tex"}, {"path": ""}], "previews": [{"id": id, "archiveDigest": id, "engine": "tectonic", "sourceMapDigest": "map", "entryPath": "main.tex", "diagnostics": "warning: overfull", "document": {"id": id, "fileDigest": id, "pages": [{"number": 1, "text": "Typeset"}]}}]}]}).to_string().as_bytes()).unwrap();
    assert_eq!(tex.entries.iter().map(|entry| entry.path.as_str()).collect::<Vec<_>>(), vec!["main.tex", "appendix.tex"]);
    assert_eq!(tex.entries[1].id, "cd".repeat(32));
    assert_eq!(tex.preview.as_ref().unwrap().document_id, id);
    assert_eq!(tex.preview.as_ref().unwrap().file_digest, id);
    assert_eq!(tex.preview.as_ref().unwrap().pages[0].text, "Typeset");
    assert!(tex.available);
    assert!(tex.engine);
    assert!(tex.navigable && tex.navigation_ready);
    assert!(dismisses_tex_navigation(true));
    assert!(!dismisses_tex_navigation(false));
    assert!(tex.source_map);
    assert!(tex.warnings);
    assert_eq!(tex.preview_archive, id);
    assert_eq!(tex.preview_engine, "tectonic");
    assert_eq!(tex.preview_log, "warning: overfull");
    assert_eq!(tex.entry_id, id);
    let unmapped = parse_tex(json!({"engineAvailable": true, "sourceNavigationAvailable": true, "sources": [{"available": true, "bundleId": id, "resourceId": id, "entries": [{"id": id, "path": "main.tex"}], "previews": [{"id": id, "entryId": id, "entryPath": "main.tex", "document": {"id": id, "fileDigest": id, "pages": [{"number": 1, "text": "Typeset"}]}}]}]}).to_string().as_bytes()).unwrap();
    assert!(unmapped.preview.is_some());
    assert!(!unmapped.source_map);
    assert!(!unmapped.navigable && unmapped.navigation_ready);
    let blocked = parse_tex(json!({"engineAvailable": true, "sourceNavigationAvailable": false, "sources": [{"available": true, "bundleId": id, "resourceId": id, "entries": [{"id": id, "path": "main.tex"}], "previews": [{"id": id, "sourceMapDigest": "map", "entryPath": "main.tex", "document": {"id": id, "fileDigest": id, "pages": [{"number": 1, "text": "Typeset"}]}}]}]}).to_string().as_bytes()).unwrap();
    assert!(blocked.source_map && !blocked.navigation_ready && !blocked.navigable);
    assert!(tex_autostart(&tex).is_none());
    assert!(!tex_source_missing(&tex));
    let kept = parse_tex(json!({"engineAvailable": true, "sources": [{"available": false, "bundleId": id, "resourceId": id, "previews": [{"id": id, "entryPath": "main.tex", "document": {"id": id, "fileDigest": id, "pages": [{"number": 1, "text": "Kept"}]}}]}]}).to_string().as_bytes()).unwrap();
    assert!(tex_source_missing(&kept));
    let ready = parse_tex(json!({"engineAvailable": true, "sources": [{"available": true, "bundleId": id, "resourceId": id, "entries": [{"id": id, "path": "main.tex"}]}]}).to_string().as_bytes()).unwrap();
    assert_eq!(tex_autostart(&ready), Some(id.as_str()));
    assert_eq!(tex_entry_path(&tex.entries, &id), Some("main.tex"));
    assert_eq!(tex_entry_path(&tex.entries, &"cd".repeat(32)), Some("appendix.tex"));
    assert!(tex_entry_path(&tex.entries, "missing").is_none());
    let several = parse_tex(json!({"engineAvailable": true, "sources": [{"available": true, "bundleId": id, "resourceId": id, "entries": [{"id": id, "path": "main.tex"}, {"id": "cd".repeat(32), "path": "appendix.tex"}]}]}).to_string().as_bytes()).unwrap();
    assert!(tex_autostart(&several).is_none());
    let unnamed = parse_tex(json!({"engineAvailable": true, "sources": [{"available": true, "bundleId": id, "resourceId": id, "entries": [{"id": "short", "path": "main.tex"}]}]}).to_string().as_bytes()).unwrap();
    assert!(tex_autostart(&unnamed).is_none());
    assert!(!unmapped.warnings);
    assert!(unmapped.preview_archive.is_empty() && unmapped.preview_engine.is_empty() && unmapped.preview_log.is_empty());
    assert_eq!(unmapped.preview_entry_id, id);
    assert_eq!(tex_retry(&tex), Some(id.as_str()));
    assert!(tex_retry(&unmapped).is_none());
    assert!(tex_retry(&ready).is_none());
    assert!(tex_can_browse(&tex));
    assert!(!tex_can_browse(&kept));
    let located = parse_tex_location(json!({"memberId": id, "memberPath": "main.tex", "line": 12}).to_string().as_bytes()).unwrap();
    assert_eq!(located.path, "main.tex");
    assert_eq!(located.line, 12);
    assert_eq!(located.page, 0);
    let opened = parse_tex_location(json!({"memberId": id, "line": 12, "anchor": {"page": 3, "rects": [{"x": 0.1, "y": 0.2, "width": 0.3, "height": 0.05}]}}).to_string().as_bytes()).unwrap();
    assert_eq!(opened.page, 3);
    assert_eq!(opened.rects.len(), 1);
    assert!(opened.rects[0].x > 0.09 && opened.rects[0].x < 0.11);
    let point: serde_json::Value = serde_json::from_slice(&tex_point_request(2, 0.2, 0.25).unwrap()).unwrap();
    assert_eq!(point["page"], 2);
    assert_eq!(point["x"], 0.2);
    assert_eq!(point["y"], 0.25);
    assert!(tex_point_request(2, 1.1, 0.25).is_none());
    assert!(tex_point_request(2, 0.5, 1.1).is_none());
    assert!(tex_point_request(0, 0.5, 0.5).is_none());
    assert!(tex_line_request(&id, 12).is_some());
    assert_eq!(tex_locate_path(&id).as_deref(), Some(format!("/api/tex-previews/{id}/locate").as_str()));
    assert!(tex_compile_request(&id, &id, &id).is_some());
    let job = parse_tex_job(json!({"id": id, "status": "failed", "error": "Missing class", "preview": null}).to_string().as_bytes()).unwrap();
    assert_eq!(job.status, TexJobStatus::Failed);
    assert_eq!(job.error, "Missing class");
    assert_eq!(job.failure, TexFailure::Compiler);
    assert!(job.failure.key().is_none());
    let timed = parse_tex_job(json!({"id": id, "status": "failed", "error": "slow", "errorCode": "timeout", "diagnostics": "a".repeat(4001)}).to_string().as_bytes()).unwrap();
    assert_eq!(timed.failure, TexFailure::Timeout);
    assert_eq!(timed.failure.key(), Some("paper.tex.timeout"));
    assert_eq!(timed.diagnostics.chars().count(), 4000);
    assert_eq!(parse_tex_job(json!({"id": id, "status": "failed", "errorCode": "biber_unavailable"}).to_string().as_bytes()).unwrap().failure, TexFailure::BiberMissing);
    assert_eq!(parse_tex_job(json!({"id": id, "status": "failed", "errorCode": "biber_version"}).to_string().as_bytes()).unwrap().failure.key(), Some("paper.tex.biber_version"));
    assert_eq!(tex_job_path(&id).as_deref(), Some(format!("/api/tex-compilations/{id}").as_str()));
    assert_eq!(pdf_path(&id).as_deref(), Some(format!("/api/pdf?paperId={id}").as_str()));
    assert_eq!(pdf_file_path(&id).as_deref(), Some(format!("/api/pdf/{id}/file").as_str()));
    assert!(pdf_file_path("short").is_none());
}
