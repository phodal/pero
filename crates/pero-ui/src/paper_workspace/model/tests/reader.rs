use super::*;
use serde_json::json;

#[test]
fn saved_html_outline_keeps_headings() {
    let id = "ab".repeat(32);
    let revisions = parse_html_revisions(json!({"revisions": [{"id": id, "source": {"url": "https://arxiv.org/html/1"}}, {"id": "short"}]}).to_string().as_bytes()).unwrap();
    assert_eq!(revisions.len(), 1);
    assert_eq!(revisions[0].url, "https://arxiv.org/html/1");
    let outline = parse_html_outline(json!({"items": [{"id": "h1", "title": "Methods", "level": 2}, {"id": " ", "title": "Dropped", "level": 1}], "nextStart": 64}).to_string().as_bytes()).unwrap();
    assert_eq!(outline.headings.len(), 1);
    assert_eq!(outline.headings[0].level, 2);
    assert_eq!(outline.next_start, Some(64));
    assert!(html_outline_request(&id, 64).is_some());
    let block = parse_html_block(json!({"blockId": "h1", "kind": "heading", "content": "Methods", "nextStart": 7}).to_string().as_bytes()).unwrap();
    assert_eq!(block.content, "Methods");
    assert_eq!(block.next_start, Some(7));
    let table = parse_html_block(json!({"blockId": "t1", "kind": "table"}).to_string().as_bytes()).unwrap();
    assert!(table.content.is_empty());
    assert!(html_list_request(&id).is_some());
    assert!(html_read_request(&id, "h1", 0).is_some());
    assert!(html_read_request(&id, "bad id", 0).is_none());
    assert_eq!(html_document_path(&id).as_deref(), Some(format!("/api/paper-documents/{id}").as_str()));
    let images = parse_html_images(json!({"status": "partial", "assets": [{"digest": id, "mime": "image/png", "bytes": 70, "url": "https://arxiv.org/html/1/fig.png"}, {"digest": "short", "mime": "image/png"}, {"digest": id, "mime": "image/svg+xml"}]}).to_string().as_bytes()).unwrap();
    assert!(images.partial);
    assert_eq!(images.assets.len(), 1);
    assert_eq!(images.assets[0].mime, HtmlImageMime::Png);
    assert_eq!(images.assets[0].url, "https://arxiv.org/html/1/fig.png");
    assert_eq!(html_images_path(&id).as_deref(), Some(format!("/api/paper-documents/{id}/images").as_str()));
    assert_eq!(html_image_path(&id, &id).as_deref(), Some(format!("/api/paper-documents/{id}/images/{id}").as_str()));
    let png = base64::Engine::decode(&base64::engine::general_purpose::STANDARD, "iVBORw0KGgoAAAANSUhEUgAAAAEAAAABCAYAAAAfFcSJAAAADUlEQVR42mP8z8BQDwAEhQGAhKmMIQAAAABJRU5ErkJggg==").unwrap();
    assert_eq!(parse_html_image(HtmlImageMime::Png, &png).unwrap(), png);
    assert!(parse_html_image(HtmlImageMime::Jpeg, &png).is_err());
    assert!(parse_html_block(br#"{"blockId":""}"#).is_err());
}

#[test]
fn saved_search_keeps_addressable_passages() {
    let paper = "cd".repeat(32);
    let file = "ab".repeat(32);
    let payload = json!({
        "query": "attention",
        "totalMatches": 3,
        "returned": 2,
        "truncated": true,
        "queryTruncated": true,
        "items": [
            {"id": "hit-1", "content": "Attention is all you need", "heading": "Abstract", "page": null, "start": 0, "end": 9,
             "source": {"paperId": paper, "title": "Attention", "contentKind": "abstract", "fetchedAt": "2026-03-01T00:00:00Z", "url": "https://example.invalid/a", "fileDigest": "not-a-digest", "contentDigest": paper}},
            {"id": "hit-2", "content": "page line", "heading": "", "page": 2, "start": 4, "end": 8,
             "source": {"paperId": paper, "title": "Attention", "url": "http://example.invalid/pdf", "documentId": file, "fileDigest": file, "contentDigest": paper}},
            {"id": "", "content": "dropped", "source": {"paperId": paper, "title": "Attention"}}
        ]
    });
    let found = parse_search(payload.to_string().as_bytes()).unwrap();
    assert_eq!(found.items.len(), 2);
    assert_eq!(found.items[0].paper_id, paper);
    assert_eq!(found.items[1].page, Some(2));
    assert_eq!(found.items[1].document_id, file);
    assert_eq!((found.items[1].start, found.items[1].end), (Some(4), Some(8)));
    assert!(found.items[0].document_id.is_empty());
    let caption = hit_caption(&found.items[0]);
    assert_eq!(caption.year, "2026");
    assert_eq!(caption.kind_key, Some("paper.content.abstract"));
    assert_eq!(caption.heading, "Abstract");
    let page = hit_caption(&found.items[1]);
    assert_eq!(page.kind_key, Some("paper.search.pdf"));
    assert_eq!(page.page, Some(2));
    assert_eq!(found.items[0].url, "https://example.invalid/a");
    assert_eq!(found.items[0].digest, paper);
    assert!(found.items[1].url.is_empty());
    assert_eq!(found.items[1].digest, file);
    assert_eq!(library_retained(true), Some("paper.library.retained"));
    assert_eq!(library_retained(false), None);
    assert!(library_unavailable(false, true));
    assert!(!library_unavailable(true, true));
    assert!(!library_unavailable(false, false));
    assert_eq!(library_refresh_notice(true, true), Some("paper.library.updating"));
    assert_eq!(library_refresh_notice(true, false), None);
    assert_eq!(library_refresh_notice(false, true), None);
    assert_eq!(search_retained(true), Some("paper.search.retained"));
    assert_eq!(search_retained(false), None);
    assert!(library_search_hides_papers(true, false, false));
    assert!(library_search_hides_papers(false, true, false));
    assert!(!library_search_hides_papers(true, true, true));
    assert_eq!(library_search_notice(true), Some("paper.search.loading"));
    assert_eq!(library_search_notice(false), None);
    assert_eq!(found.items[0].start, Some(0));
    assert_eq!(found.items[0].end, Some(9));
    let focused = focus_saved_text("Attention is all you need", 0, 9).unwrap();
    assert_eq!(focused.matched, "Attention");
    assert_eq!(focused.after, " is all you need");
    assert_eq!(focused.line, 1);
    assert_eq!(focus_saved_text("one\ntwo", 4, 7).unwrap().line, 2);
    assert_eq!(focus_lead("short"), "short");
    assert_eq!(focus_lead(&format!("{}\nKeep", "a".repeat(300))), "Keep");
    assert_eq!(focus_lead(&"b".repeat(300)).chars().count(), 240);
    assert!(focus_saved_text("Attention", 3, 3).is_none());
    assert_eq!(found.total_matches, 3);
    assert_eq!(found.returned, 2);
    assert!(found.truncated && found.query_truncated);
    assert_eq!(passage_marks("İstanbul and Bİ", &["İs".into(), "bİ".into()]), vec![("İs".into(), true), ("tanbul and ".into(), false), ("Bİ".into(), true)]);
    assert_eq!(passage_marks("İxİsi", &["i\u{307}".into(), "\u{307}s".into()]), vec![("İ".into(), true), ("x".into(), false), ("İ".into(), true), ("si".into(), false)]);
    assert_eq!(passage_marks("ΟΣ test", &["ος".into(), "test".into()]), vec![("ΟΣ".into(), true), (" ".into(), false), ("test".into(), true)]);
    assert_eq!(passage_marks("Attention is all", &["all".into(), "attention".into(), "a".into()]), vec![("Attention".into(), true), (" is ".into(), false), ("all".into(), true)]);
    assert!(parse_search(br#"{"query":"  "}"#).is_err());
}
