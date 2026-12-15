//! Research results. A saved report stays with its question, an unanswered question stays on its own, and a study with no report stays unfinished.
use super::model::{is_identity, saved_question, PaperRecord};
use serde_json::Value;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum ResultKind {
    Report,
    Question,
    Study,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct ResultRow {
    pub kind: ResultKind,
    pub title: String,
    pub detail: String,
    pub created_at: String,
    pub open_id: String,
    pub paper_ids: Vec<String>,
    search: String,
}

pub(crate) fn index_results(papers: &[PaperRecord], intents: Option<&Value>, reports: Option<&Value>, studies: Option<&Value>) -> Vec<ResultRow> {
    let saved_reports = report_links(reports);
    let mut used = Vec::new();
    let mut rows = Vec::new();
    if let Some(items) = intents.and_then(Value::as_array) {
        for item in items {
            let Some(id) = item.get("id").and_then(Value::as_str).filter(|id| is_identity(id)) else { continue };
            let Some(question) = saved_question(item.get("question")) else { continue };
            let paper_ids = identity_ids(item.get("paperIds"));
            let papers_line = paper_line(papers, item.get("paperIds"));
            let created = stamp(item.get("createdAt"));
            let linked: Vec<_> = saved_reports.iter().filter(|report| report.intent_id == id && !used.iter().any(|saved: &String| saved == &report.id)).cloned().collect();
            if linked.is_empty() {
                rows.push(row(ResultKind::Question, &question, &papers_line, &created, id, &paper_ids, &format!("{question} {papers_line}")));
                continue;
            }
            for report in linked {
                used.push(report.id.clone());
                let when = if report.created_at.is_empty() { created.clone() } else { report.created_at.clone() };
                rows.push(row(ResultKind::Report, &report.title, &question, &when, &report.id, &paper_ids, &format!("{} {question} {papers_line}", report.title)));
            }
        }
    }
    if let Some(items) = studies.and_then(Value::as_array) {
        for item in items {
            let Some(id) = item.get("id").and_then(Value::as_str).filter(|id| is_identity(id)) else { continue };
            if item.get("reportId").and_then(Value::as_str).is_some_and(|id| is_identity(id)) {
                continue;
            }
            let Some(question) = saved_question(item.get("question")) else { continue };
            let paper_ids = identity_ids(item.get("paperIds"));
            let papers_line = paper_line(papers, item.get("paperIds"));
            rows.push(row(ResultKind::Study, &question, &papers_line, &stamp(item.get("createdAt")), id, &paper_ids, &format!("{question} {papers_line}")));
        }
    }
    rows.sort_by(|left, right| right.created_at.cmp(&left.created_at).then_with(|| left.open_id.cmp(&right.open_id)).then_with(|| kind_order(left.kind).cmp(&kind_order(right.kind))));
    rows
}

pub(crate) fn paper_results(rows: &[ResultRow], paper_id: &str) -> Vec<ResultRow> {
    rows.iter().filter(|row| row.paper_ids.iter().any(|id| id == paper_id)).cloned().collect()
}

/// A result opened from the paper's own records stays with that paper.
pub(crate) fn history_keeps_the_paper(from_paper: bool) -> bool {
    from_paper
}

/// The open result stays selected while it is still listed. Otherwise the first visible row is selected.
pub(crate) fn shown_result<'a>(rows: &'a [ResultRow], kind: Option<ResultKind>, open_id: &str) -> Option<&'a ResultRow> {
    rows.iter().find(|row| Some(row.kind) == kind && row.open_id == open_id).or_else(|| rows.first())
}

pub(crate) fn visible_results(rows: &[ResultRow], query: &str, kind: Option<ResultKind>) -> Vec<ResultRow> {
    let query: String = query.trim().chars().take(200).collect::<String>().to_lowercase();
    rows.iter().filter(|row| kind.is_none_or(|selected| row.kind == selected) && (query.is_empty() || row.search.contains(&query))).cloned().collect()
}

pub(crate) fn result_day(created_at: &str) -> Option<&str> {
    let day = created_at.get(..10)?;
    let bytes = day.as_bytes();
    (bytes.len() == 10 && bytes[4] == b'-' && bytes[7] == b'-' && bytes.iter().enumerate().all(|(index, byte)| matches!(index, 4 | 7) || byte.is_ascii_digit())).then_some(day)
}

