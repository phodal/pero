//! A saved Data query cited from an observed report quotation.
use serde_json::{json, Value};

use super::model::is_identity;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum QueryRelation {
    Limitation,
    Support,
    Counterevidence,
}

impl QueryRelation {
    pub(crate) fn as_str(self) -> &'static str {
        match self {
            Self::Limitation => "limitation",
            Self::Support => "support",
            Self::Counterevidence => "counterevidence",
        }
    }

    pub(crate) fn key(self) -> &'static str {
        match self {
            Self::Limitation => "paper.program.stance.limitation",
            Self::Support => "paper.record.stance.support",
            Self::Counterevidence => "paper.record.stance.counter",
        }
    }

    pub(crate) fn next(self) -> Self {
        match self {
            Self::Limitation => Self::Support,
            Self::Support => Self::Counterevidence,
            Self::Counterevidence => Self::Limitation,
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct QueryChoice {
    pub id: String,
    pub question: String,
    pub started_at: String,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct QuoteChoice {
    pub index: usize,
    pub paper_id: String,
    pub passage_id: String,
    pub quote: String,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct DataLink {
    pub id: String,
    pub query_id: String,
    pub snapshot_id: String,
    pub definition_id: String,
    pub file_digest: String,
    pub text: String,
    pub quote: String,
    pub stance: String,
    pub paper_id: String,
    pub passage_id: String,
    pub report_id: String,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct QueryResult {
    pub status: String,
    pub row_count: Option<u64>,
    pub truncated: bool,
    pub unit: String,
    pub denominator: String,
    pub sql: String,
    pub columns: Vec<String>,
    pub rows: Vec<Vec<String>>,
}

pub(crate) fn data_links_request() -> Vec<u8> {
    serde_json::to_vec(&json!({ "operation": "list" })).unwrap_or_default()
}

pub(crate) fn saved_queries_request() -> Vec<u8> {
    serde_json::to_vec(&json!({ "operation": "queries" })).unwrap_or_default()
}

pub(crate) fn saved_query_request(id: &str) -> Option<Vec<u8>> {
    research_id(id).then(|| serde_json::to_vec(&json!({ "operation": "queries", "queryId": id })).ok())?
}

pub(crate) fn link_query_request(query_id: &str, report_id: &str, paper_id: &str, passage_id: &str, index: usize, stance: QueryRelation, claim: &str) -> Option<Vec<u8>> {
    let text = required(claim, 4000)?;
    if !research_id(query_id) || !is_identity(report_id) || !is_identity(paper_id) || !is_identity(passage_id) || index > i32::MAX as usize {
        return None;
    }
    serde_json::to_vec(&json!({
        "operation": "linkquery",
        "queryId": query_id,
        "claim": { "text": text, "stance": stance.as_str(), "reportId": report_id, "paperId": paper_id, "passageId": passage_id, "evidenceIndex": index }
    }))
    .ok()
}

pub(crate) fn parse_data_links(bytes: &[u8]) -> Result<Vec<DataLink>, &'static str> {
    let value: Value = serde_json::from_slice(bytes).map_err(|_| "paper.record.query.invalid")?;
    let items = value.get("links").and_then(Value::as_array).ok_or("paper.record.query.invalid")?;
    let mut links = Vec::new();
    for item in items {
        if let Some(link) = data_link(item) {
            if links.iter().any(|saved: &DataLink| saved.id == link.id) || links.len() == 64 {
                continue;
            }
            links.push(link);
        }
    }
    Ok(links)
}

pub(crate) fn parse_saved_link(bytes: &[u8]) -> Result<DataLink, &'static str> {
    let value: Value = serde_json::from_slice(bytes).map_err(|_| "paper.record.query.invalid")?;
    data_link(&value).ok_or("paper.record.query.invalid")
}

pub(crate) fn parse_query_choices(bytes: &[u8]) -> Result<Vec<QueryChoice>, &'static str> {
    let value: Value = serde_json::from_slice(bytes).map_err(|_| "paper.record.query.invalid")?;
    let items = value.get("queries").and_then(Value::as_array).ok_or("paper.record.query.invalid")?;
    let mut choices = Vec::new();
    for item in items {
        let Some(id) = item.get("id").and_then(Value::as_str).filter(|id| research_id(id)) else { continue };
        if choices.iter().any(|choice: &QueryChoice| choice.id == id) || choices.len() == 64 {
            continue;
        }
        choices.push(QueryChoice {
            id: id.to_string(),
            question: clip(item.get("question").and_then(Value::as_str).unwrap_or(""), 200),
            started_at: clip(item.get("startedAt").and_then(Value::as_str).unwrap_or(""), 40),
        });
    }
    Ok(choices)
}

pub(crate) fn parse_query_result(bytes: &[u8]) -> Result<QueryResult, &'static str> {
    let value: Value = serde_json::from_slice(bytes).map_err(|_| "paper.record.query.invalid")?;
    let receipt = value.get("receipt").ok_or("paper.record.query.invalid")?;
    let definition = value.get("definition").ok_or("paper.record.query.invalid")?;
    let status = receipt.get("status").and_then(Value::as_str).filter(|status| !status.is_empty()).ok_or("paper.record.query.invalid")?;
    let rows = receipt.get("rows").and_then(Value::as_array).ok_or("paper.record.query.invalid")?;
    let mut columns = Vec::new();
    if let Some(first) = rows.iter().find_map(Value::as_object) {
        columns = first.keys().take(8).cloned().collect();
    }
    let stored = rows.iter().take(100).map(|row| columns.iter().map(|column| row.get(column).map(cell_text).unwrap_or_default()).collect()).collect();
    Ok(QueryResult {
        status: clip(status, 40),
        row_count: receipt.get("rowCount").and_then(Value::as_u64),
        truncated: receipt.get("truncated").and_then(Value::as_bool).unwrap_or(false),
        unit: clip(definition.get("unit").and_then(Value::as_str).unwrap_or(""), 80),
        denominator: clip(definition.get("denominator").and_then(Value::as_str).unwrap_or(""), 200),
        sql: clip(definition.get("sql").and_then(Value::as_str).unwrap_or(""), 4000),
        columns,
        rows: stored,
    })
}

/// Evidence index follows saved section evidence, then matrix cells. Experiments are not choices.
pub(crate) fn report_quotes(bytes: &[u8]) -> Result<Vec<QuoteChoice>, &'static str> {
    let value: Value = serde_json::from_slice(bytes).map_err(|_| "paper.record.query.invalid")?;
    let mut quotes = Vec::new();
    let mut index = 0usize;
    collect_quotes(value.get("sections"), &mut quotes, &mut index);
    collect_quotes(value.get("matrix").and_then(|matrix| matrix.get("cells")), &mut quotes, &mut index);
    Ok(quotes)
}

