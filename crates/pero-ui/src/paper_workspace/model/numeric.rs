use super::*;

pub(crate) fn numeric_path(id: &str) -> Option<String> {
    is_identity(id).then(|| format!("/api/numeric?annotationId={id}"))
}

pub(crate) fn numeric_extract_request(id: &str) -> Option<Vec<u8>> {
    if !is_identity(id) {
        return None;
    }
    serde_json::to_vec(&serde_json::json!({ "annotationId": id })).ok()
}

pub(crate) fn numeric_report_path(id: &str) -> Option<String> {
    is_identity(id).then(|| format!("/api/numeric/assessments/{id}/report"))
}

pub(crate) fn numeric_reference_report_path(id: &str) -> Option<String> {
    is_identity(id).then(|| format!("/api/numeric/references/{id}/report"))
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct NumericReport {
    pub title: String,
    pub sections: Vec<(String, String)>,
}

pub(crate) fn parse_numeric_report(bytes: &[u8]) -> Result<NumericReport, String> {
    let value: Value = serde_json::from_slice(bytes).map_err(|_| "Invalid report".to_string())?;
    let title = value.get("title").and_then(Value::as_str).map(str::trim).filter(|title| !title.is_empty()).map(|title| title.chars().take(200).collect()).ok_or_else(|| "Invalid report".to_string())?;
    let sections = value.get("sections").and_then(Value::as_array).map(|items| {
        items.iter().filter_map(|item| {
            let heading = item.get("heading").and_then(Value::as_str).map(str::trim).filter(|heading| !heading.is_empty()).map(|heading| heading.chars().take(200).collect::<String>())?;
            let content = item.get("content").and_then(Value::as_str).unwrap_or("").trim().chars().take(4000).collect::<String>();
            Some((heading, content))
        }).take(8).collect()
    }).unwrap_or_default();
    Ok(NumericReport { title, sections })
}

pub(crate) fn numeric_freeze_request(id: &str) -> Option<Vec<u8>> {
    if !is_identity(id) {
        return None;
    }
    serde_json::to_vec(&serde_json::json!({ "assessmentId": id })).ok()
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct NumericValue {
    pub id: String,
    pub metric: String,
    pub condition: String,
    pub series: String,
    pub statistic: String,
    pub detail: String,
    pub unit: String,
    pub raw_text: String,
    pub value: String,
    pub source: String,
    pub method: String,
    pub extraction_id: String,
    pub ticks: String,
    pub scale: String,
    pub multiplier: String,
    pub pixel: String,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct NumericReference {
    pub id: String,
    pub value: NumericValue,
}

#[derive(Clone, Debug, PartialEq)]
pub(crate) struct ExtractionAnchor {
    pub id: String,
    pub document_id: String,
    pub file_digest: String,
    pub page: u32,
    pub verification: String,
    pub rects: Vec<PdfRegion>,
}

#[derive(Clone, Debug, PartialEq)]
pub(crate) struct NumericExtraction {
    pub id: String,
    pub classification: String,
    pub status: String,
    pub region_text: String,
    pub page_text: String,
    pub ocr_status: String,
    pub ocr_text: String,
    pub source: Option<ExtractionAnchor>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct NumericAssessment {
    pub id: String,
    pub status: String,
    pub issues: Vec<String>,
    pub candidates: Vec<NumericValue>,
    pub cross_check: String,
    pub caption_axis: String,
    pub grade: String,
    pub extraction_id: String,
}

#[derive(Clone, Debug, PartialEq)]
pub(crate) struct NumericSnapshot {
    pub status: String,
    pub classification: String,
    pub region_text: String,
    pub page_text: String,
    pub ocr_text: String,
    pub issues: Vec<String>,
    pub assessment_id: String,
    pub candidates: Vec<NumericValue>,
    pub references: Vec<NumericReference>,
    pub extractions: Vec<NumericExtraction>,
    pub assessments: Vec<NumericAssessment>,
}

pub(crate) fn numeric_source_key(source: &str) -> Option<&'static str> {
    match source {
        "figure" => Some("paper.numeric.figure"),
        "caption" => Some("paper.numeric.caption"),
        "table" => Some("paper.numeric.table"),
        "text" => Some("paper.numeric.text_source"),
        _ => None,
    }
}

pub(crate) fn numeric_method_key(method: &str) -> Option<&'static str> {
    match method {
        "manual" => Some("paper.numeric.manual"),
        "native_text" => Some("paper.numeric.native_text"),
        "ocr" => Some("paper.numeric.ocr_method"),
        "visual" => Some("paper.numeric.visual"),
        "pixel_calibration" => Some("paper.numeric.pixel_method"),
        _ => None,
    }
}

pub(crate) fn numeric_status_key(status: &str) -> Option<&'static str> {
    match status {
        "numeric_ready" => Some("paper.numeric.ready"),
        "needs_review" => Some("paper.numeric.review"),
        "qualitative_only" => Some("paper.numeric.trend"),
        "unavailable" => Some("paper.numeric.unavailable"),
        "blocked" => Some("paper.numeric.blocked"),
        _ => None,
    }
}

pub(crate) fn numeric_check_key(status: &str) -> Option<&'static str> {
    match status {
        "not_checked" => Some("paper.numeric.check.none"),
        "no_conflict" => Some("paper.numeric.check.clear"),
        "conflict" => Some("paper.numeric.check.conflict"),
        _ => None,
    }
}

