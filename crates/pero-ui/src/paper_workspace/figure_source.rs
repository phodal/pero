//! A chat figure link names one approved source image. The backend either
//! locates that image on a saved page or returns the TeX excerpt beside it.
use serde_json::Value;

use super::model::{is_identity, is_research_id, PdfRegion};

#[derive(Clone, Debug, PartialEq)]
pub(crate) struct FigureExcerpt {
    pub member_id: String,
    pub path: String,
    pub caption: String,
    pub start_line: u32,
    pub end_line: u32,
}

#[derive(Clone, Debug, PartialEq)]
pub(crate) struct FigurePage {
    pub paper_id: String,
    pub document_id: String,
    pub preview_id: String,
    pub page: u32,
    pub start: usize,
    pub end: usize,
    pub rects: Vec<PdfRegion>,
    pub tex: bool,
}

#[derive(Clone, Debug, PartialEq)]
pub(crate) struct FigurePlace {
    pub archive: String,
    pub member: String,
    pub path: String,
    pub bundle_id: String,
    pub resource_id: String,
    pub sources: Vec<FigureExcerpt>,
    pub preview: Option<FigurePage>,
    pub pdf: Option<FigurePage>,
}

pub(crate) fn figure_reference_path(archive: &str, member: &str, paper_id: Option<&str>) -> Option<String> {
    if !is_research_id(archive) || !is_research_id(member) {
        return None;
    }
    let mut path = format!("/api/research/figure-reference/{archive}/{member}");
    if let Some(paper_id) = paper_id.filter(|id| is_research_id(id)) {
        path.push_str("?paperId=");
        path.push_str(paper_id);
    }
    Some(path)
}

pub(crate) fn figure_excerpt_request(bundle_id: &str, resource_id: &str, member_id: &str, start_line: u32, end_line: u32) -> Option<Vec<u8>> {
    if !is_research_id(bundle_id) || !is_research_id(resource_id) || !is_research_id(member_id) || start_line == 0 || end_line < start_line {
        return None;
    }
    serde_json::to_vec(&serde_json::json!({
        "operation": "read",
        "bundleId": bundle_id,
        "resourceId": resource_id,
        "memberId": member_id,
        "startLine": start_line,
        "endLine": end_line,
    }))
    .ok()
}

pub(crate) fn parse_figure_place(bytes: &[u8]) -> Result<FigurePlace, &'static str> {
    let value: Value = serde_json::from_slice(bytes).map_err(|_| "paper.figure.invalid")?;
    let archive = value.get("archiveDigest").and_then(Value::as_str).filter(|id| is_research_id(id)).ok_or("paper.figure.invalid")?;
    let member = value.get("memberId").and_then(Value::as_str).filter(|id| is_research_id(id)).ok_or("paper.figure.invalid")?;
    let path = figure_path(value.get("memberPath")).ok_or("paper.figure.invalid")?;
    let bundle_id = value.get("bundleId").and_then(Value::as_str).filter(|id| is_research_id(id)).ok_or("paper.figure.invalid")?;
    let resource_id = value.get("resourceId").and_then(Value::as_str).filter(|id| is_research_id(id)).ok_or("paper.figure.invalid")?;
    let sources = value
        .get("figures")
        .and_then(Value::as_array)
        .map(|items| items.iter().filter_map(|item| figure_excerpt(item, member)).take(8).collect())
        .unwrap_or_default();
    Ok(FigurePlace {
        archive: archive.to_string(),
        member: member.to_string(),
        path,
        bundle_id: bundle_id.to_string(),
        resource_id: resource_id.to_string(),
        sources,
        preview: optional_page(value.get("preview"), true)?,
        pdf: optional_page(value.get("pdf"), false)?,
    })
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum FigureRetry {
    Reference,
    Source,
}

/// The open dialog retries the image and TeX read. No saved place means the reference lookup itself failed.
pub(crate) fn figure_retry(saved_place: bool) -> FigureRetry {
    if saved_place { FigureRetry::Source } else { FigureRetry::Reference }
}

pub(crate) fn figure_failure(message: &str) -> String {
    let Some(start) = message.find('{') else {
        return message.trim().chars().take(400).collect();
    };
    if let Ok(value) = serde_json::from_str::<Value>(&message[start..]) {
        if let Some(detail) = value.get("detail").and_then(Value::as_str).map(str::trim).filter(|detail| !detail.is_empty()) {
            return detail.chars().take(400).collect();
        }
    }
    message.trim().chars().take(400).collect()
}

fn optional_page(value: Option<&Value>, tex: bool) -> Result<Option<FigurePage>, &'static str> {
    match value {
        None | Some(Value::Null) => Ok(None),
        Some(value) => figure_page(value, tex).map(Some),
    }
}

fn figure_page(value: &Value, tex: bool) -> Result<FigurePage, &'static str> {
    let paper_id = value.get("paperId").and_then(Value::as_str).filter(|id| is_research_id(id)).ok_or("paper.figure.invalid")?;
    let preview_id = if tex {
        value.get("previewId").and_then(Value::as_str).filter(|id| is_research_id(id)).ok_or("paper.figure.invalid")?.to_string()
    } else {
        String::new()
    };
    let document_id = value.get("documentId").and_then(Value::as_str).filter(|id| is_identity(id)).unwrap_or("").to_string();
    let page = value.get("page").and_then(Value::as_u64).and_then(|page| u32::try_from(page).ok()).filter(|page| *page >= 1).ok_or("paper.figure.invalid")?;
    let start = value.get("start").and_then(Value::as_u64).and_then(|start| usize::try_from(start).ok()).unwrap_or(0);
    let end = value.get("end").and_then(Value::as_u64).and_then(|end| usize::try_from(end).ok()).unwrap_or(0);
    if end != 0 && end <= start {
        return Err("paper.figure.invalid");
    }
    let rects = value
        .get("rects")
        .and_then(Value::as_array)
        .map(|items| items.iter().filter_map(figure_rect).take(16).collect::<Vec<_>>())
        .unwrap_or_default();
    if rects.is_empty() {
        return Err("paper.figure.invalid");
    }
    Ok(FigurePage { paper_id: paper_id.to_string(), document_id, preview_id, page, start, end, rects, tex })
}

