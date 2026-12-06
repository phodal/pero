//! A Research Project owns typed assertions. Source Apps own the quoted originals.
pub mod object_page;
pub mod review;

use crate::research_project::{ProjectResourceRef, ResearchProject};
use review::{AssertionEnd, End, Reason, ReviewChoice, ReviewRecord};
use serde::{Deserialize, Serialize};

pub const VERSION: u32 = 1;

#[derive(Clone, Copy, Debug, Deserialize, Eq, Hash, PartialEq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum ConceptType {
    Study,
    Method,
    ResearchDomain,
    Dataset,
    Metric,
    Result,
}

impl ConceptType {
    /// The App object kind that can own an instance of this concept.
    pub fn owner_kind(self) -> Option<(&'static str, &'static str)> {
        matches!(self, Self::Dataset).then_some(("data", "dataset"))
    }
}

#[derive(Clone, Copy, Debug, Deserialize, Eq, Hash, PartialEq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Predicate {
    Uses,
    AppliesTo,
    Evaluates,
    ComparesWith,
    Reports,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Relation {
    pub predicate: Predicate,
    pub domain: &'static [ConceptType],
    pub range: &'static [ConceptType],
    pub same_type: bool,
}

use ConceptType::{Dataset, Method, Metric, ResearchDomain, Result as Finding, Study};
const CLASSES: &[ConceptType] = &[Study, Method, ResearchDomain, Dataset, Metric, Finding];
const STUDY_METHOD: &[ConceptType] = &[Study, Method];
const COMPARABLE: &[ConceptType] = &[Method, Dataset, Metric, Finding];
const RELATIONS: &[Relation] = &[
    Relation {
        predicate: Predicate::Uses,
        domain: STUDY_METHOD,
        range: &[Method, Dataset, Metric],
        same_type: false,
    },
    Relation {
        predicate: Predicate::AppliesTo,
        domain: STUDY_METHOD,
        range: &[ResearchDomain, Dataset],
        same_type: false,
    },
    Relation {
        predicate: Predicate::Evaluates,
        domain: STUDY_METHOD,
        range: &[Method, Finding, Metric],
        same_type: false,
    },
    Relation {
        predicate: Predicate::ComparesWith,
        domain: COMPARABLE,
        range: COMPARABLE,
        same_type: true,
    },
    Relation {
        predicate: Predicate::Reports,
        domain: &[Study],
        range: &[Finding, Metric],
        same_type: false,
    },
];

#[derive(Serialize)]
pub struct Schema {
    pub version: u32,
    pub classes: &'static [ConceptType],
    pub relations: &'static [Relation],
}

pub fn schema() -> Schema {
    Schema {
        version: VERSION,
        classes: CLASSES,
        relations: RELATIONS,
    }
}

#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct Triple {
    pub subject: String,
    pub subject_type: ConceptType,
    pub predicate: Predicate,
    pub object: String,
    pub object_type: ConceptType,
}

fn valid_label(value: &str) -> bool {
    !value.trim().is_empty() && value.chars().count() <= 300 && !value.chars().any(char::is_control)
}

/// Display names compare without case or repeated whitespace. A name is never an identity.
pub fn same_name(left: &str, right: &str) -> bool {
    let normal = |value: &str| {
        value
            .split_whitespace()
            .collect::<Vec<_>>()
            .join(" ")
            .to_lowercase()
    };
    normal(left) == normal(right)
}

impl Triple {
    pub fn validate(&self) -> Result<(), &'static str> {
        if ![&self.subject, &self.object]
            .iter()
            .all(|value| valid_label(value))
        {
            return Err("Both concepts need a label of 1–300 characters");
        }
        if !RELATIONS.iter().any(|rule| {
            rule.predicate == self.predicate
                && rule.domain.contains(&self.subject_type)
                && rule.range.contains(&self.object_type)
                && (!rule.same_type || self.subject_type == self.object_type)
        }) {
            return Err("The concept types do not fit this relation in the Project ontology");
        }
        Ok(())
    }

    pub fn concept(&self, end: End) -> (&str, ConceptType) {
        match end {
            End::Subject => (&self.subject, self.subject_type),
            End::Object => (&self.object, self.object_type),
        }
    }
}

