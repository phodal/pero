use super::*;

pub(crate) fn paper_api_path(id: &str) -> Option<String> {
    is_identity(id).then(|| format!("/api/papers/{id}"))
}

pub(crate) fn parse_library(bytes: &[u8]) -> Result<LibrarySnapshot, String> {
    let value: Value = serde_json::from_slice(bytes).map_err(|_| "Invalid library".to_string())?;
    let papers = value
        .get("papers")
        .and_then(Value::as_array)
        .map(|items| items.iter().filter_map(paper_from_value).collect::<Vec<_>>())
        .unwrap_or_default();
    let results = super::super::result_index::index_results(&papers, value.get("intents"), value.get("reports"), value.get("studies"));
    Ok(LibrarySnapshot {
        papers,
        reports: named_list(value.get("reports"), "title", |item| item.get("createdAt").and_then(Value::as_str).unwrap_or("").to_string(), |item| item.get("intentId").and_then(Value::as_str).filter(|id| is_identity(id)).map(|id| vec![id.to_string()]).unwrap_or_default()),
        studies: named_list(value.get("studies"), "question", |item| item.get("createdAt").and_then(Value::as_str).unwrap_or("").to_string(), |item| paper_id_list(item.get("paperIds"))),
        discoveries: discovery_summaries(value.get("discoveries")),
        favorites: favorite_list(value.get("favorites")),
        questions: value.get("intents").and_then(Value::as_array).map(|items| items.iter().filter_map(research_question).take(40).collect()).unwrap_or_default(),
        bundles: value.get("bundles").and_then(Value::as_array).map(|items| items.iter().filter_map(bundle_summary).collect()).unwrap_or_default(),
        results,
        matrix_count: value.get("matrixCount").and_then(Value::as_u64).and_then(|count| u32::try_from(count).ok()).unwrap_or(0),
    })
}

pub(crate) fn saved_question(value: Option<&Value>) -> Option<String> {
    value.and_then(Value::as_str).map(str::trim).filter(|question| !question.is_empty() && question.chars().count() <= 2000).map(str::to_string)
}

fn research_question(value: &Value) -> Option<ResearchQuestion> {
    let id = value.get("id").and_then(Value::as_str).filter(|id| is_identity(id))?;
    let question = saved_question(value.get("question"))?;
    Some(ResearchQuestion {
        id: id.to_string(),
        question,
        paper_ids: paper_id_list(value.get("paperIds")),
        full_text: value.get("fullText").and_then(Value::as_bool).unwrap_or(false),
    })
}

pub(super) fn paper_id_list(value: Option<&Value>) -> Vec<String> {
    let mut paper_ids = Vec::new();
    if let Some(items) = value.and_then(Value::as_array) {
        for item in items.iter().take(8) {
            let Some(paper_id) = item.as_str().filter(|paper_id| is_identity(paper_id)) else { continue };
            if !paper_ids.iter().any(|saved| saved == paper_id) {
                paper_ids.push(paper_id.to_string());
            }
        }
    }
    paper_ids
}

pub(crate) fn follow_up_selection(question: &ResearchQuestion) -> Value {
    serde_json::json!({ "paperIds": question.paper_ids, "fullText": question.full_text, "parentIntentId": question.id })
}

fn favorite_list(value: Option<&Value>) -> Vec<Favorite> {
    value
        .and_then(Value::as_array)
        .map(|items| {
            items
                .iter()
                .filter_map(|item| {
                    let id = item.get("id").and_then(Value::as_str).filter(|id| is_identity(id))?;
                    let batch_id = item.get("batchId").and_then(Value::as_str).filter(|id| is_identity(id))?;
                    let paper = item.get("paper")?;
                    let work_id = paper.get("id").and_then(Value::as_str).filter(|id| work_identity(id))?;
                    let title = paper.get("title").and_then(Value::as_str).filter(|title| !title.is_empty())?;
                    let abstract_text = paper.get("abstract").and_then(Value::as_str).unwrap_or("");
                    Some(Favorite {
                        id: id.to_string(),
                        batch_id: batch_id.to_string(),
                        seed_id: item.get("seedId").and_then(Value::as_str).filter(|id| is_identity(id)).unwrap_or("").to_string(),
                        work_id: work_id.to_string(),
                        title: title.to_string(),
                        has_abstract: !abstract_text.trim().is_empty(),
                        url: https_url(paper.get("url")),
                    })
                })
                .collect()
        })
        .unwrap_or_default()
}

pub(crate) fn library_retained(loaded: bool) -> Option<&'static str> {
    loaded.then_some("paper.library.retained")
}

/// A library that has never loaded does not present an empty catalog. A failed refresh of a loaded library keeps the catalog.
pub(crate) fn library_unavailable(loaded: bool, failed: bool) -> bool {
    !loaded && failed
}

/// A refresh of a library that already loaded keeps that library and says it is updating.
pub(crate) fn library_refresh_notice(loading: bool, loaded: bool) -> Option<&'static str> {
    (loading && loaded).then_some("paper.library.updating")
}

