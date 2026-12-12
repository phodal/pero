//! A drag on the rendered page selects the glyphs between its two ends.
//! Indices are character offsets in the extracted page text. A figure drag is one rectangle.

use serde_json::Value;

use super::model::PdfRegion;

#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct GlyphBox {
    pub start: usize,
    pub end: usize,
    pub x: f64,
    pub y: f64,
    pub width: f64,
    pub height: f64,
}

pub(crate) fn parse_page_glyphs(bytes: &[u8]) -> Result<Vec<GlyphBox>, String> {
    let value: Value = serde_json::from_slice(bytes).map_err(|_| "Invalid page text".to_string())?;
    let chars = value.get("chars").and_then(Value::as_array).ok_or_else(|| "Invalid page text".to_string())?;
    if chars.len() > 8000 {
        return Err("Invalid page text".to_string());
    }
    let mut glyphs = Vec::with_capacity(chars.len());
    let mut previous_end = 0usize;
    let mut seen = false;
    for item in chars {
        let start = item.get("start").and_then(Value::as_u64).and_then(|value| usize::try_from(value).ok()).ok_or_else(|| "Invalid page text".to_string())?;
        let end = item.get("end").and_then(Value::as_u64).and_then(|value| usize::try_from(value).ok()).ok_or_else(|| "Invalid page text".to_string())?;
        if end <= start || end - start > 32 || (seen && start < previous_end) {
            return Err("Invalid page text".to_string());
        }
        let number = |key| item.get(key).and_then(Value::as_f64).filter(|number| number.is_finite());
        let x = number("x").ok_or_else(|| "Invalid page text".to_string())?;
        let y = number("y").ok_or_else(|| "Invalid page text".to_string())?;
        let width = number("width").ok_or_else(|| "Invalid page text".to_string())?;
        let height = number("height").ok_or_else(|| "Invalid page text".to_string())?;
        if x < 0.0 || y < 0.0 || width <= 0.0 || height <= 0.0 || x + width > 1.00001 || y + height > 1.00001 {
            return Err("Invalid page text".to_string());
        }
        glyphs.push(GlyphBox { start, end, x, y, width, height });
        previous_end = end;
        seen = true;
    }
    Ok(glyphs)
}

/// One page rectangle from a drag. A side shorter than one percent of the page is not a region.
pub(crate) fn figure_region(from: (f64, f64), to: (f64, f64)) -> Option<PdfRegion> {
    if ![from.0, from.1, to.0, to.1].into_iter().all(f64::is_finite) {
        return None;
    }
    let left = from.0.clamp(0.0, 1.0);
    let right = to.0.clamp(0.0, 1.0);
    let top = from.1.clamp(0.0, 1.0);
    let bottom = to.1.clamp(0.0, 1.0);
    let region = PdfRegion { x: left.min(right), y: top.min(bottom), width: (left - right).abs(), height: (top - bottom).abs() };
    (region.width >= 0.01 && region.height >= 0.01 && region.x + region.width <= 1.00001 && region.y + region.height <= 1.00001).then_some(region)
}

/// The dragged range as page text. Offsets are characters, and a blank range copies nothing.
pub(crate) fn selected_page_text(text: &str, start: usize, end: usize) -> Option<String> {
    if end <= start || end - start > 4000 {
        return None;
    }
    let slice: String = text.chars().skip(start).take(end - start).collect();
    let trimmed = slice.trim();
    (!trimmed.is_empty()).then(|| trimmed.to_string())
}

/// A press on the page. Empty space clears a saved selection. A drag that
/// starts on a glyph and does not land on another keeps the previous one.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum PagePress {
    Select(usize, usize),
    Clear,
    Keep,
}

pub(crate) fn page_press(glyphs: &[GlyphBox], from: (f64, f64), to: (f64, f64)) -> PagePress {
    match (glyph_at(glyphs, from.0, from.1), glyph_at(glyphs, to.0, to.1)) {
        (None, None) => PagePress::Clear,
        (Some(start), Some(end)) => {
            let (left, right) = if start <= end { (start, end) } else { (end, start) };
            let start = glyphs[left].start;
            let end = glyphs[right].end;
            if end > start { PagePress::Select(start, end) } else { PagePress::Keep }
        }
        _ => PagePress::Keep,
    }
}

pub(crate) fn selection_range(glyphs: &[GlyphBox], from: (f64, f64), to: (f64, f64)) -> Option<(usize, usize)> {
    match page_press(glyphs, from, to) {
        PagePress::Select(start, end) => Some((start, end)),
        PagePress::Clear | PagePress::Keep => None,
    }
}

