//! Review and identity actions append records. One fold over the log owns every transition.
use super::{Assertion, Decision, OntologyObject, ProjectOntology};
use crate::research_project::ProjectResourceRef;
use serde::{Deserialize, Serialize};
use std::collections::HashMap;

pub const ASSERTION_UNAVAILABLE: &str =
    "This assertion belongs to a different Project or is unavailable";
pub const OBJECT_UNAVAILABLE: &str = "This object belongs to a different Project or is unavailable";
pub const DUPLICATE_ASSERTION: &str =
    "Several saved assertions share this ID. Fix the Project ontology file before acting on it.";
const MAX_ALIGNED_ENDS: usize = 32;

#[derive(Clone, Copy, Debug, Deserialize, Eq, Hash, PartialEq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum End {
    Subject,
    Object,
}

#[derive(Clone, Debug, Deserialize, Eq, Hash, PartialEq, Serialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct AssertionEnd {
    pub assertion_id: String,
    pub end: End,
}

#[derive(Clone, Copy, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum ReviewChoice {
    Accept,
    Reject,
    Revert,
}

#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(
    tag = "kind",
    rename_all = "snake_case",
    rename_all_fields = "camelCase"
)]
pub enum ReviewAction {
    Accept,
    Reject,
    /// Returns a decided assertion to review. The earlier decision stays in the log.
    Revert,
    /// `created` records whether the person created the object or merged into it.
    Link {
        end: End,
        object_id: String,
        created: bool,
    },
    Unlink {
        end: End,
        object_id: String,
    },
}

/// Only a person acting in this profile's Research Ontology App can review.
#[derive(Clone, Copy, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum Actor {
    LocalProfile,
}

/// Why a person acted, as 1–500 characters of text.
#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(try_from = "String", into = "String")]
pub struct Reason(String);

impl TryFrom<String> for Reason {
    type Error = &'static str;

    fn try_from(value: String) -> Result<Self, Self::Error> {
        let text = value.trim();
        if text.is_empty()
            || text.chars().count() > 500
            || text.chars().any(|c| c.is_control() && c != '\n')
        {
            return Err("Enter a reason of 1–500 characters");
        }
        Ok(Self(text.into()))
    }
}

impl From<Reason> for String {
    fn from(value: Reason) -> Self {
        value.0
    }
}

#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct ReviewRecord {
    pub assertion_id: String,
    pub action: ReviewAction,
    pub actor: Actor,
    pub at_ms: u64,
    pub reason: Reason,
}

/// Who acted, when and why. The shell supplies the actor and the clock.
#[derive(Clone, Debug)]
pub struct Act {
    pub actor: Actor,
    pub at_ms: u64,
    pub reason: Reason,
}

pub enum AlignTarget {
    Existing(String),
    /// The shell supplies the new ID and resolves the owner from the Project's links.
    New {
        id: String,
        label: String,
        owner: Option<ProjectResourceRef>,
    },
}

/// The current review decision and identity links of one assertion.
#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub struct AssertionState {
    pub decision: Option<Decision>,
    pub subject: Option<String>,
    pub object: Option<String>,
}

impl AssertionState {
    pub fn link(&self, end: End) -> Option<&str> {
        match end {
            End::Subject => self.subject.as_deref(),
            End::Object => self.object.as_deref(),
        }
    }

    fn next(&self, action: &ReviewAction) -> Result<Self, &'static str> {
        let mut next = self.clone();
        match action {
            ReviewAction::Accept | ReviewAction::Reject if self.decision.is_some() => {
                return Err(
                    "This assertion already has a review decision. Revert it before deciding again.",
                );
            }
            ReviewAction::Accept => next.decision = Some(Decision::Accepted),
            ReviewAction::Reject => next.decision = Some(Decision::Rejected),
            ReviewAction::Revert if self.decision.is_none() => {
                return Err("This assertion has no review decision to revert");
            }
            ReviewAction::Revert => next.decision = None,
            ReviewAction::Link { end, object_id, .. } => {
                if self.link(*end).is_some() {
                    return Err(
                        "This reference is already aligned. Unlink it before choosing another object.",
                    );
                }
                *next.slot(*end) = Some(object_id.clone());
            }
            ReviewAction::Unlink { end, object_id } => {
                if self.link(*end) != Some(object_id) {
                    return Err("This reference is not aligned to that object");
                }
                *next.slot(*end) = None;
            }
        }
        Ok(next)
    }

    fn slot(&mut self, end: End) -> &mut Option<String> {
        match end {
            End::Subject => &mut self.subject,
            End::Object => &mut self.object,
        }
    }
}