/// A result day reads as “Dec 12, 2026” or “2026年12月12日”. An impossible day stays undated.
pub(crate) fn result_day_label(created_at: &str, chinese: bool) -> Option<String> {
    let day = result_day(created_at)?;
    let year: u16 = day[..4].parse().ok()?;
    let month: u8 = day[5..7].parse().ok()?;
    let date: u8 = day[8..10].parse().ok()?;
    if !calendar_day(year, month, date) {
        return None;
    }
    Some(if chinese {
        format!("{year}年{month}月{date}日")
    } else {
        const MONTHS: [&str; 12] = ["Jan", "Feb", "Mar", "Apr", "May", "Jun", "Jul", "Aug", "Sep", "Oct", "Nov", "Dec"];
        format!("{} {date}, {year}", MONTHS[usize::from(month - 1)])
    })
}

fn calendar_day(year: u16, month: u8, day: u8) -> bool {
    let leap = year % 4 == 0 && (year % 100 != 0 || year % 400 == 0);
    let limit = match month {
        1 | 3 | 5 | 7 | 8 | 10 | 12 => 31,
        4 | 6 | 9 | 11 => 30,
        2 if leap => 29,
        2 => 28,
        _ => return false,
    };
    (1..=limit).contains(&day)
}

pub(crate) fn instant_label(stamp: &str, chinese: bool) -> String {
    match (result_day_label(stamp, chinese), result_time(stamp)) {
        (Some(day), Some(time)) => format!("{day} {time}"),
        (Some(day), None) => day,
        _ => stamp.to_string(),
    }
}

pub(crate) fn result_time(created_at: &str) -> Option<&str> {
    let time = created_at.get(11..16)?;
    let bytes = time.as_bytes();
    (created_at.as_bytes().get(10) == Some(&b'T') && bytes[2] == b':' && bytes.iter().enumerate().all(|(index, byte)| index == 2 || byte.is_ascii_digit())).then_some(time)
}

pub(crate) fn result_groups(rows: &[ResultRow]) -> Vec<(Option<&str>, &[ResultRow])> {
    let mut groups = Vec::new();
    let mut start = 0;
    while start < rows.len() {
        let day = result_day(&rows[start].created_at);
        let mut end = start + 1;
        while end < rows.len() && result_day(&rows[end].created_at) == day {
            end += 1;
        }
        groups.push((day, &rows[start..end]));
        start = end;
    }
    groups
}

/// A result card leads with the question. A saved report keeps its question, not the report title.
pub(crate) fn result_question(row: &ResultRow) -> &str {
    match row.kind {
        ResultKind::Report if !row.detail.is_empty() => row.detail.as_str(),
        _ => row.title.as_str(),
    }
}

pub(crate) fn result_status_key(kind: ResultKind) -> &'static str {
    match kind {
        ResultKind::Report => "paper.results.report",
        ResultKind::Question => "paper.results.question",
        ResultKind::Study => "paper.results.study",
    }
}

pub(crate) fn result_filter_key(kind: Option<ResultKind>) -> &'static str {
    kind.map(result_status_key).unwrap_or("paper.results.all")
}

pub(crate) fn result_caption(detail: &str, papers: &[PaperRecord], ids: &[String]) -> String {
    let mut titles = Vec::new();
    for id in ids.iter().take(8) {
        let Some(title) = papers.iter().find(|paper| &paper.id == id).map(|paper| paper.title.clone()) else { continue };
        if !titles.iter().any(|saved: &String| saved == &title) {
            titles.push(title);
        }
    }
    let titles = titles.join(" / ");
    if detail.is_empty() || detail == titles {
        titles
    } else if titles.is_empty() {
        detail.to_string()
    } else {
        format!("{detail} · {titles}")
    }
}

#[derive(Clone)]
struct ReportLink {
    id: String,
    title: String,
    intent_id: String,
    created_at: String,
}

fn report_links(reports: Option<&Value>) -> Vec<ReportLink> {
    let Some(items) = reports.and_then(Value::as_array) else { return Vec::new() };
    let mut links = Vec::new();
    for item in items {
        let Some(id) = item.get("id").and_then(Value::as_str).filter(|id| is_identity(id)) else { continue };
        let Some(intent_id) = item.get("intentId").and_then(Value::as_str).filter(|id| is_identity(id)) else { continue };
        let Some(title) = clip_text(item.get("title")) else { continue };
        if links.iter().any(|saved: &ReportLink| saved.id == id) {
            continue;
        }
        links.push(ReportLink { id: id.to_string(), title, intent_id: intent_id.to_string(), created_at: stamp(item.get("createdAt")) });
    }
    links
}

