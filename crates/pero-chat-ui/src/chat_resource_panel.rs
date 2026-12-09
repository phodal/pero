use crate::{
    panel::{ChatAction, ChatPanel},
    resource_panel::{ResourcePrimary, ResourceTabAction, panel_launcher, resource_tab_strip},
    session_artifacts::ArtifactCollection,
};
use gpui_kit::*;
use pero_contracts::{
    pane_tabs::OpenIntent, resource_tabs::ResourceSubject, workbench::ResourceTab,
};

impl ChatPanel {
    /// Show the injected terminal pane. The dock keeps owning shells and PTYs;
    /// this only selects the resource that presents them.
    pub fn open_terminal_pane(&mut self, cx: &mut Context<Self>) {
        if self.active_chat.is_none() {
            self.new_chat(cx);
        }
        let Some(thread) = self
            .active_chat
            .and_then(|index| self.chats.get(index))
            .map(|chat| chat.id.clone())
        else {
            return;
        };
        self.capture_resource_reading(&thread, cx);
        self.artifacts
            .conversations
            .entry(thread)
            .or_default()
            .show_pane(ResourceSubject::Terminal);
        cx.emit(ChatAction::ResourceTabsChanged);
        if self.compact {
            cx.emit(ChatAction::CompactNeedsSpace);
        }
        cx.notify();
    }

    /// Whether the terminal is the resource currently filling the column.
    pub fn terminal_pane_shown(&self) -> bool {
        self.active_chat
            .and_then(|index| self.chats.get(index))
            .and_then(|chat| self.artifacts.conversations.get(&chat.id))
            .is_some_and(|state| state.open && state.primary() == ResourcePrimary::Terminal)
    }

    /// Close the terminal projection without touching the dock’s shells or PTYs.
    pub fn close_terminal_pane(&mut self, cx: &mut Context<Self>) {
        let Some(thread) = self
            .active_chat
            .and_then(|index| self.chats.get(index))
            .map(|chat| chat.id.clone())
        else {
            return;
        };
        let id = self
            .artifacts
            .conversations
            .get(&thread)
            .and_then(|state| state.tabs.find(&ResourceSubject::Terminal));
        if let Some(id) = id {
            self.apply_resource_tab(&thread, ResourceTabAction::Close(id), cx);
        }
    }

    pub(crate) fn reveal_resource_column(&mut self, thread: &str, cx: &mut Context<Self>) {
        self.artifacts
            .conversations
            .entry(thread.into())
            .or_default()
            .open = true;
        self.sync_resource_projection(thread, cx);
        if self.compact {
            cx.emit(ChatAction::CompactNeedsSpace);
        }
        cx.notify();
    }

    pub fn resource_tabs_checkpoint(
        &mut self,
        cx: &App,
    ) -> std::collections::BTreeMap<String, pero_contracts::resource_tabs::ResourceTabSet> {
        let threads = self
            .chats
            .iter()
            .map(|chat| chat.id.clone())
            .collect::<Vec<_>>();
        for thread in &threads {
            self.capture_resource_reading(thread, cx);
        }
        threads
            .into_iter()
            .filter_map(|thread| {
                let state = self.artifacts.conversations.get(&thread)?;
                (!state.tabs.items().is_empty() || !state.tabs.closed().is_empty())
                    .then(|| (thread, state.tabs.clone()))
            })
            .collect()
    }

    pub fn restore_resource_tabs(
        &mut self,
        saved: &std::collections::BTreeMap<String, pero_contracts::resource_tabs::ResourceTabSet>,
        cx: &mut Context<Self>,
    ) {
        for (thread, tabs) in saved {
            if !self.chats.iter().any(|chat| chat.id == *thread) {
                continue;
            }
            let state = self
                .artifacts
                .conversations
                .entry(thread.clone())
                .or_default();
            if state.tabs.items().is_empty() && state.tabs.closed().is_empty() && !state.open {
                // Restore identities and reader state, not the warm renderer.
                state.tabs = tabs.clone();
            }
        }
        cx.notify();
    }

    pub(crate) fn capture_resource_reading(&mut self, thread: &str, cx: &App) {
        let Some(state) = self.artifacts.conversations.get_mut(thread) else {
            return;
        };
        let Some(item) = state.tabs.active() else {
            return;
        };
        let ResourceSubject::File(path) = &item.subject else {
            return;
        };
        if let Some(reader) = self
            .files
            .conversations
            .get(thread)
            .filter(|browser| browser.preview_path.as_ref() == Some(path))
            .and_then(|browser| browser.reader.as_ref())
        {
            let reading = reader.read(cx).reading_state(cx);
            state.tabs.observe(item.id, Some(reading));
        }
    }

    pub(crate) fn sync_resource_projection(&mut self, thread: &str, cx: &mut Context<Self>) {
        let Some(state) = self.artifacts.conversations.get_mut(thread) else {
            return;
        };
        let subject = state.tabs.active().map(|item| item.subject.clone());
        match subject {
            Some(ResourceSubject::File(path)) => {
                if !self.files.conversations.get(thread).is_some_and(|browser| {
                    browser.preview_open && browser.preview_path.as_ref() == Some(&path)
                }) {
                    self.load_resource_file(thread, &path, cx);
                }
            }
            Some(ResourceSubject::Files) => {
                if let Some(browser) = self.files.conversations.get_mut(thread) {
                    browser.preview_open = false;
                }
                self.ensure_files(thread, cx);
            }
            Some(ResourceSubject::Artifact { id, generation }) => {
                if state.selected.as_ref() != Some(&(id.clone(), generation)) {
                    self.select_artifact_source(thread, &id, generation, false, cx);
                }
            }
            Some(ResourceSubject::Changes) => {
                self.restore_changes_scope(thread, cx);
            }
            Some(ResourceSubject::Artifacts) => {
                state.selected = None;
                state.chart = None;
                state.pending = None;
            }
            _ => {}
        }
    }