#[cfg_attr(not(feature = "native"), allow(dead_code))]
pub(crate) fn parse_paper(bytes: &[u8]) -> Result<PaperRecord, String> {
    let value: Value = serde_json::from_slice(bytes).map_err(|_| "Invalid paper".to_string())?;
    paper_from_value(&value).ok_or_else(|| "Invalid paper".to_string())
}

fn discovery_summaries(value: Option<&Value>) -> Vec<NamedRecord> {
    value
        .and_then(Value::as_array)
        .map(|items| {
            items
                .iter()
                .filter_map(|item| {
                    let id = item.get("id").and_then(Value::as_str).filter(|id| is_identity(id))?;
                    let title = item.get("seedTitle").and_then(Value::as_str).filter(|title| !title.is_empty())?;
                    let relation = item.get("relation").and_then(Value::as_str).unwrap_or("");
                    let seed = item.get("seedId").and_then(Value::as_str).filter(|id| is_identity(id)).map(|id| vec![id.to_string()]).unwrap_or_default();
                    Some(NamedRecord {
                        id: id.to_string(),
                        title: title.to_string(),
                        trailing: relation.to_string(),
                        links: seed,
                        page: number(item.get("page")).clamp(0, 100),
                    })
                })
                .collect()
        })
        .unwrap_or_default()
}

pub(crate) fn reports_for_intent(reports: &[NamedRecord], intent_id: &str, current: &str) -> Vec<NamedRecord> {
    if !is_identity(intent_id) {
        return Vec::new();
    }
    reports.iter().filter(|report| report.id != current && report.links.len() == 1 && report.links[0] == intent_id).take(12).cloned().collect()
}

fn named_list(value: Option<&Value>, title_key: &str, trailing: impl Fn(&Value) -> String, links: impl Fn(&Value) -> Vec<String>) -> Vec<NamedRecord> {
    value
        .and_then(Value::as_array)
        .map(|items| {
            items
                .iter()
                .filter_map(|item| {
                    let id = item.get("id").and_then(Value::as_str).filter(|id| is_identity(id))?;
                    let title = item.get(title_key).and_then(Value::as_str).filter(|title| !title.is_empty())?;
                    Some(NamedRecord { id: id.to_string(), title: title.to_string(), trailing: trailing(item), links: links(item), page: 0 })
                })
                .collect()
        })
        .unwrap_or_default()
}

fn paper_from_value(value: &Value) -> Option<PaperRecord> {
    let id = value.get("id").and_then(Value::as_str).filter(|id| is_identity(id))?;
    let title = value.get("title").and_then(Value::as_str).filter(|title| !title.is_empty())?;
    let source = value.get("source").and_then(Value::as_str).unwrap_or("");
    if source.is_empty() {
        return None;
    }
    Some(PaperRecord {
        id: id.to_string(),
        title: title.to_string(),
        source: source.to_string(),
        source_id: value
            .get("sourceId")
            .and_then(Value::as_str)
            .filter(|id| !id.is_empty() && id.chars().count() <= 250 && !id.chars().any(|character| character.is_control() || character.is_whitespace()))
            .unwrap_or("")
            .to_string(),
        authors: value
            .get("authors")
            .and_then(Value::as_array)
            .map(|authors| authors.iter().filter_map(|author| author.as_str().map(str::to_string)).collect())
            .unwrap_or_default(),
        fetched_at: value.get("fetchedAt").and_then(Value::as_str).unwrap_or("").to_string(),
        content_kind: value.get("contentKind").and_then(Value::as_str).unwrap_or("full-text").to_string(),
        resource_kind: value.get("resourceKind").and_then(Value::as_str).map(str::to_string),
        content: value.get("content").and_then(Value::as_str).map(str::to_string),
        url: value.get("url").and_then(Value::as_str).unwrap_or("").to_string(),
        arxiv_url: https_url(value.get("arxivUrl")),
        full_text_url: https_url(value.get("fullTextUrl")),
        metadata_url: https_url(value.get("metadataUrl")),
        content_digest: value.get("contentDigest").and_then(Value::as_str).filter(|digest| is_identity(digest)).unwrap_or("").to_string(),
        limitation: value.get("limitation").and_then(Value::as_str).unwrap_or("").trim().chars().take(2000).collect(),
        has_saved_text: value.get("hasSavedText").and_then(Value::as_bool).unwrap_or(false),
        has_cached_pdf: value.get("hasCachedPdf").and_then(Value::as_bool).unwrap_or(false),
        has_searchable_pdf: value.get("hasSearchablePdf").and_then(Value::as_bool).unwrap_or(false),
        pdf_url: value
            .get("pdfUrl")
            .and_then(Value::as_str)
            .filter(|url| !url.is_empty())
            .or_else(|| value.get("pdfCandidateUrl").and_then(Value::as_str).filter(|url| !url.is_empty()))
            .map(str::to_string),
    })
}


#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn saved_multiline_question_survives_catalog_and_results_at_backend_limit() {
        let question = format!("{}\n{}", "测".repeat(1000), "试".repeat(999));
        let bytes = serde_json::to_vec(&serde_json::json!({
            "intents": [{ "id": "ab".repeat(32), "question": question }]
        })).unwrap();
        let library = parse_library(&bytes).unwrap();
        assert_eq!(library.questions[0].question, question);
        assert_eq!(library.results[0].title, question);
    }
}
