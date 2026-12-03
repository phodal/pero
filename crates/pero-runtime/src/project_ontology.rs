//! Stores the Project ontology alongside the profile's other Project records.
use pero_contracts::{
    project_ontology::{Assertion, Decision, ProjectOntology},
    research_project::ResearchProject,
};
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

    pub fn propose(
        &self,
        project: &ResearchProject,
        assertion: Assertion,
    ) -> io::Result<Assertion> {
        let mut ontology = self.read(project)?;
        let result = ontology
            .propose(assertion)
            .map_err(io::Error::other)?
            .clone();
        self.save(project, &ontology)?;
        Ok(result)
    }

    pub fn review(
        &self,
        project: &ResearchProject,
        id: &str,
        decision: Decision,
    ) -> io::Result<Assertion> {
        let mut ontology = self.read(project)?;
        let result = ontology
            .review(id, decision)
            .map_err(io::Error::other)?
            .clone();
        self.save(project, &ontology)?;
        Ok(result)
    }

    fn save(&self, project: &ResearchProject, ontology: &ProjectOntology) -> io::Result<()> {
        std::fs::create_dir_all(&self.directory)?;
        crate::workspace_store::write(&self.path(project), &serde_json::to_vec(ontology)?)
    }
}
