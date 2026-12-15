use super::*;
use serde_json::json;

pub(super) fn paper(id: char, title: &str, fetched_at: &str) -> PaperRecord {
    PaperRecord {
        id: id.to_string().repeat(64),
        title: title.into(),
        source: "openalex".into(),
        source_id: String::new(),
        authors: vec!["Ada Lovelace".into()],
        fetched_at: fetched_at.into(),
        content_kind: "abstract".into(),
        resource_kind: None,
        content: None,
        url: "https://example.invalid/paper".into(),
        arxiv_url: String::new(),
        full_text_url: String::new(),
        metadata_url: String::new(),
        content_digest: String::new(),
        limitation: String::new(),
        has_saved_text: false,
        has_cached_pdf: false,
        has_searchable_pdf: false,
        pdf_url: None,
    }
}

#[test]
fn saved_text_outline_keeps_short_headings() {
    let (display, outline) = saved_text_outline("# Paper\n\n## Methods\n\nBody\n\n## Results\n\nMore\n\n#### Deep\n\nSkip\n", "Paper");
    assert!(!display.starts_with("# Paper"));
    assert_eq!(outline.iter().map(|heading| heading.title.as_str()).collect::<Vec<_>>(), vec!["Methods", "Results"]);
    assert!(outline_section(&display, &outline, 0).unwrap().contains("Body"));
    assert!(!outline_section(&display, &outline, 0).unwrap().contains("More"));
    let long = format!("## {}\n\n## Kept\n\n## Also\n", "x".repeat(121));
    let outline = saved_text_outline(&long, "Other").1;
    assert_eq!(outline.iter().map(|heading| heading.title.as_str()).collect::<Vec<_>>(), vec!["Kept", "Also"]);
    assert!(saved_text_outline("## Only\n\nText\n", "Other").1.is_empty());
}

#[test]
fn shelf_promotes_only_unread_papers_on_open() {
    let cases = [
        (None, ShelfStatus::ToRead, ShelfStatus::Reading, ShelfStatus::Reading),
        (Some(ShelfStatus::Reading), ShelfStatus::Reading, ShelfStatus::Reviewed, ShelfStatus::Reading),
        (Some(ShelfStatus::Reviewed), ShelfStatus::Reviewed, ShelfStatus::ToRead, ShelfStatus::Reviewed),
    ];
    for (stored, current, cycled, opened) in cases {
        let id = "a".repeat(64);
        let mut shelf = Shelf::new();
        if let Some(status) = stored {
            shelf.insert(id.clone(), status);
        }
        assert_eq!(status_of(&shelf, &id), current);
        assert_eq!(cycle_status(current), cycled);
        assert_eq!(status_of(&open_paper(&shelf, &id), &id), opened);
        let saved = decode_shelf(&encode_shelf(&shelf));
        assert_eq!(status_of(&saved, &id), current);
        let written = with_status(&shelf, &id, current);
        assert_eq!(status_of(&written, &id), current);
        if stored == Some(current) {
            assert_eq!(written, shelf);
        }
    }
}

#[test]
fn library_rows_filter_and_sort() {
    let papers = vec![
        paper('a', "Zebra", "2026-12-01T00:00:00Z"),
        paper('b', "alpha", "2026-12-11T00:00:00Z"),
        paper('c', "Alpha", "2026-12-10T00:00:00Z"),
    ];
    let mut shelf = Shelf::new();
    shelf.insert(papers[0].id.clone(), ShelfStatus::Reading);
    shelf.insert(papers[2].id.clone(), ShelfStatus::Reviewed);
    let reading = paper_rows(&papers, &shelf, ShelfFilter::Status(ShelfStatus::Reading), PaperSort::Recent);
    assert_eq!(reading.len(), 1);
    assert_eq!(reading[0].paper.title, "Zebra");
    let recent = paper_rows(&papers, &shelf, ShelfFilter::All, PaperSort::Recent);
    assert_eq!(recent.iter().map(|row| row.paper.title.as_str()).collect::<Vec<_>>(), ["alpha", "Alpha", "Zebra"]);
    let titles = paper_rows(&papers, &shelf, ShelfFilter::All, PaperSort::Title);
    assert_eq!(titles.iter().map(|row| row.paper.title.as_str()).collect::<Vec<_>>(), ["alpha", "Alpha", "Zebra"]);
    shelf.insert("stale-shelf-entry".to_string(), ShelfStatus::Reading);
    let counts = shelf_counts(&papers, &shelf);
    assert_eq!(counts, ShelfCounts { papers: 3, reading: 1, to_read: 1 });
    assert_eq!(shelf_count(ShelfFilter::All, counts), Some(3));
    assert_eq!(shelf_count(ShelfFilter::Status(ShelfStatus::Reading), counts), Some(1));
    assert_eq!(shelf_count(ShelfFilter::Status(ShelfStatus::ToRead), counts), Some(1));
    assert_eq!(shelf_count(ShelfFilter::Status(ShelfStatus::Reviewed), counts), None);
    assert_eq!(shown_workspace_place(WorkspaceTab::Library, ShelfFilter::All), Some(WorkspacePlace::Library));
    assert_eq!(shown_workspace_place(WorkspaceTab::Library, ShelfFilter::Status(ShelfStatus::Reading)), Some(WorkspacePlace::Reading));
    assert_eq!(shown_workspace_place(WorkspaceTab::Library, ShelfFilter::Status(ShelfStatus::ToRead)), Some(WorkspacePlace::ToRead));
    assert_eq!(shown_workspace_place(WorkspaceTab::Library, ShelfFilter::Status(ShelfStatus::Reviewed)), None);
    assert_eq!(shown_workspace_place(WorkspaceTab::Discover, ShelfFilter::All), Some(WorkspacePlace::Discover));
    assert_eq!(shown_workspace_place(WorkspaceTab::Results, ShelfFilter::Status(ShelfStatus::Reading)), Some(WorkspacePlace::Results));
    assert_eq!(shown_workspace_place(WorkspaceTab::Programs, ShelfFilter::All), Some(WorkspacePlace::Programs));
}

