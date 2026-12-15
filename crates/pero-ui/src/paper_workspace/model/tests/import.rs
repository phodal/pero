use super::*;
use serde_json::json;

#[test]
fn import_request_requires_https_snapshot() {
    let body = import_request("A paper", "https://example.invalid/a", "Exact text", ContentKind::FullText).unwrap();
    let value: serde_json::Value = serde_json::from_slice(&body).unwrap();
    assert_eq!(value["contentKind"], "full-text");
    assert_eq!(value["authors"], serde_json::json!([]));
    assert_eq!(import_request("  ", "https://example.invalid/a", "text", ContentKind::Abstract), Err("paper.import.required"));
    assert_eq!(import_request("A paper", "http://example.invalid/a", "text", ContentKind::Report), Err("paper.import.url_https"));
    assert_eq!(import_request(&"t".repeat(1001), "https://example.invalid/a", "text", ContentKind::FullText), Err("paper.import.too_long"));
    assert_eq!(pdf_import_path("Paper 1.pdf").unwrap(), "/api/pdf/import?filename=Paper%201.pdf");
    assert_eq!(pdf_import_path("论文.pdf").unwrap(), "/api/pdf/import?filename=%E8%AE%BA%E6%96%87.pdf");
    assert_eq!(pdf_import_path("../secret.pdf"), Err("paper.import.pdf_name"));
    assert_eq!(pdf_import_path(" "), Err("paper.import.pdf_name"));
    assert!(accept_pdf(b"%PDF-1.7\n").is_ok());
    assert_eq!(accept_pdf(b"not a pdf"), Err("paper.import.pdf_file"));
    let mut oversized = vec![0_u8; PDF_IMPORT_LIMIT + 1];
    oversized[..5].copy_from_slice(b"%PDF-");
    assert_eq!(accept_pdf(&oversized), Err("paper.import.pdf_file"));
    let notes = snapshot_file("Notes.md", b"\xEF\xBB\xBFExact text").unwrap();
    assert_eq!(notes.title, "Notes");
    assert_eq!(notes.content, "Exact text");
    assert_eq!(snapshot_file("a.b.markdown", b"x").unwrap().title, "a.b");
    assert_eq!(snapshot_file("nope.pdf", b"x"), Err("paper.import.file_invalid"));
    assert_eq!(snapshot_file("bad.txt", b"\xff"), Err("paper.import.file_invalid"));
    assert_eq!(snapshot_file("big.txt", &vec![b'a'; 500_001]), Err("paper.import.file_invalid"));
    assert_eq!(snapshot_file("edge.txt", &vec![b'a'; 500_000]).unwrap().content.len(), 500_000);
}

#[test]
fn opening_add_papers_focuses_the_visible_field() {
    assert_eq!(opened_add_papers_field(AddPapersForm::Find), Some(AddPapersField::Search));
    assert_eq!(opened_add_papers_field(AddPapersForm::Snapshot), Some(AddPapersField::Title));
    assert_eq!(opened_add_papers_field(AddPapersForm::Link), Some(AddPapersField::Link));
    assert_eq!(opened_add_papers_field(AddPapersForm::Pdf), None);
}

#[test]
fn research_url_stays_locked_until_the_field_is_free() {
    assert!(!research_url_locked(false, false, false));
    assert!(research_url_locked(true, false, false));
    assert!(research_url_locked(false, true, false));
    assert!(research_url_locked(false, false, true));
}