pub(crate) fn numeric_grade_key(level: &str) -> Option<&'static str> {
    match level {
        "low" => Some("paper.numeric.grade.low"),
        "medium" => Some("paper.numeric.grade.medium"),
        "unknown" => Some("paper.numeric.grade.unknown"),
        _ => None,
    }
}

pub(crate) fn numeric_classification_key(classification: &str) -> Option<&'static str> {
    match classification {
        "native" => Some("paper.numeric.native"),
        "mixed" => Some("paper.numeric.mixed"),
        "image_based" => Some("paper.numeric.image"),
        "uncertain" => Some("paper.numeric.uncertain"),
        _ => None,
    }
}

pub(crate) fn numeric_issue_key(issue: &str) -> Option<&'static str> {
    match issue {
        "semantic_identity_missing" => Some("paper.numeric.issue.identity_missing"),
        "semantic_identity_unconfirmed" => Some("paper.numeric.issue.identity_unconfirmed"),
        "unit_missing" => Some("paper.numeric.issue.unit_missing"),
        "unit_unconfirmed" => Some("paper.numeric.issue.unit_unconfirmed"),
        "transcription_unconfirmed" => Some("paper.numeric.issue.transcription"),
        "explicit_review_required" => Some("paper.numeric.issue.review"),
        "numeric_value_missing" => Some("paper.numeric.issue.value_missing"),
        "raw_value_mismatch" => Some("paper.numeric.issue.raw_mismatch"),
        "axis_calibration_missing" => Some("paper.numeric.issue.axis_missing"),
        "point_pixel_missing" => Some("paper.numeric.issue.pixel_missing"),
        "value_not_calibrated_point" => Some("paper.numeric.issue.not_calibrated"),
        "invalid_correction_target" => Some("paper.numeric.issue.correction"),
        "source_conflict" => Some("paper.numeric.issue.conflict"),
        "semantic_identity_mismatch" => Some("paper.numeric.issue.mismatch"),
        "insufficient_ticks" => Some("paper.numeric.issue.ticks"),
        "ambiguous_scale" => Some("paper.numeric.issue.scale"),
        "axis_unit_unconfirmed" => Some("paper.numeric.issue.axis_unit"),
        "axis_multiplier_unconfirmed" => Some("paper.numeric.issue.multiplier"),
        "axis_geometry_inconsistent" => Some("paper.numeric.issue.geometry"),
        "declared_scale_inconsistent" => Some("paper.numeric.issue.declared_scale"),
        "point_outside_axis" => Some("paper.numeric.issue.outside"),
        "tick_transcription_unconfirmed" => Some("paper.numeric.issue.tick_transcription"),
        "tick_transcription_mismatch" => Some("paper.numeric.issue.tick_mismatch"),
        "tick_geometry_degenerate" => Some("paper.numeric.issue.tick_geometry"),
        "tick_values_not_monotonic" => Some("paper.numeric.issue.monotonic"),
        "reproduction_output_not_reference" => Some("paper.numeric.issue.reproduction"),
        _ => None,
    }
}

