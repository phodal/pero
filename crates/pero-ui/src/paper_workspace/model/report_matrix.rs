use super::*;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum ReportCellStatus {
    Supported,
    Missing,
    Conflict,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct ReportColumn {
    pub id: String,
    pub label: String,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct ReportMatrixCell {
    pub paper_id: String,
    pub column_id: String,
    pub value: String,
    pub status: ReportCellStatus,
    pub quotes: Vec<String>,
    pub passage_ids: Vec<String>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct ReportMatrix {
    pub columns: Vec<ReportColumn>,
    pub cells: Vec<ReportMatrixCell>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct ReportRevision {
    pub version: u32,
    pub reason: String,
    pub value: String,
    pub status: ReportCellStatus,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct ReportMatrixState {
    pub matrix: Option<ReportMatrix>,
    pub revisions: Vec<ReportRevision>,
}

pub(crate) fn matrix_missing_request(paper_id: &str, column_id: &str, reason: &str) -> Option<Vec<u8>> {
    let column_id = column_id.trim();
    if !is_identity(paper_id) || column_id.is_empty() || column_id.chars().count() > 40 || column_id.chars().any(char::is_control) || reason.chars().count() > 2000 {
        return None;
    }
    serde_json::to_vec(&serde_json::json!({
        "cell": { "paperId": paper_id, "columnId": column_id, "value": "", "status": "missing", "evidence": [] },
        "reason": reason
    })).ok()
}

pub(crate) fn matrix_value_request(paper_id: &str, column_id: &str, value: &str, quotes: &[String], passages: &[String], conflict: bool, reason: &str) -> Option<Vec<u8>> {
    let column_id = column_id.trim();
    let value = value.trim();
    let mut evidence = Vec::new();
    let mut chosen = Vec::new();
    for (index, quote) in quotes.iter().enumerate() {
        let quote = quote.trim();
        if quote.is_empty() || evidence.iter().any(|saved: &String| saved == quote) { continue; }
        let passage = passages.get(index).map(String::as_str).unwrap_or("").trim();
        if !passage.is_empty() && !is_identity(passage) { return None; }
        evidence.push(quote.to_string());
        chosen.push(passage.to_string());
    }
    if !is_identity(paper_id) || column_id.is_empty() || column_id.chars().count() > 40 || column_id.chars().any(char::is_control) || value.is_empty() || value.chars().count() > 4000 || reason.chars().count() > 2000 || evidence.is_empty() || (conflict && evidence.len() < 2) {
        return None;
    }
    let evidence: Vec<Value> = evidence.iter().zip(chosen).map(|(quote, passage)| {
        let mut item = serde_json::json!({ "paperId": paper_id, "quote": quote });
        if !passage.is_empty() { item["passageId"] = Value::from(passage); }
        item
    }).collect();
    serde_json::to_vec(&serde_json::json!({
        "cell": { "paperId": paper_id, "columnId": column_id, "value": value, "status": if conflict { "conflict" } else { "supported" }, "evidence": evidence },
        "reason": reason
    })).ok()
}

pub(crate) fn matrix_quote_request(paper_id: &str, column_id: &str, value: &str, quotes: &[String], replacement: &str, conflict: bool, reason: &str) -> Option<Vec<u8>> {
    let replacement = replacement.trim();
    if replacement.is_empty() || replacement.chars().count() > 4000 {
        return None;
    }
    let mut next = vec![replacement.to_string()];
    for quote in quotes {
        let quote = quote.trim();
        if quote.is_empty() || next.iter().any(|saved| saved == quote) {
            continue;
        }
        next.push(quote.to_string());
    }
    matrix_value_request(paper_id, column_id, value, &next, &[], conflict, reason)
}

pub(crate) fn report_matrix_path(id: &str) -> Option<String> {
    is_identity(id).then(|| format!("/api/reports/{id}/matrix"))
}

pub(crate) fn parse_report_matrix_state(bytes: &[u8]) -> Result<ReportMatrixState, String> {
    let value: Value = serde_json::from_slice(bytes).map_err(|_| "Invalid matrix".to_string())?;
    let mut revisions = value
        .get("revisions")
        .and_then(Value::as_array)
        .map(|items| items.iter().filter_map(report_revision).take(40).collect::<Vec<_>>())
        .unwrap_or_default();
    revisions.sort_by_key(|revision| revision.version);
    revisions.dedup_by_key(|revision| revision.version);
    Ok(ReportMatrixState { matrix: value.get("matrix").and_then(report_matrix), revisions })
}

fn report_revision(value: &Value) -> Option<ReportRevision> {
    let version = value.get("version").and_then(Value::as_u64).and_then(|version| u32::try_from(version).ok()).filter(|version| *version >= 1)?;
    let cell = value.get("cell")?;
    let status = match cell.get("status").and_then(Value::as_str) {
        Some("supported") => ReportCellStatus::Supported,
        Some("missing") => ReportCellStatus::Missing,
        Some("conflict") => ReportCellStatus::Conflict,
        _ => return None,
    };
    let value_text = cell.get("value").and_then(Value::as_str).unwrap_or("").trim().chars().take(4000).collect::<String>();
    let reason = value.get("reason").and_then(Value::as_str).unwrap_or("").trim().chars().take(2000).collect::<String>();
    Some(ReportRevision { version, reason, value: value_text, status })
}

pub(super) fn report_matrix(value: &Value) -> Option<ReportMatrix> {
    let mut columns = Vec::new();
    for item in value.get("columns").and_then(Value::as_array).into_iter().flatten().take(8) {
        let Some(id) = item.get("id").and_then(Value::as_str).map(str::trim).filter(|id| !id.is_empty() && id.chars().count() <= 40 && !id.chars().any(char::is_control)) else { continue };
        let Some(label) = item.get("label").and_then(Value::as_str).map(str::trim).filter(|label| !label.is_empty() && label.chars().count() <= 100 && !label.chars().any(char::is_control)) else { continue };
        if columns.iter().any(|column: &ReportColumn| column.id == id) {
            continue;
        }
        columns.push(ReportColumn { id: id.to_string(), label: label.to_string() });
    }
    if columns.is_empty() {
        return None;
    }
    let mut cells = Vec::new();
    for item in value.get("cells").and_then(Value::as_array).into_iter().flatten().take(40) {
        let Some(cell) = report_matrix_cell(item, &columns) else { continue };
        if cells.iter().any(|saved: &ReportMatrixCell| saved.paper_id == cell.paper_id && saved.column_id == cell.column_id) {
            continue;
        }
        cells.push(cell);
    }
    Some(ReportMatrix { columns, cells })
}

fn report_matrix_cell(value: &Value, columns: &[ReportColumn]) -> Option<ReportMatrixCell> {
    let paper_id = value.get("paperId").and_then(Value::as_str).filter(|id| is_identity(id))?;
    let column_id = value.get("columnId").and_then(Value::as_str).filter(|id| columns.iter().any(|column| column.id == *id))?;
    let status = match value.get("status").and_then(Value::as_str) {
        Some("supported") => ReportCellStatus::Supported,
        Some("missing") => ReportCellStatus::Missing,
        Some("conflict") => ReportCellStatus::Conflict,
        _ => return None,
    };
    let mut quotes = Vec::new();
    let mut passage_ids = Vec::new();
    for item in value.get("evidence").and_then(Value::as_array).into_iter().flatten().take(8) {
        let Some(quote) = item.get("quote").and_then(Value::as_str).map(str::trim).filter(|quote| !quote.is_empty()).map(|quote| quote.chars().take(4000).collect::<String>()) else { continue };
        passage_ids.push(item.get("passageId").and_then(Value::as_str).filter(|id| is_identity(id)).unwrap_or("").to_string());
        quotes.push(quote);
    }
    let value_text = value.get("value").and_then(Value::as_str).unwrap_or("").trim().chars().take(4000).collect::<String>();
    let (value_text, quotes, passage_ids) = if status == ReportCellStatus::Missing {
        (String::new(), Vec::new(), Vec::new())
    } else if value_text.is_empty() || quotes.is_empty() || (status == ReportCellStatus::Conflict && quotes.len() < 2) {
        return None;
    } else {
        (value_text, quotes, passage_ids)
    };
    Some(ReportMatrixCell { paper_id: paper_id.to_string(), column_id: column_id.to_string(), value: value_text, status, quotes, passage_ids })
}
