//! The fixed object page: identity, relations, references and review history of one entity.
use super::review::{AssertionState, End, OBJECT_UNAVAILABLE, ReviewAction, ReviewRecord};
use super::{ConceptType, Decision, Evidence, OntologyObject, Predicate, ProjectOntology, Triple};
use serde::{Deserialize, Serialize};
use std::collections::{HashMap, HashSet};

/// An aligned object, or the unresolved v1 identity of a type and label.
#[derive(Clone, Debug, Deserialize, Eq, Hash, PartialEq, Serialize)]
#[serde(
    tag = "kind",
    rename_all = "snake_case",
    rename_all_fields = "camelCase",
    deny_unknown_fields
)]
pub enum ObjectKey {
    Object {
        id: String,
    },
    Label {
        concept_type: ConceptType,
        label: String,
    },
}

impl ObjectKey {
    /// The one name rule for unaligned v1 strings: a name is its concept type and its label
    /// exactly as saved. References group on one page by this key, and an object is a same-name
    /// candidate only for the same key. Case or spacing variants are different names; the align
    /// dialog still lists every object of the type. A name never merges anything by itself.
    fn shares_name(&self, object: &OntologyObject) -> bool {
        matches!(self, Self::Label { concept_type, label }
            if *concept_type == object.concept_type && *label == object.label)
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum IdentityStatus {
    /// A person aligned this reference to a stable object.
    Verified,
    /// Unaligned, and an object shares its exact name key (see `ObjectKey::shares_name`).
    Candidate,
    Unaligned,
}

#[derive(Clone, Debug, Eq, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Endpoint {
    pub key: ObjectKey,
    pub label: String,
    pub concept_type: ConceptType,
    pub status: IdentityStatus,
}

#[derive(Clone, Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct AssertionView<'a> {
    pub id: &'a str,
    pub triple: &'a Triple,
    pub evidence: &'a Evidence,
    pub decision: Option<Decision>,
    pub legacy_decision: Option<Decision>,
    pub subject: Endpoint,
    pub object: Endpoint,
}

#[derive(Clone, Copy, Debug, Default, Eq, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ReviewSummary {
    pub needs_review: usize,
    pub accepted: usize,
    pub rejected: usize,
}