/// A saved record the fold could not apply. Writes never append one, so it comes from a file
/// edited or damaged outside Pero. It changes no state and stays visible as a diagnostic.
#[derive(Clone, Debug, Eq, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct InvalidRecord {
    /// Position in the saved log.
    pub index: usize,
    pub assertion_id: String,
    pub error: &'static str,
}

/// The current state of each saved assertion and every saved record that did not fit.
#[derive(Debug, Default)]
pub struct Folded<'a> {
    pub states: HashMap<&'a str, AssertionState>,
    pub invalid: Vec<InvalidRecord>,
}

impl ProjectOntology {
    /// Folds the log over each saved assertion, in order. A v1 `decision` seeds the fold.
    pub fn fold(&self) -> Folded<'_> {
        let mut folded = Folded {
            states: self
                .assertions
                .iter()
                .map(|item| {
                    let state = AssertionState {
                        decision: item.legacy_decision,
                        ..Default::default()
                    };
                    (item.id.as_str(), state)
                })
                .collect(),
            invalid: Vec::new(),
        };
        let assertions = self.assertion_index();
        for (index, record) in self.history.iter().enumerate() {
            let id = record.assertion_id.as_str();
            let next = match (assertions.get(id), folded.states.get(id)) {
                (Some(Ok(assertion)), Some(state)) => self.step(assertion, state, &record.action),
                (Some(Err(error)), _) => Err(*error),
                _ => Err("The record names an assertion this Project does not have"),
            };
            match next {
                Ok(next) => {
                    folded.states.insert(id, next);
                }
                Err(error) => folded.invalid.push(InvalidRecord {
                    index,
                    assertion_id: record.assertion_id.clone(),
                    error,
                }),
            }
        }
        folded
    }

    /// The one transition rule for saved and new records alike.
    fn step(
        &self,
        assertion: &Assertion,
        state: &AssertionState,
        action: &ReviewAction,
    ) -> Result<AssertionState, &'static str> {
        if let ReviewAction::Link { end, object_id, .. } = action {
            let object = self
                .object(object_id)
                .ok_or("The record links an object this Project does not have")?;
            if object.concept_type != assertion.triple.concept(*end).1 {
                return Err("The object type does not match this reference");
            }
        }
        state.next(action)
    }

    /// The one assertion lookup for replay and writes. Writes never save two assertions with one
    /// ID, so a repeated ID comes from a file edited outside Pero. It resolves to an error rather
    /// than either copy: the fold reports its records as invalid and every write refuses it.
    pub(super) fn assertion_index(&self) -> HashMap<&str, Result<&Assertion, &'static str>> {
        let mut index = HashMap::new();
        for item in &self.assertions {
            index
                .entry(item.id.as_str())
                .and_modify(|found| *found = Err(DUPLICATE_ASSERTION))
                .or_insert(Ok(item));
        }
        index
    }

    fn assertion(&self, id: &str) -> Result<&Assertion, &'static str> {
        self.assertion_index()
            .remove(id)
            .unwrap_or(Err(ASSERTION_UNAVAILABLE))
    }

    /// Repeating the current decision, as a double click or a retry does, appends nothing and
    /// returns `None`. A different decision still needs a revert first.
    pub fn review(
        &mut self,
        assertion_id: &str,
        choice: ReviewChoice,
        act: Act,
    ) -> Result<Option<&ReviewRecord>, &'static str> {
        self.assertion(assertion_id)?;
        let (action, decision) = match choice {
            ReviewChoice::Accept => (ReviewAction::Accept, Some(Decision::Accepted)),
            ReviewChoice::Reject => (ReviewAction::Reject, Some(Decision::Rejected)),
            ReviewChoice::Revert => (ReviewAction::Revert, None),
        };
        if decision.is_some() && self.fold().states[assertion_id].decision == decision {
            return Ok(None);
        }
        self.append(vec![(assertion_id.into(), action)], act)
            .map(Some)
    }

    pub fn unlink(&mut self, end: &AssertionEnd, act: Act) -> Result<&ReviewRecord, &'static str> {
        self.assertion(&end.assertion_id)?;
        let object_id = self.fold().states[end.assertion_id.as_str()]
            .link(end.end)
            .ok_or("This reference is not aligned to an object")?
            .to_owned();
        self.append(
            vec![(
                end.assertion_id.clone(),
                ReviewAction::Unlink {
                    end: end.end,
                    object_id,
                },
            )],
            act,
        )
    }

    /// Aligns references to one object. Nothing merges by name: the person names the target.
    pub fn align(
        &mut self,
        ends: &[AssertionEnd],
        target: AlignTarget,
        act: Act,
    ) -> Result<&OntologyObject, &'static str> {
        if ends.is_empty() || ends.len() > MAX_ALIGNED_ENDS {
            return Err("Choose 1–32 references to align");
        }
        if ends
            .iter()
            .enumerate()
            .any(|(index, end)| ends[..index].contains(end))
        {
            return Err("Choose each reference once");
        }
        let mut concept_type = None;
        for end in ends {
            let (_, kind) = self.assertion(&end.assertion_id)?.triple.concept(end.end);
            if concept_type.is_some_and(|prior| prior != kind) {
                return Err("Only references of one concept type can share an object");
            }
            concept_type = Some(kind);
        }
        let concept_type = concept_type.expect("At least one reference");
        let (object, created) = match target {
            AlignTarget::Existing(id) => {
                (self.object(&id).ok_or(OBJECT_UNAVAILABLE)?.clone(), false)
            }
            AlignTarget::New { id, label, owner } => {
                let object = OntologyObject {
                    id,
                    concept_type,
                    label: label.trim().into(),
                    owner,
                };
                object.validate()?;
                if self.object(&object.id).is_some() {
                    return Err("This object ID is already in use. Try again.");
                }
                if self.objects.iter().any(|prior| prior.same_owner(&object)) {
                    return Err(
                        "An object already represents this App object. Merge into it instead.",
                    );
                }
                (object, true)
            }
        };
        let id = object.id.clone();
        let records: Vec<_> = ends
            .iter()
            .map(|end| {
                let action = ReviewAction::Link {
                    end: end.end,
                    object_id: id.clone(),
                    created,
                };
                (end.assertion_id.clone(), action)
            })
            .collect();
        if created {
            self.objects.push(object);
        }
        if let Err(error) = self.append(records, act) {
            if created {
                self.objects.pop();
            }
            return Err(error);
        }
        Ok(self.object(&id).expect("Aligned object exists"))
    }

    /// All records apply or none do. Each passes the fold's own step, so writes never append
    /// a record the fold would report as invalid.
    fn append(
        &mut self,
        records: Vec<(String, ReviewAction)>,
        act: Act,
    ) -> Result<&ReviewRecord, &'static str> {
        let mut states = self.fold().states;
        for (id, action) in &records {
            let assertion = self.assertion(id)?;
            let state = states.get_mut(id.as_str()).ok_or(ASSERTION_UNAVAILABLE)?;
            *state = self.step(assertion, state, action)?;
        }
        self.history.extend(
            records
                .into_iter()
                .map(|(assertion_id, action)| ReviewRecord {
                    assertion_id,
                    action,
                    actor: act.actor,
                    at_ms: act.at_ms,
                    reason: act.reason.clone(),
                }),
        );
        Ok(self.history.last().expect("Appended a record"))
    }
}