fn glyph_at(glyphs: &[GlyphBox], x: f64, y: f64) -> Option<usize> {
    if !x.is_finite() || !y.is_finite() {
        return None;
    }
    let x = x.clamp(0.0, 1.0);
    let y = y.clamp(0.0, 1.0);
    let mut inside = None;
    let mut inside_area = f64::INFINITY;
    for (index, glyph) in glyphs.iter().enumerate() {
        if x + 1e-6 >= glyph.x && y + 1e-6 >= glyph.y && x <= glyph.x + glyph.width + 1e-6 && y <= glyph.y + glyph.height + 1e-6 {
            let area = glyph.width * glyph.height;
            if area < inside_area {
                inside = Some(index);
                inside_area = area;
            }
        }
    }
    if inside.is_some() {
        return inside;
    }
    let mut nearest = None;
    let mut nearest_distance = f64::INFINITY;
    for (index, glyph) in glyphs.iter().enumerate() {
        let center_y = glyph.y + glyph.height / 2.0;
        if (center_y - y).abs() > glyph.height.max(0.02) {
            continue;
        }
        let center_x = glyph.x + glyph.width / 2.0;
        let distance = (center_x - x).powi(2) + (center_y - y).powi(2);
        if distance < nearest_distance {
            nearest = Some(index);
            nearest_distance = distance;
        }
    }
    nearest.filter(|_| nearest_distance.sqrt() <= 0.08)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sample() -> Vec<GlyphBox> {
        vec![
            GlyphBox { start: 0, end: 1, x: 0.10, y: 0.20, width: 0.05, height: 0.02 },
            GlyphBox { start: 1, end: 2, x: 0.16, y: 0.20, width: 0.05, height: 0.02 },
            GlyphBox { start: 3, end: 4, x: 0.30, y: 0.20, width: 0.05, height: 0.02 },
        ]
    }

    #[test]
    fn drag_selects_the_glyphs_between_its_ends() {
        let glyphs = sample();
        assert_eq!(selected_page_text("Attention is all you need", 0, 9), Some("Attention".to_string()));
        assert_eq!(selected_page_text("  all  ", 0, 7), Some("all".to_string()));
        assert!(selected_page_text("blank", 1, 1).is_none());
        assert!(selected_page_text("   ", 0, 3).is_none());
        assert_eq!(selection_range(&glyphs, (0.12, 0.21), (0.32, 0.21)), Some((0, 4)));
        assert_eq!(selection_range(&glyphs, (0.32, 0.21), (0.12, 0.21)), Some((0, 4)));
        assert_eq!(selection_range(&glyphs, (0.12, 0.21), (0.12, 0.21)), Some((0, 1)));
        assert_eq!(selection_range(&glyphs, (0.12, 0.21), (0.18, 0.21)), Some((0, 2)));
        assert!(selection_range(&glyphs, (0.50, 0.80), (0.60, 0.80)).is_none());
        assert_eq!(page_press(&glyphs, (0.50, 0.80), (0.60, 0.80)), PagePress::Clear);
        assert_eq!(page_press(&glyphs, (0.12, 0.21), (0.50, 0.80)), PagePress::Keep);
        assert_eq!(page_press(&glyphs, (0.50, 0.80), (0.12, 0.21)), PagePress::Keep);
        assert_eq!(page_press(&glyphs, (0.12, 0.21), (0.32, 0.21)), PagePress::Select(0, 4));
        let parsed = parse_page_glyphs(br#"{"chars":[{"start":0,"end":1,"x":0.1,"y":0.2,"width":0.05,"height":0.02}]}"#).unwrap();
        assert_eq!(parsed, vec![sample()[0]]);
        assert!(parse_page_glyphs(br#"{"chars":[{"start":2,"end":1,"x":0.1,"y":0.2,"width":0.05,"height":0.02}]}"#).is_err());
        assert!(parse_page_glyphs(br#"{"chars":[{"start":0,"end":1,"x":0.1,"y":0.2,"width":0,"height":0.02}]}"#).is_err());
        assert!(parse_page_glyphs(br#"{"chars":[{"start":0,"end":2,"x":0.1,"y":0.2,"width":0.05,"height":0.02},{"start":1,"end":3,"x":0.2,"y":0.2,"width":0.05,"height":0.02}]}"#).is_err());
        let region = figure_region((0.75, 0.75), (0.25, 0.25)).unwrap();
        assert_eq!(region, PdfRegion { x: 0.25, y: 0.25, width: 0.5, height: 0.5 });
        assert_eq!(figure_region((-0.25, 1.5), (0.5, 0.25)).unwrap(), PdfRegion { x: 0.0, y: 0.25, width: 0.5, height: 0.75 });
        assert!(figure_region((0.10, 0.10), (0.105, 0.50)).is_none());
        let id = "ab".repeat(32);
        let body: serde_json::Value = serde_json::from_slice(&super::super::model::figure_request(&id, &id, 2, &region, "").unwrap()).unwrap();
        assert_eq!(body["kind"], "figure");
        assert_eq!(body["quote"], "");
        assert_eq!(body["rects"].as_array().map(Vec::len), Some(1));
        assert!(super::super::model::figure_request("short", &id, 2, &region, "").is_none());
    }
}
