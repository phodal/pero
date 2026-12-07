use crate::{
    apps::Apps,
    project_resources::{DataAvailability, DataDataset},
};
use pero_contracts::{
    project_ontology::{
        self, AgentRequest, AlignRequest, Assertion, BrowseRequest, Evidence, EvidenceSource,
        review::{Act, Actor, AlignTarget, AssertionEnd},
    },
    research_project::{ProjectResourceRef, ResearchProject},
};
use pero_runtime::{project_ontology::ProjectOntologies, settings::load_research_projects};
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use sha2::{Digest, Sha256};
use std::{
    io::Read,
    path::Path,
    time::{Duration, SystemTime, UNIX_EPOCH},
};

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct PaperRange<'a> {
    paper_id: &'a str,
    paper_revision: &'a str,
    document_id: Option<&'a str>,
    file_digest: Option<&'a str>,
    page: u32,
    start_line: u32,
    end_line: Option<u32>,
}

#[derive(Deserialize, Serialize)]
struct NumberedLine {
    line: u32,
    text: String,
}

#[derive(Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
struct PaperPage {
    #[serde(flatten)]
    evidence: Evidence,
    lines: Vec<NumberedLine>,
    next_line: Option<u32>,
    #[serde(default)]
    truncated_line: bool,
}

pub(crate) fn saved_project(settings: &Path, project_id: &str) -> Result<ResearchProject, String> {
    load_research_projects(settings)
        .map_err(|error| error.to_string())?
        .research_projects
        .into_iter()
        .find(|project| project.id == project_id)
        .ok_or("Select an existing Research Project".into())
}

fn view(
    store: &ProjectOntologies,
    project: &ResearchProject,
    recent: Option<usize>,
) -> Result<Value, String> {
    let ontology = store.read(project).map_err(|error| error.to_string())?;
    let assertions = ontology.views();
    let count = assertions.len();
    let start = recent.map_or(0, |limit| count.saturating_sub(limit));
    Ok(json!({
        "project": {"id":project.id, "title":project.title},
        "ontology":project_ontology::schema(),
        "assertions":&assertions[start..],
        "assertionCount":count,
        "objects":&ontology.objects,
        "invalidRecords":ontology.fold().invalid,
        "revision":ontology.revision(),
        "papers":project.resources.iter().filter(|source|source.app=="paper-agent" && source.kind=="paper").collect::<Vec<_>>(),
    }))
}

fn now_ms() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default()
        .as_millis() as u64
}

/// Owner facts for one App object, read only while the Project still links it.
#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
struct OwnerView {
    /// Stable owner identity with the revision this view describes.
    reference: ProjectResourceRef,
    linked_revision: Option<String>,
    location: Option<String>,
    name: Option<String>,
    sha256: Option<String>,
    availability: Option<DataAvailability>,
    archived: bool,
    error: Option<String>,
}

fn owner_view(
    project: &ResearchProject,
    reference: &ProjectResourceRef,
    catalog: &Result<Vec<DataDataset>, String>,
) -> OwnerView {
    let linked =
        project_ontology::linked_resource(project, &reference.app, &reference.kind, &reference.id);
    let mut view = OwnerView {
        reference: reference.clone(),
        linked_revision: linked.map(|item| item.revision.clone()),
        location: None,
        name: None,
        sha256: None,
        availability: None,
        archived: false,
        error: None,
    };
    if linked.is_none() {
        return view;
    }
    view.location = reference.data_version_location();
    let dataset = catalog.as_ref().map_err(Clone::clone).and_then(|datasets| {
        datasets
            .iter()
            .find(|item| item.dataset_id == reference.id)
            .ok_or("Data no longer lists this dataset".into())
    });
    match dataset {
        Err(error) => view.error = Some(error),
        Ok(dataset) => {
            view.name = Some(dataset.name.clone());
            view.archived = dataset.archived;
            match dataset
                .versions
                .iter()
                .find(|version| version.version_id == reference.revision)
            {
                Some(version) => {
                    view.sha256 = Some(version.sha256.clone());
                    view.availability = Some(version.availability);
                }
                None => view.error = Some("Data no longer lists this dataset version".into()),
            }
        }
    }
    view
}

