//! One review row for a paper and the files that name the same work and revision.
use super::model::ImportResource;

#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct ImportGroup {
    pub key: String,
    pub primary_id: String,
    pub member_ids: Vec<String>,
}

impl ImportGroup {
    pub(crate) fn html_id<'a>(&self, resources: &'a [ImportResource]) -> Option<&'a str> {
        let order = std::iter::once(self.primary_id.as_str()).chain(self.member_ids.iter().map(String::as_str));
        for id in order {
            if let Some(resource) = resources.iter().find(|resource| resource.id == id && resource.html) {
                return Some(resource.id.as_str());
            }
        }
        None
    }
}

pub(crate) fn selected_group_count(groups: &[ImportGroup], selected: &[String]) -> (usize, usize) {
    let chosen = groups.iter().filter(|group| group.member_ids.iter().any(|id| selected.iter().any(|saved| saved == id))).count();
    (chosen, groups.len())
}

pub(crate) fn group_import_resources(resources: &[ImportResource]) -> Vec<ImportGroup> {
    let mut buckets: Vec<(String, Vec<usize>)> = Vec::new();
    for (index, resource) in resources.iter().enumerate() {
        let key = group_key(resource);
        if let Some((_, members)) = buckets.iter_mut().find(|(saved, _)| saved == &key) {
            members.push(index);
        } else {
            buckets.push((key, vec![index]));
        }
    }
    buckets
        .into_iter()
        .map(|(key, members)| {
            let primary = members.iter().copied().find(|index| resources[*index].kind == "paper").or_else(|| members.iter().copied().find(|index| resources[*index].kind == "pdf_candidate")).unwrap_or(members[0]);
            ImportGroup { key, primary_id: resources[primary].id.clone(), member_ids: members.into_iter().map(|index| resources[index].id.clone()).collect() }
        })
        .collect()
}

fn group_key(resource: &ImportResource) -> String {
    let grouped = matches!(resource.kind.as_str(), "paper" | "pdf_candidate" | "source_archive");
    if grouped && !resource.work.is_empty() && !resource.revision.is_empty() {
        format!("work:{}:{}", resource.work, resource.revision)
    } else {
        format!("resource:{}", resource.id)
    }
}

#[cfg(test)]
mod tests {
    use super::super::model::{parse_import_draft, ImportStatus};
    use super::*;
    use serde_json::json;

    #[test]
    fn import_groups_keep_one_row_for_the_same_work_and_revision() {
        let paper = "a".repeat(64);
        let pdf = "b".repeat(64);
        let source = "d".repeat(64);
        let zip = "e".repeat(64);
        let other = "f".repeat(64);
        let draft = parse_import_draft(json!({"id": paper, "seedUrl": "https://arxiv.org/abs/1706.03762", "status": "ready", "resources": [
            {"id": paper, "kind": "paper", "title": "Attention", "url": "https://arxiv.org/abs/1706.03762v1", "revision": "v1", "workIdentity": "arxiv:1706.03762"},
            {"id": pdf, "kind": "pdf_candidate", "title": "PDF", "url": "https://arxiv.org/pdf/1706.03762v1", "revision": "v1", "workIdentity": "arxiv:1706.03762"},
            {"id": source, "kind": "source_archive", "title": "TeX", "url": "https://arxiv.org/src/1706.03762v1", "revision": "v1", "workIdentity": "arxiv:1706.03762"},
            {"id": zip, "kind": "source_archive", "title": "Zip", "url": "https://example.invalid/source.zip"},
            {"id": other, "kind": "pdf_candidate", "title": "Other", "url": "https://example.invalid/other.pdf", "revision": "v1", "workIdentity": "doi:10.0000/other"}
        ]}).to_string().as_bytes()).unwrap();
        assert_eq!(draft.status, ImportStatus::Ready);
        assert_eq!(draft.resources[0].work, "arxiv:1706.03762");
        let groups = group_import_resources(&draft.resources);
        assert_eq!(groups.len(), 3);
        assert_eq!(groups[0].primary_id, paper);
        assert_eq!(groups[0].member_ids, vec![paper.clone(), pdf.clone(), source.clone()]);
        assert_eq!(groups[0].html_id(&draft.resources), Some(paper.as_str()));
        assert_eq!(groups[1].member_ids, vec![zip.clone()]);
        assert_eq!(groups[1].html_id(&draft.resources), None);
        assert_eq!(groups[2].primary_id, other);
        assert_eq!(groups[2].member_ids, vec![other.clone()]);
        assert_eq!(selected_group_count(&groups, &[paper.clone()]), (1, 3));
        assert_eq!(selected_group_count(&groups, &[]), (0, 3));
        assert_eq!(selected_group_count(&groups, &[paper, zip, other]), (3, 3));
    }
}
