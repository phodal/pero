use crate::apps::Apps;
use pero_contracts::{
    project_ontology::{self, AgentRequest, Assertion, BrowseRequest, Evidence, EvidenceSource},
    research_project::{ProjectResourceRef, ResearchProject},
};
use pero_runtime::{project_ontology::ProjectOntologies, settings::load_research_projects};
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use sha2::{Digest, Sha256};
use std::{io::Read, path::Path, time::Duration};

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

fn saved_project(settings: &Path, project_id: &str) -> Result<ResearchProject, String> {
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
    let count = ontology.assertions.len();
    let start = recent.map_or(0, |limit| count.saturating_sub(limit));
    Ok(json!({
        "project": {"id":project.id, "title":project.title},
        "ontology":project_ontology::schema(),
        "assertions":&ontology.assertions[start..],
        "assertionCount":count,
        "papers":project.resources.iter().filter(|source|source.app=="paper-agent" && source.kind=="paper").collect::<Vec<_>>(),
    }))
}

pub(crate) fn browse(apps: &Apps, request: BrowseRequest) -> Result<Value, String> {
    let (settings, lock) = apps.ontology_context()?;
    let _guard = lock.lock().map_err(|error| error.to_string())?;
    let store = ProjectOntologies::new(settings);
    match request {
        BrowseRequest::View { project_id } => {
            view(&store, &saved_project(settings, &project_id)?, None)
        }
        BrowseRequest::Review {
            project_id,
            assertion_id,
            decision,
        } => {
            let project = saved_project(settings, &project_id)?;
            let assertion = store
                .review(&project, &assertion_id, decision)
                .map_err(|error| error.to_string())?;
            Ok(json!(assertion))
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
                decision: None,
            };
            let _guard = lock.lock().map_err(|error| error.to_string())?;
            let current = saved_project(settings, project_id)?;
            if project_ontology::linked_paper(&current, &paper_id)? != linked {
                return Err("The linked Paper revision changed. Read it again before proposing an assertion.".into());
            }
            Ok(json!(
                store
                    .propose(&current, assertion)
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
    } = &page.evidence.source;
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
