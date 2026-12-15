#![cfg_attr(not(test), allow(dead_code))]
//! Split a report paragraph at `[label](evidence:N)` without treating code as a citation.
//! A section's paper list becomes one numbered row per quote.
//! N is the 1-based index into that section's evidence array.

use super::model::ReportCitation;

#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct CitationRow {
    pub number: String,
    pub title: String,
    pub page: Option<u32>,
    pub sole: bool,
    pub paper_id: String,
    pub quote: String,
    pub passage_id: String,
    pub exact: bool,
}

/// Opening a closed detail records its key. Opening it again removes that key.
pub(crate) fn toggle_key(open: &[String], key: &str) -> Vec<String> {
    let mut next = open.to_vec();
    if let Some(index) = next.iter().position(|saved| saved == key) {
        next.remove(index);
    } else {
        next.push(key.to_string());
    }
    next
}

/// A failed export can be dismissed. The note that a file was saved stays.
pub(crate) fn dismisses_export_failure(failed: bool) -> bool {
    failed
}

/// `None` shows every section. A pages report with two or more sections can name one.
pub(crate) fn visible_section(pages: bool, count: usize, chosen: Option<usize>) -> Option<usize> {
    if !pages || count < 2 {
        return None;
    }
    chosen.filter(|index| *index < count)
}

/// One row per quote for each listed paper. The number follows the intent's paper order.
pub(crate) fn citation_rows(paper_ids: &[String], evidence: &[ReportCitation], order: &[String], titles: &[(String, String)], pages: &[(String, u32)]) -> Vec<CitationRow> {
    let sole = if order.is_empty() { paper_ids.len() == 1 } else { order.len() == 1 };
    let mut rows = Vec::new();
    for id in paper_ids {
        let refs: Vec<&ReportCitation> = evidence.iter().filter(|item| &item.paper_id == id).collect();
        let count = refs.len().max(1);
        let index = order.iter().position(|saved| saved == id).or_else(|| paper_ids.iter().position(|saved| saved == id)).unwrap_or(0) + 1;
        let title = titles.iter().find(|(paper, _)| paper == id).map(|(_, title)| title.clone()).unwrap_or_else(|| id.clone());
        for slot in 0..count {
            let citation = refs.get(slot).map(|item| (*item).clone());
            rows.push(CitationRow {
                number: if count > 1 { format!("{index}.{}", slot + 1) } else { index.to_string() },
                title: title.clone(),
                page: citation.as_ref().and_then(|item| pages.iter().find(|(passage, _)| passage == &item.passage_id).map(|(_, page)| *page)),
                sole,
                paper_id: id.clone(),
                quote: citation.as_ref().map(|item| item.quote.clone()).unwrap_or_default(),
                passage_id: citation.as_ref().map(|item| item.passage_id.clone()).unwrap_or_default(),
                exact: citation.as_ref().is_some_and(|item| !item.quote.is_empty()),
            });
        }
    }
    rows
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) enum ReportPiece {
    Text(String),
    Cite { index: usize, label: String },
}

/// `evidence:N` with N a positive integer and no leading zero.
pub(crate) fn evidence_link(url: &str) -> Option<usize> {
    let rest = url.strip_prefix("evidence:")?;
    if rest.is_empty() || rest.as_bytes()[0] == b'0' || !rest.bytes().all(|byte| byte.is_ascii_digit()) {
        return None;
    }
    rest.parse().ok()
}

pub(crate) fn report_pieces(content: &str) -> Vec<ReportPiece> {
    if content.is_empty() {
        return Vec::new();
    }
    let chars: Vec<char> = content.chars().collect();
    let mut pieces = Vec::new();
    let mut text = String::new();
    let mut index = 0;
    while index < chars.len() {
        if let Some(end) = code_span(&chars, index) {
            text.extend(chars[index..end].iter());
            index = end;
            continue;
        }
        if let Some((end, cite, label)) = citation_at(&chars, index) {
            push_text(&mut pieces, &mut text);
            pieces.push(ReportPiece::Cite { index: cite, label });
            index = end;
            continue;
        }
        text.push(chars[index]);
        index += 1;
    }
    push_text(&mut pieces, &mut text);
    pieces
}

fn push_text(pieces: &mut Vec<ReportPiece>, text: &mut String) {
    if !text.is_empty() {
        pieces.push(ReportPiece::Text(std::mem::take(text)));
    }
}

fn citation_at(chars: &[char], start: usize) -> Option<(usize, usize, String)> {
    if chars.get(start) != Some(&'[') || escaped(chars, start) {
        return None;
    }
    if start > 0 && chars[start - 1] == '!' && !escaped(chars, start - 1) {
        return None;
    }
    let mut end_label = start + 1;
    while end_label < chars.len() && chars[end_label] != ']' && chars[end_label] != '\n' && chars[end_label] != '[' {
        end_label += 1;
    }
    if chars.get(end_label) != Some(&']') {
        return None;
    }
    let tail = end_label + 1;
    let marker = ['(', 'e', 'v', 'i', 'd', 'e', 'n', 'c', 'e', ':'];
    if chars.len() < tail + marker.len() || chars[tail..tail + marker.len()] != marker {
        return None;
    }
    let digit_start = tail + marker.len();
    let mut digit = digit_start;
    if chars.get(digit).is_none_or(|mark| !mark.is_ascii_digit() || *mark == '0') {
        return None;
    }
    digit += 1;
    while chars.get(digit).is_some_and(|mark| mark.is_ascii_digit()) {
        digit += 1;
    }
    if chars.get(digit) != Some(&')') {
        return None;
    }
    let cite = chars[digit_start..digit].iter().collect::<String>().parse::<usize>().ok()?;
    let label = chars[start + 1..end_label].iter().collect();
    Some((digit + 1, cite, label))
}

