//! Structured HTML article. Blocks keep the kinds the arXiv HTML parser
//! recorded: headings, paragraphs, lists, equations, tables, and figures.
use super::model::block_identity;
use serde_json::Value;

const PAGE: usize = 48;

#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct HtmlRun {
    pub text: String,
    pub url: String,
    pub math: bool,
    pub source_formula: bool,
    pub target: String,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct HtmlCell {
    pub row: u16,
    pub column: u16,
    pub row_span: u16,
    pub column_span: u16,
    pub header: bool,
    pub text: String,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct HtmlImageRef {
    pub url: String,
    pub alt: String,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct HtmlLayoutBlock {
    pub id: String,
    pub kind: String,
    pub level: u8,
    pub runs: Vec<HtmlRun>,
    pub cells: Vec<HtmlCell>,
    pub images: Vec<HtmlImageRef>,
    pub limitations: Vec<String>,
    pub anchors: Vec<String>,
}

pub(crate) enum AnchorMatch {
    One(String),
    Many(Vec<String>),
    None,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct HtmlLayout {
    pub blocks: Vec<HtmlLayoutBlock>,
    pub truncated: bool,
    pub source_url: String,
    pub partial: bool,
}

pub(crate) fn parse_html_layout(bytes: &[u8], skip: usize) -> Result<HtmlLayout, String> {
    let value: Value = serde_json::from_slice(bytes).map_err(|_| "Invalid document".to_string())?;
    let items = value.get("blocks").and_then(Value::as_array).ok_or_else(|| "Invalid document".to_string())?;
    let mut blocks = Vec::new();
    let mut seen = 0usize;
    for block in items {
        let Some(layout) = layout_block(block) else { continue };
        if seen >= skip && blocks.len() < PAGE {
            blocks.push(layout);
        }
        seen += 1;
    }
    if blocks.is_empty() && skip == 0 {
        return Err("Invalid document".to_string());
    }
    Ok(HtmlLayout { truncated: seen > skip + blocks.len(), blocks, source_url: https_url(value.get("source").and_then(|source| source.get("url"))), partial: document_partial(value.get("warnings")) })
}

/// A page selection names one block only when every anchor belongs to that same block.
pub(crate) fn selection_block(blocks: &[HtmlLayoutBlock], anchors: &[String]) -> Option<String> {
    let mut chosen = None;
    if anchors.is_empty() {
        return None;
    }
    for anchor in anchors {
        let AnchorMatch::One(id) = resolve_anchor(blocks, anchor) else {
            return None;
        };
        if chosen.as_ref().is_some_and(|saved| saved != &id) {
            return None;
        }
        chosen = Some(id);
    }
    chosen
}

/// A citation names one block, several blocks, or none of the loaded article.
pub(crate) fn resolve_anchor(blocks: &[HtmlLayoutBlock], target: &str) -> AnchorMatch {
    if !anchor_token(target) {
        return AnchorMatch::None;
    }
    let mut matches = Vec::new();
    for block in blocks {
        if block.id.is_empty() || !block.anchors.iter().any(|anchor| anchor == target) {
            continue;
        }
        if !matches.contains(&block.id) {
            matches.push(block.id.clone());
        }
        if matches.len() == 8 {
            break;
        }
    }
    match matches.len() {
        0 => AnchorMatch::None,
        1 => AnchorMatch::One(matches.remove(0)),
        _ => AnchorMatch::Many(matches),
    }
}

pub(crate) fn block_text(block: &HtmlLayoutBlock) -> String {
    let mut text = String::new();
    for run in &block.runs {
        text.push_str(&run.text);
    }
    let mut previous = None;
    for cell in &block.cells {
        if let Some(row) = previous {
            text.push(if row == cell.row { ' ' } else { '\n' });
        }
        text.push_str(&cell.text);
        previous = Some(cell.row);
    }
    text.chars().take(4800).collect()
}

fn layout_block(block: &Value) -> Option<HtmlLayoutBlock> {
    let runs = runs_of(block.get("content"));
    let cells = table_cells(block.get("cells"));
    let images = image_refs(block.get("images"));
    let visible = runs.iter().any(|run| !run.text.trim().is_empty()) || cells.iter().any(|cell| !cell.text.trim().is_empty()) || !images.is_empty();
    if !visible {
        return None;
    }
    let kind = block.get("kind").and_then(Value::as_str).unwrap_or("");
    let kind = match kind {
        "title" | "heading" | "paragraph" | "equation" | "figure" | "table" | "reference" | "code" | "footnote" | "list-item" => kind,
        _ => "paragraph",
    };
    let level = if kind == "heading" || kind == "title" {
        block.get("level").and_then(Value::as_u64).and_then(|level| u8::try_from(level).ok()).filter(|level| (1..=6).contains(level)).unwrap_or(1)
    } else {
        0
    };
    let id = block.get("id").and_then(Value::as_str).filter(|id| block_identity(id)).unwrap_or("").to_string();
    Some(HtmlLayoutBlock { id, kind: kind.to_string(), level, runs, cells, images, limitations: limitations_of(block.get("limitations")), anchors: anchors_of(block.get("anchors")) })
}

fn document_partial(value: Option<&Value>) -> bool {
    value.and_then(Value::as_array).is_some_and(|items| items.iter().take(16).any(|item| item.as_str().is_some_and(|warning| warning != "image-bytes-not-acquired" && limitation_token(warning))))
}

fn limitations_of(value: Option<&Value>) -> Vec<String> {
    let Some(items) = value.and_then(Value::as_array) else { return Vec::new() };
    let mut limits = Vec::new();
    for item in items.iter().take(12) {
        let Some(token) = item.as_str().filter(|token| limitation_token(token)) else { continue };
        if !limits.iter().any(|saved| saved == token) && limits.len() < 6 {
            limits.push(token.to_string());
        }
    }
    limits
}

fn limitation_token(value: &str) -> bool {
    !value.is_empty() && value.len() <= 64 && value.bytes().all(|byte| byte.is_ascii_lowercase() || byte.is_ascii_digit() || byte == b'-')
}

fn runs_of(value: Option<&Value>) -> Vec<HtmlRun> {
    let Some(items) = value.and_then(Value::as_array) else { return Vec::new() };
    let mut runs = Vec::new();
    for item in items.iter().take(80) {
        if runs.len() >= 40 {
            break;
        }
        let kind = item.get("kind").and_then(Value::as_str).unwrap_or("text");
        let text = item.get("text").and_then(Value::as_str).unwrap_or("");
        let latex = item.get("latex").and_then(Value::as_str).unwrap_or("");
        if kind == "math" {
            let label = if latex.trim().is_empty() { text } else { latex };
            let label = label.trim();
            let mathml = item.get("mathml").and_then(Value::as_str).is_some_and(|value| !value.trim().is_empty());
            if label.is_empty() && mathml {
                continue;
            }
            runs.push(HtmlRun { text: bounded(label, 400), url: String::new(), math: true, source_formula: !mathml, target: String::new() });
            continue;
        }
        if text.is_empty() {
            continue;
        }
        let url = if kind == "link" { https_url(item.get("url")) } else { String::new() };
        let target = item.get("target").and_then(Value::as_str).filter(|target| anchor_token(target)).unwrap_or("").to_string();
        runs.push(HtmlRun { text: bounded(text, 800), url, math: false, source_formula: false, target });
    }
    runs
}

fn anchors_of(value: Option<&Value>) -> Vec<String> {
    let Some(items) = value.and_then(Value::as_array) else { return Vec::new() };
    let mut anchors = Vec::new();
    for item in items.iter().take(24) {
        let Some(anchor) = item.as_str().filter(|anchor| anchor_token(anchor)) else { continue };
        if !anchors.iter().any(|saved| saved == anchor) && anchors.len() < 16 {
            anchors.push(anchor.to_string());
        }
    }
    anchors
}

fn anchor_token(value: &str) -> bool {
    !value.is_empty() && value.len() <= 200 && !value.chars().any(|character| character.is_whitespace() || character.is_control())
}

fn table_cells(value: Option<&Value>) -> Vec<HtmlCell> {
    let Some(cells) = value.and_then(Value::as_array) else { return Vec::new() };
    let mut placed = Vec::new();
    let mut occupied = Vec::new();
    for cell in cells.iter().take(80) {
        if placed.len() == 40 {
            break;
        }
        let row = cell.get("row").and_then(Value::as_u64).and_then(|row| u16::try_from(row).ok()).unwrap_or(0);
        let column = cell.get("column").and_then(Value::as_u64).and_then(|column| u16::try_from(column).ok()).unwrap_or(0);
        if row > 40 || column > 12 {
            continue;
        }
        let Some(row_span) = cell_span(cell, "row_span") else { continue };
        let Some(column_span) = cell_span(cell, "column_span") else { continue };
        if row.saturating_add(row_span) > 41 || column.saturating_add(column_span) > 13 {
            continue;
        }
        if !slots_free(&occupied, row, column, row_span, column_span) {
            continue;
        }
        let text = bounded(runs_of(cell.get("content")).into_iter().map(|run| run.text).collect::<String>().trim(), 200);
        let header = cell.get("header").and_then(Value::as_bool).unwrap_or(false);
        if text.is_empty() && !header && row_span == 1 && column_span == 1 {
            continue;
        }
        for slot_row in row..row + row_span {
            for slot_column in column..column + column_span {
                occupied.push((slot_row, slot_column));
            }
        }
        placed.push(HtmlCell { row, column, row_span, column_span, header, text });
    }
    placed.sort_by_key(|cell| (cell.row, cell.column));
    placed
}

fn cell_span(cell: &Value, key: &str) -> Option<u16> {
    match cell.get(key) {
        None => Some(1),
        Some(value) => value.as_u64().and_then(|span| u16::try_from(span).ok()).filter(|span| (1..=8).contains(span)),
    }
}

fn slots_free(occupied: &[(u16, u16)], row: u16, column: u16, row_span: u16, column_span: u16) -> bool {
    (row..row + row_span).all(|slot_row| (column..column + column_span).all(|slot_column| !occupied.contains(&(slot_row, slot_column))))
}

fn image_refs(value: Option<&Value>) -> Vec<HtmlImageRef> {
    let Some(items) = value.and_then(Value::as_array) else { return Vec::new() };
    let mut images = Vec::new();
    for item in items.iter().take(8) {
        let url = https_url(item.get("url"));
        if !url.is_empty() && images.iter().all(|image: &HtmlImageRef| image.url != url) && images.len() < 4 {
            let alt = item.get("alt").and_then(Value::as_str).map(str::trim).filter(|text| !text.is_empty() && !text.chars().any(char::is_control)).map(|text| text.chars().take(200).collect()).unwrap_or_default();
            images.push(HtmlImageRef { url, alt });
        }
    }
    images
}

fn https_url(value: Option<&Value>) -> String {
    value.and_then(Value::as_str).filter(|url| url.starts_with("https://") && url.len() <= 2000 && !url.chars().any(char::is_whitespace)).unwrap_or("").to_string()
}

fn bounded(text: &str, limit: usize) -> String {
    text.chars().take(limit).collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn html_layout_keeps_links_math_and_table_rows() {
        let article = parse_html_layout(&json!({"source": {"url": "https://arxiv.org/html/1"}, "warnings": ["image-bytes-not-acquired", "source-conversion-error", "Not a token"], "blocks": [
            {"id": "t", "kind": "title", "level": 1, "content": [{"kind": "text", "text": "Attention"}]},
            {"id": "p", "kind": "paragraph", "content": [
                {"kind": "text", "text": "Exact "},
                {"kind": "link", "text": "paper", "url": "https://arxiv.org/abs/1"},
                {"kind": "link", "text": "drop", "url": "http://arxiv.org/abs/1"},
                {"kind": "text", "text": "Fig. 1", "target": "fig1"},
                {"kind": "math", "text": "x", "latex": "E=mc^2"},
                {"kind": "math", "text": "", "latex": ""},
                {"kind": "math", "text": "y", "latex": "y", "mathml": "<math><mi>y</mi></math>"}
            ]},
            {"id": "empty", "kind": "paragraph", "content": [{"kind": "text", "text": ""}]},
            {"id": "item", "kind": "list-item", "content": [{"kind": "text", "text": "First"}]},
            {"id": "table", "kind": "table", "cells": [
                {"row": 0, "column": 0, "column_span": 2, "header": true, "content": [{"text": "Score"}]},
                {"row": 0, "column": 1, "content": [{"text": "overlap"}]},
                {"row": 1, "column": 0, "content": [{"text": "12"}]},
                {"row": 1, "column": 1, "content": [{"text": "34"}]},
                {"row": 2, "column": 0, "row_span": 2, "content": [{"text": "56"}]},
                {"row": 2, "column": 0, "row_span": 0, "content": [{"text": "bad"}]}
            ]},
            {"id": "fig", "kind": "figure", "anchors": ["fig1", "fig1", "bad id"], "limitations": ["source-conversion-error", "source-conversion-error", "has space"], "content": [{"text": "Figure 1"}], "images": [{"url": "https://arxiv.org/html/1/fig.png", "alt": " Plot "}, {"url": "http://arxiv.org/html/1/fig.png", "alt": "dropped"}, {"url": "https://arxiv.org/html/1/blank.png", "alt": "bad\nname"}]}
        ]}).to_string().as_bytes(), 0).unwrap();
        assert_eq!(article.blocks.len(), 5);
        assert_eq!(article.blocks[0].kind, "title");
        assert_eq!(article.blocks[1].runs.iter().map(|run| (run.text.as_str(), run.url.as_str(), run.math, run.source_formula)).collect::<Vec<_>>(), vec![
            ("Exact ", "", false, false),
            ("paper", "https://arxiv.org/abs/1", false, false),
            ("drop", "", false, false),
            ("Fig. 1", "", false, false),
            ("E=mc^2", "", true, true),
            ("", "", true, true),
            ("y", "", true, false),
        ]);
        assert_eq!(article.blocks[1].runs[3].target, "fig1");
        assert_eq!(article.blocks[4].anchors, vec!["fig1".to_string()]);
        assert!(matches!(resolve_anchor(&article.blocks, "fig1"), AnchorMatch::One(ref id) if id == "fig"));
        assert!(matches!(resolve_anchor(&article.blocks, "missing"), AnchorMatch::None));
        let shared = parse_html_layout(&json!({"blocks": [
            {"id": "a", "kind": "paragraph", "anchors": ["dup"], "content": [{"text": "One"}]},
            {"id": "b", "kind": "paragraph", "anchors": ["dup"], "content": [{"text": "Two"}]}
        ]}).to_string().as_bytes(), 0).unwrap();
        assert!(matches!(resolve_anchor(&shared.blocks, "dup"), AnchorMatch::Many(ref ids) if ids == &["a".to_string(), "b".to_string()]));
        assert_eq!(selection_block(&article.blocks, &["fig1".to_string()]).as_deref(), Some("fig"));
        assert!(selection_block(&article.blocks, &["fig1".to_string(), "missing".to_string()]).is_none());
        assert!(selection_block(&shared.blocks, &["dup".to_string()]).is_none());
        assert!(selection_block(&article.blocks, &[]).is_none());
        assert_eq!(article.blocks[2].kind, "list-item");
        assert_eq!(article.blocks[3].cells.iter().map(|cell| (cell.row, cell.column, cell.row_span, cell.column_span, cell.header, cell.text.as_str())).collect::<Vec<_>>(), vec![
            (0, 0, 1, 2, true, "Score"),
            (1, 0, 1, 1, false, "12"),
            (1, 1, 1, 1, false, "34"),
            (2, 0, 2, 1, false, "56"),
        ]);
        assert_eq!(article.blocks[4].images.iter().map(|image| (image.url.as_str(), image.alt.as_str())).collect::<Vec<_>>(), vec![("https://arxiv.org/html/1/fig.png", "Plot"), ("https://arxiv.org/html/1/blank.png", "")]);
        assert_eq!(article.blocks[4].limitations, vec!["source-conversion-error".to_string()]);
        assert!(article.partial);
        assert_eq!(article.source_url, "https://arxiv.org/html/1");
        let images_only = parse_html_layout(&json!({"warnings": ["image-bytes-not-acquired"], "source": {"url": "http://arxiv.org/html/1"}, "blocks": [{"kind": "paragraph", "content": [{"text": "Body"}]}]}).to_string().as_bytes(), 0).unwrap();
        assert!(!images_only.partial);
        assert!(images_only.source_url.is_empty());
        assert!(!article.truncated);
        assert!(parse_html_layout(br#"{"blocks":[]}"#, 0).is_err());
        let many: Vec<_> = (0..49).map(|index| json!({"kind": "paragraph", "content": [{"text": format!("p{index}")}]})).collect();
        let many = serde_json::to_vec(&json!({"blocks": many})).unwrap();
        let first = parse_html_layout(&many, 0).unwrap();
        assert_eq!(first.blocks.len(), 48);
        assert!(first.truncated);
        let rest = parse_html_layout(&many, 48).unwrap();
        assert_eq!(rest.blocks.len(), 1);
        assert_eq!(rest.blocks[0].runs[0].text, "p48");
        assert!(!rest.truncated);
    }
}