pub(crate) fn parse_numeric_snapshot(bytes: &[u8]) -> Result<NumericSnapshot, String> {
    let value: Value = serde_json::from_slice(bytes).map_err(|_| "Invalid values".to_string())?;
    let assessments = numeric_assessments(value.get("assessments"));
    let latest = assessments.last();
    let status = latest.and_then(|item| numeric_status_key(&item.status).map(|_| item.status.clone())).unwrap_or_default();
    let issues = latest.map(|item| item.issues.clone()).unwrap_or_default();
    let candidates = latest.map(|item| item.candidates.clone()).unwrap_or_default();
    let assessment_id = latest.map(|item| item.id.clone()).unwrap_or_default();
    let references = value
        .get("references")
        .and_then(Value::as_array)
        .map(|items| items.iter().filter_map(numeric_reference).take(16).collect())
        .unwrap_or_default();
    let extractions = numeric_extractions(value.get("extractions"));
    let extraction = extractions.last();
    let classification = extraction.map(|item| item.classification.clone()).unwrap_or_default();
    let region_text = extraction.map(|item| item.region_text.clone()).unwrap_or_default();
    let page_text = extraction.map(|item| item.page_text.clone()).unwrap_or_default();
    let ocr_text = extraction.map(|item| item.ocr_text.clone()).unwrap_or_default();
    Ok(NumericSnapshot { status, classification, region_text, page_text, ocr_text, issues, assessment_id, candidates, references, extractions, assessments })
}

fn numeric_assessments(value: Option<&Value>) -> Vec<NumericAssessment> {
    let Some(items) = value.and_then(Value::as_array) else { return Vec::new() };
    items.iter().skip(items.len().saturating_sub(16)).map(|row| {
        let id = row.get("id").and_then(Value::as_str).filter(|id| is_identity(id)).unwrap_or("").to_string();
        let assessment = row.get("assessment");
        let status = assessment.and_then(|item| item.get("status")).and_then(Value::as_str).unwrap_or("").trim().chars().take(40).collect::<String>();
        let cross_check = check_status(assessment.and_then(|item| item.get("crossCheck")));
        let caption_axis = check_status(assessment.and_then(|item| item.get("captionAxisCrossCheck")));
        let grade = assessment.and_then(|item| item.get("confidence")).and_then(|item| item.get("level")).and_then(Value::as_str).unwrap_or("").trim().chars().take(16).collect::<String>();
        let extraction_id = row.get("extractionId").and_then(Value::as_str).filter(|id| is_identity(id)).unwrap_or("").to_string();
        let superseded = assessment
            .and_then(|item| item.get("supersededIds"))
            .and_then(Value::as_array)
            .map(|items| items.iter().filter_map(|item| item.as_str().map(str::to_string)).collect::<Vec<_>>())
            .unwrap_or_default();
        let candidates = row
            .get("evidence")
            .and_then(Value::as_array)
            .map(|items| items.iter().filter(|item| item.get("id").and_then(Value::as_str).is_none_or(|id| !superseded.iter().any(|saved| saved == id))).filter_map(numeric_value).take(16).collect())
            .unwrap_or_default();
        let mut issues = Vec::new();
        if let Some(listed) = assessment.and_then(|item| item.get("issues")).and_then(Value::as_array) {
            for issue in listed.iter().filter_map(Value::as_str) {
                if numeric_issue_key(issue).is_some() && !issues.iter().any(|saved: &String| saved == issue) && issues.len() < 12 {
                    issues.push(issue.to_string());
                }
            }
        }
        NumericAssessment { id, status, issues, candidates, cross_check, caption_axis, grade, extraction_id }
    }).collect()
}