    fn apply_resource_tab(
        &mut self,
        thread: &str,
        action: ResourceTabAction,
        cx: &mut Context<Self>,
    ) {
        self.capture_resource_reading(thread, cx);
        let Some(state) = self.artifacts.conversations.get_mut(thread) else {
            return;
        };
        match action {
            ResourceTabAction::Select(id) => {
                if !state.tabs.activate(id) {
                    return;
                }
                state.launcher = false;
            }
            ResourceTabAction::Close(id) => {
                if state.tabs.close(id).is_none() {
                    return;
                }
            }
            ResourceTabAction::Pin(id, pinned) => {
                state.tabs.pin(id, pinned);
            }
            ResourceTabAction::Keep(id) => {
                if let Some(item) = state.tabs.item(id) {
                    state.tabs.open(item.subject.clone(), OpenIntent::Permanent);
                }
            }
            ResourceTabAction::Reopen => {
                if state.tabs.reopen().is_none() {
                    return;
                }
                state.launcher = false;
            }
            ResourceTabAction::Launcher => {
                self.open_panel_launcher(thread, cx);
                return;
            }
        }
        self.sync_resource_projection(thread, cx);
        cx.emit(ChatAction::ResourceTabsChanged);
        cx.notify();
    }

    pub fn close_resource_tab_at_focus(&mut self, window: &Window, cx: &mut Context<Self>) -> bool {
        let Some(thread) = self
            .active_chat
            .and_then(|index| self.chats.get(index))
            .map(|chat| chat.id.clone())
        else {
            return false;
        };
        let focused = self
            .artifacts
            .conversations
            .get(&thread)
            .is_some_and(|state| {
                state.open
                    && state
                        .resource_focus
                        .as_ref()
                        .is_some_and(|focus| focus.contains_focused(window, cx))
            });
        if focused {
            self.close_focused_resource_tab(&thread, cx);
        }
        focused
    }

    pub(crate) fn close_focused_resource_tab(&mut self, thread: &str, cx: &mut Context<Self>) {
        // A pinned active tab can move focus without closing a slot.
        self.capture_resource_reading(thread, cx);
        let Some(state) = self.artifacts.conversations.get_mut(thread) else {
            return;
        };
        if let Some(id) = state.tabs.keyboard_close_target() {
            self.apply_resource_tab(thread, ResourceTabAction::Close(id), cx);
        } else {
            self.sync_resource_projection(thread, cx);
            cx.emit(ChatAction::ResourceTabsChanged);
            cx.notify();
        }
    }

    pub(crate) fn open_panel_launcher(&mut self, thread: &str, cx: &mut Context<Self>) {
        let state = self
            .artifacts
            .conversations
            .entry(thread.into())
            .or_default();
        state.open = true;
        state.launcher = true;
        state.inline_open = false;
        if self.compact {
            cx.emit(ChatAction::CompactNeedsSpace);
        }
        cx.notify();
    }

    pub(crate) fn select_panel_view(
        &mut self,
        thread: &str,
        pane: ResourcePrimary,
        cx: &mut Context<Self>,
    ) {
        self.capture_resource_reading(thread, cx);
        match pane {
            ResourcePrimary::Launcher => self.open_panel_launcher(thread, cx),
            ResourcePrimary::Files => self.choose_resource_tab(thread, ResourceTab::Files, cx),
            ResourcePrimary::Artifacts => self.open_resource_tab(ResourceTab::Artifacts, cx),
            ResourcePrimary::Changes => self.open_changes_pane(thread, cx),
            ResourcePrimary::Terminal => self.open_terminal_pane(cx),
            ResourcePrimary::Desktop => self.open_desktop_pane(cx),
        }
    }

    pub(crate) fn conversation_panel_launcher(
        &self,
        thread: &str,
        cx: &Context<Self>,
    ) -> AnyElement {
        let mut available = vec![
            ResourcePrimary::Files,
            ResourcePrimary::Artifacts,
            ResourcePrimary::Changes,
            ResourcePrimary::Terminal,
        ];
        if self.desktop_pane_available() {
            available.push(ResourcePrimary::Desktop);
        }
        let owner = cx.entity().downgrade();
        let selection_thread = thread.to_owned();
        panel_launcher(
            &available,
            &self.locale,
            move |pane, cx| {
                let _ = owner.update(cx, |this, cx| this.select_panel_view(&selection_thread, pane, cx));
            },
            |pane| self.artifact_probe(thread, pane.label()),
            cx,
        )
    }

    pub(crate) fn conversation_panel_tabs(
        &self,
        thread: &str,
        state: &ArtifactCollection,
        cx: &Context<Self>,
    ) -> AnyElement {
        let owner = cx.entity().downgrade();
        let thread = thread.to_owned();
        resource_tab_strip(
            &state.tabs,
            state.launcher,
            |subject| match subject {
                ResourceSubject::Artifact { id, generation } => state
                    .items
                    .iter()
                    .find(|item| &item.id == id)
                    .map(|item| format!("{} · v{generation}", item.title)),
                _ => None,
            },
            &self.locale,
            move |action, cx| {
                let _ = owner.update(cx, |this, cx| this.apply_resource_tab(&thread, action, cx));
            },
            cx,
        )
    }
}