fn collect_quotes(groups: Option<&Value>, quotes: &mut Vec<QuoteChoice>, index: &mut usize) {
    let Some(groups) = groups.and_then(Value::as_array) else { return };
    for group in groups {
        let Some(evidence) = group.get("evidence").and_then(Value::as_array) else { continue };
        for item in evidence {
            if quotes.len() < 128 {
                if let Some(choice) = quote_choice(item, *index) {
                    quotes.push(choice);
                }
            }
            *index += 1;
        }
    }
}

fn quote_choice(item: &Value, index: usize) -> Option<QuoteChoice> {
    let paper_id = item.get("paperId").and_then(Value::as_str).filter(|id| is_identity(id))?.to_string();
    let passage_id = item.get("passageId").and_then(Value::as_str).filter(|id| is_identity(id))?.to_string();
    let quote = item.get("quote").and_then(Value::as_str).filter(|quote| !quote.trim().is_empty())?;
    Some(QuoteChoice { index, paper_id, passage_id, quote: clip(quote, 4000) })
}

fn data_link(item: &Value) -> Option<DataLink> {
    let claim = item.get("claim")?;
    let source = item.get("source")?;
    Some(DataLink {
        id: item.get("id").and_then(Value::as_str).filter(|id| is_identity(id))?.to_string(),
        query_id: item.get("queryId").and_then(Value::as_str).filter(|id| research_id(id))?.to_string(),
        snapshot_id: item.get("snapshotId").and_then(Value::as_str).filter(|id| research_id(id))?.to_string(),
        definition_id: item.get("definitionId").and_then(Value::as_str).filter(|id| research_id(id))?.to_string(),
        file_digest: source.get("fileDigest").and_then(Value::as_str).filter(|id| research_id(id))?.to_string(),
        text: required(claim.get("text").and_then(Value::as_str).unwrap_or(""), 4000)?,
        quote: required(claim.get("quote").and_then(Value::as_str).unwrap_or(""), 4000)?,
        stance: claim.get("stance").and_then(Value::as_str).filter(|stance| matches!(*stance, "support" | "counterevidence" | "limitation"))?.to_string(),
        paper_id: claim.get("paperId").and_then(Value::as_str).filter(|id| is_identity(id))?.to_string(),
        passage_id: claim.get("passageId").and_then(Value::as_str).filter(|id| is_identity(id))?.to_string(),
        report_id: claim.get("reportId").and_then(Value::as_str).filter(|id| is_identity(id))?.to_string(),
    })
}