impl ReviewSummary {
    fn add(&mut self, decision: Option<Decision>) {
        match decision {
            None => self.needs_review += 1,
            Some(Decision::Accepted) => self.accepted += 1,
            Some(Decision::Rejected) => self.rejected += 1,
        }
    }
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Neighbor {
    pub endpoint: Endpoint,
    pub evidence_count: usize,
    pub review: ReviewSummary,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct PredicateGroup {
    pub predicate: Predicate,
    pub neighbors: Vec<Neighbor>,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Candidate<'a> {
    pub object: &'a OntologyObject,
    pub same_name: bool,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ObjectPage<'a> {
    pub key: ObjectKey,
    pub label: String,
    pub concept_type: ConceptType,
    pub identity: IdentityStatus,
    pub object: Option<&'a OntologyObject>,
    pub review: ReviewSummary,
    /// Objects a person may merge unresolved references into, same-name first.
    pub candidates: Vec<Candidate<'a>>,
    pub outgoing: Vec<PredicateGroup>,
    pub incoming: Vec<PredicateGroup>,
    pub references: Vec<AssertionView<'a>>,
    pub history: Vec<HistoryEntry<'a>>,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct HistoryEntry<'a> {
    #[serde(flatten)]
    pub record: &'a ReviewRecord,
    /// Why the fold did not apply this saved record.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub invalid: Option<&'static str>,
}

impl ProjectOntology {
    fn endpoint(&self, triple: &Triple, end: End, state: &AssertionState) -> Endpoint {
        let (label, concept_type) = triple.concept(end);
        if let Some(object) = state.link(end).and_then(|id| self.object(id)) {
            return Endpoint {
                key: ObjectKey::Object {
                    id: object.id.clone(),
                },
                label: object.label.clone(),
                concept_type: object.concept_type,
                status: IdentityStatus::Verified,
            };
        }
        let key = ObjectKey::Label {
            concept_type,
            label: label.into(),
        };
        let candidate = self.objects.iter().any(|object| key.shares_name(object));
        Endpoint {
            key,
            label: label.into(),
            concept_type,
            status: if candidate {
                IdentityStatus::Candidate
            } else {
                IdentityStatus::Unaligned
            },
        }
    }

    pub fn views(&self) -> Vec<AssertionView<'_>> {
        self.views_of(&self.fold().states)
    }

    fn views_of(&self, states: &HashMap<&str, AssertionState>) -> Vec<AssertionView<'_>> {
        self.assertions
            .iter()
            .map(|item| {
                let state = &states[item.id.as_str()];
                AssertionView {
                    id: &item.id,
                    triple: &item.triple,
                    evidence: &item.evidence,
                    decision: state.decision,
                    legacy_decision: item.legacy_decision,
                    subject: self.endpoint(&item.triple, End::Subject, state),
                    object: self.endpoint(&item.triple, End::Object, state),
                }
            })
            .collect()
    }

    /// A missing object and another Project's object return the same error.
    pub fn page(&self, key: &ObjectKey) -> Result<ObjectPage<'_>, &'static str> {
        let folded = self.fold();
        let references: Vec<_> = self
            .views_of(&folded.states)
            .into_iter()
            .filter(|view| view.subject.key == *key || view.object.key == *key)
            .collect();
        let (label, concept_type, object) = match key {
            ObjectKey::Object { id } => {
                let object = self.object(id).ok_or(OBJECT_UNAVAILABLE)?;
                (object.label.clone(), object.concept_type, Some(object))
            }
            ObjectKey::Label {
                concept_type,
                label,
            } if !references.is_empty() => (label.clone(), *concept_type, None),
            ObjectKey::Label { .. } => return Err(OBJECT_UNAVAILABLE),
        };
        let mut candidates: Vec<_> = object
            .is_none()
            .then(|| {
                self.objects
                    .iter()
                    .filter(|item| item.concept_type == concept_type)
                    .map(|item| Candidate {
                        object: item,
                        same_name: key.shares_name(item),
                    })
                    .collect()
            })
            .unwrap_or_default();
        candidates.sort_by_key(|candidate| !candidate.same_name);
        let identity = match (
            object,
            candidates.iter().any(|candidate| candidate.same_name),
        ) {
            (Some(_), _) => IdentityStatus::Verified,
            (None, true) => IdentityStatus::Candidate,
            (None, false) => IdentityStatus::Unaligned,
        };
        let mut review = ReviewSummary::default();
        references.iter().for_each(|view| review.add(view.decision));
        let invalid: HashMap<usize, &'static str> = folded
            .invalid
            .iter()
            .map(|item| (item.index, item.error))
            .collect();
        // An object keeps the history of every assertion the fold ever linked to it, so an
        // unlink does not hide the decisions made while it was linked.
        let scope: HashSet<&str> = match object {
            Some(object) => self
                .history
                .iter()
                .enumerate()
                .filter(|(index, record)| {
                    !invalid.contains_key(index)
                        && matches!(&record.action, ReviewAction::Link { object_id, .. } if *object_id == object.id)
                })
                .map(|(_, record)| record.assertion_id.as_str())
                .collect(),
            None => references.iter().map(|view| view.id).collect(),
        };
        // Identity records appear only on the page of the object or name they changed. A name
        // matches the saved triple, so it keeps the records of a reference linked away from it.
        let assertions = self.assertion_index();
        let concerns = |record: &ReviewRecord| match (&record.action, object) {
            (
                ReviewAction::Link { object_id, .. } | ReviewAction::Unlink { object_id, .. },
                Some(object),
            ) => *object_id == object.id,
            (ReviewAction::Link { end, .. } | ReviewAction::Unlink { end, .. }, None) => {
                matches!(assertions.get(record.assertion_id.as_str()), Some(Ok(assertion))
                    if assertion.triple.concept(*end) == (label.as_str(), concept_type))
            }
            _ => scope.contains(record.assertion_id.as_str()),
        };
        let history = self
            .history
            .iter()
            .enumerate()
            .filter(|(_, record)| concerns(record))
            .map(|(index, record)| HistoryEntry {
                record,
                invalid: invalid.get(&index).copied(),
            })
            .collect();
        Ok(ObjectPage {
            key: key.clone(),
            label,
            concept_type,
            identity,
            object,
            review,
            candidates,
            outgoing: relations(&references, key, End::Subject),
            incoming: relations(&references, key, End::Object),
            references,
            history,
        })
    }
}

/// Groups the far end of each reference where this entity is `end`, by predicate then neighbor.
fn relations(references: &[AssertionView<'_>], key: &ObjectKey, end: End) -> Vec<PredicateGroup> {
    let mut groups: Vec<PredicateGroup> = Vec::new();
    let mut positions: HashMap<(Predicate, &ObjectKey), (usize, usize)> = HashMap::new();
    for view in references {
        let (near, far) = match end {
            End::Subject => (&view.subject, &view.object),
            End::Object => (&view.object, &view.subject),
        };
        if near.key != *key {
            continue;
        }
        let predicate = view.triple.predicate;
        let (group, neighbor) = *positions.entry((predicate, &far.key)).or_insert_with(|| {
            let group = groups
                .iter()
                .position(|item| item.predicate == predicate)
                .unwrap_or_else(|| {
                    groups.push(PredicateGroup {
                        predicate,
                        neighbors: Vec::new(),
                    });
                    groups.len() - 1
                });
            groups[group].neighbors.push(Neighbor {
                endpoint: far.clone(),
                evidence_count: 0,
                review: ReviewSummary::default(),
            });
            (group, groups[group].neighbors.len() - 1)
        });
        let item = &mut groups[group].neighbors[neighbor];
        item.evidence_count += 1;
        item.review.add(view.decision);
    }
    groups
}

#[cfg(test)]
mod tests {
    use super::super::review::fixtures::{act, dataset, new_object, object_end, ontology};
    use super::super::review::{ASSERTION_UNAVAILABLE, ReviewChoice};
    use super::*;
    use ConceptType::{Dataset, Method};

    fn label(concept_type: ConceptType, label: &str) -> ObjectKey {
        ObjectKey::Label {
            concept_type,
            label: label.into(),
        }
    }

    #[test]
    fn same_name_datasets_stay_separate_objects() {
        let mut ontology = ontology();
        let first = ontology
            .align(
                &[object_end("first")],
                new_object('a', "Measurements", Some(dataset('1'))),
                act(1),
            )
            .unwrap()
            .id
            .clone();
        assert_eq!(
            ontology
                .page(&label(Dataset, "Measurements"))
                .unwrap()
                .identity,
            IdentityStatus::Candidate
        );
        let second = ontology
            .align(
                &[object_end("second")],
                new_object('b', "Measurements", Some(dataset('2'))),
                act(2),
            )
            .unwrap()
            .id
            .clone();
        assert_ne!(first, second);
        let views = ontology.views();
        assert_ne!(views[0].object.key, views[1].object.key);
        assert_eq!(views[0].object.status, IdentityStatus::Verified);
        for (id, reference) in [(first, "first"), (second, "second")] {
            let page = ontology.page(&ObjectKey::Object { id }).unwrap();
            assert_eq!(
                page.references
                    .iter()
                    .map(|view| view.id)
                    .collect::<Vec<_>>(),
                [reference]
            );
            assert_eq!(page.label, "Measurements");
        }
        assert_eq!(
            ontology.page(&label(Dataset, "Measurements")).unwrap_err(),
            OBJECT_UNAVAILABLE
        );
    }

    #[test]
    fn one_exact_name_rule_groups_references_and_finds_candidates() {
        let mut ontology = ontology();
        for (id, name) in [("upper", "MEASUREMENTS"), ("spaced", "Measurements  ")] {
            let mut variant = ontology.assertions[1].clone();
            variant.id = id.into();
            variant.triple.object = name.into();
            ontology.assertions.push(variant);
        }
        let id = ontology
            .align(
                &[object_end("first")],
                new_object('a', "Measurements", None),
                act(1),
            )
            .unwrap()
            .id
            .clone();
        for (name, reference, identity) in [
            ("Measurements", "second", IdentityStatus::Candidate),
            ("MEASUREMENTS", "upper", IdentityStatus::Unaligned),
            ("Measurements  ", "spaced", IdentityStatus::Unaligned),
        ] {
            let key = label(Dataset, name);
            let page = ontology.page(&key).unwrap();
            assert_eq!(
                page.references
                    .iter()
                    .map(|view| view.id)
                    .collect::<Vec<_>>(),
                [reference],
                "{name:?}"
            );
            assert_eq!(page.identity, identity, "{name:?}");
            assert_eq!(
                page.candidates
                    .iter()
                    .map(|item| (item.object.id.as_str(), item.same_name))
                    .collect::<Vec<_>>(),
                [(id.as_str(), identity == IdentityStatus::Candidate)],
                "{name:?}"
            );
            let view = &page.references[0].object;
            assert_eq!((&view.key, view.status), (&key, identity), "{name:?}");
        }
        ontology
            .align(
                &[object_end("second")],
                new_object('b', "Measurements", None),
                act(2),
            )
            .unwrap();
        let views = ontology.views();
        assert_ne!(views[0].object.key, views[1].object.key);
        assert_eq!(
            ontology.page(&label(Dataset, "Measurements")).unwrap_err(),
            OBJECT_UNAVAILABLE
        );
        let page = ontology.page(&label(Dataset, "MEASUREMENTS")).unwrap();
        assert_eq!(page.candidates.len(), 2);
        assert!(page.candidates.iter().all(|item| !item.same_name));
    }

    #[test]
    fn page_groups_relations_and_keeps_history() {
        let mut ontology = ontology();
        ontology
            .review("third", ReviewChoice::Reject, act(5))
            .unwrap();
        let page = ontology.page(&label(Method, "Transformer")).unwrap();
        assert_eq!(page.identity, IdentityStatus::Unaligned);
        assert_eq!(
            page.review,
            ReviewSummary {
                needs_review: 0,
                accepted: 1,
                rejected: 1
            }
        );
        assert!(page.incoming.is_empty());
        assert_eq!(page.outgoing.len(), 1);
        let neighbors: Vec<_> = page.outgoing[0]
            .neighbors
            .iter()
            .map(|item| (item.endpoint.label.as_str(), item.evidence_count))
            .collect();
        assert_eq!(neighbors, [("Measurements", 1), ("Baseline", 1)]);
        assert_eq!(page.history.len(), 1);
        let dataset = ontology.page(&label(Dataset, "Measurements")).unwrap();
        assert_eq!(dataset.incoming[0].neighbors.len(), 2);
        assert_eq!(
            dataset.review,
            ReviewSummary {
                needs_review: 1,
                accepted: 1,
                rejected: 0
            }
        );
        for missing in [
            label(Dataset, "Unknown"),
            label(Method, "Measurements"),
            ObjectKey::Object {
                id: "obj-other".into(),
            },
        ] {
            assert_eq!(ontology.page(&missing).unwrap_err(), OBJECT_UNAVAILABLE);
        }
    }

    #[test]
    fn an_unlinked_object_keeps_its_history() {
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
        ontology.unlink(&object_end("first"), act(3)).unwrap();
        assert_eq!(
            ontology.views()[0].object.key,
            label(Dataset, "Measurements")
        );
        let page = ontology
            .page(&ObjectKey::Object { id: id.clone() })
            .unwrap();
        assert!(page.references.is_empty());
        assert_eq!(page.history.len(), 2);
        assert!(
            matches!(&page.history[1].record.action, ReviewAction::Unlink { object_id, .. } if *object_id == id)
        );
    }

    #[test]
    fn an_object_keeps_decisions_made_while_an_assertion_was_linked() {
        let mut ontology = ontology();
        let id = ontology
            .align(
                &[object_end("second")],
                new_object('a', "Measurements", None),
                act(1),
            )
            .unwrap()
            .id
            .clone();
        let subject = |assertion_id: &str| super::super::review::AssertionEnd {
            assertion_id: assertion_id.into(),
            end: End::Subject,
        };
        let method = ontology
            .align(&[subject("second")], new_object('b', "CNN", None), act(2))
            .unwrap()
            .id
            .clone();
        ontology
            .review("second", ReviewChoice::Accept, act(3))
            .unwrap();
        ontology.unlink(&object_end("second"), act(4)).unwrap();
        ontology
            .review("first", ReviewChoice::Revert, act(5))
            .unwrap();
        ontology.history.push(ReviewRecord {
            assertion_id: "first".into(),
            action: ReviewAction::Link {
                end: End::Subject,
                object_id: id.clone(),
                created: false,
            },
            actor: super::super::review::Actor::LocalProfile,
            at_ms: 6,
            reason: "Edited outside Pero".to_owned().try_into().unwrap(),
        });
        let history = |id: &str| {
            let page = ontology.page(&ObjectKey::Object { id: id.into() }).unwrap();
            page.history
                .iter()
                .map(|entry| {
                    (
                        entry.record.assertion_id.as_str(),
                        entry.record.at_ms,
                        entry.invalid.is_some(),
                    )
                })
                .collect::<Vec<_>>()
        };
        assert_eq!(
            history(&id),
            [
                ("second", 1, false),
                ("second", 3, false),
                ("second", 4, false),
                ("first", 6, true)
            ]
        );
        assert_eq!(
            history(&method),
            [("second", 2, false), ("second", 3, false)]
        );
        let name = ontology.page(&label(Dataset, "Measurements")).unwrap();
        assert_eq!(
            name.history
                .iter()
                .map(|entry| (entry.record.assertion_id.as_str(), entry.record.at_ms))
                .collect::<Vec<_>>(),
            [("second", 1), ("second", 3), ("second", 4), ("first", 5)]
        );
        assert_eq!(
            super::super::review::fixtures::ontology()
                .page(&ObjectKey::Object { id })
                .unwrap_err(),
            OBJECT_UNAVAILABLE
        );
    }

    #[test]
    fn a_name_keeps_the_identity_records_of_references_linked_away_from_it() {
        let mut ontology = ontology();
        let subject = super::super::review::AssertionEnd {
            assertion_id: "first".into(),
            end: End::Subject,
        };
        for (end, target, at_ms) in [
            (
                object_end("first"),
                new_object('a', "Measurements", None),
                1,
            ),
            (subject, new_object('b', "Transformer", None), 2),
            (object_end("third"), new_object('c', "Baseline", None), 3),
        ] {
            ontology.align(&[end], target, act(at_ms)).unwrap();
        }
        ontology.history.push(ReviewRecord {
            assertion_id: "elsewhere".into(),
            action: ReviewAction::Unlink {
                end: End::Object,
                object_id: ontology.objects[0].id.clone(),
            },
            actor: super::super::review::Actor::LocalProfile,
            at_ms: 4,
            reason: "Edited outside Pero".to_owned().try_into().unwrap(),
        });
        let history = |ontology: &ProjectOntology, key: ObjectKey| {
            ontology
                .page(&key)
                .unwrap()
                .history
                .iter()
                .map(|entry| (entry.record.assertion_id.clone(), entry.record.at_ms))
                .collect::<Vec<_>>()
        };
        let measurements = || label(Dataset, "Measurements");
        assert_eq!(
            history(&ontology, measurements()),
            [("first".to_owned(), 1)]
        );
        assert_eq!(
            history(&ontology, label(Method, "Transformer")),
            [("first".to_owned(), 2)]
        );
        ontology.unlink(&object_end("first"), act(5)).unwrap();
        assert_eq!(
            history(&ontology, measurements()),
            [("first".to_owned(), 1), ("first".to_owned(), 5)]
        );
        let other = super::super::review::fixtures::ontology();
        assert!(history(&other, measurements()).is_empty());
    }

    #[test]
    fn a_project_never_reveals_another_projects_object() {
        let mut first = ontology();
        let id = first
            .align(
                &[object_end("first")],
                new_object('a', "Measurements", None),
                act(1),
            )
            .unwrap()
            .id
            .clone();
        let other = ontology();
        let key = ObjectKey::Object { id };
        assert!(first.page(&key).is_ok());
        assert_eq!(
            other.page(&key).unwrap_err(),
            other
                .page(&ObjectKey::Object {
                    id: "obj-none".into()
                })
                .unwrap_err()
        );
        assert!(
            other
                .views()
                .iter()
                .all(|view| view.object.status == IdentityStatus::Unaligned)
        );
        assert_eq!(
            other
                .clone()
                .align(
                    &[object_end("first")],
                    super::super::review::AlignTarget::Existing(first.objects[0].id.clone()),
                    act(2)
                )
                .unwrap_err(),
            OBJECT_UNAVAILABLE
        );
        assert_eq!(
            other
                .clone()
                .review("elsewhere", ReviewChoice::Accept, act(2))
                .unwrap_err(),
            ASSERTION_UNAVAILABLE
        );
    }
}
