use super::*;
use serde_json::json;

#[test]
fn literature_search_keeps_public_hits_and_source_warnings() {
    let payload = json!({
        "query": {"query": "attention", "sources": ["alphaxiv", "openalex"], "priority": "popular"},
        "items": [
            {"source": "alphaxiv", "id": "1706.03762", "title": "Attention", "authors": ["A"], "publicationDate": "2017-06-12T00:00:00Z", "abstract": "A method", "citations": 12, "citationSource": "openalex", "hfVotes": 8, "githubStars": 12, "url": "https://example.invalid/a", "pdfUrl": "http://example.invalid/a.pdf", "fullTextUrl": "https://example.invalid/full", "doi": "10.1/x", "githubUrl": "http://github.com/x", "projectUrl": "https://example.invalid/proj", "paperUrl": "https://example.invalid/paper", "thumbnailId": "1706.03762", "thumbnailUrl": "https://cdn-thumbnails.huggingface.co/social-thumbnails/papers/1706.03762.png", "alternatives": [{"source": "openalex", "id": "W1", "url": "https://example.invalid/alt"}]},
            {"source": "pubmed", "id": "9", "title": "beta", "publicationDate": "2016", "hfVotes": -1, "citationSource": "bad source", "thumbnailId": "1706.03762v1", "thumbnailUrl": "https://example.invalid/thumb.png"}
        ],
        "warnings": [{"source": "pubmed", "message": "unavailable"}]
    });
    let found = parse_literature(payload.to_string().as_bytes()).unwrap();
    assert_eq!(found.query, "attention");
    assert_eq!(found.items.len(), 2);
    assert_eq!(found.warnings, vec!["pubmed: unavailable".to_string()]);
    assert_eq!(publication_day(&found.items[0].published), "2017-06-12");
    assert_eq!(found.items[0].citations, Some(12));
    assert_eq!(found.items[0].citation_source, "openalex");
    assert_eq!(found.items[0].votes, Some(8));
    assert_eq!(found.items[0].stars, Some(12));
    assert!(found.cited_scope);
    assert!(found.items[1].votes.is_none());
    assert!(found.items[1].citation_source.is_empty());
    assert!(found.items[0].full_text);
    assert!(found.items[0].pdf_url.is_empty());
    assert_eq!(found.items[0].doi, "10.1/x");
    assert_eq!(found.items[0].doi_url, "https://doi.org/10.1/x");
    assert_eq!(import_card_links(&found.items[0]).iter().map(|(kind, _)| *kind).collect::<Vec<_>>(), vec![HitLinkKind::Original, HitLinkKind::Source, HitLinkKind::Project, HitLinkKind::Image]);
    let mut same = found.items[0].clone();
    same.paper_url = same.url.clone();
    assert!(!import_card_links(&same).iter().any(|(kind, _)| *kind == HitLinkKind::Original));
    assert!(import_card_links(&same).iter().any(|(kind, _)| *kind == HitLinkKind::Source));
    assert!(found.items[0].github_url.is_empty());
    assert_eq!(found.items[0].thumbnail_id, "1706.03762");
    assert!(is_thumbnail_url(&found.items[0].thumbnail_url));
    assert!(found.items[1].thumbnail_id.is_empty() && found.items[1].thumbnail_url.is_empty());
    assert_eq!(thumbnail_path("1706.03762").as_deref(), Some("/api/paper-thumbnails/1706.03762.png"));
    assert!(thumbnail_path("1706.03762v1").is_none());
    assert!(accept_thumbnail(b"\x89PNG\r\n\x1a\n"));
    assert!(!accept_thumbnail(b"GIF89a"));
    assert_eq!(thumbnail_ids(&found.items), vec!["1706.03762".to_string()]);
    assert_eq!(hit_links(&found.items[0]).iter().map(|(kind, _)| *kind).collect::<Vec<_>>(), vec![HitLinkKind::Original, HitLinkKind::FullText, HitLinkKind::Project, HitLinkKind::Doi, HitLinkKind::Source, HitLinkKind::Image]);
    assert_eq!(hit_links(&found.items[0]).iter().find(|(kind, _)| *kind == HitLinkKind::Source).map(|(_, url)| url.as_str()), Some("https://example.invalid/paper"));
    assert_eq!(hit_links(&found.items[0]).last().map(|(_, url)| url.as_str()), Some("https://cdn-thumbnails.huggingface.co/social-thumbnails/papers/1706.03762.png"));
    assert_eq!(literature_warning_key(1, 2), Some("paper.literature.warn_one"));
    assert_eq!(literature_warning_key(2, 2), Some("paper.literature.warn_many"));
    assert!(literature_warning_key(1, 0).is_none());
    assert!(literature_warning_key(0, 2).is_none());
    assert_eq!(literature_status(true, false, true), Some("paper.literature.refreshing"));
    assert_eq!(literature_status(false, true, true), Some("paper.literature.retained"));
    assert_eq!(literature_status(true, true, true), Some("paper.literature.retained"));
    assert!(literature_status(true, false, false).is_none());
    assert_eq!(literature_first_search(true, false), Some("paper.search.loading"));
    assert_eq!(literature_first_search(true, true), None);
    assert_eq!(literature_first_search(false, false), None);
    assert_eq!(discovery_hold_notice(true, false, true), Some("paper.loading"));
    assert_eq!(discovery_hold_notice(false, true, true), Some("paper.discover.retained"));
    assert_eq!(discovery_hold_notice(false, true, false), None);
    assert_eq!(discovery_library_notice(true, true), Some("paper.discover.library_failed"));
    assert_eq!(discovery_library_notice(false, true), None);
    let missed = ("openalex:W1".to_string(), "missing".to_string());
    assert_eq!(add_failure(Some(&missed), "openalex:W1"), Some("missing"));
    assert_eq!(add_failure(Some(&missed), "read:W1"), None);
    assert_eq!(found.items[0].alternatives[0].url, "https://example.invalid/alt");
    assert!(!found.items[1].full_text);
    assert_eq!(shown_hits(&found.items, LiteratureOrder::Title, false).iter().map(|hit| hit.title.as_str()).collect::<Vec<_>>(), vec!["Attention", "beta"]);
    assert_eq!(shown_hits(&found.items, LiteratureOrder::Relevance, true).len(), 1);
    let mut saved = paper('a', "Attention", "");
    saved.source = "alphaxiv".into();
    saved.source_id = "1706.03762".into();
    assert_eq!(saved_hit(&[saved], &found.items[0]).is_some(), true);
    let body = literature_request("  attention  ", None, LiteratureOrder::Relevance).unwrap();
    let request: serde_json::Value = serde_json::from_slice(&body).unwrap();
    assert_eq!(request["query"], "attention");
    assert_eq!(request["priority"], "default");
    assert_eq!(request["sources"].as_array().unwrap().len(), literature_sources().len());
    let newest = literature_request("attention", Some("pubmed"), LiteratureOrder::Newest).unwrap();
    let newest: serde_json::Value = serde_json::from_slice(&newest).unwrap();
    assert_eq!(newest["priority"], "recency");
    assert_eq!(literature_request("attention", None, LiteratureOrder::Cited).map(|body| serde_json::from_slice::<serde_json::Value>(&body).unwrap()["priority"].as_str().unwrap().to_string()).unwrap(), "popular");
    assert_eq!(LiteratureOrder::Title.priority(), "default");
    assert!(literature_request("", None, LiteratureOrder::Relevance).is_err());
    assert!(literature_request("attention", Some("local"), LiteratureOrder::Relevance).is_err());
    let read = read_paper_request("  https://arxiv.org/abs/1706.03762  ", None).unwrap();
    let read: serde_json::Value = serde_json::from_slice(&read).unwrap();
    assert_eq!(read["id"], "https://arxiv.org/abs/1706.03762");
    assert_eq!(read["full"], true);
    assert!(read.get("source").is_none());
    let sourced = read_paper_request("1706.03762", Some("alphaxiv")).unwrap();
    let sourced: serde_json::Value = serde_json::from_slice(&sourced).unwrap();
    assert_eq!(sourced["source"], "alphaxiv");
    assert_eq!(sourced["full"], true);
    assert!(read_paper_request("bad id", None).is_err());
    assert!(read_paper_request("1706.03762", Some("local")).is_err());
    assert!(read_paper_request("", None).is_err());
    assert!(read_paper_request(&"a".repeat(251), None).is_err());
    let batch = "cd".repeat(32);
    let huge = "a".repeat(120_001);
    let found = parse_discovery(json!({"id": batch, "seedId": batch, "seedTitle": "Seed", "work": {"id": "W1", "title": "Seed work"}, "fetchedAt": "2026-12-12T00:00:00Z", "items": [
        {"id": "W12", "title": "Related", "publicationDate": "2024-01-02", "authors": ["Ada"], "abstract": "A method", "citations": 1200, "url": "http://example.invalid/x", "fullTextUrl": "https://example.invalid/full"},
        {"id": "W13", "title": "Bare", "abstract": " ", "citations": -1, "url": "https://example.invalid/bare", "authors": ["", "Lin"]},
        {"id": "W14", "title": "Long", "abstract": huge},
        {"id": "nope", "title": "Dropped"}
    ]}).to_string().as_bytes()).unwrap();
    assert_eq!(found.work_id, "W1");
    assert_eq!(found.work_title, "Seed work");
    assert_eq!(found.fetched_at, "2026-12-12T00:00:00Z");
    assert_eq!(found.works.len(), 3);
    assert_eq!(found.works[0].published, "2024-01-02");
    assert_eq!(found.works[0].year(), "2024");
    assert_eq!(found.works[0].authors, vec!["Ada".to_string()]);
    assert!(found.works[0].readable());
    assert_eq!(found.works[0].citations, Some(1200));
    assert_eq!(grouped_count(1200), "1,200");
    assert_eq!(grouped_count(12), "12");
    assert!(found.works[0].url.is_empty());
    assert_eq!(found.works[0].original(), "https://example.invalid/full");
    assert!(!found.works[1].readable());
    assert!(found.works[1].year().is_empty());
    assert_eq!(found.works[1].authors, vec!["Lin".to_string()]);
    assert_eq!(found.works[1].citations, None);
    assert_eq!(found.works[1].original(), "https://example.invalid/bare");
    assert!(!found.works[2].readable());
    assert!(found.works[2].abstract_text.is_empty());
    let read = discovery_read_request(&batch, "W12").unwrap();
    let read: serde_json::Value = serde_json::from_slice(&read).unwrap();
    assert_eq!(read["workId"], "W12");
    assert!(discovery_read_request("short", "W12").is_none());
    let path = format!("/api/discoveries/{batch}");
    assert_eq!(discovery_path(&batch).as_deref(), Some(path.as_str()));
    let seed = "ab".repeat(32);
    let started = discover_request(&seed, "citing", 2, Some("W12")).unwrap();
    let started: serde_json::Value = serde_json::from_slice(&started).unwrap();
    assert_eq!(started["relation"], "citing");
    assert_eq!(started["workId"], "W12");
    assert!(discover_request(&seed, "nearby", 1, None).is_none());
    let choice = parse_discover_result(json!({"status": "choose-seed", "candidates": [{"id": "W99", "title": "Match"}]}).to_string().as_bytes()).unwrap();
    assert!(matches!(choice, DiscoverResult::Choose(items) if items.len() == 1));
    let save = save_found_request("alphaxiv", "1706.03762").unwrap();
    let save: serde_json::Value = serde_json::from_slice(&save).unwrap();
    assert_eq!(save["full"], true);
    assert!(save_found_request("local", "1706.03762").is_err());
}
