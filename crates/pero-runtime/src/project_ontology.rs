//! Stores the Project ontology alongside the profile's other Project records.
use pero_contracts::{project_ontology::ProjectOntology, research_project::ResearchProject};
use std::{
    io,
    path::{Path, PathBuf},
};

pub struct ProjectOntologies {
    directory: PathBuf,
}

impl ProjectOntologies {
    pub fn new(settings: &Path) -> Self {
        Self {
            directory: settings.with_extension("project-ontologies"),
        }
    }

    fn path(&self, project: &ResearchProject) -> PathBuf {
        self.directory.join(format!("{}.json", project.id))
    }

    pub fn read(&self, project: &ResearchProject) -> io::Result<ProjectOntology> {
        match std::fs::read(self.path(project)) {
            Ok(bytes) => Ok(serde_json::from_slice(&bytes)?),
            Err(error) if error.kind() == io::ErrorKind::NotFound => Ok(ProjectOntology::default()),
            Err(error) => Err(error),
        }
    }

    /// Applies one domain change and saves only when it succeeds.
    pub fn update<T>(
        &self,
        project: &ResearchProject,
        change: impl FnOnce(&mut ProjectOntology) -> Result<T, &'static str>,
    ) -> io::Result<T> {
        let mut ontology = self.read(project)?;
        let result = change(&mut ontology).map_err(io::Error::other)?;
        self.save(project, &ontology)?;
        Ok(result)
    }

    fn save(&self, project: &ResearchProject, ontology: &ProjectOntology) -> io::Result<()> {
        std::fs::create_dir_all(&self.directory)?;
        crate::workspace_store::write(&self.path(project), &serde_json::to_vec(ontology)?)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use pero_contracts::project_ontology::{
        object_page::ObjectKey,
        review::{Act, Actor, AlignTarget, AssertionEnd, End, ReviewChoice},
    };

    #[test]
    fn saved_v1_assertions_survive_review_and_alignment_in_their_project_only() {
        let home = std::env::temp_dir().join(format!("pero-ontology-{}", uuid::Uuid::new_v4()));
        let store = ProjectOntologies::new(&home.join("settings.json"));
        let project = |id: &str| {
            ResearchProject::new(id.into(), "Project".into(), String::new(), None).unwrap()
        };
        let (first, second) = (project("first"), project("second"));
        let v1 = serde_json::json!([{
            "id":"a","ontologyVersion":1,"decision":"accepted",
            "triple":{"subject":"Transformer","subjectType":"method","predicate":"applies_to","object":"Measurements","objectType":"dataset"},
            "evidence":{"source":{"kind":"paper","paperId":"p","paperRevision":"r","documentId":"d","fileDigest":"f","page":1,"startLine":1,"endLine":2},"title":"Paper","quote":"Quote"}
        }]);
        std::fs::create_dir_all(&store.directory).unwrap();
        std::fs::write(
            store.path(&first),
            serde_json::to_vec(&serde_json::json!({"assertions":v1})).unwrap(),
        )
        .unwrap();
        let act = |at_ms| Act {
            actor: Actor::LocalProfile,
            at_ms,
            reason: "Checked".to_owned().try_into().unwrap(),
        };
        store
            .update(&first, |ontology| {
                ontology
                    .review("a", ReviewChoice::Revert, act(1))
                    .map(|_| ())
            })
            .unwrap();
        let id = store
            .update(&first, |ontology| {
                let end = AssertionEnd {
                    assertion_id: "a".into(),
                    end: End::Object,
                };
                let target = AlignTarget::New {
                    id: format!("obj-{}", "a".repeat(32)),
                    label: "Measurements".into(),
                    owner: None,
                };
                ontology
                    .align(&[end], target, act(2))
                    .map(|object| object.id.clone())
            })
            .unwrap();
        assert!(
            store
                .update(&first, |ontology| ontology
                    .review("a", ReviewChoice::Revert, act(3))
                    .map(|_| ()))
                .is_err()
        );
        let saved: serde_json::Value =
            serde_json::from_slice(&std::fs::read(store.path(&first)).unwrap()).unwrap();
        assert_eq!(saved["assertions"], v1);
        assert_eq!(saved["history"].as_array().unwrap().len(), 2);
        let key = ObjectKey::Object { id };
        assert_eq!(
            store
                .read(&first)
                .unwrap()
                .page(&key)
                .unwrap()
                .references
                .len(),
            1
        );
        assert!(store.read(&second).unwrap().page(&key).is_err());
        std::fs::remove_dir_all(home).unwrap();
    }
}
