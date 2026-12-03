//! A Research Project owns typed assertions. Source Apps own the quoted originals.
use crate::research_project::{ProjectResourceRef, ResearchProject};
use serde::{Deserialize, Serialize};

pub const VERSION: u32 = 1;

#[derive(Clone, Copy, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum ConceptType {
    Study,
    Method,
    ResearchDomain,
    Dataset,
    Metric,
    Result,
}

#[derive(Clone, Copy, Debug, Deserialize, Eq, PartialEq, Serialize)]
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

impl Triple {
    pub fn validate(&self) -> Result<(), &'static str> {
        if [&self.subject, &self.object].iter().any(|value| {
            value.trim().is_empty()
                || value.chars().count() > 300
                || value.chars().any(char::is_control)
        }) {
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
}

/// A read always resolves through a Project's actual reference, never a caller-supplied revision.
pub fn linked_paper<'a>(
    project: &'a ResearchProject,
    paper_id: &str,
) -> Result<&'a ProjectResourceRef, &'static str> {
    project
        .resources
        .iter()
        .find(|item| item.app == "paper-agent" && item.kind == "paper" && item.id == paper_id)
        .ok_or("Link this saved paper to the Project before using it as evidence")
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

#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Assertion {
    pub id: String,
    pub ontology_version: u32,
    pub triple: Triple,
    pub evidence: Evidence,
    #[serde(default)]
    pub decision: Option<Decision>,
}

#[derive(Clone, Debug, Default, Deserialize, Serialize)]
pub struct ProjectOntology {
    pub assertions: Vec<Assertion>,
}

impl ProjectOntology {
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

    pub fn review(&mut self, id: &str, decision: Decision) -> Result<&Assertion, &'static str> {
        let item = self
            .assertions
            .iter_mut()
            .find(|item| item.id == id)
            .ok_or("This assertion belongs to a different Project or is unavailable")?;
        if item.decision.is_some_and(|prior| prior != decision) {
            return Err("This assertion already has a review decision");
        }
        item.decision = Some(decision);
        Ok(item)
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
    Review {
        project_id: String,
        assertion_id: String,
        decision: Decision,
    },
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
}