fn row(kind: ResultKind, title: &str, detail: &str, created_at: &str, open_id: &str, paper_ids: &[String], search: &str) -> ResultRow {
    ResultRow { kind, title: title.to_string(), detail: detail.to_string(), created_at: created_at.to_string(), open_id: open_id.to_string(), paper_ids: paper_ids.to_vec(), search: search.to_lowercase() }
}

fn identity_ids(value: Option<&Value>) -> Vec<String> {
    let Some(items) = value.and_then(Value::as_array) else { return Vec::new() };
    let mut ids = Vec::new();
    for item in items.iter().take(32) {
        let Some(id) = item.as_str().filter(|id| is_identity(id)) else { continue };
        if !ids.iter().any(|saved: &String| saved == id) {
            ids.push(id.to_string());
        }
    }
    ids
}

fn paper_line(papers: &[PaperRecord], ids: Option<&Value>) -> String {
    let Some(items) = ids.and_then(Value::as_array) else { return String::new() };
    let mut titles = Vec::new();
    for item in items.iter().take(8) {
        let Some(id) = item.as_str().filter(|id| is_identity(id)) else { continue };
        let Some(title) = papers.iter().find(|paper| paper.id == id).map(|paper| paper.title.clone()) else { continue };
        if !titles.iter().any(|saved: &String| saved == &title) {
            titles.push(title);
        }
    }
    titles.join(" / ")
}

fn clip_text(value: Option<&Value>) -> Option<String> {
    value.and_then(Value::as_str).map(str::trim).filter(|text| !text.is_empty() && text.chars().count() <= 1000 && !text.chars().any(char::is_control)).map(str::to_string)
}

fn stamp(value: Option<&Value>) -> String {
    value.and_then(Value::as_str).filter(|text| text.len() <= 40 && !text.chars().any(|character| character.is_control() || character.is_whitespace())).unwrap_or("").to_string()
}