fn figure_excerpt(value: &Value, member: &str) -> Option<FigureExcerpt> {
    let ids = value.get("memberIds").and_then(Value::as_array);
    if ids.is_some_and(|ids| !ids.iter().any(|id| id.as_str() == Some(member))) {
        return None;
    }
    let member_id = value.get("texMemberId").and_then(Value::as_str).filter(|id| is_research_id(id))?;
    let path = figure_path(value.get("texPath"))?;
    let start_line = value.get("startLine").and_then(Value::as_u64).and_then(|line| u32::try_from(line).ok()).filter(|line| *line >= 1)?;
    let end_line = value.get("endLine").and_then(Value::as_u64).and_then(|line| u32::try_from(line).ok()).filter(|line| *line >= start_line)?;
    let caption = value.get("caption").and_then(Value::as_str).map(str::trim).unwrap_or("").chars().take(500).collect();
    Some(FigureExcerpt { member_id: member_id.to_string(), path, caption, start_line, end_line })
}

fn figure_rect(value: &Value) -> Option<PdfRegion> {
    let number = |key| value.get(key).and_then(Value::as_f64).filter(|number| number.is_finite() && (0.0..=1.0).contains(number));
    let x = number("x")?;
    let y = number("y")?;
    let width = number("width").filter(|width| *width > 0.0)?;
    let height = number("height").filter(|height| *height > 0.0)?;
    Some(PdfRegion { x, y, width, height })
}

fn figure_path(value: Option<&Value>) -> Option<String> {
    let path = value.and_then(Value::as_str).map(str::trim).filter(|path| !path.is_empty() && path.chars().count() <= 500 && !path.chars().any(|character| character.is_control()))?;
    Some(path.to_string())
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn figure_source_failure_retries_the_same_read() {
        assert_eq!(figure_retry(true), FigureRetry::Source);
        assert_eq!(figure_retry(false), FigureRetry::Reference);
    }

    #[test]
    fn figure_place_keeps_the_page_and_caption_without_the_page_essay() {
        let archive = "a".repeat(64);
        let member = "b".repeat(64);
        let bundle = "c".repeat(64);
        let resource = "d".repeat(64);
        let tex = "e".repeat(64);
        let preview = "f".repeat(64);
        let paper = "1".repeat(64);
        let other = "9".repeat(64);
        let essay = "DO_NOT_KEEP_PAGE_ESSAY";
        let place = parse_figure_place(
            json!({
                "archiveDigest": archive,
                "memberId": member,
                "memberPath": "figures/plot.png",
                "bundleId": bundle,
                "resourceId": resource,
                "figures": [{
                    "texMemberId": tex,
                    "texPath": "main.tex",
                    "startLine": 10,
                    "endLine": 18,
                    "caption": "Sepal length",
                    "memberIds": [member],
                }, {
                    "texMemberId": tex,
                    "texPath": "other.tex",
                    "startLine": 1,
                    "endLine": 2,
                    "caption": "Dropped",
                    "memberIds": ["0".repeat(64)],
                }],
                "preview": {
                    "previewId": preview,
                    "paperId": paper,
                    "page": 4,
                    "rects": [{"x": 0.1, "y": 0.2, "width": 0.3, "height": 0.4}],
                    "reading": {"content": essay, "limitation": essay},
                },
                "pdf": {
                    "paperId": other,
                    "documentId": "ab".repeat(32),
                    "page": 2,
                    "start": 3,
                    "end": 9,
                    "rects": [{"x": 0.2, "y": 0.3, "width": 0.1, "height": 0.1}],
                },
            })
            .to_string()
            .as_bytes(),
        )
        .unwrap();
        assert!(!format!("{place:?}").contains(essay));
        assert_eq!(place.path, "figures/plot.png");
        assert_eq!(place.sources.len(), 1);
        assert_eq!(place.sources[0].caption, "Sepal length");
        assert_eq!((place.sources[0].start_line, place.sources[0].end_line), (10, 18));
        let preview_page = place.preview.unwrap();
        assert!(preview_page.tex);
        assert_eq!(preview_page.preview_id, preview);
        assert_eq!(preview_page.page, 4);
        assert_eq!(preview_page.rects.len(), 1);
        let pdf = place.pdf.unwrap();
        assert!(!pdf.tex);
        assert_eq!(pdf.document_id, "ab".repeat(32));
        assert_eq!((pdf.start, pdf.end), (3, 9));
        let path = figure_reference_path(&archive, &member, Some(paper.as_str())).unwrap();
        assert_eq!(path, format!("/api/research/figure-reference/{archive}/{member}?paperId={paper}"));
        assert!(figure_reference_path(&archive, &member, Some("NOPE")).unwrap().ends_with(&member));
        let request: Value = serde_json::from_slice(&figure_excerpt_request(&bundle, &resource, &tex, 10, 18).unwrap()).unwrap();
        assert_eq!(request["endLine"], 18);
        assert_eq!(request["operation"], "read");
        assert!(parse_figure_place(br#"{"archiveDigest":"short"}"#).is_err());
        assert_eq!(figure_failure(r#"409 {"code":"research_invalid","detail":"Restore this exact source archive before opening its figure."}"#), "Restore this exact source archive before opening its figure.");
    }
}