fn code_span(chars: &[char], start: usize) -> Option<usize> {
    if chars.get(start) != Some(&'`') || escaped(chars, start) {
        return None;
    }
    let run = chars[start..].iter().take_while(|mark| **mark == '`').count();
    if run >= 3 && fence_line(chars, start) {
        return Some(close_fence(chars, start, run));
    }
    let mut cursor = start + run;
    while cursor < chars.len() {
        if chars[cursor] != '`' {
            cursor += 1;
            continue;
        }
        let close = chars[cursor..].iter().take_while(|mark| **mark == '`').count();
        if close == run {
            return Some(cursor + run);
        }
        cursor += close;
    }
    None
}

fn fence_line(chars: &[char], start: usize) -> bool {
    let line = chars[..start].iter().rposition(|mark| *mark == '\n').map(|position| position + 1).unwrap_or(0);
    chars[line..start].iter().all(|mark| *mark == ' ' || *mark == '\t')
}

fn close_fence(chars: &[char], start: usize, run: usize) -> usize {
    let mut cursor = start + run;
    while cursor < chars.len() {
        if chars[cursor] == '\n' {
            let mut mark = cursor + 1;
            while chars.get(mark).is_some_and(|item| *item == ' ' || *item == '\t') {
                mark += 1;
            }
            let close = chars[mark..].iter().take_while(|item| **item == '`').count();
            if close >= run {
                let mut after = mark + close;
                while chars.get(after).is_some_and(|item| *item == ' ' || *item == '\t') {
                    after += 1;
                }
                if after == chars.len() {
                    return chars.len();
                }
                if chars[after] == '\n' {
                    return after + 1;
                }
            }
        }
        cursor += 1;
    }
    chars.len()
}

fn escaped(chars: &[char], index: usize) -> bool {
    let mut slashes = 0;
    let mut cursor = index;
    while cursor > 0 && chars[cursor - 1] == '\\' {
        slashes += 1;
        cursor -= 1;
    }
    slashes % 2 == 1
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_failed_export_can_be_dismissed() {
        assert!(dismisses_export_failure(true));
        assert!(!dismisses_export_failure(false));
    }

    #[test]
    fn report_text_keeps_evidence_indexes_outside_code() {
        let pieces = report_pieces("See [Table 1](evidence:2) and `[x](evidence:1)` plus ![pic](evidence:4) \\[cell](evidence:5) [gone](evidence:9)");
        assert_eq!(
            pieces,
            vec![
                ReportPiece::Text("See ".into()),
                ReportPiece::Cite { index: 2, label: "Table 1".into() },
                ReportPiece::Text(" and `[x](evidence:1)` plus ![pic](evidence:4) \\[cell](evidence:5) ".into()),
                ReportPiece::Cite { index: 9, label: "gone".into() },
            ]
        );
        let fenced = report_pieces("Before\n```\n[y](evidence:3)\n```\nAfter [ok](evidence:1)");
        assert_eq!(
            fenced,
            vec![
                ReportPiece::Text("Before\n```\n[y](evidence:3)\n```\nAfter ".into()),
                ReportPiece::Cite { index: 1, label: "ok".into() },
            ]
        );
        assert!(report_pieces("[zero](evidence:0)").iter().all(|piece| matches!(piece, ReportPiece::Text(_))));
        assert!(report_pieces("[pad](evidence:01)").iter().all(|piece| matches!(piece, ReportPiece::Text(_))));
        assert_eq!(evidence_link("evidence:2"), Some(2));
        assert_eq!(evidence_link("evidence:0"), None);
        assert_eq!(evidence_link("evidence:01"), None);
        assert_eq!(evidence_link("https://example.com"), None);
        let first = "ab".repeat(32);
        let second = "cd".repeat(32);
        let rows = citation_rows(
            &[second.clone(), first.clone()],
            &[
                ReportCitation { paper_id: first.clone(), passage_id: first.clone(), quote: "Exact".into() },
                ReportCitation { paper_id: first.clone(), passage_id: String::new(), quote: String::new() },
            ],
            &[first.clone(), second.clone()],
            &[(first.clone(), "Alpha".into())],
            &[(first.clone(), 4)],
        );
        assert_eq!(rows[0].number, "2");
        assert_eq!(rows[0].title, second);
        assert!(!rows[0].exact);
        assert_eq!(rows[1].number, "1.1");
        assert_eq!(rows[1].title, "Alpha");
        assert_eq!(rows[1].page, Some(4));
        assert!(rows[1].exact);
        assert_eq!(rows[2].number, "1.2");
        assert!(!rows[2].exact);
        assert!(!rows[0].sole);
        assert_eq!(visible_section(false, 3, Some(1)), None);
        assert_eq!(visible_section(true, 1, Some(0)), None);
        assert_eq!(visible_section(true, 3, None), None);
        assert_eq!(visible_section(true, 3, Some(1)), Some(1));
        assert_eq!(visible_section(true, 3, Some(3)), None);
        assert_eq!(toggle_key(&["commands".into()], "file"), vec!["commands".to_string(), "file".to_string()]);
        assert_eq!(toggle_key(&["commands".into(), "file".into()], "commands"), vec!["file".to_string()]);
        assert!(report_pieces("").is_empty());
    }
}
