//! A numeric candidate is assessed as entered. Quote count and extraction do not invent its axis.
use serde_json::{json, Value};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum NumericSource {
    Figure,
    Caption,
    Table,
    Text,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum NumericMethod {
    Manual,
    NativeText,
    Ocr,
    Visual,
    Pixel,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum AxisScale {
    Auto,
    Linear,
    Log,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct NumericCorrection {
    pub evidence_id: String,
    pub assessment_id: String,
    pub extraction_id: String,
}

pub(crate) struct NumericCandidate<'a> {
    pub metric: &'a str,
    pub condition: &'a str,
    pub series: &'a str,
    pub statistic: &'a str,
    pub unit: &'a str,
    pub raw: &'a str,
    pub value: &'a str,
    pub source: NumericSource,
    pub method: NumericMethod,
    pub reviewer: &'a str,
    pub reason: &'a str,
    pub ticks: &'a str,
    pub scale: AxisScale,
    pub multiplier: &'a str,
    pub pixel: &'a str,
    pub axis_reviewed: bool,
    pub comparison: &'a str,
    pub comparison_text: &'a str,
    pub previous_id: &'a str,
    pub previous_assessment: &'a str,
    pub extraction_id: &'a str,
}

pub(crate) fn numeric_assess_request(annotation_id: &str, candidate: &NumericCandidate<'_>) -> Result<Vec<u8>, &'static str> {
    if !is_identity(annotation_id) {
        return Err("paper.numeric.invalid");
    }
    for field in [candidate.metric, candidate.condition, candidate.series, candidate.statistic, candidate.unit] {
        if field.chars().count() > 1000 {
            return Err("paper.numeric.invalid");
        }
    }
    if candidate.raw.chars().count() > 4000 || candidate.reviewer.chars().count() > 500 || candidate.reason.chars().count() > 4000 {
        return Err("paper.numeric.invalid");
    }
    let reviewer = candidate.reviewer.trim();
    let reason = candidate.reason.trim();
    let correcting = is_identity(candidate.previous_id);
    if (candidate.method == NumericMethod::Manual || correcting) && (reviewer.is_empty() || reason.is_empty()) {
        return Err("paper.numeric.review_pair");
    }
    if reviewer.is_empty() != reason.is_empty() {
        return Err("paper.numeric.review_pair");
    }
    let value = finite_number(candidate.value)?;
    let mut evidence = json!({
        "identity": {
            "metric": candidate.metric.trim(),
            "condition": candidate.condition.trim(),
            "series": candidate.series.trim(),
            "statistic": candidate.statistic.trim(),
            "unit": candidate.unit.trim(),
        },
        "sourceKind": source_name(candidate.source),
        "method": method_name(candidate.method),
        "role": "paper_reported",
        "rawText": candidate.raw.trim(),
        "value": value,
        "engine": if candidate.method == NumericMethod::Ocr { "unspecified" } else { "user_entered" },
        "engineVersion": "unspecified",
        "recognitionScore": Value::Null,
        "semanticConfirmed": false,
        "unitConfirmed": false,
        "transcriptionConfirmed": false,
        "seriesReliable": false,
        "directionReliable": false,
    });
    if !reviewer.is_empty() {
        evidence["reviewer"] = json!(reviewer);
        evidence["reason"] = json!(reason);
    }
    if correcting {
        evidence["previousId"] = json!(candidate.previous_id);
    }
    if let Some(axis) = axis_body(candidate)? {
        evidence["axis"] = axis;
    }
    let mut rows = vec![evidence];
    if let Some(compared) = comparison_evidence(candidate, &rows[0])? {
        rows.push(compared);
    }
    let mut body = json!({ "annotationId": annotation_id, "evidence": rows });
    if is_identity(candidate.previous_assessment) {
        body["previousAssessmentId"] = json!(candidate.previous_assessment);
    }
    if is_identity(candidate.extraction_id) {
        body["extractionId"] = json!(candidate.extraction_id);
    }
    serde_json::to_vec(&body).map_err(|_| "paper.numeric.invalid")
}

pub(crate) fn numeric_review_request(overview: &[u8], annotation_id: &str, assessment_id: &str, reviewer: &str, reason: &str, trend: bool, axis_reviewed: bool) -> Result<Vec<u8>, &'static str> {
    if !is_identity(annotation_id) || !is_identity(assessment_id) {
        return Err("paper.numeric.invalid");
    }
    let reviewer = reviewer.trim();
    let reason = reason.trim();
    if reviewer.is_empty() || reason.is_empty() || reviewer.chars().count() > 500 || reason.chars().count() > 4000 {
        return Err("paper.numeric.review_pair");
    }
    let overview: Value = serde_json::from_slice(overview).map_err(|_| "paper.numeric.invalid")?;
    let latest = overview.get("assessments").and_then(Value::as_array).and_then(|items| items.last()).ok_or("paper.numeric.invalid")?;
    if latest.get("id").and_then(Value::as_str) != Some(assessment_id) || latest.get("annotationId").and_then(Value::as_str) != Some(annotation_id) {
        return Err("paper.numeric.invalid");
    }
    let superseded = latest.get("assessment").and_then(|item| item.get("supersededIds")).and_then(Value::as_array);
    let mut evidence = Vec::new();
    for item in latest.get("evidence").and_then(Value::as_array).ok_or("paper.numeric.invalid")? {
        let id = item.get("id").and_then(Value::as_str).unwrap_or("");
        let dropped = superseded.is_some_and(|saved| saved.iter().any(|saved| saved.as_str() == Some(id)));
        if dropped {
            continue;
        }
        evidence.push(review_evidence(item, reviewer, reason, trend, axis_reviewed)?);
        if evidence.len() > 32 {
            return Err("paper.numeric.invalid");
        }
    }
    if evidence.is_empty() {
        return Err("paper.numeric.invalid");
    }
    let mut body = json!({ "annotationId": annotation_id, "previousAssessmentId": assessment_id, "evidence": evidence });
    if let Some(extraction_id) = latest.get("extractionId").and_then(Value::as_str).filter(|id| is_identity(id)) {
        body["extractionId"] = json!(extraction_id);
    }
    serde_json::to_vec(&body).map_err(|_| "paper.numeric.invalid")
}

fn comparison_evidence(candidate: &NumericCandidate<'_>, primary: &Value) -> Result<Option<Value>, &'static str> {
    let text = candidate.comparison.trim();
    if text.is_empty() {
        return Ok(None);
    }
    if candidate.comparison_text.chars().count() > 4000 {
        return Err("paper.numeric.invalid");
    }
    let Some(value) = finite_number(text)? else {
        return Err("paper.numeric.invalid");
    };
    let mut compared = primary.clone();
    compared["sourceKind"] = json!("caption");
    compared["method"] = json!("visual");
    compared["rawText"] = json!(candidate.comparison_text.trim());
    compared["value"] = json!(value);
    compared["engine"] = json!("user_entered");
    compared["engineVersion"] = json!("unspecified");
    if let Some(object) = compared.as_object_mut() {
        object.remove("axis");
        object.remove("previousId");
    }
    Ok(Some(compared))
}

fn review_evidence(item: &Value, reviewer: &str, reason: &str, trend: bool, axis_reviewed: bool) -> Result<Value, &'static str> {
    let id = item.get("id").and_then(Value::as_str).filter(|id| is_identity(id)).ok_or("paper.numeric.invalid")?;
    let mut evidence = item.clone();
    let object = evidence.as_object_mut().ok_or("paper.numeric.invalid")?;
    object.remove("id");
    object.remove("checks");
    object.remove("confidence");
    object.remove("reviewProvenance");
    object.remove("recognitionScoreMeaning");
    let unit = item.get("identity").and_then(|identity| identity.get("unit")).and_then(Value::as_str).unwrap_or("").trim();
    object.insert("previousId".into(), json!(id));
    object.insert("reviewer".into(), json!(reviewer));
    object.insert("reason".into(), json!(reason));
    object.insert("semanticConfirmed".into(), Value::Bool(true));
    object.insert("unitConfirmed".into(), Value::Bool(!unit.is_empty()));
    object.insert("transcriptionConfirmed".into(), Value::Bool(true));
    object.insert("seriesReliable".into(), Value::Bool(trend));
    object.insert("directionReliable".into(), Value::Bool(trend));
    if let Some(axis) = item.get("axis").filter(|axis| axis.is_object()) {
        let scale = axis.get("scale").and_then(Value::as_str).unwrap_or("auto");
        if !matches!(scale, "auto" | "linear" | "log") {
            return Err("paper.numeric.invalid");
        }
        let mut axis = axis.clone();
        if let Some(axis) = axis.as_object_mut() {
            axis.insert("scaleConfirmed".into(), Value::Bool(axis_reviewed && scale != "auto"));
            axis.insert("transcriptionConfirmed".into(), Value::Bool(axis_reviewed));
            axis.insert("unitConfirmed".into(), Value::Bool(axis_reviewed));
            axis.insert("multiplierConfirmed".into(), Value::Bool(axis_reviewed));
        }
        object.insert("axis".into(), axis);
    }
    Ok(evidence)
}

fn axis_body(candidate: &NumericCandidate<'_>) -> Result<Option<Value>, &'static str> {
    let relevant = candidate.source == NumericSource::Figure || candidate.method == NumericMethod::Pixel;
    if !relevant {
        return Ok(None);
    }
    let ticks = tick_rows(candidate.ticks)?;
    let multiplier = match finite_number(candidate.multiplier)? {
        Some(value) if value > 0.0 => value,
        None => 1.0,
        Some(_) => return Err("paper.numeric.invalid"),
    };
    let pixel = finite_number(candidate.pixel)?;
    let changed = !ticks.is_empty() || pixel.is_some() || candidate.scale != AxisScale::Auto || multiplier != 1.0 || candidate.axis_reviewed;
    if !changed {
        return Ok(None);
    }
    let confirmed = candidate.axis_reviewed;
    Ok(Some(json!({
        "ticks": ticks,
        "scale": scale_name(candidate.scale),
        "scaleConfirmed": confirmed && candidate.scale != AxisScale::Auto,
        "transcriptionConfirmed": confirmed,
        "unitConfirmed": confirmed,
        "multiplierConfirmed": confirmed,
        "multiplier": multiplier,
        "pixel": pixel,
    })))
}

fn tick_rows(text: &str) -> Result<Vec<Value>, &'static str> {
    let mut rows = Vec::new();
    for line in text.lines() {
        let line = line.trim();
        if line.is_empty() {
            continue;
        }
        let Some((pixel, raw)) = line.split_once(',') else {
            return Err("paper.numeric.invalid");
        };
        let Some(pixel) = finite_number(pixel)? else {
            return Err("paper.numeric.invalid");
        };
        let raw = raw.trim();
        let Some(value) = finite_number(raw)? else {
            return Err("paper.numeric.invalid");
        };
        if raw.chars().count() > 100 {
            return Err("paper.numeric.invalid");
        }
        rows.push(json!({ "pixel": pixel, "rawText": raw, "value": value }));
        if rows.len() > 100 {
            return Err("paper.numeric.invalid");
        }
    }
    Ok(rows)
}

fn finite_number(text: &str) -> Result<Option<f64>, &'static str> {
    let text = text.trim();
    if text.is_empty() {
        return Ok(None);
    }
    let Ok(value) = text.parse::<f64>() else {
        return Err("paper.numeric.invalid");
    };
    if value.is_finite() { Ok(Some(value)) } else { Err("paper.numeric.invalid") }
}

fn source_name(source: NumericSource) -> &'static str {
    match source {
        NumericSource::Figure => "figure",
        NumericSource::Caption => "caption",
        NumericSource::Table => "table",
        NumericSource::Text => "text",
    }
}

