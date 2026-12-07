//! Save one Notebook revision from text already observed in the primary conversation.
use crate::{apps::Apps, research_assets};
use pero_contracts::{
    HostEvent,
    context::{ContextContent, ContextKind, ContextReference},
    research_project::{NotebookProjectLink, ProjectResourceRef},
};
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use sha2::{Digest, Sha256};
use std::path::PathBuf;

#[derive(Debug, Deserialize, Serialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub(crate) struct NoteDraft {
    title: String,
    sections: Vec<NoteSection>,
    source_heading: String,
}

#[derive(Debug, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
struct NoteSection {
    heading: String,
    paragraphs: Vec<String>,
}

pub(crate) struct SaveNote {
    pub settings: PathBuf,
    pub project: String,
    pub thread: String,
    pub request_id: String,
    pub draft: NoteDraft,
    pub source: String,
}

#[derive(Deserialize)]
struct Revision {
    id: String,
    title: String,
    revision: u64,
}

pub(crate) struct SavedNote {
    settings: PathBuf,
    project: String,
    request_id: String,
    source_digest: String,
    revision: Revision,
}

pub(crate) fn source(events: &[HostEvent], thread: &str, quote: &str) -> Result<String, String> {
    if quote.trim().is_empty() || quote.chars().take(201).count() > 200 {
        return Err(
            "Choose a distinctive exact quote of up to 200 characters from the original text"
                .into(),
        );
    }
    for event in events
        .iter()
        .rev()
        .filter(|event| event.kind == "user_message" && event.thread_id.as_deref() == Some(thread))
    {
        if let Some(contexts) = event.data.get("contexts") {
            let contexts: Vec<ContextReference> =
                serde_json::from_value(contexts.clone()).unwrap_or_default();
            for context in contexts {
                if matches!(context.kind, ContextKind::File | ContextKind::Selection)
                    && let ContextContent::Text { text } = context.content
                    && text.contains(quote)
                {
                    return Ok(text);
                }
            }
        }
        if event.text.contains(quote) {
            return Ok(event.text.clone());
        }
    }
    Err("That quote does not occur in a user message or selected text in this conversation".into())
}

impl SaveNote {
    pub fn save(self, apps: &Apps) -> Result<SavedNote, String> {
        pero_contracts::project_agent::request_key(&self.request_id)?;
        crate::project_ontology::saved_project(&self.settings, &self.project)?;
        let backend = apps.notebook_project_access()?;
        let key = serde_json::to_vec(&(&self.project, &self.thread, &self.request_id))
            .map_err(|e| e.to_string())?;
        let identity = format!("{:x}", Sha256::digest(key));
        let source_digest = format!("{:x}", Sha256::digest(self.source.as_bytes()));
        let revision: Revision = research_assets::post(
            &research_assets::client(15)?,
            &backend,
            "/internal/project-note",
            &json!({"id": &identity[..32], "draft": self.draft, "source": self.source}),
        )?;
        Ok(SavedNote {
            settings: self.settings,
            project: self.project,
            request_id: self.request_id,
            source_digest,
            revision,
        })
    }
}

impl SavedNote {
    pub fn associate(self) -> Value {
        let change = NotebookProjectLink {
            project_id: self.project.clone(),
            entry_id: self.revision.id.clone(),
            revision: self.revision.revision,
            expected_revision: None,
            linked: true,
            read_only: false,
        };
        let location = ProjectResourceRef::new(
            "notebook".into(),
            "entry".into(),
            change.entry_id.clone(),
            change.revision.to_string(),
        )
        .ok()
        .and_then(|reference| reference.notebook_revision_location());
        let association = (|| {
            let project = crate::project_ontology::saved_project(&self.settings, &self.project)?;
            let already_linked = project.resources.iter().any(|reference| {
                reference.app == "notebook"
                    && reference.kind == "entry"
                    && reference.id == change.entry_id
                    && reference.revision == change.revision.to_string()
            });
            if !already_linked {
                let preferences =
                    pero_runtime::settings::save_notebook_project_link(&self.settings, &change)
                        .map_err(|e| e.to_string())?;
                let mut event = HostEvent::new("workbench_settings", None, String::new());
                event.data = json!(preferences);
                let _ = crate::emit(event);
            }
            let mut event = HostEvent::new("project_materials_saved", None, self.project);
            event.data = json!({"app":"notebook"});
            let _ = crate::emit(event);
            Ok::<_, String>(())
        })();
        json!({
            "status": if association.is_ok() { "saved" } else { "association_pending" },
            "associationError": association.err(),
            "requestId": self.request_id, "entryId": self.revision.id, "revision": self.revision.revision,
            "title": self.revision.title, "sourceSha256": self.source_digest, "location": location,
            "appLinks": location.map(|url| vec![json!({"label": self.revision.title, "url": url})]).unwrap_or_default(),
        })
    }
}