fn research_id(id: &str) -> bool {
    id.len() == 64 && id.bytes().all(|byte| byte.is_ascii_digit() || (b'a'..=b'f').contains(&byte))
}

fn required(value: &str, limit: usize) -> Option<String> {
    let trimmed = value.trim();
    if trimmed.is_empty() || value.chars().count() > limit { None } else { Some(trimmed.to_string()) }
}

fn clip(value: &str, limit: usize) -> String {
    value.trim().chars().take(limit).collect()
}

fn cell_text(value: &Value) -> String {
    let text = match value {
        Value::Null => "NULL".to_string(),
        Value::String(text) => text.clone(),
        other => other.to_string(),
    };
    text.chars().take(200).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn id(byte: u8) -> String {
        "ab".repeat(31) + &format!("{byte:02x}")
    }

    #[test]
    fn data_query_link_keeps_the_saved_quotation_index() {
        let paper = id(1);
        let passage = id(2);
        let report = id(3);
        let query = id(4);
        let quotes = report_quotes(json!({"id": report, "sections": [{"evidence": [{"paperId": paper, "passageId": passage, "quote": "Exact"}, {"paperId": "short"}]}], "matrix": {"cells": [{"evidence": [{"paperId": paper, "passageId": passage, "quote": "Later"}]}]}}).to_string().as_bytes()).unwrap();
        assert_eq!(quotes.iter().map(|quote| quote.index).collect::<Vec<_>>(), vec![0, 2]);
        let body = link_query_request(&query, &report, &paper, &passage, quotes[1].index, QueryRelation::Limitation, " Synthetic arithmetic ").unwrap();
        let value: Value = serde_json::from_slice(&body).unwrap();
        assert_eq!(value["operation"], "linkquery");
        assert_eq!(value["queryId"], query);
        assert_eq!(value["claim"]["text"], "Synthetic arithmetic");
        assert_eq!(value["claim"]["evidenceIndex"], 2);
        assert!(value["claim"].get("quote").is_none());
        assert!(link_query_request(&query.to_uppercase(), &report, &paper, &passage, 0, QueryRelation::Support, "Noted").is_none());
        assert!(link_query_request(&query, &report, &paper, &passage, 0, QueryRelation::Support, "  ").is_none());
        assert_eq!(QueryRelation::Limitation.next().as_str(), "support");
        assert_eq!(QueryRelation::Counterevidence.key(), "paper.record.stance.counter");
        let link = json!({"id": id(9), "queryId": query, "snapshotId": id(5), "definitionId": id(6), "resultId": id(7), "acceptance": "needs_review", "source": {"fileDigest": id(8)}, "claim": {"text": "Synthetic arithmetic", "quote": "Exact", "stance": "limitation", "paperId": paper, "passageId": passage, "reportId": report}});
        let parsed = parse_data_links(json!({"links": [link.clone()]}).to_string().as_bytes()).unwrap();
        assert_eq!(parsed[0].quote, "Exact");
        assert_eq!(parsed[0].file_digest, id(8));
        let choices = parse_query_choices(json!({"queries": [{"id": query, "question": " Mean n? ", "startedAt": "2026-12-01T00:00:00Z"}, {"id": "SHORT", "question": "Dropped"}]}).to_string().as_bytes()).unwrap();
        assert_eq!(choices.len(), 1);
        assert_eq!(choices[0].question, "Mean n?");
        let result = parse_query_result(json!({"id": query, "definition": {"sql": "SELECT 1", "unit": "cm", "denominator": "rows"}, "receipt": {"status": "completed", "rows": [{"value": 2.0, "extra": null}], "rowCount": 1, "truncated": false}}).to_string().as_bytes()).unwrap();
        let value_at = result.columns.iter().position(|column| column == "value").unwrap();
        let extra_at = result.columns.iter().position(|column| column == "extra").unwrap();
        assert_eq!(result.rows[0][value_at], "2.0");
        assert_eq!(result.rows[0][extra_at], "NULL");
        assert_eq!(result.row_count, Some(1));
        assert_eq!(serde_json::from_slice::<Value>(&data_links_request()).unwrap()["operation"], "list");
        assert_eq!(serde_json::from_slice::<Value>(&saved_queries_request()).unwrap()["operation"], "queries");
        assert_eq!(parse_saved_link(&serde_json::to_vec(&link).unwrap()).unwrap().quote, "Exact");
        assert!(parse_query_result(br#"{"definition":{},"receipt":{"status":"completed"}}"#).is_err());
        assert!(saved_query_request("ab").is_none());
        assert!(saved_query_request(&query).is_some());
    }
}
