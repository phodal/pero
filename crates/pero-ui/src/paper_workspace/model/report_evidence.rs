use super::*;

pub(crate) fn evidence_request(intent_id: &str, paper_id: &str, quote: &str, passage_id: &str) -> Option<Vec<u8>> {
    if !is_identity(intent_id) || !is_identity(paper_id) || quote.trim().is_empty() || quote.chars().count() > 4000 || (!passage_id.is_empty() && !is_identity(passage_id)) {
        return None;
    }
    let mut body = serde_json::json!({ "intentId": intent_id, "paperId": paper_id, "quote": quote });
    if !passage_id.is_empty() {
        body["passageId"] = serde_json::Value::from(passage_id);
    }
    serde_json::to_vec(&body).ok()
}

#[derive(Clone, Debug, PartialEq)]
pub(crate) struct EvidenceChoices {
    pub places: Vec<QuoteFocus>,
    pub total: usize,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct EvidenceContext {
    pub heading: String,
    pub before: String,
    pub quote: String,
    pub after: String,
    pub page_only: bool,
}

#[derive(Clone, Debug, PartialEq)]
pub(crate) struct EvidenceLocated {
    pub place: EvidencePlace,
    pub context: EvidenceContext,
}

#[derive(Clone, Debug, PartialEq)]
pub(crate) enum EvidencePlace {
    One(QuoteFocus),
    Choices(EvidenceChoices),
}

pub(crate) fn parse_evidence_place(bytes: &[u8]) -> Option<EvidenceLocated> {
    let value: Value = serde_json::from_slice(bytes).ok()?;
    let clip = |key: &str, limit: usize| value.get(key).and_then(Value::as_str).unwrap_or("").chars().take(limit).collect::<String>();
    let context = EvidenceContext {
        heading: clip("heading", 200),
        before: clip("before", 500),
        quote: clip("quote", 4000),
        after: clip("after", 500),
        page_only: value.get("pdf").and_then(|pdf| pdf.get("verification")).and_then(Value::as_str) == Some("page-text-match"),
    };
    let pdf = value.get("pdf")?;
    if let Some(candidates) = pdf.get("candidates").and_then(Value::as_array).filter(|items| !items.is_empty()) {
        let choices = candidates.iter().filter_map(evidence_focus).take(64).collect::<Vec<_>>();
        if !choices.is_empty() {
            let counted = pdf.get("candidateCount").and_then(Value::as_u64).and_then(|total| usize::try_from(total).ok()).unwrap_or(choices.len());
            return Some(EvidenceLocated { place: EvidencePlace::Choices(EvidenceChoices { total: counted.max(choices.len()), places: choices }), context });
        }
    }
    let pages = pdf.get("pages").and_then(Value::as_array)?;
    let focuses = pages.iter().filter_map(|page| page.as_u64().and_then(|page| u32::try_from(page).ok()).filter(|page| *page >= 1).map(|page| QuoteFocus { page, start: 0, end: 0, rects: Vec::new() })).take(64).collect::<Vec<_>>();
    if focuses.len() > 1 {
        let total = focuses.len();
        return Some(EvidenceLocated { place: EvidencePlace::Choices(EvidenceChoices { places: focuses, total }), context });
    }
    let mut focus = focuses.first()?.clone();
    if let Some(anchor) = pdf.get("anchor") {
        if let Some(located) = evidence_focus(anchor) {
            focus = located;
        }
    }
    if focus.rects.is_empty() {
        focus.rects = evidence_rects(pdf);
    }
    Some(EvidenceLocated { place: EvidencePlace::One(focus), context })
}

/// A passage locator is exact only when the frozen source, quotation and
/// original PDF identities all match. A page-text-match is not a substitute.
pub(crate) fn frozen_evidence(bytes: &[u8], paper_id: &str, quote: &str) -> Option<(PinnedPage, EvidenceLocated)> {
    let value: Value = serde_json::from_slice(bytes).ok()?;
    if value.get("paperId").and_then(Value::as_str) != Some(paper_id) || value.get("quote").and_then(Value::as_str) != Some(quote) {
        return None;
    }
    let pdf = value.get("pdf")?;
    let document_id = pdf.get("documentId").and_then(Value::as_str).filter(|id| is_research_id(id))?;
    let digest = pdf.get("fileDigest").and_then(Value::as_str).filter(|id| is_research_id(id))?;
    let located = parse_evidence_place(bytes)?;
    let page = match (&located.place, pdf.get("verification").and_then(Value::as_str)) {
        (EvidencePlace::One(focus), Some("pdf-text-match")) if evidence_match(focus) => focus.page,
        (EvidencePlace::Choices(choices), Some("ambiguous")) if choices.places.iter().all(evidence_match) => choices.places.first()?.page,
        _ => return None,
    };
    Some((PinnedPage { paper_id: paper_id.to_string(), document_id: document_id.to_string(), digest: digest.to_string(), page }, located))
}

pub(crate) fn evidence_match(focus: &QuoteFocus) -> bool {
    focus.end > focus.start || !focus.rects.is_empty()
}

/// One `/api/evidence` exchange: a located quote, a real miss, or a request the panel could not read.
#[derive(Clone, Debug, PartialEq)]
pub(crate) enum EvidenceRead {
    Located(EvidenceLocated),
    Missing,
    Failed,
}

/// `Ok` is a 2xx body. `Err` is the proxy text (`{status} {body}` or a transport message).
/// A readable body with no page or region is a miss. Transport errors, other statuses, and
/// unreadable bodies are failures. The paper service reports a genuine miss as HTTP 400.
pub(crate) fn read_evidence(result: Result<&[u8], &str>) -> EvidenceRead {
    match result {
        Ok(bytes) => match parse_evidence_place(bytes) {
            Some(located) => EvidenceRead::Located(located),
            None if serde_json::from_slice::<Value>(bytes).is_ok() => EvidenceRead::Missing,
            None => EvidenceRead::Failed,
        },
        Err(error) if evidence_quote_missing(error) => EvidenceRead::Missing,
        Err(_) => EvidenceRead::Failed,
    }
}

fn evidence_quote_missing(error: &str) -> bool {
    error.starts_with("400 ") && (error.contains("absent from the frozen source") || error.contains("does not exactly match"))
}

fn evidence_focus(value: &Value) -> Option<QuoteFocus> {
    let page = value.get("page").and_then(Value::as_u64).and_then(|page| u32::try_from(page).ok()).filter(|page| *page >= 1)?;
    let start = value.get("start").and_then(Value::as_u64).and_then(|start| usize::try_from(start).ok()).unwrap_or(0);
    let end = value.get("end").and_then(Value::as_u64).and_then(|end| usize::try_from(end).ok()).unwrap_or(0);
    Some(QuoteFocus { page, start, end: if end > start { end } else { 0 }, rects: evidence_rects(value) })
}

fn evidence_rects(value: &Value) -> Vec<PdfRegion> {
    value.get("rects").and_then(Value::as_array).map(|items| items.iter().filter_map(pdf_region).take(100).collect()).unwrap_or_default()
}
