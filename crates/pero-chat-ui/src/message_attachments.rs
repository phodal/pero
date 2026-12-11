//! Which context labels still need a chip under a sent user message.

/// Labels for contexts that are not already visible as `@label` chips in the
/// sent prompt. App objects become inline mentions in the composer; repeating
/// them under the bubble looks like an extra agent line.
pub(crate) fn attachment_labels(text: &str, contexts: &[serde_json::Value]) -> Vec<String> {
    contexts
        .iter()
        .filter_map(|reference| {
            let label = reference["label"].as_str()?.trim();
            if label.is_empty() {
                return None;
            }
            let mention = format!("@{}", label.replace(['\n', '\r', '\t'], " "));
            (!text.contains(&mention)).then(|| label.to_string())
        })
        .collect()
}

/// Mentions parked after the words the user typed. The chip row already shows
/// them, so the field paints the sentence without a second copy of the name.
pub(crate) fn trailing_context_tokens(
    text: &str,
    ranges: &[std::ops::Range<usize>],
) -> Vec<std::ops::Range<usize>> {
    let mut ordered: Vec<_> = ranges
        .iter()
        .cloned()
        .filter(|range| range.start < range.end && range.end <= text.len())
        .collect();
    ordered.sort_by_key(|range| range.start);
    let mut index = text.len();
    let mut trailing = Vec::new();
    while index > 0 {
        let end = index;
        let trimmed = text[..end].trim_end_matches(char::is_whitespace).len();
        let Some(position) = ordered.iter().rposition(|range| range.end == trimmed) else {
            break;
        };
        let range = ordered.remove(position);
        if text[range.end..end].chars().any(|ch| !ch.is_whitespace()) {
            break;
        }
        index = range.start;
        trailing.push(range);
    }
    trailing.reverse();
    trailing
}

#[cfg(test)]
mod tests {
    use super::{attachment_labels, trailing_context_tokens};
    use serde_json::json;

    #[test]
    fn skips_context_labels_already_mentioned_inline() {
        let contexts = [
            json!({"label": "Paper Agent"}),
            json!({"label": "notes.md"}),
            json!({"label": "  "}),
        ];
        assert_eq!(
            attachment_labels("@Paper Agent 这篇论文在介绍什么？", &contexts),
            vec!["notes.md".to_string()]
        );
        assert_eq!(
            attachment_labels("summarize this", &contexts),
            vec!["Paper Agent".to_string(), "notes.md".to_string()]
        );
    }

    #[test]
    fn a_mention_after_the_typed_words_stays_on_the_chip() {
        let mention = |text: &str, label: &str| {
            let start = text.find(label).unwrap();
            start..start + label.len()
        };
        for (text, labels, trailing) in [
            (
                "hi@Paper Agent ",
                &["@Paper Agent"][..],
                &["@Paper Agent"][..],
            ),
            ("explain @notes.md please", &["@notes.md"], &[]),
            ("hi @a @b ", &["@a", "@b"], &["@a", "@b"]),
            ("hi@a more @b ", &["@a", "@b"], &["@b"]),
            ("@Paper Agent ", &["@Paper Agent"], &["@Paper Agent"]),
        ] {
            let ranges: Vec<_> = labels.iter().map(|label| mention(text, label)).collect();
            let expected: Vec<_> = trailing.iter().map(|label| mention(text, label)).collect();
            assert_eq!(trailing_context_tokens(text, &ranges), expected, "{text}");
        }
    }
}