pub(crate) fn kept_record_index(found: Option<usize>, previous: Option<usize>, len: usize, known_id: bool) -> Option<usize> {
    if known_id { found.filter(|index| *index < len) } else { previous.filter(|index| *index < len) }
}

pub(crate) fn numeric_result_indexes(items: &[NumericAssessment]) -> Vec<usize> {
    let mut chosen = Vec::new();
    for (index, item) in items.iter().enumerate() {
        let key = numeric_result_key(item, index);
        if let Some(slot) = chosen.iter_mut().find(|(saved, _)| saved == &key) {
            slot.1 = index;
        } else {
            chosen.push((key, index));
        }
    }
    chosen.into_iter().map(|(_, index)| index).collect()
}

fn numeric_result_key(item: &NumericAssessment, index: usize) -> String {
    let Some(value) = item.candidates.first() else { return numeric_result_fallback(item, index) };
    if value.metric.is_empty() || value.condition.is_empty() || value.series.is_empty() || value.statistic.is_empty() || value.unit.is_empty() {
        return numeric_result_fallback(item, index);
    }
    format!("{}|{}|{}|{}|{}", value.metric, value.condition, value.series, value.statistic, value.unit)
}

fn numeric_result_fallback(item: &NumericAssessment, index: usize) -> String {
    if item.id.is_empty() { format!("row:{index}") } else { format!("id:{}", item.id) }
}

fn check_status(value: Option<&Value>) -> String {
    let status = value.and_then(|item| item.get("status")).and_then(Value::as_str).unwrap_or("");
    numeric_check_key(status).map(|_| status.to_string()).unwrap_or_default()
}

fn numeric_extractions(value: Option<&Value>) -> Vec<NumericExtraction> {
    let Some(items) = value.and_then(Value::as_array) else { return Vec::new() };
    items.iter().take(16).filter_map(|item| {
        let result = item.get("result")?;
        let clip = |key: &str, limit: usize| result.get(key).and_then(Value::as_str).unwrap_or("").trim().chars().take(limit).collect::<String>();
        let classification = result.get("classification").and_then(Value::as_str).unwrap_or("");
        let classification = numeric_classification_key(classification).map(|_| classification.to_string()).unwrap_or_default();
        let ocr = result.get("ocr");
        let ocr_text = |limit: usize| ocr.and_then(|ocr| ocr.get("text")).and_then(Value::as_str).unwrap_or("").trim().chars().take(limit).collect::<String>();
        let ocr_status = ocr.and_then(|ocr| ocr.get("status")).and_then(Value::as_str).unwrap_or("").trim().chars().take(40).collect::<String>();
        let id = item.get("id").and_then(Value::as_str).filter(|id| is_identity(id)).unwrap_or("").to_string();
        Some(NumericExtraction { id, classification, status: clip("status", 40), region_text: clip("nativeRegionText", 4000), page_text: clip("nativePageText", 2000), ocr_status, ocr_text: ocr_text(4000), source: result.get("anchor").and_then(extraction_anchor) })
    }).collect()
}

fn extraction_anchor(value: &Value) -> Option<ExtractionAnchor> {
    let document_id = value.get("documentId").and_then(Value::as_str).filter(|id| is_identity(id))?.to_string();
    let file_digest = value.get("fileDigest").and_then(Value::as_str).filter(|id| is_identity(id))?.to_string();
    let page = value.get("page").and_then(Value::as_u64).and_then(|page| u32::try_from(page).ok()).filter(|page| *page >= 1)?;
    let id = value.get("id").and_then(Value::as_str).filter(|id| is_identity(id)).unwrap_or("").to_string();
    let verification = value.get("verification").and_then(Value::as_str).filter(|text| *text == "pdf-region" || *text == "page-only").unwrap_or("").to_string();
    Some(ExtractionAnchor { id, document_id, file_digest, page, verification, rects: page_regions(value.get("rects")) })
}