fn kind_order(kind: ResultKind) -> u8 {
    match kind {
        ResultKind::Report => 0,
        ResultKind::Question => 1,
        ResultKind::Study => 2,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    fn paper(id: &str, title: &str) -> PaperRecord {
        PaperRecord {
            id: id.to_string(),
            title: title.into(),
            source: "alphaxiv".into(),
            source_id: String::new(),
            authors: Vec::new(),
            fetched_at: String::new(),
            content_kind: String::new(),
            resource_kind: None,
            content: None,
            url: String::new(),
            arxiv_url: String::new(),
            full_text_url: String::new(),
            metadata_url: String::new(),
            content_digest: String::new(),
            limitation: String::new(),
            has_saved_text: false,
            has_cached_pdf: false,
            has_searchable_pdf: false,
            pdf_url: None,
        }
    }

    #[test]
    fn searches_a_report_linked_to_the_forty_first_saved_question() {
        let intents = json!((1_u32..=41).map(|number| json!({
            "id": format!("{number:064x}"), "question": format!("Question {number}")
        })).collect::<Vec<_>>());
        let report_id = "ab".repeat(32);
        let reports = json!([{ "id": report_id, "intentId": format!("{:064x}", 41_u32), "title": "Saved evidence" }]);
        let rows = index_results(&[], Some(&intents), Some(&reports), None);
        let matches = visible_results(&rows, "Saved evidence", Some(ResultKind::Report));
        assert_eq!(matches.len(), 1);
        assert_eq!(matches[0].open_id, report_id);
    }

    #[test]
    fn research_results_keep_reports_questions_and_unfinished_studies() {
        let paper_id = "ab".repeat(32);
        let intent = "cd".repeat(32);
        let report = "ef".repeat(32);
        let other = "12".repeat(32);
        let study = "34".repeat(32);
        let finished = "56".repeat(32);
        let papers = vec![paper(&paper_id, "Attention")];
        let rows = index_results(
            &papers,
            Some(&json!([
                {"id": intent, "question": "Which conditions matter?", "paperIds": [paper_id], "createdAt": "2026-12-01T00:00:00Z"},
                {"id": other, "question": "What is missing?", "createdAt": "2026-11-01T00:00:00Z"}
            ])),
            Some(&json!([
                {"id": report, "title": "Notes", "intentId": intent, "createdAt": "2026-12-02T00:00:00Z"},
                {"id": other, "title": "Orphan", "createdAt": "2026-12-03T00:00:00Z"}
            ])),
            Some(&json!([
                {"id": study, "question": "Still running", "paperIds": [paper_id], "createdAt": "2026-12-04T00:00:00Z"},
                {"id": finished, "question": "Done", "reportId": report, "createdAt": "2026-12-05T00:00:00Z"}
            ])),
        );
        assert_eq!(rows.iter().map(|row| (row.kind, row.title.as_str())).collect::<Vec<_>>(), vec![
            (ResultKind::Study, "Still running"),
            (ResultKind::Report, "Notes"),
            (ResultKind::Question, "What is missing?"),
        ]);
        assert_eq!(rows[1].detail, "Which conditions matter?");
        assert_eq!(result_question(&rows[1]), "Which conditions matter?");
        assert_eq!(result_status_key(rows[1].kind), "paper.results.report");
        assert_eq!(result_question(&rows[0]), "Still running");
        assert_eq!(result_status_key(ResultKind::Study), "paper.results.study");
        assert_eq!(result_question(&rows[2]), "What is missing?");
        assert_eq!(result_filter_key(None), "paper.results.all");
        assert_eq!(result_caption("", &papers, &rows[1].paper_ids), "Attention");
        assert_eq!(rows[1].open_id, report);
        assert_eq!(visible_results(&rows, " attention ", None).iter().map(|row| row.title.as_str()).collect::<Vec<_>>(), vec!["Still running", "Notes"]);
        assert_eq!(visible_results(&rows, "notes", Some(ResultKind::Report)).len(), 1);
        assert!(visible_results(&rows, "notes", Some(ResultKind::Study)).is_empty());
        assert!(visible_results(&rows, "orphan", None).is_empty());
        assert_eq!(paper_results(&rows, &paper_id).iter().map(|row| row.title.as_str()).collect::<Vec<_>>(), vec!["Still running", "Notes"]);
        assert!(paper_results(&rows, &other).is_empty());
        assert_eq!(result_day("2026-12-02T03:04:00Z"), Some("2026-12-02"));
        assert_eq!(result_day_label("2026-12-02T03:04:00Z", false).as_deref(), Some("Dec 2, 2026"));
        assert_eq!(result_day_label("2026-12-02", true).as_deref(), Some("2026年12月2日"));
        assert_eq!(instant_label("2026-12-02T04:00:00", false), "Dec 2, 2026 04:00");
        assert_eq!(instant_label("2026-12-02T04:00:00", true), "2026年12月2日 04:00");
        assert!(result_day_label("2026-02-31", false).is_none());
        assert!(result_day_label("2024-02-29", false).is_some());
        assert_eq!(result_time("2026-12-02T03:04:00Z"), Some("03:04"));
        assert!(result_day("2026-12-02").is_some());
        assert!(result_time("2026-12-02").is_none());
        assert!(result_day("not-a-date").is_none());
        let groups = result_groups(&rows);
        assert_eq!(groups.iter().map(|(day, items)| (*day, items[0].title.as_str())).collect::<Vec<_>>(), vec![(Some("2026-12-04"), "Still running"), (Some("2026-12-02"), "Notes"), (Some("2026-11-01"), "What is missing?")]);
        assert!(history_keeps_the_paper(true));
        assert!(!history_keeps_the_paper(false));
        assert_eq!(shown_result(&rows, Some(ResultKind::Report), &report).map(|row| row.title.as_str()), Some("Notes"));
        assert_eq!(shown_result(&rows, Some(ResultKind::Question), &report).map(|row| row.title.as_str()), Some("Still running"));
        assert!(shown_result(&[], Some(ResultKind::Study), &study).is_none());
        assert_eq!(result_caption(&rows[1].detail, &papers, &rows[1].paper_ids), "Which conditions matter? · Attention");
        assert_eq!(result_caption(&rows[0].detail, &papers, &rows[0].paper_ids), "Attention");
        assert!(result_caption("", &papers, &[]).is_empty());
    }
}