/// The new object's owner must be linked to this Project; its revision comes from that link.
fn align_target(
    project: &ResearchProject,
    request: AlignRequest,
    new_id: String,
) -> Result<AlignTarget, &'static str> {
    Ok(match request {
        AlignRequest::Existing { object_id } => AlignTarget::Existing(object_id),
        AlignRequest::New { label, owner } => AlignTarget::New {
            id: new_id,
            label,
            owner: owner
                .map(|choice| {
                    project_ontology::linked_resource(
                        project,
                        &choice.app,
                        &choice.kind,
                        &choice.id,
                    )
                    .cloned()
                    .ok_or("Link this App object to the Project before aligning to it")
                })
                .transpose()?,
        },
    })
}

fn new_object_id(project: &str) -> String {
    let nanos = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default()
        .as_nanos();
    let digest = Sha256::digest(format!("{project}:{}:{nanos}", std::process::id()));
    format!("obj-{}", &format!("{digest:x}")[..32])
}

pub(crate) fn browse(apps: &Apps, request: BrowseRequest) -> Result<Value, String> {
    let (settings, lock) = apps.ontology_context()?;
    let guard = lock.lock().map_err(|error| error.to_string())?;
    let store = ProjectOntologies::new(settings);
    let act = |reason| Act {
        actor: Actor::LocalProfile,
        at_ms: now_ms(),
        reason,
    };
    let failed = |error: std::io::Error| error.to_string();
    match request {
        BrowseRequest::View { project_id } => {
            view(&store, &saved_project(settings, &project_id)?, None)
        }
        BrowseRequest::Object { project_id, key } => {
            let project = saved_project(settings, &project_id)?;
            let ontology = store.read(&project).map_err(|error| error.to_string())?;
            let page = ontology.page(&key)?;
            let owner = page.object.and_then(|object| object.owner.clone());
            let choices: Vec<ProjectResourceRef> =
                match (page.object, page.concept_type.owner_kind()) {
                    (None, Some((app, kind))) => project
                        .resources
                        .iter()
                        .filter(|item| item.app == app && item.kind == kind)
                        .cloned()
                        .collect(),
                    _ => Vec::new(),
                };
            let mut value = json!(page);
            drop(guard);
            let linked = owner.as_ref().is_some_and(|item| {
                project_ontology::linked_resource(&project, &item.app, &item.kind, &item.id)
                    .is_some()
            });
            let catalog = if linked || !choices.is_empty() {
                apps.data_research_versions()
            } else {
                Ok(Vec::new())
            };
            value["owner"] = json!(owner.map(|item| owner_view(&project, &item, &catalog)));
            value["ownerChoices"] = json!(
                choices
                    .iter()
                    .map(|item| owner_view(&project, item, &catalog))
                    .collect::<Vec<_>>()
            );
            Ok(value)
        }
        BrowseRequest::Review {
            project_id,
            assertion_id,
            choice,
            reason,
        } => {
            let project = saved_project(settings, &project_id)?;
            store
                .update(&project, |ontology| {
                    ontology
                        .review(&assertion_id, choice, act(reason))
                        .map(|_| ())
                })
                .map_err(failed)?;
            view(&store, &project, None)
        }
        BrowseRequest::Unlink {
            project_id,
            assertion_id,
            end,
            reason,
        } => {
            let project = saved_project(settings, &project_id)?;
            let end = AssertionEnd { assertion_id, end };
            store
                .update(&project, |ontology| {
                    ontology.unlink(&end, act(reason)).map(|_| ())
                })
                .map_err(failed)?;
            view(&store, &project, None)
        }
        BrowseRequest::Align {
            project_id,
            ends,
            target,
            reason,
        } => {
            let project = saved_project(settings, &project_id)?;
            let target = align_target(&project, target, new_object_id(&project.id))?;
            store
                .update(&project, |ontology| {
                    ontology.align(&ends, target, act(reason)).map(|_| ())
                })
                .map_err(failed)?;
            view(&store, &project, None)
        }
    }
}

