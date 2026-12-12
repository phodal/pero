//! Inspector abstract. The library list omits the saved text; the full paper
//! record carries it. A repeated Markdown title is the paper heading, not the
//! abstract.

pub(crate) const ABSTRACT_FOLD: usize = 420;
pub(crate) const ABSTRACT_WINDOW: usize = 8000;

pub(crate) fn abstract_source(title: &str, content: &str) -> String {
    let Some(line) = content.lines().next() else {
        return String::new();
    };
    let Some(heading) = line.strip_prefix("# ") else {
        return content.trim().to_string();
    };
    if heading.trim() != title {
        return content.trim().to_string();
    }
    let mut skip = line.len();
    if content.as_bytes().get(skip) == Some(&b'\r') {
        skip += 1;
    }
    if content.as_bytes().get(skip) == Some(&b'\n') {
        skip += 1;
    }
    let rest = content.get(skip..).unwrap_or("").trim();
    if rest.is_empty() {
        content.trim().to_string()
    } else {
        rest.to_string()
    }
}

/// Text the inspector can format, and whether it is longer than the folded preview.
/// The folded preview hides the tail after layout. It does not cut a formula in half.
pub(crate) fn abstract_preview(text: &str) -> (String, bool) {
    let count = text.chars().count();
    let shown = if count > ABSTRACT_WINDOW { text.chars().take(ABSTRACT_WINDOW).collect() } else { text.to_string() };
    (shown, count > ABSTRACT_FOLD)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn abstract_drops_a_repeated_title_and_folds() {
        assert_eq!(abstract_source("Attention", "# Attention\n\nWe propose."), "We propose.");
        assert_eq!(abstract_source("Attention", "# Other\n\nWe propose."), "# Other\n\nWe propose.");
        assert_eq!(abstract_source("Attention", "# Attention"), "# Attention");
        assert_eq!(abstract_source("Attention", "## Attention\n\nKept"), "## Attention\n\nKept");
        assert_eq!(abstract_source("Attention", "  "), "");
        let huge = "b".repeat(ABSTRACT_WINDOW + 1);
        let formula = format!("See $E=mc^2$ and {}", "a".repeat(ABSTRACT_FOLD));
        let (preview, long) = abstract_preview(&formula);
        assert!(long);
        assert!(preview.contains("$E=mc^2$"));
        assert_eq!(abstract_preview("Exact"), ("Exact".to_string(), false));
        let (window, long) = abstract_preview(&huge);
        assert!(long);
        assert_eq!(window.chars().count(), ABSTRACT_WINDOW);
    }
}
