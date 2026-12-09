//! Per-conversation resource views. A view does not own the resource or its producer.
use crate::{
    pane_tabs::OpenIntent, reader_state::ReaderState, workspace_session::MAX_NAVIGATION_HISTORY,
};
use serde::{Deserialize, Serialize};

use crate::pane_tabs::ViewId;

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ResourceSubject {
    Files,
    Artifacts,
    File(String),
    Artifact { id: String, generation: u64 },
    Changes,
    Terminal,
    Desktop,
}

impl ResourceSubject {
    pub fn file(path: &str) -> Option<Self> {
        // Preserve case and symlinks: these paths are relative to the session's
        // workspace, which need not be mounted on the UI machine.
        let mut parts = Vec::new();
        if path.starts_with('/') || path.contains(['\\', ':', '\0']) {
            return None;
        }
        for part in path.split('/') {
            match part {
                "" | "." => {}
                ".." => {
                    parts.pop()?;
                }
                part => parts.push(part),
            }
        }
        (!parts.is_empty()).then(|| Self::File(parts.join("/")))
    }

    pub fn warm(&self) -> bool {
        matches!(self, Self::Terminal | Self::Desktop)
    }
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct ResourceItem {
    pub id: ViewId,
    pub subject: ResourceSubject,
    pub reading: Option<ReaderState>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub scope: Option<crate::workspace_changes::ChangeScope>,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct ResourceTabSet {
    items: Vec<ResourceItem>,
    active: Option<ViewId>,
    preview: Option<ViewId>,
    pinned_count: usize,
    activation_history: Vec<ViewId>,
    closed: Vec<ResourceItem>,
    next_id: u64,
}

impl ResourceTabSet {
    pub fn items(&self) -> &[ResourceItem] {
        &self.items
    }
    pub fn active(&self) -> Option<&ResourceItem> {
        self.item(self.active?)
    }
    pub fn preview(&self) -> Option<ViewId> {
        self.preview
    }
    pub fn item(&self, id: ViewId) -> Option<&ResourceItem> {
        self.items.iter().find(|item| item.id == id)
    }
    pub fn find(&self, subject: &ResourceSubject) -> Option<ViewId> {
        self.items
            .iter()
            .find(|item| &item.subject == subject)
            .map(|item| item.id)
    }
    pub fn closed(&self) -> &[ResourceItem] {
        &self.closed
    }
    pub fn is_pinned(&self, id: ViewId) -> bool {
        self.items
            .iter()
            .take(self.pinned_count)
            .any(|item| item.id == id)
    }

    pub fn activate(&mut self, id: ViewId) -> bool {
        if self.item(id).is_none() {
            return false;
        }
        self.active = Some(id);
        self.activation_history.retain(|entry| *entry != id);
        self.activation_history.insert(0, id);
        true
    }

    pub fn open(&mut self, subject: ResourceSubject, intent: OpenIntent) -> Option<ViewId> {
        let subject = match subject {
            ResourceSubject::File(path) => ResourceSubject::file(&path)?,
            subject => subject,
        };
        if intent == OpenIntent::Preview && subject.warm() {
            return None;
        }
        if let Some(id) = self.find(&subject) {
            if intent == OpenIntent::Permanent && self.preview == Some(id) {
                self.preview = None;
            }
            if intent != OpenIntent::Background {
                self.activate(id);
            }
            return Some(id);
        }
        let mut at = self
            .active
            .and_then(|id| self.items.iter().position(|item| item.id == id))
            .map_or(self.items.len(), |index| index + 1)
            .max(self.pinned_count);
        self.next_id = self.next_id.checked_add(1)?;
        let id = ViewId(self.next_id);
        if intent == OpenIntent::Preview {
            if let Some(previous) = self.preview.replace(id) {
                if let Some(index) = self.items.iter().position(|item| item.id == previous) {
                    at = index;
                    self.items.remove(index);
                    self.activation_history.retain(|id| *id != previous);
                }
            }
        }
        self.items.insert(
            at.min(self.items.len()),
            ResourceItem {
                id,
                subject,
                reading: None,
                scope: None,
            },
        );
        if intent != OpenIntent::Background || self.active.is_none() {
            self.activate(id);
        } else {
            self.activation_history.push(id);
        }
        Some(id)
    }

    pub fn pin(&mut self, id: ViewId, pinned: bool) -> bool {
        let Some(at) = self.items.iter().position(|item| item.id == id) else {
            return false;
        };
        if (at < self.pinned_count) == pinned {
            return false;
        }
        let item = self.items.remove(at);
        if pinned {
            if self.preview == Some(id) {
                self.preview = None;
            }
            self.items.insert(self.pinned_count, item);
            self.pinned_count += 1;
        } else {
            self.pinned_count -= 1;
            self.items.insert(self.pinned_count, item);
        }
        true
    }

    pub fn keyboard_close_target(&mut self) -> Option<ViewId> {
        let active = self.active?;
        if !self.is_pinned(active) {
            return Some(active);
        }
        if let Some(item) = self.items.get(self.pinned_count) {
            self.activate(item.id);
        }
        None
    }

    pub fn close(&mut self, id: ViewId) -> Option<ResourceItem> {
        if self.is_pinned(id) {
            return None;
        }
        let index = self.items.iter().position(|item| item.id == id)?;
        let removed = self.items.remove(index);
        if self.preview == Some(id) {
            self.preview = None;
        } else {
            self.closed
                .drain(..self.closed.len().saturating_sub(MAX_NAVIGATION_HISTORY - 1));
            self.closed.push(removed.clone());
        }
        self.activation_history.retain(|entry| *entry != id);
        if self.active == Some(id) {
            self.active = self.activation_history.first().copied();
        }
        Some(removed)
    }

    pub fn reopen(&mut self) -> Option<ViewId> {
        let closed = self.closed.pop()?;
        let existing = self.find(&closed.subject);
        let id = self.open(closed.subject, OpenIntent::History)?;
        if existing.is_none() {
            self.observe(id, closed.reading);
            if let Some(scope) = closed.scope {
                self.change_scope(scope);
            }
        }
        Some(id)
    }

    pub fn change_scope(&mut self, scope: crate::workspace_changes::ChangeScope) {
        if let Some(item) = self
            .items
            .iter_mut()
            .find(|item| item.subject == ResourceSubject::Changes)
        {
            item.scope = Some(scope);
        }
    }

    pub fn valid(&self) -> bool {
        let usable = |item: &ResourceItem| {
            item.id.0 > 0
                && item.id.0 <= self.next_id
                && (!matches!(&item.subject, ResourceSubject::File(path)
                    if ResourceSubject::file(path).as_ref() != Some(&item.subject)))
                && (item.scope.is_none() || item.subject == ResourceSubject::Changes)
        };
        self.pinned_count <= self.items.len()
            && self.closed.len() <= MAX_NAVIGATION_HISTORY
            && self.active.is_none_or(|id| self.item(id).is_some())
            && (self.items.is_empty() == self.active.is_none())
            && self.preview.is_none_or(|id| {
                self.item(id)
                    .is_some_and(|item| !item.subject.warm() && !self.is_pinned(id))
            })
            && self.activation_history.len() == self.items.len()
            && self.activation_history.iter().enumerate().all(|(at, id)| {
                self.item(*id).is_some() && !self.activation_history[..at].contains(id)
            })
            && self.items.iter().enumerate().all(|(at, item)| {
                usable(item)
                    && !self.items[..at]
                        .iter()
                        .any(|other| other.id == item.id || other.subject == item.subject)
            })
            && self.closed.iter().all(usable)
    }

    pub fn observe(&mut self, id: ViewId, reading: Option<ReaderState>) {
        if let Some(item) = self.items.iter_mut().find(|item| item.id == id) {
            item.reading = reading;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use OpenIntent::*;

    #[test]
    fn resource_transitions_keep_identity_and_only_one_disposable_preview() {
        let mut tabs = ResourceTabSet::default();
        let changes = tabs.open(ResourceSubject::Changes, Permanent).unwrap();
        let a = tabs
            .open(ResourceSubject::file("src/./a").unwrap(), Preview)
            .unwrap();
        assert_eq!(
            tabs.open(ResourceSubject::File("src/inner/../a".into()), Preview),
            Some(a)
        );
        let b = tabs
            .open(ResourceSubject::File("src/b".into()), Background)
            .unwrap();
        assert_eq!(tabs.active().unwrap().id, a);
        assert_eq!(tabs.preview(), Some(a));
        let c = tabs
            .open(
                ResourceSubject::Artifact {
                    id: "test".into(),
                    generation: 1,
                },
                Preview,
            )
            .unwrap();
        assert!(tabs.item(a).is_none());
        assert!(tabs.closed().is_empty());
        tabs.change_scope(crate::workspace_changes::ChangeScope::Turn);
        tabs.change_scope(crate::workspace_changes::ChangeScope::Worktree);
        assert_eq!(
            tabs.open(ResourceSubject::Changes, Permanent),
            Some(changes)
        );
        assert_eq!(
            tabs.item(changes).unwrap().scope,
            Some(crate::workspace_changes::ChangeScope::Worktree)
        );
        assert!(tabs.pin(changes, true));
        assert!(tabs.close(changes).is_none());
        assert_eq!(tabs.keyboard_close_target(), None);
        assert_ne!(tabs.active().unwrap().id, changes);
        assert!(tabs.open(ResourceSubject::Terminal, Preview).is_none());
        tabs.observe(
            b,
            Some(ReaderState {
                query: "needle".into(),
                ..Default::default()
            }),
        );
        tabs.close(b).unwrap();
        let json = serde_json::to_string(&tabs).unwrap();
        let mut tabs: ResourceTabSet = serde_json::from_str(&json).unwrap();
        assert!(tabs.valid());
        let reopened = tabs.reopen().unwrap();
        assert_ne!(reopened, b);
        assert_eq!(
            tabs.item(reopened).unwrap().reading.as_ref().unwrap().query,
            "needle"
        );
        assert_eq!(tabs.preview(), Some(c));
    }
}