#[test]
fn research_link_keeps_ready_resources_and_reference_commit() {
    let paper = "a".repeat(64);
    let pdf = "b".repeat(64);
    let source = "d".repeat(64);
    let zip = "e".repeat(64);
    let asset = "f".repeat(64);
    let draft = parse_import_draft(json!({"id": paper, "seedUrl": "https://arxiv.org/abs/1706.03762", "status": "ready", "warnings": ["Version is explicit"], "resources": [
        {"id": paper, "kind": "paper", "title": "Attention", "url": "https://arxiv.org/abs/1706.03762v1", "revision": "v1", "workIdentity": "arxiv:1706.03762", "assets": [{"id": asset, "filename": "notes.txt", "size": 12, "license": "MIT"}, {"id": "9".repeat(64), "filename": "bare.txt", "license": "   "}]},
        {"id": pdf, "kind": "pdf_candidate", "title": "PDF", "url": "https://arxiv.org/pdf/1706.03762v1", "revision": "v1"},
        {"id": source, "kind": "source_archive", "title": "TeX", "url": "https://arxiv.org/src/1706.03762v1", "revision": "v1", "workIdentity": "arxiv:1706.03762"},
        {"id": zip, "kind": "source_archive", "title": "Zip", "url": "https://example.invalid/source.zip"},
        {"id": "1".repeat(64), "kind": "source_archive", "title": "Unversioned", "url": "https://arxiv.org/src/1", "workIdentity": "arxiv:1706.03762"},
        {"id": "c".repeat(64), "kind": "note", "title": "Dropped", "url": "https://example.invalid/x"}
    ]}).to_string().as_bytes()).unwrap();
    assert_eq!(draft.status, ImportStatus::Ready);
    assert_eq!(draft.resources.len(), 5);
    assert_eq!(draft.resources[1].kind, "pdf_candidate");
    assert!(draft.resources[0].html);
    assert!(draft.resources[2].source_download);
    assert!(!draft.resources[3].source_download);
    assert_eq!(draft.resources[0].assets[0].filename, "notes.txt");
    assert_eq!(draft.resources[0].assets[0].size, Some(12));
    assert_eq!(draft.resources[0].assets[0].license, "MIT");
    assert!(draft.resources[0].assets[1].size.is_none() && draft.resources[0].assets[1].license.is_empty());
    assert_eq!(selected_asset_bytes(&[Some(12), Some(4)]), Some(16));
    assert!(selected_asset_bytes(&[Some(12), None]).is_none());
    assert!(selected_asset_bytes(&[]).is_none());
    assert!(repeated_pdf_url(&draft.resources, &[pdf.clone()], &draft.resources[1]).is_none());
    let pair = parse_import_draft(json!({"id": paper, "seedUrl": "https://arxiv.org/abs/1", "status": "ready", "resources": [
        {"id": pdf, "kind": "pdf_candidate", "title": "A", "url": "https://arxiv.org/pdf/1", "originalUrl": "https://arxiv.org/pdf/1", "revision": "v1", "workIdentity": "arxiv:1"},
        {"id": "8".repeat(64), "kind": "pdf_candidate", "title": "B", "url": "https://arxiv.org/pdf/2", "originalUrl": "http://example.invalid/2", "revision": "v1", "workIdentity": "arxiv:1"}
    ]}).to_string().as_bytes()).unwrap();
    let members = vec![pdf.clone(), "8".repeat(64)];
    assert_eq!(repeated_pdf_url(&pair.resources, &members, &pair.resources[0]).as_deref(), Some("https://arxiv.org/pdf/1"));
    assert_eq!(repeated_pdf_url(&pair.resources, &members, &pair.resources[1]).as_deref(), Some("https://arxiv.org/pdf/2"));
    assert!(source_needs_version(&draft.resources[4]));
    assert!(!source_needs_version(&draft.resources[2]) && !source_needs_version(&draft.resources[3]));
    let none: &[String] = &[];
    let references = research_commit_request(&draft.id, &draft.resources, &[paper.clone()], none, none, none, none, false).unwrap();
    let references: serde_json::Value = serde_json::from_slice(&references).unwrap();
    assert!(references.get("confirmedDownloads").is_none());
    assert_eq!(references["pdfIds"], json!([]));
    assert_eq!(research_commit_request(&draft.id, &draft.resources, &[paper.clone(), pdf.clone()], &[pdf.clone()], none, none, none, false), Err("paper.import.link_confirm"));
    let saved = research_commit_request(&draft.id, &draft.resources, &[paper.clone(), pdf.clone(), source.clone()], &[pdf.clone()], &[source.clone()], &[paper.clone()], &[asset.clone()], true).unwrap();
    let saved: serde_json::Value = serde_json::from_slice(&saved).unwrap();
    assert_eq!(saved["confirmedDownloads"], true);
    assert_eq!(saved["sourceIds"][0], source);
    assert_eq!(saved["htmlIds"][0], paper);
    assert_eq!(saved["downloadIds"][0], asset);
    assert_eq!(research_commit_request(&draft.id, &draft.resources, &[zip.clone()], none, &[zip.clone()], none, none, true), Err("paper.import.link_source"));
    let refreshed = research_refresh_request("https://arxiv.org/abs/1706.03762").unwrap();
    let refreshed: serde_json::Value = serde_json::from_slice(&refreshed).unwrap();
    assert_eq!(refreshed["refresh"], true);
    let saved_rows = parse_saved_inspections(json!({"drafts": [{"id": paper, "seedUrl": "https://arxiv.org/abs/1706.03762", "status": "ready"}, {"id": pdf, "seedUrl": "https://arxiv.org/abs/1", "status": "later"}]}).to_string().as_bytes()).unwrap();
    assert_eq!(saved_rows.len(), 1);
    assert_eq!(saved_rows[0].status, ImportStatus::Ready);
    assert_eq!(research_inspect_request("http://arxiv.org/abs/1"), Err("paper.import.link_url"));
    assert_eq!(research_inspect_request("https://localhost/paper"), Err("paper.import.link_url"));
    assert_eq!(research_inspect_request("https://arxiv.org/abs/1?token=secret"), Err("paper.import.link_url"));
    assert!(research_draft_request(&paper, true).is_some());
    assert_eq!(committed_bundle_id(json!({"id": paper}).to_string().as_bytes()).unwrap(), paper);
}
