//! The last PDF page, zoom stop, and text or PDF mode for one saved file.
use serde_json::{json, Value};

use super::model::{is_identity, PinnedPage};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct ReaderPlace {
    pub page: u32,
    pub zoom: u16,
    pub text: bool,
    pub selection: Option<(usize, usize)>,
    pub x: i32,
    pub y: i32,
}

pub(crate) fn reader_place(page: u32, zoom: u16, text: bool, page_count: u32) -> Option<ReaderPlace> {
    if page_count == 0 || page < 1 || page > page_count || !zoom_stop(zoom) {
        return None;
    }
    Some(ReaderPlace { page, zoom, text, selection: None, x: 0, y: 0 })
}

/// A saved drag is character offsets in that page's text, at most 4000 characters.
pub(crate) fn kept_span(start: usize, end: usize, page_text_len: usize) -> Option<(usize, usize)> {
    (end > start && end - start <= 4000 && end <= page_text_len).then_some((start, end))
}

/// Keep the newest place for this file and drop the oldest past 64.
pub(crate) fn remember_places(bytes: &[u8], document_id: &str, file_digest: &str, page: u32, zoom: u16, text: bool, page_count: u32, selection: Option<(usize, usize)>, page_text_len: usize, x: Option<i32>, y: Option<i32>, paper_id: Option<&str>) -> Option<Vec<u8>> {
    let mut place = reader_place(page, zoom, text, page_count)?;
    place.selection = selection.and_then(|(start, end)| kept_span(start, end, page_text_len));
    if !is_identity(document_id) || !is_identity(file_digest) {
        return None;
    }
    let previous = recall_place(bytes, document_id, file_digest, page_count);
    place.x = kept_axis(x, previous.as_ref(), page, |saved| saved.x);
    place.y = kept_axis(y, previous.as_ref(), page, |saved| saved.y);
    let mut places = decode_places(bytes);
    places.retain(|entry| entry.document_id != document_id || entry.file_digest != file_digest);
    places.push(PlaceEntry { paper_id: paper_id.filter(|id| is_identity(id)).map(str::to_string), document_id: document_id.to_string(), file_digest: file_digest.to_string(), place });
    let skip = places.len().saturating_sub(64);
    Some(encode_places(&places[skip..]))
}

pub(crate) fn recall_place(bytes: &[u8], document_id: &str, file_digest: &str, page_count: u32) -> Option<ReaderPlace> {
    decode_places(bytes).into_iter().rev().find(|entry| entry.document_id == document_id && entry.file_digest == file_digest).and_then(|entry| {
        let mut place = reader_place(entry.place.page, entry.place.zoom, entry.place.text, page_count)?;
        place.selection = entry.place.selection;
        place.x = entry.place.x;
        place.y = entry.place.y;
        Some(place)
    })
}

/// A place from an older build may still restore inside the reader, but cannot
/// be advertised on the Library until a save associates it with a paper.
pub(crate) fn latest_library_place(bytes: &[u8], contains: impl Fn(&str) -> bool) -> Option<PinnedPage> {
    decode_places(bytes).into_iter().rev().find_map(|entry| {
        let paper_id = entry.paper_id.filter(|id| contains(id))?;
        Some(PinnedPage { paper_id, document_id: entry.document_id, digest: entry.file_digest, page: entry.place.page })
    })
}

fn decode_places(bytes: &[u8]) -> Vec<PlaceEntry> {
    if bytes.is_empty() || bytes.len() > 65_536 {
        return Vec::new();
    }
    let Ok(value) = serde_json::from_slice::<Value>(bytes) else {
        return Vec::new();
    };
    if value.get("schema").and_then(Value::as_u64) != Some(1) {
        return Vec::new();
    }
    value.get("places").and_then(Value::as_array).map(|places| places.iter().filter_map(place_entry).take(64).collect()).unwrap_or_default()
}

fn encode_places(places: &[PlaceEntry]) -> Vec<u8> {
    let places = places.iter().map(|entry| json!({
        "paperId": entry.paper_id,
        "documentId": entry.document_id,
        "fileDigest": entry.file_digest,
        "page": entry.place.page,
        "zoom": entry.place.zoom,
        "mode": if entry.place.text { "text" } else { "pdf" },
        "selection": entry.place.selection.map(|(start, end)| json!({"start": start, "end": end})),
        "x": entry.place.x,
        "y": entry.place.y,
    })).collect::<Vec<_>>();
    serde_json::to_vec(&json!({"schema": 1, "places": places})).unwrap_or_default()
}

struct PlaceEntry {
    paper_id: Option<String>,
    document_id: String,
    file_digest: String,
    place: ReaderPlace,
}

fn place_entry(value: &Value) -> Option<PlaceEntry> {
    let document_id = value.get("documentId").and_then(Value::as_str).filter(|id| is_identity(id))?;
    let file_digest = value.get("fileDigest").and_then(Value::as_str).filter(|id| is_identity(id))?;
    let page = value.get("page").and_then(Value::as_u64).and_then(|page| u32::try_from(page).ok())?;
    let zoom = value.get("zoom").and_then(Value::as_u64).and_then(|zoom| u16::try_from(zoom).ok())?;
    let text = match value.get("mode").and_then(Value::as_str) {
        Some("text") => true,
        Some("pdf") => false,
        _ => return None,
    };
    let mut place = reader_place(page, zoom, text, page)?;
    place.selection = span_of(value.get("selection"));
    place.x = axis_of(value.get("x"));
    place.y = axis_of(value.get("y"));
    let paper_id = value.get("paperId").and_then(Value::as_str).filter(|id| is_identity(id)).map(str::to_string);
    Some(PlaceEntry { paper_id, document_id: document_id.to_string(), file_digest: file_digest.to_string(), place })
}

