//! The last PDF page, zoom stop, and text or PDF mode for one saved file.
use serde_json::{json, Value};

use super::model::is_identity;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct ReaderPlace {
    pub page: u32,
    pub zoom: u16,
    pub text: bool,
}

pub(crate) fn reader_place(page: u32, zoom: u16, text: bool, page_count: u32) -> Option<ReaderPlace> {
    if page_count == 0 || page < 1 || page > page_count || !zoom_stop(zoom) {
        return None;
    }
    Some(ReaderPlace { page, zoom, text })
}

/// Keep the newest place for this file and drop the oldest past 64.
pub(crate) fn remember_places(bytes: &[u8], document_id: &str, file_digest: &str, page: u32, zoom: u16, text: bool, page_count: u32) -> Option<Vec<u8>> {
    let place = reader_place(page, zoom, text, page_count)?;
    if !is_identity(document_id) || !is_identity(file_digest) {
        return None;
    }
    let mut places = decode_places(bytes);
    places.retain(|entry| entry.document_id != document_id || entry.file_digest != file_digest);
    places.push(PlaceEntry { document_id: document_id.to_string(), file_digest: file_digest.to_string(), place });
    let skip = places.len().saturating_sub(64);
    Some(encode_places(&places[skip..]))
}

pub(crate) fn recall_place(bytes: &[u8], document_id: &str, file_digest: &str, page_count: u32) -> Option<ReaderPlace> {
    decode_places(bytes).into_iter().rev().find(|entry| entry.document_id == document_id && entry.file_digest == file_digest).and_then(|entry| reader_place(entry.place.page, entry.place.zoom, entry.place.text, page_count))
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
        "documentId": entry.document_id,
        "fileDigest": entry.file_digest,
        "page": entry.place.page,
        "zoom": entry.place.zoom,
        "mode": if entry.place.text { "text" } else { "pdf" },
    })).collect::<Vec<_>>();
    serde_json::to_vec(&json!({"schema": 1, "places": places})).unwrap_or_default()
}

struct PlaceEntry {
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
    let place = reader_place(page, zoom, text, page)?;
    Some(PlaceEntry { document_id: document_id.to_string(), file_digest: file_digest.to_string(), place })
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
    fn reader_place_keeps_the_newest_page_zoom_and_mode() {
        let document = id('a');
        let digest = id('b');
        let saved = remember_places(b"", &document, &digest, 3, 125, true, 8).unwrap();
        let place = recall_place(&saved, &document, &digest, 8).unwrap();
        assert_eq!(place, ReaderPlace { page: 3, zoom: 125, text: true });
        assert!(recall_place(&saved, &document, &digest, 2).is_none());
        assert!(remember_places(b"", &document, &digest, 0, 100, false, 8).is_none());
        assert!(remember_places(b"", &document, &digest, 2, 110, false, 8).is_none());
        assert!(remember_places(b"", "short", &digest, 1, 100, false, 8).is_none());
        let mut bytes = Vec::new();
        for index in 0..65 {
            let document = format!("{:064x}", index);
            bytes = remember_places(&bytes, &document, &digest, 1, 100, false, 4).unwrap();
        }
        assert!(recall_place(&bytes, &format!("{:064x}", 0), &digest, 4).is_none());
        assert!(recall_place(&bytes, &format!("{:064x}", 64), &digest, 4).is_some());
        let replaced = remember_places(&saved, &document, &digest, 4, 50, false, 8).unwrap();
        assert_eq!(recall_place(&replaced, &document, &digest, 8).unwrap().zoom, 50);
        assert!(!recall_place(&replaced, &document, &digest, 8).unwrap().text);
    }
}