pub(crate) fn agent(apps: &Apps, project_id: &str, request: AgentRequest) -> Result<Value, String> {
    let (settings, lock) = apps.ontology_context()?;
    let store = ProjectOntologies::new(settings);
    let project = saved_project(settings, project_id)?;
    match request {
        AgentRequest::List {} => {
            let _guard = lock.lock().map_err(|error| error.to_string())?;
            view(&store, &project, Some(24))
        }
        AgentRequest::Page {
            paper_id,
            page,
            start_line,
        } => {
            let linked = project_ontology::linked_paper(&project, &paper_id)?;
            let input = paper_range(linked, page, start_line.unwrap_or(1));
            let page = read_paper(apps, &input)?;
            Ok(json!(page))
        }
        AgentRequest::Propose {
            paper_id,
            document_id,
            file_digest,
            page,
            start_line,
            end_line,
            triple,
        } => {
            let linked = project_ontology::linked_paper(&project, &paper_id)?;
            let input = PaperRange {
                document_id: Some(&document_id),
                file_digest: Some(&file_digest),
                end_line: Some(end_line),
                ..paper_range(linked, page, start_line)
            };
            let evidence = read_paper(apps, &input)?.evidence;
            let version = project_ontology::VERSION;
            let identity = serde_json::to_vec(&(&project.id, version, &triple, &evidence.source))
                .map_err(|error| error.to_string())?;
            let assertion = Assertion {
                id: format!("{:x}", Sha256::digest(identity)),
                ontology_version: version,
                triple,
                evidence,
                legacy_decision: None,
            };
            let _guard = lock.lock().map_err(|error| error.to_string())?;
            let current = saved_project(settings, project_id)?;
            if project_ontology::linked_paper(&current, &paper_id)? != linked {
                return Err("The linked Paper revision changed. Read it again before proposing an assertion.".into());
            }
            Ok(json!(
                store
                    .update(&current, |ontology| ontology.propose(assertion).cloned())
                    .map_err(|error| error.to_string())?
            ))
        }
    }
}

fn paper_range(reference: &ProjectResourceRef, page: u32, start_line: u32) -> PaperRange<'_> {
    PaperRange {
        paper_id: &reference.id,
        paper_revision: &reference.revision,
        document_id: None,
        file_digest: None,
        page,
        start_line,
        end_line: None,
    }
}