fn method_name(method: NumericMethod) -> &'static str {
    match method {
        NumericMethod::Manual => "manual",
        NumericMethod::NativeText => "native_text",
        NumericMethod::Ocr => "ocr",
        NumericMethod::Visual => "visual",
        NumericMethod::Pixel => "pixel_calibration",
    }
}

fn scale_name(scale: AxisScale) -> &'static str {
    match scale {
        AxisScale::Auto => "auto",
        AxisScale::Linear => "linear",
        AxisScale::Log => "log",
    }
}

fn is_identity(value: &str) -> bool {
    value.len() == 64 && value.bytes().all(|byte| byte.is_ascii_hexdigit())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn id() -> String {
        "ab".repeat(32)
    }

    fn manual<'a>(value: &'a str, ticks: &'a str) -> NumericCandidate<'a> {
        NumericCandidate {
            metric: "AUC",
            condition: "test",
            series: "A",
            statistic: "mean",
            unit: "1",
            raw: "0.91",
            value,
            source: NumericSource::Figure,
            method: NumericMethod::Manual,
            reviewer: "Ada",
            reason: "Read from the caption",
            ticks,
            scale: AxisScale::Auto,
            multiplier: "",
            pixel: "",
            axis_reviewed: false,
            comparison: "",
            comparison_text: "",
            previous_id: "",
            previous_assessment: "",
            extraction_id: "",
        }
    }

    #[test]
    fn numeric_assess_keeps_a_manual_value_and_optional_axis() {
        let paper = id();
        let plain = numeric_assess_request(&paper, &manual("0.91", "")).unwrap();
        let plain: serde_json::Value = serde_json::from_slice(&plain).unwrap();
        assert_eq!(plain["evidence"][0]["method"], "manual");
        assert_eq!(plain["evidence"][0]["value"].as_f64(), "0.91".parse().ok());
        assert_eq!(plain["evidence"][0]["reviewer"], "Ada");
        assert!(plain["evidence"][0].get("axis").is_none());
        let empty = numeric_assess_request(&paper, &manual("", "")).unwrap();
        let empty: serde_json::Value = serde_json::from_slice(&empty).unwrap();
        assert!(empty["evidence"][0]["value"].is_null());

        let mut calibrated = manual("12", "0,0\n100,10");
        calibrated.scale = AxisScale::Linear;
        calibrated.pixel = "50";
        calibrated.axis_reviewed = true;
        let body = numeric_assess_request(&paper, &calibrated).unwrap();
        let body: serde_json::Value = serde_json::from_slice(&body).unwrap();
        assert_eq!(body["evidence"][0]["axis"]["ticks"].as_array().unwrap().len(), 2);
        assert_eq!(body["evidence"][0]["axis"]["ticks"][1]["value"], 10.0);
        assert_eq!(body["evidence"][0]["axis"]["pixel"], 50.0);
        assert_eq!(body["evidence"][0]["axis"]["scaleConfirmed"], true);
        assert_eq!(body["evidence"][0]["axis"]["multiplier"], 1.0);

        let mut caption = manual("0.91", "0,0\n100,10");
        caption.source = NumericSource::Caption;
        let caption_body = numeric_assess_request(&paper, &caption).unwrap();
        let caption_body: serde_json::Value = serde_json::from_slice(&caption_body).unwrap();
        assert!(caption_body["evidence"][0].get("axis").is_none());

        let mut pixel_method = manual("1", "0,1");
        pixel_method.source = NumericSource::Table;
        pixel_method.method = NumericMethod::Pixel;
        let pixel_method = numeric_assess_request(&paper, &pixel_method).unwrap();
        let pixel_method: serde_json::Value = serde_json::from_slice(&pixel_method).unwrap();
        assert_eq!(pixel_method["evidence"][0]["method"], "pixel_calibration");
        assert_eq!(pixel_method["evidence"][0]["axis"]["ticks"][0]["value"].as_f64(), Some(1.0));

        let mut visual = manual("1", "");
        visual.source = NumericSource::Text;
        visual.method = NumericMethod::Visual;
        visual.reviewer = "";
        visual.reason = "";
        let visual = numeric_assess_request(&paper, &visual).unwrap();
        let visual: serde_json::Value = serde_json::from_slice(&visual).unwrap();
        assert_eq!(visual["evidence"][0]["sourceKind"], "text");
        assert_eq!(visual["evidence"][0]["method"], "visual");
        assert!(visual["evidence"][0].get("reviewer").is_none());

        let mut logged = manual("1", "1,1\n10,100");
        logged.method = NumericMethod::NativeText;
        logged.scale = AxisScale::Log;
        let logged = numeric_assess_request(&paper, &logged).unwrap();
        let logged: serde_json::Value = serde_json::from_slice(&logged).unwrap();
        assert_eq!(logged["evidence"][0]["method"], "native_text");
        assert_eq!(logged["evidence"][0]["axis"]["scale"], "log");

        let mut ocr = manual("1", "");
        ocr.method = NumericMethod::Ocr;
        ocr.source = NumericSource::Caption;
        let ocr = numeric_assess_request(&paper, &ocr).unwrap();
        let ocr: serde_json::Value = serde_json::from_slice(&ocr).unwrap();
        assert_eq!(ocr["evidence"][0]["engine"], "unspecified");

        let mut compared = manual("0.91", "");
        compared.comparison = "2.5";
        compared.comparison_text = "caption 2.5";
        let compared = numeric_assess_request(&paper, &compared).unwrap();
        let compared: serde_json::Value = serde_json::from_slice(&compared).unwrap();
        assert_eq!(compared["evidence"].as_array().unwrap().len(), 2);
        assert_eq!(compared["evidence"][1]["sourceKind"], "caption");
        assert_eq!(compared["evidence"][1]["method"], "visual");
        assert_eq!(compared["evidence"][1]["rawText"], "caption 2.5");
        assert!(compared["evidence"][1].get("axis").is_none());
        let mut broken_comparison = manual("0.91", "");
        broken_comparison.comparison = "inf";
        assert_eq!(numeric_assess_request(&paper, &broken_comparison), Err("paper.numeric.invalid"));

        let mut missing = manual("0.91", "");
        missing.reviewer = "";
        assert_eq!(numeric_assess_request(&paper, &missing), Err("paper.numeric.review_pair"));
        let mut broken = manual("inf", "");
        assert_eq!(numeric_assess_request(&paper, &broken), Err("paper.numeric.invalid"));
        broken.value = "0.91";
        broken.ticks = "0";
        broken.source = NumericSource::Figure;
        assert_eq!(numeric_assess_request(&paper, &broken), Err("paper.numeric.invalid"));
        assert!(numeric_assess_request("short", &manual("", "")).is_err());
        let kept = "cd".repeat(32);
        let mut corrected = manual("0.91", "");
        corrected.method = NumericMethod::Visual;
        corrected.previous_id = &kept;
        corrected.previous_assessment = &paper;
        corrected.extraction_id = &paper;
        corrected.comparison = "2.5";
        corrected.comparison_text = "caption 2.5";
        let corrected_body = numeric_assess_request(&paper, &corrected).unwrap();
        let corrected_body: serde_json::Value = serde_json::from_slice(&corrected_body).unwrap();
        assert_eq!(corrected_body["previousAssessmentId"], paper);
        assert_eq!(corrected_body["extractionId"], paper);
        assert_eq!(corrected_body["evidence"][0]["previousId"], kept);
        assert!(corrected_body["evidence"][1].get("previousId").is_none());
        corrected.reviewer = "";
        corrected.reason = "";
        assert_eq!(numeric_assess_request(&paper, &corrected), Err("paper.numeric.review_pair"));
    }

    #[test]
    fn numeric_review_confirms_the_latest_candidate() {
        let annotation = "ab".repeat(32);
        let assessment = "cd".repeat(32);
        let kept = "ef".repeat(32);
        let dropped = "12".repeat(32);
        let extraction = "34".repeat(32);
        let overview = serde_json::json!({
            "assessments": [{
                "id": assessment,
                "annotationId": annotation,
                "extractionId": extraction,
                "assessment": { "supersededIds": [dropped] },
                "evidence": [{
                    "id": kept,
                    "identity": { "metric": "AUC", "condition": "test", "series": "A", "statistic": "mean", "unit": "1" },
                    "sourceKind": "figure",
                    "method": "manual",
                    "role": "paper_reported",
                    "rawText": "0.91",
                    "value": 0.91,
                    "checks": ["explicit_review_required"],
                    "axis": { "ticks": [], "scale": "linear", "multiplier": 1, "pixel": 50, "scaleConfirmed": false }
                }, {
                    "id": dropped,
                    "identity": { "metric": "AUC", "condition": "test", "series": "A", "statistic": "mean", "unit": "" },
                    "sourceKind": "caption",
                    "method": "visual",
                    "role": "paper_reported",
                    "rawText": "old",
                    "value": 1
                }]
            }]
        });
        let bytes = serde_json::to_vec(&overview).unwrap();
        let body = numeric_review_request(&bytes, &annotation, &assessment, "Ada", "Checked the figure", true, true).unwrap();
        let body: serde_json::Value = serde_json::from_slice(&body).unwrap();
        assert_eq!(body["previousAssessmentId"], assessment);
        assert_eq!(body["extractionId"], extraction);
        assert_eq!(body["evidence"].as_array().unwrap().len(), 1);
        assert_eq!(body["evidence"][0]["previousId"], kept);
        assert_eq!(body["evidence"][0]["semanticConfirmed"], true);
        assert_eq!(body["evidence"][0]["unitConfirmed"], true);
        assert_eq!(body["evidence"][0]["seriesReliable"], true);
        assert_eq!(body["evidence"][0]["axis"]["scaleConfirmed"], true);
        assert!(body["evidence"][0].get("checks").is_none());
        assert_eq!(numeric_review_request(&bytes, &annotation, &assessment, "", "reason", false, false), Err("paper.numeric.review_pair"));
        assert!(numeric_review_request(&bytes, &annotation, &kept, "Ada", "Checked the figure", false, false).is_err());
    }
}