fn span_of(value: Option<&Value>) -> Option<(usize, usize)> {
    let value = value.filter(|value| !value.is_null())?;
    let start = value.get("start").and_then(Value::as_u64).and_then(|start| usize::try_from(start).ok())?;
    let end = value.get("end").and_then(Value::as_u64).and_then(|end| usize::try_from(end).ok())?;
    (end > start && end - start <= 4000 && end <= 1_000_000).then_some((start, end))
}

fn kept_axis(next: Option<i32>, previous: Option<&ReaderPlace>, page: u32, current: impl Fn(&ReaderPlace) -> i32) -> i32 {
    next.filter(|offset| (0..=1_000_000).contains(offset)).unwrap_or_else(|| previous.filter(|saved| saved.page == page).map(current).unwrap_or(0))
}

fn axis_of(value: Option<&Value>) -> i32 {
    value.and_then(Value::as_i64).and_then(|offset| i32::try_from(offset).ok()).filter(|offset| (0..=1_000_000).contains(offset)).unwrap_or(0)
}

fn zoom_stop(zoom: u16) -> bool {
    matches!(zoom, 50 | 75 | 100 | 125 | 150 | 200 | 300)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn id(mark: char) -> String {
        mark.to_string().repeat(64)
    }

    #[test]
    fn library_resume_requires_an_owned_saved_place_and_uses_the_latest_matching_file() {
        let fisher = id('a');
        let other = id('b');
        let v1 = id('c');
        let v2 = id('d');
        let digest = id('e');
        let legacy = remember_places(b"", &v1, &digest, 2, 125, false, 11, None, 0, None, None, None).unwrap();
        assert_eq!(recall_place(&legacy, &v1, &digest, 11).unwrap().page, 2);
        assert!(latest_library_place(&legacy, |_| true).is_none());
        let bound = remember_places(&legacy, &v1, &digest, 4, 125, false, 11, None, 0, None, None, Some(&fisher)).unwrap();
        let both = remember_places(&bound, &v2, &digest, 5, 100, false, 7, None, 0, None, None, Some(&other)).unwrap();
        assert_eq!(latest_library_place(&both, |_| true).unwrap().paper_id, other);
        assert_eq!(latest_library_place(&both, |id| id == fisher), Some(PinnedPage {
            paper_id: fisher, document_id: v1, digest, page: 4,
        }));
        assert!(latest_library_place(&both, |_| false).is_none());
    }

    #[test]
    fn reader_place_keeps_the_newest_page_zoom_and_mode() {
        let document = id('a');
        let digest = id('b');
        let saved = remember_places(b"", &document, &digest, 3, 125, true, 8, Some((1, 4)), 8, Some(180), None, None).unwrap();
        let place = recall_place(&saved, &document, &digest, 8).unwrap();
        assert_eq!(place, ReaderPlace { page: 3, zoom: 125, text: true, selection: Some((1, 4)), x: 180, y: 0 });
        let kept = remember_places(&saved, &document, &digest, 3, 125, true, 8, Some((1, 4)), 8, None, Some(420), None).unwrap();
        assert_eq!((recall_place(&kept, &document, &digest, 8).unwrap().x, recall_place(&kept, &document, &digest, 8).unwrap().y), (180, 420));
        assert!(recall_place(&saved, &document, &digest, 2).is_none());
        assert!(remember_places(b"", &document, &digest, 0, 100, false, 8, None, 0, None, None, None).is_none());
        assert!(remember_places(b"", &document, &digest, 2, 110, false, 8, None, 0, None, None, None).is_none());
        assert!(remember_places(b"", "short", &digest, 1, 100, false, 8, None, 0, None, None, None).is_none());
        let dropped = remember_places(b"", &document, &digest, 3, 100, false, 8, Some((1, 9)), 8, None, None, None).unwrap();
        assert!(recall_place(&dropped, &document, &digest, 8).unwrap().selection.is_none());
        let cleared = remember_places(&saved, &document, &digest, 3, 125, true, 8, None, 8, None, None, None).unwrap();
        assert!(recall_place(&cleared, &document, &digest, 8).unwrap().selection.is_none());
        let mut bytes = Vec::new();
        for index in 0..65 {
            let document = format!("{:064x}", index);
            bytes = remember_places(&bytes, &document, &digest, 1, 100, false, 4, None, 0, None, None, None).unwrap();
        }
        assert!(recall_place(&bytes, &format!("{:064x}", 0), &digest, 4).is_none());
        assert!(recall_place(&bytes, &format!("{:064x}", 64), &digest, 4).is_some());
        let replaced = remember_places(&saved, &document, &digest, 4, 50, false, 8, None, 0, None, None, None).unwrap();
        assert_eq!(recall_place(&replaced, &document, &digest, 8).unwrap().x, 0);
        assert_eq!(recall_place(&replaced, &document, &digest, 8).unwrap().y, 0);
        assert_eq!(recall_place(&replaced, &document, &digest, 8).unwrap().zoom, 50);
        assert!(!recall_place(&replaced, &document, &digest, 8).unwrap().text);
    }
}