#[cfg(test)]
pub(super) mod fixtures {
    use super::super::{ConceptType, Evidence, EvidenceSource, Predicate, Triple};
    use super::*;

    fn assertion(id: &str, subject: &str, object: &str, decision: Option<Decision>) -> Assertion {
        let source = EvidenceSource::Paper {
            paper_id: "paper".into(),
            paper_revision: "revision".into(),
            document_id: "document".into(),
            file_digest: "digest".into(),
            page: 2,
            start_line: 3,
            end_line: 4,
        };
        Assertion {
            id: id.into(),
            ontology_version: 1,
            triple: Triple {
                subject: subject.into(),
                subject_type: ConceptType::Method,
                predicate: Predicate::AppliesTo,
                object: object.into(),
                object_type: ConceptType::Dataset,
            },
            evidence: Evidence {
                source,
                title: "Paper".into(),
                quote: id.into(),
            },
            legacy_decision: decision,
        }
    }

    /// The first assertion carries a v1 decision without an actor, time or reason.
    pub fn ontology() -> ProjectOntology {
        ProjectOntology {
            assertions: vec![
                assertion(
                    "first",
                    "Transformer",
                    "Measurements",
                    Some(Decision::Accepted),
                ),
                assertion("second", "CNN", "Measurements", None),
                assertion("third", "Transformer", "Baseline", None),
            ],
            ..Default::default()
        }
    }