#[test]
fn added_dates_use_the_supplied_calendar_day() {
    let today = (2026, 12, 12);
    assert_eq!(added_when("2026-12-12T23:00:00Z", today), AddedWhen::Today);
    assert_eq!(added_when("2026-12-11", today), AddedWhen::Yesterday);
    assert_eq!(added_when("2026-01-02T00:00:00Z", today), AddedWhen::Earlier { year: 2026, month: 1, day: 2 });
    assert_eq!(added_when("2026-02-31", today), AddedWhen::Unknown);
    assert_eq!(added_when("not-a-date", today), AddedWhen::Unknown);
    assert_eq!(local_stamp("2026-12-01T20:00:00Z", 8 * 60).as_deref(), Some("2026-12-02T04:00:00"));
    assert_eq!(local_stamp("2026-12-01T20:00:00.500Z", 8 * 60).as_deref(), Some("2026-12-02T04:00:00"));
    assert_eq!(local_stamp("2026-12-02T03:04:00+08:00", 8 * 60).as_deref(), Some("2026-12-02T03:04:00"));
    assert_eq!(local_stamp("2026-12-02T03:04:00Z", -5 * 60).as_deref(), Some("2026-12-01T22:04:00"));
    assert_eq!(local_stamp("2024-02-29T23:30:00Z", 60).as_deref(), Some("2024-03-01T00:30:00"));
    assert_eq!(local_stamp("1970-01-01T00:00:00Z", 0).as_deref(), Some("1970-01-01T00:00:00"));
    assert!(local_stamp("2026-02-31T00:00:00Z", 0).is_none());
    assert!(local_stamp("not-a-date", 0).is_none());
    assert!(local_stamp("2026-12-01T20:00:00Z", 15 * 60).is_none());
    assert_eq!(fetched_year("2026-12-12T23:00:00Z"), Some("2026"));
    assert_eq!(fetched_year("2026"), Some("2026"));
    assert_eq!(fetched_year("not-a-date"), None);
    assert_eq!(fetched_year("202"), None);
    assert_eq!(fetched_year(""), None);
}

