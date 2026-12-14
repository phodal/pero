use super::*;

#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct DiscoveryWork {
    pub id: String,
    pub title: String,
    pub published: String,
    pub authors: Vec<String>,
    pub abstract_text: String,
    pub citations: Option<u64>,
    pub url: String,
    pub full_text_url: String,
}

impl DiscoveryWork {
    pub(crate) fn readable(&self) -> bool {
        !self.abstract_text.trim().is_empty()
    }

    pub(crate) fn year(&self) -> String {
        self.published.chars().take(4).collect()
    }

    pub(crate) fn original(&self) -> &str {
        if !self.full_text_url.is_empty() { &self.full_text_url } else { &self.url }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct DiscoveryBatchView {
    pub id: String,
    pub seed_id: String,
    pub seed_title: String,
    pub relation: String,
    pub page: u32,
    pub has_more: bool,
    pub work_id: String,
    pub work_title: String,
    pub fetched_at: String,
    pub works: Vec<DiscoveryWork>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
#[cfg_attr(not(feature = "native"), allow(dead_code))]
pub(crate) struct DiscoveryChoice {
    pub seed_id: String,
    pub relation: String,
    pub candidates: Vec<DiscoveryWork>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
#[cfg_attr(not(feature = "native"), allow(dead_code))]
pub(crate) enum OpenDiscovery {
    Batch(DiscoveryBatchView),
    Choose(DiscoveryChoice),
}

pub(crate) fn discovery_path(id: &str) -> Option<String> {
    is_identity(id).then(|| format!("/api/discoveries/{id}"))
}

pub(crate) fn parse_discovery(bytes: &[u8]) -> Result<DiscoveryBatchView, String> {
    let value: Value = serde_json::from_slice(bytes).map_err(|_| "Invalid discovery".to_string())?;
    let id = value.get("id").and_then(Value::as_str).filter(|id| is_identity(id)).ok_or_else(|| "Invalid discovery".to_string())?;
    let seed_title = value.get("seedTitle").and_then(Value::as_str).unwrap_or("").to_string();
    let seed_id = value.get("seedId").and_then(Value::as_str).filter(|id| is_identity(id)).unwrap_or("").to_string();
    let relation = value.get("relation").and_then(Value::as_str).filter(|relation| matches!(*relation, "related" | "references" | "citing")).unwrap_or("").to_string();
    let work_id = value.get("work").and_then(|work| work.get("id")).and_then(Value::as_str).filter(|id| work_identity(id)).unwrap_or("").to_string();
    let work_title = bounded_text(value.get("work").and_then(|work| work.get("title")), 1000);
    let fetched_at = bounded_text(value.get("fetchedAt"), 40);
    let works = value
        .get("items")
        .and_then(Value::as_array)
        .map(|items| items.iter().filter_map(discovery_work).collect())
        .unwrap_or_default();
    Ok(DiscoveryBatchView {
        id: id.to_string(),
        seed_id,
        seed_title,
        relation,
        page: number(value.get("page")).max(1),
        has_more: value.get("hasMore").and_then(Value::as_bool).unwrap_or(false),
        work_id,
        work_title,
        fetched_at,
        works,
    })
}

fn bounded_text(value: Option<&Value>, limit: usize) -> String {
    value.and_then(Value::as_str).unwrap_or("").chars().take(limit).collect()
}

fn discovery_work(value: &Value) -> Option<DiscoveryWork> {
    let id = value.get("id").and_then(Value::as_str).filter(|id| work_identity(id))?;
    let title = value.get("title").and_then(Value::as_str).filter(|title| !title.is_empty())?;
    let authors = value
        .get("authors")
        .and_then(Value::as_array)
        .map(|authors| {
            authors
                .iter()
                .filter_map(|author| {
                    let name = author.as_str()?.trim();
                    (!name.is_empty()).then(|| name.chars().take(300).collect::<String>())
                })
                .take(100)
                .collect()
        })
        .unwrap_or_default();
    let abstract_text = value.get("abstract").and_then(Value::as_str).unwrap_or("");
    let abstract_text = if abstract_text.chars().count() > 120_000 { String::new() } else { abstract_text.to_string() };
    Some(DiscoveryWork {
        id: id.to_string(),
        title: title.to_string(),
        published: bounded_text(value.get("publicationDate"), 10),
        authors,
        abstract_text,
        citations: value.get("citations").and_then(Value::as_u64),
        url: https_url(value.get("url")),
        full_text_url: https_url(value.get("fullTextUrl")),
    })
}

pub(crate) fn grouped_count(value: u64) -> String {
    let digits = value.to_string();
    let mut grouped = String::new();
    for (index, digit) in digits.chars().rev().enumerate() {
        if index > 0 && index % 3 == 0 {
            grouped.push(',');
        }
        grouped.push(digit);
    }
    grouped.chars().rev().collect()
}

pub(super) fn work_identity(id: &str) -> bool {
    let mut chars = id.chars();
    chars.next() == Some('W') && (1..=20).contains(&chars.clone().count()) && chars.all(|character| character.is_ascii_digit())
}

pub(crate) fn discover_request(seed_id: &str, relation: &str, page: u32, work_id: Option<&str>) -> Option<Vec<u8>> {
    if !is_identity(seed_id) || !matches!(relation, "related" | "references" | "citing") || !(1..=100).contains(&page) {
        return None;
    }
    if work_id.is_some_and(|id| !work_identity(id)) {
        return None;
    }
    let mut value = serde_json::json!({"seedId": seed_id, "relation": relation, "page": page});
    if let Some(work_id) = work_id {
        value["workId"] = serde_json::json!(work_id);
    }
    serde_json::to_vec(&value).ok()
}

pub(crate) enum DiscoverResult {
    Batch(DiscoveryBatchView),
    Choose(Vec<DiscoveryWork>),
}

pub(crate) fn parse_discover_result(bytes: &[u8]) -> Result<DiscoverResult, String> {
    let value: Value = serde_json::from_slice(bytes).map_err(|_| "Invalid discovery".to_string())?;
    if value.get("status").and_then(Value::as_str) == Some("choose-seed") {
        let candidates = value.get("candidates").and_then(Value::as_array).map(|items| items.iter().filter_map(discovery_work).collect()).unwrap_or_default();
        return Ok(DiscoverResult::Choose(candidates));
    }
    parse_discovery(bytes).map(DiscoverResult::Batch)
}

pub(crate) fn discovery_read_request(batch_id: &str, work_id: &str) -> Option<Vec<u8>> {
    if !is_identity(batch_id) || !work_identity(work_id) {
        return None;
    }
    serde_json::to_vec(&serde_json::json!({"batchId": batch_id, "workId": work_id})).ok()
}
