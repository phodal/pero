use super::*;

pub(super) fn string_list(value: Option<&Value>) -> Vec<String> {
    value
        .and_then(Value::as_array)
        .map(|items| items.iter().filter_map(|item| item.as_str().filter(|text| !text.is_empty()).map(str::to_string)).collect())
        .unwrap_or_default()
}

pub(super) fn identity_list(value: Option<&Value>) -> Vec<String> {
    let mut ids = Vec::new();
    let Some(items) = value.and_then(Value::as_array) else {
        return ids;
    };
    let mut unique = std::collections::HashSet::new();
    for item in items {
        let Some(id) = item.as_str().filter(|id| is_identity(id)) else {
            continue;
        };
        if unique.insert(id) {
            ids.push(id.to_string());
        }
    }
    ids
}

pub(super) fn https_url(value: Option<&Value>) -> String {
    value
        .and_then(Value::as_str)
        .filter(|url| url.starts_with("https://") && url.len() <= 2000 && !url.chars().any(char::is_whitespace))
        .unwrap_or("")
        .to_string()
}

pub(super) fn query_component(value: &str) -> String {
    let mut encoded = String::new();
    for byte in value.bytes() {
        match byte {
            b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' | b'-' | b'_' | b'.' | b'~' => encoded.push(byte as char),
            _ => encoded.push_str(&format!("%{byte:02X}")),
        }
    }
    encoded
}

pub(crate) fn is_identity(id: &str) -> bool {
    id.len() == 64 && id.bytes().all(|byte| byte.is_ascii_hexdigit())
}

/// Paper Agent record ids are lowercase hex. Uppercase hex is a different token.
pub(crate) fn is_research_id(id: &str) -> bool {
    id.len() == 64 && id.bytes().all(|byte| byte.is_ascii_digit() || (b'a'..=b'f').contains(&byte))
}


#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn saved_bundle_keeps_later_approvals_and_deduplicates_in_order() {
        let ids: Vec<_> = (0..21).map(|id| format!("{id:064x}")).collect();
        let mut persisted = ids.clone();
        persisted.push(ids[0].clone());
        persisted.push("malformed".into());
        let bundle = parse_bundle(&serde_json::to_vec(&serde_json::json!({
            "id": "aa".repeat(32), "title": "Bundle", "pdfDownloadIds": persisted,
        })).unwrap()).unwrap();
        assert_eq!(bundle.pdf_download_ids, ids);
    }
}