fn numeric_reference(item: &Value) -> Option<NumericReference> {
    let value = numeric_value(item.get("reference").unwrap_or(item))?;
    let id = item.get("id").and_then(Value::as_str).filter(|id| is_identity(id)).unwrap_or("").to_string();
    Some(NumericReference { id, value })
}

fn numeric_value(item: &Value) -> Option<NumericValue> {
    let identity = item.get("identity")?;
    let clip = |key: &str| identity.get(key).and_then(Value::as_str).unwrap_or("").trim().chars().take(200).collect::<String>();
    let metric = clip("metric");
    let condition = clip("condition");
    let series = clip("series");
    let statistic = clip("statistic");
    let detail = [condition.clone(), series.clone(), statistic.clone()].into_iter().filter(|part| !part.is_empty()).collect::<Vec<_>>().join(" · ");
    let unit = clip("unit");
    let raw_text = item.get("rawText").and_then(Value::as_str).unwrap_or("").trim().chars().take(400).collect::<String>();
    let value = item.get("value").and_then(number_text).unwrap_or_default();
    if metric.is_empty() && value.is_empty() && raw_text.is_empty() {
        return None;
    }
    let id = item.get("id").and_then(Value::as_str).filter(|id| is_identity(id)).unwrap_or("").to_string();
    let source = known_token(item.get("sourceKind"), &["figure", "caption", "table", "text"]);
    let method = known_token(item.get("method"), &["manual", "native_text", "ocr", "visual", "pixel_calibration"]);
    let extraction_id = item.get("extractionId").and_then(Value::as_str).filter(|id| is_identity(id)).unwrap_or("").to_string();
    let (ticks, scale, multiplier, pixel) = axis_fields(item.get("axis"));
    Some(NumericValue { id, metric, condition, series, statistic, detail, unit, raw_text, value, source, method, extraction_id, ticks, scale, multiplier, pixel })
}

fn known_token(value: Option<&Value>, allowed: &[&str]) -> String {
    value.and_then(Value::as_str).filter(|token| allowed.contains(token)).unwrap_or("").to_string()
}

fn axis_fields(axis: Option<&Value>) -> (String, String, String, String) {
    let Some(axis) = axis else { return (String::new(), String::new(), String::new(), String::new()) };
    let scale = known_token(axis.get("scale"), &["auto", "linear", "log"]);
    let multiplier = axis.get("multiplier").and_then(number_text).unwrap_or_default();
    let pixel = axis.get("pixel").and_then(number_text).unwrap_or_default();
    let mut ticks = String::new();
    if let Some(items) = axis.get("ticks").and_then(Value::as_array) {
        for tick in items.iter().take(100) {
            let pixel = tick.get("pixel").and_then(number_text).unwrap_or_default();
            let raw = tick.get("rawText").and_then(Value::as_str).unwrap_or("").trim();
            if pixel.is_empty() || raw.is_empty() || raw.chars().count() > 100 {
                continue;
            }
            if !ticks.is_empty() {
                ticks.push('\n');
            }
            ticks.push_str(&pixel);
            ticks.push(',');
            ticks.push_str(raw);
            if ticks.chars().count() > 4000 {
                break;
            }
        }
    }
    (ticks, scale, multiplier, pixel)
}

fn number_text(value: &Value) -> Option<String> {
    let number = value.as_number()?;
    if let Some(integer) = number.as_i64() {
        return Some(integer.to_string());
    }
    let float = number.as_f64().filter(|number| number.is_finite())?;
    Some(format!("{float}"))
}