#[test]
fn library_payload_keeps_addressable_records() {
    let id = "ab".repeat(32);
    let source_id = "cd".repeat(32);
    let bare = "12".repeat(32);
    let payload = json!({
        "papers": [
            {"id": id, "title": "Attention", "source": "alphaxiv", "authors": ["A", "B", "C", "D", "E"], "fetchedAt": "2026-12-12T00:00:00Z", "contentKind": "full-text", "url": "https://example.invalid/a", "fullTextUrl": "https://publisher.example/full", "metadataUrl": "http://doi.org/10.1/x", "contentDigest": id},
            {"id": "short", "title": "Dropped", "source": "import"}
        ],
        "reports": [{"id": id, "title": "Notes", "intentId": id, "createdAt": "2026-12-01T00:00:00Z"}, {"id": source_id, "title": "Other", "intentId": id}, {"id": bare, "title": "Elsewhere", "intentId": source_id}],
        "studies": [{"id": id, "question": "What changed?", "createdAt": "2026-12-02T00:00:00Z"}],
        "discoveries": [{"id": id, "seedId": id, "seedTitle": "Seed", "relation": "citing", "page": 2}, {"id": source_id, "seedTitle": "Bare", "relation": "related", "page": 400}],
        "favorites": [{"id": id, "batchId": id, "seedId": id, "paper": {"id": "W12", "title": "Kept", "abstract": "A method", "url": "https://example.invalid/kept"}}, {"id": bare, "batchId": id, "paper": {"id": "W13", "title": "Bare", "abstract": " ", "url": "http://example.invalid/bare"}}, {"id": "short", "paper": {"id": "W1", "title": "Dropped"}}],
        "matrixCount": 4,
        "intents": [{"id": id, "question": "Which conditions matter?", "paperIds": [id, "short", id]}, {"id": "short", "question": "Dropped"}],
        "bundles": [{"id": id, "title": "Attention resources", "seedUrl": "http://example.invalid/drop", "resources": [
            {"id": id, "title": "Paper", "kind": "paper", "url": "https://arxiv.org/pdf/1", "paperId": id, "revision": "v1", "identity": "arxiv:1", "originalUrl": "https://arxiv.org/abs/1", "observedAt": "2026-12-12T00:00:00Z", "license": "MIT", "size": 1536, "relation": "cites", "confidence": "explicit", "authors": ["Ada"], "excerpt": "A method", "evidence": [{"url": "https://example.invalid/e", "label": "PDF", "position": 2, "href": "http://example.invalid/drop"}, {"url": "https://example.invalid/page", "label": "Code", "href": "https://github.com/example/repo"}], "unresolved": ["Check the version"]},
            {"id": "short", "title": "Dropped", "kind": "paper"},
            {"id": id, "title": "Notes", "kind": "other", "url": "not a url"},
            {"id": format!("{id}"), "title": "File", "kind": "pdf_candidate", "url": "https://arxiv.org/pdf/1.pdf"},
            {"id": source_id, "title": "Source", "kind": "source_archive", "url": "https://arxiv.org/src/1", "assets": [
                {"id": source_id, "filename": "data.csv", "size": 12, "license": "MIT"},
                {"id": "short", "filename": "skip.csv"},
                {"id": source_id, "filename": "../secret", "size": 1}
            ]}
        ], "pdfDownloadIds": [id, "short", id], "sourceDownloadIds": [source_id, "short"], "downloadIds": [source_id, "short"]}, {"id": "short", "title": "Dropped"}]
    });
    let library = parse_library(payload.to_string().as_bytes()).unwrap();
    assert_eq!(library.matrix_count, 4);
    assert_eq!(parse_library(br#"{"matrixCount": -1}"#).unwrap().matrix_count, 0);
    assert_eq!(library.papers.len(), 1);
    assert_eq!(library.papers[0].url, "https://example.invalid/a");
    assert_eq!(library.papers[0].full_text_url, "https://publisher.example/full");
    assert!(library.papers[0].metadata_url.is_empty());
    assert!(open_link(&library.papers[0].url));
    assert!(!open_link("http://example.invalid/a"));
    assert_eq!(library.papers[0].content_digest, id);
    assert!(library.papers[0].limitation.is_empty());
    let limited = parse_paper(json!({"id": id, "title": "Attention", "source": "alphaxiv", "limitation": format!("  {}", "x".repeat(2001))}).to_string().as_bytes()).unwrap();
    assert_eq!(limited.limitation.chars().count(), 2000);
    assert!(limited.limitation.chars().all(|character| character == 'x'));
    let blank = parse_paper(json!({"id": id, "title": "Attention", "source": "alphaxiv", "limitation": "   "}).to_string().as_bytes()).unwrap();
    assert!(blank.limitation.is_empty());
    assert_eq!(shown_authors(&library.papers[0].authors, false), "A, B et al.");
    assert_eq!(shown_authors(&library.papers[0].authors, true), "A, B, C, D, E");
    assert_eq!(shown_authors(&["Ada".into(), "Lin".into()], false), "Ada, Lin");
    assert!(!needs_full_text(&library.papers[0]));
    let mut abstract_paper = paper('b', "Abs", "2026-01-01T00:00:00Z");
    abstract_paper.source = "alphaxiv".into();
    abstract_paper.source_id = "2401.00001".into();
    abstract_paper.content_kind = "abstract".into();
    assert!(needs_full_text(&abstract_paper));
    abstract_paper.content_kind = "full-text".into();
    assert!(!needs_full_text(&abstract_paper));
    assert_eq!(author_line(&library.papers[0].authors, "et al."), "A, B, C, D et al.");
    assert_eq!(author_line(&library.papers[0].authors, "等"), "A, B, C, D 等");
    assert_eq!(source_name(&library.papers[0].source), SourceName::Known("alphaXiv"));
    assert_eq!(content_kind_key(Some("web_article"), "full-text"), "paper.content.article");
    assert_eq!(library.reports[0].title, "Notes");
    assert_eq!(library.reports[0].links, vec![id.clone()]);
    assert_eq!(reports_for_intent(&library.reports, &id, &id).iter().map(|report| report.title.as_str()).collect::<Vec<_>>(), vec!["Other"]);
    assert!(reports_for_intent(&library.reports, "short", &id).is_empty());
    assert_eq!(library.studies[0].title, "What changed?");
    assert_eq!(library.discoveries[0].trailing, "citing");
    assert_eq!(library.discoveries[0].page, 2);
    assert_eq!(library.discoveries[0].links, vec![id.clone()]);
    assert_eq!(library.discoveries[1].page, 100);
    assert_eq!(library.favorites.len(), 2);
    assert_eq!(library.favorites[0].title, "Kept");
    assert_eq!(library.favorites[0].work_id, "W12");
    assert!(library.favorites[0].has_abstract);
    assert_eq!(library.favorites[0].url, "https://example.invalid/kept");
    assert_eq!(library.favorites[0].seed_id, id);
    assert!(!library.favorites[1].has_abstract);
    assert!(library.favorites[1].url.is_empty());
    assert_eq!(library.questions.len(), 1);
    assert_eq!(library.questions[0].question, "Which conditions matter?");
    assert_eq!(library.questions[0].paper_ids, vec![id.clone()]);
    assert_eq!(follow_up_message("Which conditions matter?", &["Attention".into(), "  ".into()]), "Which conditions matter?\n\n- Attention\n");
    assert_eq!(library.questions[0].full_text, false);
    assert_eq!(follow_up_selection(&library.questions[0])["parentIntentId"], id);
    assert_eq!(library.bundles.len(), 1);
    assert_eq!(library.bundles[0].resources, 4);
    let bundle = parse_bundle(payload.to_string().as_bytes()).unwrap_err();
    assert_eq!(bundle, "Invalid bundle");
    let opened = parse_bundle(payload["bundles"][0].to_string().as_bytes()).unwrap();
    assert_eq!(opened.seed_url, "");
    assert_eq!(opened.resources[0].kind_key, "paper.bundle.paper");
    assert_eq!(opened.resources[0].paper_id, id);
    assert_eq!(opened.resources[0].revision, "v1");
    assert_eq!(opened.resources[0].fact.identity, "arxiv:1");
    assert_eq!(opened.resources[0].fact.original_url, "https://arxiv.org/abs/1");
    assert_eq!(opened.resources[0].fact.observed_at, "2026-12-12T00:00:00Z");
    assert_eq!(opened.resources[0].fact.license, "MIT");
    assert_eq!(opened.resources[0].fact.size, Some(1536));
    assert_eq!(asset_size(1536), "1.5 KiB");
    assert_eq!(asset_size(12), "12 B");
    assert_eq!(asset_size(1024), "1 KiB");
    assert_eq!(opened.resources[0].fact.relation, "paper.resource.cites");
    assert_eq!(opened.resources[0].fact.confidence, "paper.resource.explicit");
    assert_eq!(opened.resources[0].fact.authors, vec!["Ada".to_string()]);
    assert_eq!(opened.resources[0].fact.excerpt, "A method");
    assert_eq!(opened.resources[0].fact.evidence[0].label, "PDF");
    assert_eq!(opened.resources[0].fact.evidence[0].position, Some(2));
    assert!(opened.resources[0].fact.evidence[0].href.is_empty());
    assert_eq!(opened.resources[0].fact.evidence[1].href, "https://github.com/example/repo");
    assert_eq!(opened.resources[0].fact.evidence[1].url, "https://example.invalid/page");
    assert!(opened.resources[1].fact.identity.is_empty());
    assert_eq!(opened.resources[1].kind_key, "");
    assert_eq!(opened.resources[1].url, "");
    assert_eq!(pdf_download_targets(&opened), vec![id.clone()]);
    assert_eq!(source_download_targets(&opened), vec![source_id.clone()]);
    let assets = asset_download_targets(&opened);
    assert_eq!(assets.len(), 1);
    assert_eq!(assets[0].filename, "data.csv");
    assert_eq!(assets[0].license, "MIT");
    let running = parse_asset_download(&source_id, json!({"download": {"status": "running", "received": 4, "total": 12, "error": null}, "asset": null, "receipt": {"retryable": false}}).to_string().as_bytes()).unwrap();
    assert_eq!(running.received, 4);
    assert!(running.job_id.is_empty() && running.catalog_id.is_empty() && !running.reused);
    let recorded_asset = parse_asset_download(&source_id, json!({"download": {"status": "completed", "received": 12, "total": 12}, "asset": {"localAvailable": true, "sha256": source_id}, "receipt": {"jobId": "catalog-0123abcd", "catalogAssetId": "0123abcd", "reused": true, "retryable": false}}).to_string().as_bytes()).unwrap();
    assert_eq!(recorded_asset.job_id, "catalog-0123abcd");
    assert_eq!(recorded_asset.catalog_id, "0123abcd");
    assert!(recorded_asset.reused && recorded_asset.digest == source_id);
    let hidden_job = parse_asset_download(&source_id, json!({"download": null, "asset": null, "receipt": {"jobId": "bad\nid", "catalogAssetId": null, "reused": false, "retryable": false}}).to_string().as_bytes()).unwrap();
    assert!(hidden_job.job_id.is_empty() && hidden_job.catalog_id.is_empty());
    assert_eq!(asset_status_key(&running), "paper.asset.running");
    assert_eq!(asset_action(&running), Some(PdfAction::Cancel));
    let missing = parse_asset_download(&source_id, json!({"download": {"status": "completed", "received": 12, "total": 12}, "asset": {"localAvailable": false, "sha256": source_id}, "receipt": {"retryable": true}}).to_string().as_bytes()).unwrap();
    assert_eq!(asset_status_key(&missing), "paper.asset.missing");
    assert_eq!(asset_action(&missing), Some(PdfAction::Retry));
    let fresh = parse_asset_download(&source_id, json!({"download": null, "asset": null, "receipt": {"retryable": false}}).to_string().as_bytes()).unwrap();
    assert_eq!(asset_action(&fresh), Some(PdfAction::Start));
    assert!(asset_download_request("browse", &id, &source_id).is_none());
    assert_eq!(bundle_path(&id).as_deref(), Some(format!("/api/research/bundles/{id}").as_str()));
    let saved = parse_pdf_download(json!({"resourceId": id, "status": "completed", "localAvailable": true, "readPages": [2, 0], "receipt": {"paperId": id, "fileDigest": id, "pageCount": 8, "textPages": 0, "extractionWarnings": ["No text", " ", "Table skipped"]}}).to_string().as_bytes()).unwrap();
    assert_eq!(saved.paper_id, id);
    assert_eq!(saved.page_count, 8);
    assert_eq!(saved.read_pages, vec![2]);
    assert_eq!(saved.warnings, vec!["No text".to_string(), "Table skipped".to_string()]);
    assert!(saved.size.is_none() && saved.source_page.is_empty() && saved.restored_at.is_empty());
    let recorded = parse_pdf_download(json!({"resourceId": id, "status": "completed", "localAvailable": true, "readPages": [3, 0, 1], "restoredAt": "2026-12-01T20:00:00Z", "restoreFinalUrl": "https://arxiv.org/pdf/1.pdf", "receipt": {"paperId": id, "fileDigest": id, "documentId": id, "pageCount": 8, "textPages": 6, "size": 1536, "sourcePageUrl": "https://arxiv.org/abs/1", "requestUrl": "http://arxiv.org/pdf/1", "finalUrl": "https://arxiv.org/pdf/1.pdf", "fetchedAt": "2026-12-01T20:00:00Z", "explicitVersion": "v1", "workIdentity": "arxiv:1706.03762"}}).to_string().as_bytes()).unwrap();
    assert_eq!(recorded.read_pages, vec![3, 1]);
    assert_eq!(recorded.size, Some(1536));
    assert_eq!(recorded.source_page, "https://arxiv.org/abs/1");
    assert_eq!(recorded.request_url, "http://arxiv.org/pdf/1");
    assert_eq!(recorded.final_url, "https://arxiv.org/pdf/1.pdf");
    assert_eq!(recorded.fetched_at, "2026-12-01T20:00:00Z");
    assert_eq!(recorded.document_id, id);
    assert_eq!(recorded.version, "v1");
    assert_eq!(recorded.work_identity, "arxiv:1706.03762");
    assert_eq!(recorded.restored_at, "2026-12-01T20:00:00Z");
    assert_eq!(recorded.restore_url, "https://arxiv.org/pdf/1.pdf");
    assert_eq!(recorded.text_pages, 6);
    assert_eq!(pdf_status_key(&saved), "paper.pdf.completed");
    assert_eq!(pdf_action(&saved), None);
    assert!(pdf_can_open(&saved));
    let missing = PdfDownload { local_available: Some(false), ..saved.clone() };
    assert_eq!(pdf_status_key(&missing), "paper.pdf.unavailable");
    assert_eq!(pdf_action(&missing), Some(PdfAction::Restore));
    assert!(!pdf_can_open(&missing));
    let fresh = PdfDownload { status: PdfJobStatus::NotStarted, has_receipt: false, paper_id: String::new(), local_available: None, ..saved.clone() };
    assert_eq!(pdf_action(&fresh), Some(PdfAction::Start));
    let kept = PdfDownload { status: PdfJobStatus::Failed, ..saved.clone() };
    assert_eq!(pdf_action(&kept), Some(PdfAction::RetryRestore));
    let dropped = PdfDownload { status: PdfJobStatus::Failed, has_receipt: false, ..saved };
    assert_eq!(pdf_action(&dropped), Some(PdfAction::Retry));
    assert!(parse_pdf_download(br#"{"resourceId":"ab","status":"done"}"#).is_err());
    assert!(pdf_download_request("status", &id, &id).is_some());
    assert!(pdf_download_request("delete", &id, &id).is_none());
    let source = parse_source_download(json!({"resourceId": source_id, "status": "source_available", "localAvailable": true, "stage": "available", "receipt": {"archiveDigest": source_id, "memberCount": 4, "texCount": 2, "revision": "v2"}}).to_string().as_bytes()).unwrap();
    assert_eq!(source.member_count, 4);
    assert_eq!(source.tex_count, 2);
    assert_eq!(source.digest, source_id);
    assert!(source.size.is_none() && source.source_page.is_empty() && source.byte_version.is_empty() && source.restored_at.is_empty());
    let recorded_source = parse_source_download(json!({"resourceId": source_id, "status": "source_available", "localAvailable": true, "restoredAt": "2026-12-01T20:00:00Z", "restoreFinalUrl": "https://arxiv.org/src/1", "previewRebuiltAt": "2026-12-02T20:00:00Z", "receipt": {"archiveDigest": source_id, "memberCount": 4, "texCount": 2, "revision": "v2", "size": 1536, "sourcePageUrl": "https://arxiv.org/abs/1", "requestUrl": "http://arxiv.org/src/1", "finalUrl": "https://arxiv.org/src/1.tar.gz", "fetchedAt": "2026-12-01T20:00:00Z", "format": "tar.gz", "mime": "application/gzip", "workIdentity": "arxiv:1706.03762", "explicitVersion": "b1"}}).to_string().as_bytes()).unwrap();
    assert_eq!(recorded_source.size, Some(1536));
    assert_eq!(recorded_source.source_page, "https://arxiv.org/abs/1");
    assert_eq!(recorded_source.request_url, "http://arxiv.org/src/1");
    assert_eq!(recorded_source.final_url, "https://arxiv.org/src/1.tar.gz");
    assert_eq!(recorded_source.fetched_at, "2026-12-01T20:00:00Z");
    assert_eq!(recorded_source.file_format, "tar.gz");
    assert_eq!(recorded_source.mime, "application/gzip");
    assert_eq!(recorded_source.work_identity, "arxiv:1706.03762");
    assert_eq!(recorded_source.byte_version, "b1");
    assert_eq!(recorded_source.rebuilt_at, "2026-12-02T20:00:00Z");
    assert_eq!(recorded_source.restored_at, "2026-12-01T20:00:00Z");
    assert_eq!(recorded_source.restore_url, "https://arxiv.org/src/1");
    assert_eq!(source_status_key(&source), "paper.texsource.available");
    assert_eq!(source_action(&source), None);
    let missing_source = SourceDownload { local_available: false, ..source.clone() };
    assert_eq!(source_status_key(&missing_source), "paper.texsource.unavailable");
    assert_eq!(source_action(&missing_source), Some(PdfAction::Restore));
    let kept_source = SourceDownload { status: SourceJobStatus::Failed, ..source.clone() };
    assert_eq!(source_action(&kept_source), Some(PdfAction::RetryRestore));
    let dropped_source = SourceDownload { status: SourceJobStatus::Failed, has_receipt: false, ..source.clone() };
    assert_eq!(source_action(&dropped_source), Some(PdfAction::Retry));
    let parsing = SourceDownload { status: SourceJobStatus::Running, parsing: true, has_receipt: false, ..source.clone() };
    assert_eq!(source_status_key(&parsing), "paper.texsource.parsing");
    assert_eq!(source_action(&parsing), Some(PdfAction::Cancel));
    assert!(source_can_browse(&source));
    assert!(!source_can_browse(&missing_source));
    let listing = parse_source_files(json!({"receipt": {"archiveDigest": source_id}, "limitations": ["Literal TeX structure only.", " ", "bad\nline", "x".repeat(401)], "members": [{"id": source_id, "path": "main.tex", "kind": "tex", "sha256": source_id, "lineCount": 40, "size": 1536}, {"id": "short", "path": "skip", "kind": "tex"}, {"id": source_id, "path": " fig.png ", "kind": "image", "warning": "Listed only; no conversion.", "previewSha256": source_id, "previewUrl": format!("/api/research/source-image/{source_id}/{source_id}"), "originalWidth": 800, "originalHeight": 600, "width": 400, "height": 300}]}).to_string().as_bytes()).unwrap();
    let files = listing.files;
    assert_eq!(files.len(), 2);
    assert_eq!(listing.archive, source_id);
    assert_eq!(listing.limitations, vec!["Literal TeX structure only.".to_string()]);
    assert_eq!(source_pixel_size(files[1].original_width, files[1].original_height).as_deref(), Some("800 × 600 px"));
    assert_eq!(source_pixel_size(files[1].preview_width, files[1].preview_height).as_deref(), Some("400 × 300 px"));
    assert_eq!(files[1].preview_digest, source_id);
    assert!(files[1].preview);
    assert!(source_file_blocked(&files[1]).is_none());
    let blocked = parse_source_files(json!({"members": [
        {"id": source_id, "path": "data.bin", "kind": "binary"},
        {"id": source_id, "path": "notes.tex", "kind": "unknown_encoding"},
        {"id": source_id, "path": "plot.png", "kind": "image", "previewUrl": "https://example.invalid/plot.png"}
    ]}).to_string().as_bytes()).unwrap();
    assert_eq!(source_file_blocked(&blocked.files[0]), Some("paper.texfile.no_preview"));
    assert_eq!(source_file_blocked(&blocked.files[1]), Some("paper.texfile.encoding"));
    assert!(!blocked.files[2].preview);
    assert_eq!(source_file_blocked(&blocked.files[2]), Some("paper.texfile.no_preview"));
    assert!(source_pixel_size(None, Some(4)).is_none());
    assert_eq!(files[0].size, Some(1536));
    assert!(files[0].warning.is_empty());
    assert_eq!(source_file_trailing("TeX", files[0].size, files[0].line_count, "{n} lines"), "TeX · 1.5 KiB · 40 lines");
    assert_eq!(files[1].warning, "Listed only; no conversion.");
    assert!(files[1].size.is_none());
    assert!(source_file_readable(&files[0]));
    assert!(files[0].structures.is_empty());
    assert!(!source_file_readable(&files[1]));
    let structured = parse_source_files(json!({"members": [{"id": source_id, "path": "main.tex", "kind": "tex", "structures": [
        {"kind": "section", "name": "Methods", "start": 80, "startLine": 12, "endLine": 40},
        {"kind": "caption", "name": "caption", "caption": "Figure 1", "startLine": 41, "endLine": 44},
        {"kind": "includegraphics", "reference": " figures/plot.png ", "startLine": 8, "endLine": 9},
        {"kind": "figure", "caption": "Plot", "context": "\\includegraphics{plot.png}", "startLine": 10, "endLine": 20},
        {"kind": "section", "startLine": 0, "endLine": 2},
        {"kind": "not a kind", "startLine": 1, "endLine": 2}
    ]}]}).to_string().as_bytes()).unwrap().files;
    assert_eq!(structured[0].structures.len(), 4);
    assert_eq!(structured[0].structures[0].name, "Methods");
    assert_eq!(structured[0].structures[0].start, Some(80));
    assert_eq!(structured[0].structures[1].start, None);
    let offset: serde_json::Value = serde_json::from_slice(&source_offset_request(&id, &source_id, &source_id, 80, Some(120)).unwrap()).unwrap();
    assert_eq!(offset["start"], 80);
    assert_eq!(offset["end"], 120);
    assert!(offset.get("startLine").is_none());
    let open_ended: serde_json::Value = serde_json::from_slice(&source_offset_request(&id, &source_id, &source_id, 80, Some(80)).unwrap()).unwrap();
    assert!(open_ended.get("end").is_none());
    assert_eq!(source_structure_notes(&structured[0].structures[0]), ("section: Methods".to_string(), Vec::<SourceStructureNote>::new()));
    assert_eq!(structured[0].structures[1].caption, "Figure 1");
    assert_eq!(source_structure_notes(&structured[0].structures[1]).0, "caption");
    assert_eq!(source_structure_notes(&structured[0].structures[1]).1, vec![SourceStructureNote::Caption("Figure 1".to_string())]);
    assert_eq!(source_structure_notes(&structured[0].structures[2]), ("includegraphics".to_string(), vec![SourceStructureNote::Reference("figures/plot.png".to_string())]));
    assert_eq!(source_structure_notes(&structured[0].structures[3]).1, vec![SourceStructureNote::Caption("Plot".to_string()), SourceStructureNote::Context("\\includegraphics{plot.png}".to_string())]);
    assert_eq!(files[1].path, "fig.png");
    let page = parse_source_page(json!({"memberId": source_id, "memberPath": "main.tex", "startLine": 1, "endLine": 20, "totalLines": 40, "content": "\\section{A}", "start": 0, "nextLine": 21, "nextStart": 400}).to_string().as_bytes()).unwrap();
    assert_eq!(page.start, Some(0));
    assert_eq!(page.next_start, Some(400));
    assert_eq!(page.next_line, Some(21));
    let continued = parse_source_page(json!({"memberId": source_id, "memberPath": "main.tex", "startLine": 12, "endLine": 20, "totalLines": 40, "content": "mid", "start": 80, "nextStart": 4880}).to_string().as_bytes()).unwrap();
    assert_eq!(continued.start, Some(80));
    assert_eq!(continued.next_start, Some(4880));
    let dense = parse_source_page(json!({"memberId": source_id, "memberPath": "main.tex", "startLine": 12, "endLine": 112, "totalLines": 112, "content": format!("{}tail", "猫\n".repeat(100)), "start": 8}).to_string().as_bytes()).unwrap();
    assert_eq!(source_window_lines(&dense.content, dense.start_line).len(), 80);
    assert_eq!((dense.end_line, dense.next_line, dense.next_start), (91, Some(92), Some(168)));
    assert_eq!(source_window_lines("a\nb\n", 12), vec![(12, "a".to_string()), (13, "b".to_string())]);
    assert!(source_window_lines("", 1).is_empty());
    assert!(source_window_lines("a", 0).is_empty());
    assert_eq!(source_mark(&source_id, 12).as_ref().map(|(id, line)| (id.as_str(), *line)), Some((source_id.as_str(), 12)));
    assert!(source_mark("short", 12).is_none());
    assert!(source_mark(&source_id, 0).is_none());
    assert!(source_line_marked(&source_id, 12, Some((&source_id, 12))));
    assert!(!source_line_marked(&source_id, 13, Some((&source_id, 12))));
    assert_eq!(page.content, "\\section{A}");
    assert!(page.notice.warning.is_empty());
    assert!(!page.notice.recorded);
    let empty = parse_source_page(json!({"memberId": source_id, "memberPath": "main.tex", "startLine": 1, "endLine": 1, "totalLines": 1, "content": "", "observationWarning": " Empty source window contains no readable text; no reportable observation was recorded. ", "observationId": "ABCD".repeat(16)}).to_string().as_bytes()).unwrap();
    assert_eq!(empty.notice.warning, "Empty source window contains no readable text; no reportable observation was recorded.");
    assert!(!empty.notice.recorded);
    let kept = parse_source_page(json!({"memberId": source_id, "memberPath": "main.tex", "startLine": 1, "endLine": 1, "totalLines": 1, "content": "A", "observationId": source_id}).to_string().as_bytes()).unwrap();
    assert!(kept.notice.recorded);
    assert!(source_list_request(&id, &source_id).is_some());
    assert!(source_read_request(&id, &source_id, &source_id, 0, None).is_none());
    let focused: serde_json::Value = serde_json::from_slice(&source_read_request(&id, &source_id, &source_id, 12, Some(31)).unwrap()).unwrap();
    assert_eq!(focused["startLine"], 12);
    assert_eq!(focused["endLine"], 31);
    let png = parse_source_image(json!({"type": "source_image", "mimeType": "image/png", "data": "iVBORw0KGgoAAAANSUhEUgAAAAEAAAABCAYAAAAfFcSJAAAADUlEQVR42mP8z8BQDwAEhQGAhKmMIQAAAABJRU5ErkJggg==", "observationId": source_id}).to_string().as_bytes()).unwrap();
    assert!(png.bytes.starts_with(b"\x89PNG"));
    assert!(png.notice.recorded);
    assert!(source_image_request(&id, &source_id, &source_id).is_some());
    assert!(parse_source_image(br#"{"type":"source_image","mimeType":"image/jpeg","data":"aaaa"}"#).is_err());
    let compared = parse_source_comparison(json!({"status": "matched", "reason": "Literal caption matches only.", "matches": [
        {"source": {"memberPath": "main.tex", "archiveDigest": source_id, "memberDigest": source_id, "startLine": 12, "endLine": 14, "caption": "Figure 1"}, "pdf": {"paperId": id, "documentId": id, "fileDigest": source_id, "page": 3, "start": 4, "end": 12, "quote": "Figure 1"}},
        {"source": {"memberPath": " ", "startLine": 1, "endLine": 1}, "pdf": {"page": 1, "quote": "Dropped"}}
    ]}).to_string().as_bytes()).unwrap();
    assert!(compared.matched);
    assert_eq!(compared.matches.len(), 1);
    assert_eq!(compared.matches[0].paper_id, id);
    assert_eq!((compared.matches[0].document_id.as_str(), compared.matches[0].file_digest.as_str(), compared.matches[0].archive_digest.as_str(), compared.matches[0].member_digest.as_str(), compared.matches[0].start_line, compared.matches[0].end_line, compared.matches[0].page, compared.matches[0].start, compared.matches[0].end), (id.as_str(), source_id.as_str(), source_id.as_str(), source_id.as_str(), 12, 14, 3, 4, 12));
    let current = saved_pdf_version(json!({"localAvailable": true, "receipt": {"paperId": id, "documentId": id, "fileDigest": source_id}}).to_string().as_bytes()).unwrap().unwrap();
    assert_eq!(current.file_digest, source_id);
    assert!(saved_pdf_version(json!({"localAvailable": false, "receipt": {"paperId": id, "documentId": id, "fileDigest": source_id}}).to_string().as_bytes()).unwrap().is_none());
    assert!(!compared.notice.recorded);
    let unsaved = parse_source_comparison(json!({"status": "unresolved", "reason": "No literal caption matched.", "observationWarning": "Read delivered, but its observation could not be saved. This read cannot be added to a report; existing reports are unchanged."}).to_string().as_bytes()).unwrap();
    assert!(!unsaved.matched);
    assert!(unsaved.notice.warning.contains("could not be saved"));
    assert!(!unsaved.notice.recorded);
    assert!(source_compare_request(&id, &source_id, &id).is_some());
    assert!(parse_source_comparison(br#"{"status":"done"}"#).is_err());
    assert!(parse_source_page(br#"{"memberId":"short"}"#).is_err());
    assert!(parse_source_download(br#"{"resourceId":"cd","status":"done"}"#).is_err());
    assert!(source_download_request("start", &id, &source_id).is_some());
    assert!(matches!(parse_location(&format!("paper/{id}")), AppPlace::Paper(found) if found == id));
    assert_eq!(parse_location(&format!("paper/{id}/pdf/{id}")), AppPlace::InvalidPinnedPage);
    assert!(matches!(parse_location(&format!("study/{id}")), AppPlace::Study(found) if found == id));
    assert!(matches!(parse_location(&format!("figure/{id}/{source_id}")), AppPlace::Figure { archive, member } if archive == id && member == source_id));
    assert!(matches!(parse_location(&format!("figure/{id}/{}", "A".repeat(64))), AppPlace::Unrecognized));
    assert!(matches!(parse_location(&format!("figure/{id}/{source_id}/extra")), AppPlace::Unrecognized));
    assert!(matches!(parse_location("paper/nope"), AppPlace::Unrecognized));
    let digest = "ef".repeat(32);
    assert!(matches!(parse_location(&format!("paper/{id}/pdf/{source_id}/{digest}/page/3")), AppPlace::Pinned(page) if page.paper_id == id && page.document_id == source_id && page.digest == digest && page.page == 3));
    assert!(matches!(parse_location(&format!("paper/{id}/pdf/{source_id}/{digest}/page/0")), AppPlace::InvalidPinnedPage));
    assert!(matches!(parse_location(&format!("paper/{id}/pdf/{source_id}/{digest}/page/3/extra")), AppPlace::InvalidPinnedPage));
    let pin = PinnedPage { paper_id: id.clone(), document_id: source_id.clone(), digest: digest.clone(), page: 3 };
    assert!(pinned_document_matches(json!({"document": {"id": source_id, "paperId": id, "fileDigest": digest, "pages": [{"number":1}, {"number":2}, {"number":3}]}}).to_string().as_bytes(), &pin));
    assert!(!pinned_document_matches(json!({"document": {"id": source_id, "paperId": id, "fileDigest": digest, "pages": [{"number":1}, {"number":2}, {"number":4}]}}).to_string().as_bytes(), &pin));
    assert!(!pinned_document_matches(json!({"document": {"id": source_id, "paperId": id, "fileDigest": id, "pages": [{"number":1}, {"number":2}, {"number":3}]}}).to_string().as_bytes(), &pin));
    assert_eq!(pdf_document_path(&source_id).as_deref(), Some(format!("/api/pdf/{source_id}").as_str()));
    assert!(matches!(parse_location(&format!("report/{id}/citation/0")), AppPlace::Citation { report, index } if report == id && index == 0));
    assert!(matches!(parse_location(&format!("report/{id}/passage/{source_id}")), AppPlace::Passage { report, passage } if report == id && passage == source_id));
    assert!(matches!(parse_location(&format!("report/{id}/citation/0000000000")), AppPlace::Unrecognized));
    let attempt = "a".repeat(32);
    assert!(matches!(parse_location(&format!("fisher/{id}/attempt/{attempt}/receipt/{source_id}")), AppPlace::Fisher { item, attempt: found, receipt } if item == id && found == attempt && receipt == source_id));
    assert!(matches!(parse_location(&format!("fisher/{id}/attempt/{attempt}/receipt/{source_id}/extra")), AppPlace::Unrecognized));
    let report = json!({"intentId": id, "sections": [{"evidence": [{"paperId": id, "quote": "First", "passageId": source_id}, {"paperId": "short", "quote": "Dropped"}]}], "experiments": [{"evidence": [{"paperId": id, "quote": "Experiment"}]}], "matrix": {"cells": [{"evidence": [{"paperId": id, "quote": "Matrix", "passageId": digest}, {"paperId": id, "quote": "Matrix", "passageId": digest}]}]}});
    let bytes = report.to_string();
    assert!(matches!(lookup_report_citation(bytes.as_bytes(), &ReportLocate::Index(0)), CitationLookup::Found(found) if found.quote == "First" && found.paper_id == id && found.passage_id == source_id));
    assert!(matches!(lookup_report_citation(bytes.as_bytes(), &ReportLocate::Index(1)), CitationLookup::Unavailable));
    assert!(matches!(lookup_report_citation(bytes.as_bytes(), &ReportLocate::Index(2)), CitationLookup::Found(found) if found.quote == "Matrix"));
    assert!(matches!(lookup_report_citation(bytes.as_bytes(), &ReportLocate::Passage(digest.clone())), CitationLookup::Found(found) if found.quote == "Matrix"));
    let ambiguous = json!({"sections": [{"evidence": [{"paperId": id, "passageId": source_id, "quote": "One"}, {"paperId": id, "passageId": source_id, "quote": "Two"}]}]});
    assert!(matches!(lookup_report_citation(ambiguous.to_string().as_bytes(), &ReportLocate::Passage(source_id.clone())), CitationLookup::Ambiguous));
    let ambiguous = json!({"sections": [{"evidence": [{"paperId": id, "passageId": source_id, "quote": "Same"}, {"paperId": digest, "passageId": source_id, "quote": "Same"}]}]});
    assert_eq!(lookup_report_citation(ambiguous.to_string().as_bytes(), &ReportLocate::Passage(source_id.clone())), CitationLookup::Ambiguous);
    assert_eq!(report_intent_id(bytes.as_bytes()).as_deref(), Some(id.as_str()));
    assert_eq!(intent_identity(json!({"id": id}).to_string().as_bytes()).as_deref(), Some(id.as_str()));
    assert_eq!(paper_api_path(&id).as_deref(), Some(format!("/api/papers/{id}").as_str()));
}
