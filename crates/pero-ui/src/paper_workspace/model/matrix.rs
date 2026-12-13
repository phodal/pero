use super::*;

#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct MatrixCell {
    pub id: String,
    pub column: String,
    pub paper_id: String,
    pub page: u32,
    pub kind: String,
    pub quote: String,
    pub note: String,
    pub annotation_id: String,
}

pub(crate) fn matrix_add_request(annotation_id: &str, column: &str) -> Option<Vec<u8>> {
    let column = column.trim();
    if !is_identity(annotation_id) || column.is_empty() || column.chars().count() > 80 || column.chars().any(char::is_control) {
        return None;
    }
    serde_json::to_vec(&serde_json::json!({ "annotationId": annotation_id, "column": column })).ok()
}

pub(crate) fn parse_matrix(bytes: &[u8]) -> Result<Vec<MatrixCell>, String> {
    let value: Value = serde_json::from_slice(bytes).map_err(|_| "Invalid matrix".to_string())?;
    Ok(value.get("cells").and_then(Value::as_array).map(|items| items.iter().filter_map(matrix_cell).take(200).collect()).unwrap_or_default())
}

fn matrix_cell(value: &Value) -> Option<MatrixCell> {
    let id = value.get("id").and_then(Value::as_str).filter(|id| is_identity(id))?;
    let column = value.get("column").and_then(Value::as_str).map(str::trim).filter(|column| !column.is_empty() && column.chars().count() <= 80)?;
    let annotation = value.get("annotation")?;
    let paper_id = annotation.get("paperId").and_then(Value::as_str).filter(|id| is_identity(id))?;
    let page = annotation.get("page").and_then(Value::as_u64).and_then(|page| u32::try_from(page).ok()).filter(|page| *page >= 1)?;
    let kind = annotation.get("kind").and_then(Value::as_str).filter(|kind| *kind == "highlight" || *kind == "figure")?;
    let clip = |key| annotation.get(key).and_then(Value::as_str).map(str::trim).unwrap_or("").chars().take(400).collect::<String>();
    let annotation_id = annotation.get("id").and_then(Value::as_str).filter(|id| is_identity(id)).unwrap_or("").to_string();
    Some(MatrixCell { id: id.to_string(), column: column.to_string(), paper_id: paper_id.to_string(), page, kind: kind.to_string(), quote: clip("quote"), note: clip("note"), annotation_id })
}


#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reading_matrix_retains_all_200_backend_cells() {
        let paper = "ab".repeat(32);
        let cells: Vec<_> = (1..=200).map(|page| serde_json::json!({
            "id": format!("{page:064x}"), "column": "Evidence",
            "annotation": { "paperId": paper, "page": page, "kind": "highlight" },
        })).collect();
        let parsed = parse_matrix(&serde_json::to_vec(&serde_json::json!({ "cells": cells })).unwrap()).unwrap();
        assert_eq!(parsed.len(), 200);
        assert_eq!(parsed[80].page, 81);
        assert_eq!(parsed[199].page, 200);
    }
}
