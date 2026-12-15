//! Research already connected to one library paper.
use super::model::{Favorite, LibrarySnapshot, NamedRecord, ResearchQuestion};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum RelatedKind {
    Study,
    Progress,
    Discovery,
    Favorite,
}

impl RelatedKind {
    pub(crate) fn key(self) -> &'static str {
        match self {
            Self::Study => "paper.related.study",
            Self::Progress => "paper.related.progress",
            Self::Discovery => "paper.related.discovery",
            Self::Favorite => "paper.related.favorite",
        }
    }

    pub(crate) fn opens_reader(self) -> bool {
        matches!(self, Self::Study | Self::Progress)
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct RelatedWork {
    pub id: String,
    pub title: String,
    pub kind: RelatedKind,
    pub detail: String,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum InspectorPane {
    Overview,
    Notes,
    Related,
    Workspace,
}

impl InspectorPane {
    pub(crate) fn key(self) -> &'static str {
        match self {
            Self::Overview => "paper.inspector.overview",
            Self::Notes => "paper.inspector.notes",
            Self::Related => "paper.inspector.related",
            Self::Workspace => "paper.inspector.workspace",
        }
    }

    pub(crate) const ALL: [Self; 4] = [Self::Overview, Self::Notes, Self::Related, Self::Workspace];
}

/// Choosing another paper returns the inspector to Overview. The same paper keeps the open tab.
pub(crate) fn shown_inspector_pane(previous: &str, next: &str, current: InspectorPane) -> InspectorPane {
    if !next.is_empty() && previous == next { current } else { InspectorPane::Overview }
}

pub(crate) fn workspace_study_count(library: &LibrarySnapshot, paper_id: &str) -> usize {
    if paper_id.is_empty() {
        return 0;
    }
    let studies = library.studies.iter().filter(|study| study.links.iter().any(|id| id == paper_id)).count();
    let questions = library.questions.iter().filter(|question| question.paper_ids.iter().any(|id| id == paper_id)).count();
    studies + questions
}

pub(crate) fn related_work(library: &LibrarySnapshot, paper_id: &str) -> Vec<RelatedWork> {
    if paper_id.is_empty() {
        return Vec::new();
    }
    let mut items = Vec::new();
    items.extend(linked(&library.studies, paper_id, RelatedKind::Study, false).into_iter().take(4));
    items.extend(questions(&library.questions, paper_id).into_iter().take(4));
    items.extend(linked(&library.discoveries, paper_id, RelatedKind::Discovery, true).into_iter().take(3));
    items.extend(favorites(&library.favorites, paper_id).into_iter().take(3));
    items
}

fn linked(records: &[NamedRecord], paper_id: &str, kind: RelatedKind, keep_detail: bool) -> Vec<RelatedWork> {
    records
        .iter()
        .filter(|record| record.links.iter().any(|link| link == paper_id))
        .map(|record| RelatedWork {
            id: record.id.clone(),
            title: record.title.clone(),
            kind,
            detail: if keep_detail { record.trailing.clone() } else { String::new() },
        })
        .collect()
}

fn questions(records: &[ResearchQuestion], paper_id: &str) -> Vec<RelatedWork> {
    records
        .iter()
        .filter(|question| question.paper_ids.iter().any(|id| id == paper_id))
        .map(|question| RelatedWork { id: question.id.clone(), title: question.question.clone(), kind: RelatedKind::Progress, detail: String::new() })
        .collect()
}

fn favorites(records: &[Favorite], paper_id: &str) -> Vec<RelatedWork> {
    records
        .iter()
        .filter(|favorite| favorite.seed_id == paper_id || favorite.work_id == paper_id)
        .map(|favorite| RelatedWork { id: favorite.id.clone(), title: favorite.title.clone(), kind: RelatedKind::Favorite, detail: String::new() })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::paper_workspace::model::parse_library;
    use serde_json::json;

    #[test]
    fn related_work_keeps_records_that_name_the_paper() {
        let id = "ab".repeat(32);
        let other = "cd".repeat(32);
        let library = parse_library(
            json!({
                "studies": [
                    {"id": id, "question": "What changed?", "paperIds": [id, "short", id]},
                    {"id": other, "question": "Elsewhere", "paperIds": [other]}
                ],
                "discoveries": [
                    {"id": id, "seedId": id, "seedTitle": "Attention", "relation": "citing"},
                    {"id": other, "seedId": other, "seedTitle": "Other", "relation": "related"}
                ],
                "favorites": [
                    {"id": id, "batchId": id, "seedId": id, "paper": {"id": "W12", "title": "Kept"}},
                    {"id": other, "batchId": other, "seedId": other, "paper": {"id": "W13", "title": "Other"}}
                ],
                "intents": [
                    {"id": id, "question": "Which conditions matter?", "paperIds": [id]},
                    {"id": other, "question": "Dropped", "paperIds": [other]}
                ]
            })
            .to_string()
            .as_bytes(),
        )
        .unwrap();
        let related = related_work(&library, &id);
        assert_eq!(
            related.iter().map(|item| (item.kind, item.title.as_str(), item.detail.as_str())).collect::<Vec<_>>(),
            vec![
                (RelatedKind::Study, "What changed?", ""),
                (RelatedKind::Progress, "Which conditions matter?", ""),
                (RelatedKind::Discovery, "Attention", "citing"),
                (RelatedKind::Favorite, "Kept", ""),
            ]
        );
        assert!(related_work(&library, &other)[0].kind == RelatedKind::Study);
        assert!(related_work(&library, "short").is_empty());
        assert_eq!(workspace_study_count(&library, &id), 2);
        assert_eq!(workspace_study_count(&library, &other), 2);
        assert_eq!(workspace_study_count(&library, "short"), 0);
        assert_eq!(workspace_study_count(&library, ""), 0);
        let studies: Vec<_> = (0..5).map(|index| json!({"id": id, "question": format!("Study {index}"), "paperIds": [id]})).collect();
        let many = parse_library(json!({"studies": studies, "intents": [{"id": id, "question": "Also counted", "paperIds": [id]}]}).to_string().as_bytes()).unwrap();
        assert_eq!(workspace_study_count(&many, &id), 6);
        assert_eq!(related_work(&many, &id).iter().filter(|item| item.kind == RelatedKind::Study).count(), 4);
        assert_eq!(shown_inspector_pane("a", "a", InspectorPane::Notes), InspectorPane::Notes);
        assert_eq!(shown_inspector_pane("a", "b", InspectorPane::Notes), InspectorPane::Overview);
        assert_eq!(shown_inspector_pane("a", "", InspectorPane::Workspace), InspectorPane::Overview);
    }
}