fn read_paper(apps: &Apps, input: &PaperRange<'_>) -> Result<PaperPage, String> {
    let (backend, _) = apps.paper_research_access()?;
    let response = reqwest::blocking::Client::builder()
        .no_proxy()
        .redirect(reqwest::redirect::Policy::none())
        .timeout(Duration::from_secs(8))
        .build()
        .map_err(|error| error.to_string())?
        .post(format!("{}/internal/research-pdf-lines", backend.url))
        .header("X-Pero-App-Token", &backend.token)
        .header("X-Pero-Research-Internal", "1")
        .json(input)
        .send()
        .map_err(|error| error.to_string())?;
    let status = response.status();
    let mut bytes = Vec::new();
    response
        .take(64 * 1024 + 1)
        .read_to_end(&mut bytes)
        .map_err(|error| error.to_string())?;
    if bytes.len() > 64 * 1024 {
        return Err("Paper returned too much evidence for one read".into());
    }
    if !status.is_success() {
        let error = serde_json::from_slice::<Value>(&bytes).ok();
        return Err(error
            .as_ref()
            .and_then(|value| value["detail"].as_str())
            .unwrap_or("The saved Paper evidence is unavailable")
            .into());
    }
    let page: PaperPage = serde_json::from_slice(&bytes).map_err(|error| error.to_string())?;
    let EvidenceSource::Paper {
        paper_id,
        paper_revision,
        document_id,
        file_digest,
        page: number,
        start_line,
        end_line,
    } = &page.evidence.source else {
        return Err("Paper did not return PDF evidence".into());
    };
    if paper_id != input.paper_id
        || paper_revision != input.paper_revision
        || *number != input.page
        || *start_line != input.start_line
        || input.end_line.is_some_and(|line| line != *end_line)
        || input.document_id.is_some_and(|id| id != document_id)
        || input
            .file_digest
            .is_some_and(|digest| digest != file_digest)
    {
        return Err("Paper did not return the requested source revision and range".into());
    }
    Ok(page)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::project_resources::DataVersion;
    use pero_contracts::project_ontology::OwnerChoice;

    fn dataset(id: char, version: char) -> ProjectResourceRef {
        ProjectResourceRef::new(
            "data".into(),
            "dataset".into(),
            format!("ds-{}", id.to_string().repeat(32)),
            version.to_string().repeat(32),
        )
        .unwrap()
    }

    fn project(id: &str, resources: Vec<ProjectResourceRef>) -> ResearchProject {
        ResearchProject {
            resources,
            ..ResearchProject::new(id.into(), "Project".into(), String::new(), None).unwrap()
        }
    }

    fn catalog() -> Result<Vec<DataDataset>, String> {
        Ok(vec![DataDataset {
            dataset_id: dataset('1', 'a').id,
            name: "Measurements".into(),
            archived: false,
            versions: [
                ('a', DataAvailability::Present),
                ('b', DataAvailability::Changed),
            ]
            .map(|(version, availability)| DataVersion {
                version_id: version.to_string().repeat(32),
                sha256: version.to_string().repeat(64),
                availability,
            })
            .into(),
        }])
    }

    #[test]
    fn owner_attributes_follow_the_frozen_version_and_the_projects_link() {
        let linked = project("p", vec![dataset('1', 'b'), dataset('2', 'a')]);
        let elsewhere = project("other", vec![]);
        let measurements = Some("Measurements");
        for (project, reference, catalog, name, sha256, linked_revision, error) in [
            (
                &linked,
                dataset('1', 'a'),
                catalog(),
                measurements,
                Some("a".repeat(64)),
                Some("b".repeat(32)),
                None,
            ),
            (
                &elsewhere,
                dataset('1', 'a'),
                catalog(),
                None,
                None,
                None,
                None,
            ),
            (
                &linked,
                dataset('1', 'c'),
                catalog(),
                measurements,
                None,
                Some("b".repeat(32)),
                Some("Data no longer lists this dataset version"),
            ),
            (
                &linked,
                dataset('2', 'a'),
                catalog(),
                None,
                None,
                Some("a".repeat(32)),
                Some("Data no longer lists this dataset"),
            ),
            (
                &linked,
                dataset('1', 'a'),
                Err("Data is disabled".into()),
                None,
                None,
                Some("b".repeat(32)),
                Some("Data is disabled"),
            ),
        ] {
            let view = owner_view(project, &reference, &catalog);
            assert_eq!(
                (
                    view.name.as_deref(),
                    view.sha256,
                    view.linked_revision,
                    view.error.as_deref()
                ),
                (name, sha256, linked_revision, error)
            );
            assert_eq!(view.location.is_some(), project.id == "p");
        }
    }

    #[test]
    fn the_view_lists_saved_records_the_fold_cannot_apply() {
        let home = std::env::temp_dir().join(format!("pero-host-ontology-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&home);
        let store = ProjectOntologies::new(&home.join("settings.json"));
        let project = project("p", vec![]);
        store
            .update(&project, |ontology| {
                ontology.history.push(
                    serde_json::from_value(json!({
                        "assertionId":"gone","action":{"kind":"accept"},
                        "actor":{"kind":"local_profile"},"atMs":1,"reason":"Edited"
                    }))
                    .unwrap(),
                );
                Ok(())
            })
            .unwrap();
        assert_eq!(
            view(&store, &project, None).unwrap()["invalidRecords"],
            json!([{
                "index":0,"assertionId":"gone",
                "error":"The record names an assertion this Project does not have"
            }])
        );
        std::fs::remove_dir_all(home).unwrap();
    }

    #[test]
    fn a_new_object_owner_must_be_linked_to_this_project() {
        let first = project("first", vec![dataset('1', 'b')]);
        let second = project("second", vec![dataset('2', 'a')]);
        let choice = |id: char| AlignRequest::New {
            label: "Measurements".into(),
            owner: Some(OwnerChoice {
                app: "data".into(),
                kind: "dataset".into(),
                id: format!("ds-{}", id.to_string().repeat(32)),
            }),
        };
        let AlignTarget::New { owner, .. } =
            align_target(&first, choice('1'), "obj-new".into()).unwrap()
        else {
            panic!("Expected a new object")
        };
        assert_eq!(owner, Some(dataset('1', 'b')));
        for (project, id) in [(&first, '2'), (&second, '1'), (&first, '9')] {
            assert_eq!(
                align_target(project, choice(id), "obj-new".into()).err(),
                Some("Link this App object to the Project before aligning to it")
            );
        }
    }
}