/// A read always resolves through a Project's actual reference, never a caller-supplied revision.
pub fn linked_resource<'a>(
    project: &'a ResearchProject,
    app: &str,
    kind: &str,
    id: &str,
) -> Option<&'a ProjectResourceRef> {
    project
        .resources
        .iter()
        .find(|item| item.app == app && item.kind == kind && item.id == id)
}

pub fn linked_paper<'a>(
    project: &'a ResearchProject,
    paper_id: &str,
) -> Result<&'a ProjectResourceRef, &'static str> {
    linked_resource(project, "paper-agent", "paper", paper_id)
        .ok_or("Link this saved paper to the Project before using it as evidence")
}

/// A formal ontology object. `id` is its stable identity and `label` only names it.
/// `owner` names the App object by app, kind and id; its revision is the version frozen
/// when a person aligned the object, not the Project's current link.
#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct OntologyObject {
    pub id: String,
    pub concept_type: ConceptType,
    pub label: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub owner: Option<ProjectResourceRef>,
}

impl OntologyObject {
    fn validate(&self) -> Result<(), &'static str> {
        let hex = self.id.strip_prefix("obj-").is_some_and(|value| {
            value.len() == 32
                && value
                    .bytes()
                    .all(|b| b.is_ascii_digit() || (b'a'..=b'f').contains(&b))
        });
        if !hex {
            return Err("An ontology object needs a generated stable ID");
        }
        if !valid_label(&self.label) {
            return Err("An ontology object needs a name of 1–300 characters");
        }
        if let Some(owner) = &self.owner {
            if self.concept_type.owner_kind() != Some((owner.app.as_str(), owner.kind.as_str()))
                || !owner.valid()
            {
                return Err("This App object cannot own this concept type");
            }
        }
        Ok(())
    }

    fn same_owner(&self, other: &Self) -> bool {
        match (&self.owner, &other.owner) {
            (Some(left), Some(right)) => {
                left.app == right.app && left.kind == right.kind && left.id == right.id
            }
            _ => false,
        }
    }
}

#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(
    tag = "kind",
    rename_all = "snake_case",
    rename_all_fields = "camelCase"
)]
pub enum EvidenceSource {
    Paper {
        paper_id: String,
        paper_revision: String,
        document_id: String,
        file_digest: String,
        page: u32,
        start_line: u32,
        end_line: u32,
    },
}

#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Evidence {
    pub source: EvidenceSource,
    pub title: String,
    pub quote: String,
}

#[derive(Clone, Copy, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Decision {
    Accepted,
    Rejected,
}

/// The proposal as the Agent saved it. Later review and identity actions never rewrite it.
#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Assertion {
    pub id: String,
    pub ontology_version: u32,
    pub triple: Triple,
    pub evidence: Evidence,
    /// A decision saved before review records carried an actor, time and reason.
    #[serde(default, rename = "decision", skip_serializing_if = "Option::is_none")]
    pub legacy_decision: Option<Decision>,
}

#[derive(Clone, Debug, Default, Deserialize, Serialize)]
pub struct ProjectOntology {
    pub assertions: Vec<Assertion>,
    #[serde(default)]
    pub objects: Vec<OntologyObject>,
    #[serde(default)]
    pub history: Vec<ReviewRecord>,
}

impl ProjectOntology {
    /// Every collection only grows, so a larger revision is a newer snapshot.
    pub fn revision(&self) -> usize {
        self.assertions.len() + self.objects.len() + self.history.len()
    }

    pub fn object(&self, id: &str) -> Option<&OntologyObject> {
        self.objects.iter().find(|object| object.id == id)
    }

    pub fn propose(&mut self, assertion: Assertion) -> Result<&Assertion, &'static str> {
        if let Some(index) = self
            .assertions
            .iter()
            .position(|prior| prior.id == assertion.id)
        {
            return Ok(&self.assertions[index]);
        }
        assertion.triple.validate()?;
        self.assertions.push(assertion);
        Ok(self.assertions.last().expect("Inserted one assertion"))
    }
}

