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
    if candidate.method == NumericMethod::Manual && (reviewer.is_empty() || reason.is_empty()) {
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
    if let Some(axis) = axis_body(candidate)? {
        evidence["axis"] = axis;
    }
    serde_json::to_vec(&json!({ "annotationId": annotation_id, "evidence": [evidence] })).map_err(|_| "paper.numeric.invalid")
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
    }
}
