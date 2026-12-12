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

/// Folded text, and whether the source is longer than the fold.
pub(crate) fn abstract_fold(text: &str, expanded: bool) -> (String, bool) {
    let count = text.chars().count();
    if count <= ABSTRACT_FOLD {
        return (text.to_string(), false);
    }
    let limit = if expanded { ABSTRACT_WINDOW } else { ABSTRACT_FOLD };
    (text.chars().take(limit).collect(), true)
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
        let long = "a".repeat(ABSTRACT_FOLD + 1);
        let (folded, more) = abstract_fold(&long, false);
        assert!(more);
        assert_eq!(folded.chars().count(), ABSTRACT_FOLD);
        let (open, more) = abstract_fold(&long, true);
        assert!(more);
        assert_eq!(open, long);
        let huge = "b".repeat(ABSTRACT_WINDOW + 1);
        let (window, more) = abstract_fold(&huge, true);
        assert!(more);
        assert_eq!(window.chars().count(), ABSTRACT_WINDOW);
        let (short, more) = abstract_fold("Exact", false);
        assert!(!more);
        assert_eq!(short, "Exact");
    }
}