#[derive(Debug, Deserialize, Serialize)]
#[serde(
    tag = "operation",
    rename_all = "snake_case",
    rename_all_fields = "camelCase",
    deny_unknown_fields
)]
pub enum AgentRequest {
    List {},
    Page {
        paper_id: String,
        page: u32,
        start_line: Option<u32>,
    },
    Propose {
        paper_id: String,
        document_id: String,
        file_digest: String,
        page: u32,
        start_line: u32,
        end_line: u32,
        triple: Triple,
    },
}

#[derive(Deserialize)]
#[serde(
    tag = "operation",
    rename_all = "snake_case",
    rename_all_fields = "camelCase",
    deny_unknown_fields
)]
pub enum BrowseRequest {
    View {
        project_id: String,
    },
    Object {
        project_id: String,
        key: object_page::ObjectKey,
    },
    Review {
        project_id: String,
        assertion_id: String,
        choice: ReviewChoice,
        reason: Reason,
    },
    Align {
        project_id: String,
        ends: Vec<AssertionEnd>,
        target: AlignRequest,
        reason: Reason,
    },
    Unlink {
        project_id: String,
        assertion_id: String,
        end: End,
        reason: Reason,
    },
}

/// A person's choice for unresolved references: merge into an object or create one.
#[derive(Debug, Deserialize)]
#[serde(
    tag = "kind",
    rename_all = "snake_case",
    rename_all_fields = "camelCase",
    deny_unknown_fields
)]
pub enum AlignRequest {
    Existing {
        object_id: String,
    },
    New {
        label: String,
        owner: Option<OwnerChoice>,
    },
}

/// Names a Project-linked App object. The Host resolves its revision from the Project.
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct OwnerChoice {
    pub app: String,
    pub kind: String,
    pub id: String,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn relation_types() {
        for (predicate, subject_type, object_type, valid) in [
            (Predicate::AppliesTo, Method, ResearchDomain, true),
            (Predicate::AppliesTo, ResearchDomain, Method, false),
            (Predicate::ComparesWith, Metric, Metric, true),
            (Predicate::ComparesWith, Metric, Finding, false),
        ] {
            assert_eq!(
                Triple {
                    subject: "An entity".into(),
                    object: "Another entity".into(),
                    subject_type,
                    object_type,
                    predicate
                }
                .validate()
                .is_ok(),
                valid
            );
        }
    }

    #[test]
    fn the_agent_cannot_review_or_align() {
        for request in [
            serde_json::json!({"operation":"review","assertionId":"a","choice":"accept","reason":"Agent"}),
            serde_json::json!({"operation":"align","ends":[],"target":{"kind":"existing","objectId":"obj"},"reason":"Agent"}),
            serde_json::json!({"operation":"unlink","assertionId":"a","end":"subject","reason":"Agent"}),
        ] {
            assert!(serde_json::from_value::<AgentRequest>(request).is_err());
        }
    }

    #[test]
    fn v1_assertions_load_and_save_unchanged() {
        let saved = serde_json::json!({"assertions":[{
            "id":"a","ontologyVersion":1,"decision":"accepted",
            "triple":{"subject":"Measurements","subjectType":"dataset","predicate":"compares_with","object":"Baseline","objectType":"dataset"},
            "evidence":{"source":{"kind":"paper","paperId":"p","paperRevision":"r","documentId":"d","fileDigest":"f","page":1,"startLine":1,"endLine":2},"title":"Paper","quote":"Quote"}
        }]});
        let ontology: ProjectOntology = serde_json::from_value(saved.clone()).unwrap();
        assert_eq!(
            ontology.assertions[0].legacy_decision,
            Some(Decision::Accepted)
        );
        let written = serde_json::to_value(&ontology).unwrap();
        assert_eq!(written["assertions"], saved["assertions"]);
        assert_eq!(written["objects"], serde_json::json!([]));
        assert_eq!(written["history"], serde_json::json!([]));
    }
}