    pub fn act(at_ms: u64) -> Act {
        Act {
            actor: Actor::LocalProfile,
            at_ms,
            reason: "Checked the cited lines".to_owned().try_into().unwrap(),
        }
    }

    pub fn object_end(id: &str) -> AssertionEnd {
        AssertionEnd {
            assertion_id: id.into(),
            end: End::Object,
        }
    }

    pub fn dataset(id: char) -> ProjectResourceRef {
        ProjectResourceRef::new(
            "data".into(),
            "dataset".into(),
            format!("ds-{}", id.to_string().repeat(32)),
            "a".repeat(32),
        )
        .unwrap()
    }

    pub fn new_object(id: char, label: &str, owner: Option<ProjectResourceRef>) -> AlignTarget {
        AlignTarget::New {
            id: format!("obj-{}", id.to_string().repeat(32)),
            label: label.into(),
            owner,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::fixtures::{act, dataset, new_object, object_end, ontology};
    use super::*;

    #[test]
    fn review_appends_and_never_redecides() {
        let mut ontology = ontology();
        let redecide =
            "This assertion already has a review decision. Revert it before deciding again.";
        let (appended, repeated) = (Ok(true), Ok(false));
        for (id, choice, expected) in [
            ("first", ReviewChoice::Reject, Err(redecide)),
            ("first", ReviewChoice::Accept, repeated),
            (
                "second",
                ReviewChoice::Revert,
                Err("This assertion has no review decision to revert"),
            ),
            ("second", ReviewChoice::Accept, appended),
            ("second", ReviewChoice::Accept, repeated),
            ("second", ReviewChoice::Reject, Err(redecide)),
            ("second", ReviewChoice::Revert, appended),
            ("second", ReviewChoice::Reject, appended),
            ("second", ReviewChoice::Reject, repeated),
            ("second", ReviewChoice::Accept, Err(redecide)),
            ("first", ReviewChoice::Revert, appended),
            ("missing", ReviewChoice::Accept, Err(ASSERTION_UNAVAILABLE)),
        ] {
            let before = ontology.history.len();
            let result = ontology
                .review(id, choice, act(10))
                .map(|record| record.is_some());
            assert_eq!(result, expected, "{id} {choice:?}");
            assert_eq!(
                ontology.history.len() - before,
                usize::from(result == appended),
                "{id} {choice:?}"
            );
        }
        assert_eq!(
            ontology
                .history
                .iter()
                .map(|record| (record.assertion_id.as_str(), &record.action))
                .collect::<Vec<_>>(),
            [
                ("second", &ReviewAction::Accept),
                ("second", &ReviewAction::Revert),
                ("second", &ReviewAction::Reject),
                ("first", &ReviewAction::Revert)
            ],
        );
        let states = ontology.fold().states;
        assert_eq!(
            (states["first"].decision, states["second"].decision),
            (None, Some(Decision::Rejected))
        );
        assert_eq!(ontology.assertions, fixtures::ontology().assertions);
    }

    #[test]
    fn identity_choices_are_explicit_and_never_merge_by_name() {
        let wrong_owner =
            ProjectResourceRef::new("paper-agent".into(), "paper".into(), "p".into(), "r".into())
                .unwrap();
        for (target, expected) in [
            (
                new_object('c', "Measurements", Some(dataset('1'))),
                Err("An object already represents this App object. Merge into it instead."),
            ),
            (
                new_object('a', "Another name", None),
                Err("This object ID is already in use. Try again."),
            ),
            (new_object('c', "Measurements", None), Ok(true)),
            (
                AlignTarget::Existing("obj-missing".into()),
                Err(OBJECT_UNAVAILABLE),
            ),
            (
                AlignTarget::Existing(format!("obj-{}", "a".repeat(32))),
                Ok(false),
            ),
            (
                new_object('d', " ", None),
                Err("An ontology object needs a name of 1–300 characters"),
            ),
            (
                new_object('d', "Wrong owner", Some(wrong_owner.clone())),
                Err("This App object cannot own this concept type"),
            ),
        ] {
            let mut ontology = ontology();
            ontology
                .align(
                    &[object_end("first")],
                    new_object('a', "Measurements", Some(dataset('1'))),
                    act(1),
                )
                .unwrap();
            let saved = ontology.clone();
            let result = ontology
                .align(&[object_end("second")], target, act(2))
                .map(|_| ());
            match expected {
                Ok(created) => {
                    assert_eq!(result, Ok(()));
                    assert!(
                        matches!(ontology.history[1].action, ReviewAction::Link { created: actual, .. } if actual == created)
                    );
                }
                Err(error) => {
                    assert_eq!(result, Err(error));
                    assert_eq!(
                        (ontology.objects, ontology.history),
                        (saved.objects, saved.history)
                    );
                }
            }
        }
        let mut ontology = ontology();
        let both = vec![
            object_end("first"),
            AssertionEnd {
                assertion_id: "first".into(),
                end: End::Subject,
            },
        ];
        for (ends, expected) in [
            (vec![], "Choose 1–32 references to align"),
            (
                vec![object_end("first"), object_end("first")],
                "Choose each reference once",
            ),
            (
                both,
                "Only references of one concept type can share an object",
            ),
            (vec![object_end("other-project")], ASSERTION_UNAVAILABLE),
        ] {
            assert_eq!(
                ontology
                    .align(&ends, new_object('e', "Measurements", None), act(3))
                    .unwrap_err(),
                expected
            );
        }
        assert!(ontology.objects.is_empty() && ontology.history.is_empty());
    }

    #[test]
    fn a_reference_is_relinked_only_after_an_appended_unlink() {
        let mut ontology = ontology();
        let id = ontology
            .align(
                &[object_end("first")],
                new_object('a', "Measurements", None),
                act(1),
            )
            .unwrap()
            .id
            .clone();
        let again = ontology.align(
            &[object_end("first")],
            new_object('b', "Measurements", None),
            act(2),
        );
        assert_eq!(
            again.unwrap_err(),
            "This reference is already aligned. Unlink it before choosing another object."
        );
        assert_eq!(ontology.objects.len(), 1);
        assert_eq!(
            ontology.unlink(&object_end("second"), act(2)).unwrap_err(),
            "This reference is not aligned to an object"
        );
        ontology.unlink(&object_end("first"), act(3)).unwrap();
        ontology
            .align(&[object_end("first")], AlignTarget::Existing(id), act(4))
            .unwrap();
        assert_eq!(ontology.history.len(), 3);
    }

    #[test]
    fn a_tampered_log_reports_every_record_it_cannot_apply() {
        let mut ontology = ontology();
        let id = ontology
            .align(
                &[object_end("first")],
                new_object('a', "Measurements", None),
                act(1),
            )
            .unwrap()
            .id
            .clone();
        let subject = |assertion_id: &str| AssertionEnd {
            assertion_id: assertion_id.into(),
            end: End::Subject,
        };
        let link = |end: End, object_id: &str| ReviewAction::Link {
            end,
            object_id: object_id.into(),
            created: false,
        };
        let rows = [
            (
                "missing",
                ReviewAction::Accept,
                Some("The record names an assertion this Project does not have"),
            ),
            (
                "first",
                ReviewAction::Accept,
                Some(
                    "This assertion already has a review decision. Revert it before deciding again.",
                ),
            ),
            (
                "second",
                ReviewAction::Unlink {
                    end: End::Object,
                    object_id: id.clone(),
                },
                Some("This reference is not aligned to that object"),
            ),
            (
                "second",
                link(End::Object, "obj-missing"),
                Some("The record links an object this Project does not have"),
            ),
            (
                "third",
                link(End::Subject, &id),
                Some("The object type does not match this reference"),
            ),
            ("second", ReviewAction::Reject, None),
        ];
        for (assertion_id, action, _) in &rows {
            ontology.history.push(ReviewRecord {
                assertion_id: (*assertion_id).into(),
                action: action.clone(),
                actor: Actor::LocalProfile,
                at_ms: 2,
                reason: "Edited outside Pero".to_owned().try_into().unwrap(),
            });
        }
        let expected: Vec<_> = rows
            .iter()
            .enumerate()
            .filter_map(|(index, (assertion_id, _, error))| {
                error.map(|error| InvalidRecord {
                    index: index + 1,
                    assertion_id: (*assertion_id).into(),
                    error,
                })
            })
            .collect();
        let folded = ontology.fold();
        assert_eq!(folded.invalid, expected);
        assert_eq!(
            (&folded.states["second"], &folded.states["third"]),
            (
                &AssertionState {
                    decision: Some(Decision::Rejected),
                    ..Default::default()
                },
                &AssertionState::default()
            )
        );
        assert_eq!(folded.states["first"].object.as_deref(), Some(id.as_str()));

        let saved = ontology.history.len();
        assert_eq!(
            ontology.align(
                &[subject("third")],
                AlignTarget::Existing(id.clone()),
                act(3)
            ),
            Err("The object type does not match this reference")
        );
        ontology
            .review("second", ReviewChoice::Reject, act(3))
            .unwrap();
        ontology
            .review("first", ReviewChoice::Revert, act(4))
            .unwrap();
        ontology
            .align(&[object_end("second")], AlignTarget::Existing(id), act(5))
            .unwrap();
        assert_eq!(ontology.history.len(), saved + 2);
        assert_eq!(ontology.fold().invalid, expected);
    }

    #[test]
    fn a_repeated_assertion_id_is_refused_by_writes_and_replay_alike() {
        let mut ontology = ontology();
        let id = ontology
            .align(
                &[object_end("first")],
                new_object('a', "Measurements", None),
                act(1),
            )
            .unwrap()
            .id
            .clone();
        ontology
            .review("second", ReviewChoice::Accept, act(2))
            .unwrap();
        let mut copy = ontology.assertions[1].clone();
        copy.triple.object_type = super::super::ConceptType::Method;
        ontology.assertions.push(copy);
        let saved = ontology.clone();
        let second = || object_end("second");
        assert_eq!(
            ontology.review("second", ReviewChoice::Revert, act(3)),
            Err(DUPLICATE_ASSERTION)
        );
        assert_eq!(
            ontology
                .align(&[second()], AlignTarget::Existing(id.clone()), act(3))
                .map(|_| ()),
            Err(DUPLICATE_ASSERTION)
        );
        assert_eq!(
            ontology.unlink(&second(), act(3)).map(|_| ()),
            Err(DUPLICATE_ASSERTION)
        );
        assert_eq!(
            (&ontology.objects, &ontology.history),
            (&saved.objects, &saved.history)
        );
        assert_eq!(
            ontology.fold().invalid,
            [InvalidRecord {
                index: 1,
                assertion_id: "second".into(),
                error: DUPLICATE_ASSERTION,
            }]
        );
        ontology
            .review("third", ReviewChoice::Accept, act(4))
            .unwrap();
        ontology.unlink(&object_end("first"), act(5)).unwrap();
        assert_eq!(ontology.fold().invalid.len(), 1);
    }

    #[test]
    fn reasons_are_validated_once_at_the_boundary() {
        for (text, valid) in [
            ("Checked", true),
            (" ", false),
            ("line\nline", true),
            ("tab\tvalue", false),
        ] {
            assert_eq!(
                serde_json::from_value::<Reason>(serde_json::json!(text)).is_ok(),
                valid,
                "{text:?}"
            );
        }
        assert!(serde_json::from_value::<Reason>(serde_json::json!("r".repeat(501))).is_err());
    }
}
