use crate::session_state::SessionState;
use crate::{
    conversation::{Conversation, StreamItem},
    history_recovery::HistoryLoad,
    panel::ChatPanel,
};
use gpui_kit::{
    component::{button::*, *},
    prelude::*,
    *,
};
use pero_contracts::{HostEvent, session_history::{SessionReplay, recorded_kind}};
use serde_json::json;

pub(crate) use crate::process::TranscriptRow as RenderItem;
pub(crate) fn render_items(chat: &Conversation) -> Vec<RenderItem> {
    use crate::process::ProcessEntry;
    crate::process::transcript_rows(chat.timeline.iter().filter_map(|item| match *item {
        StreamItem::Message(index) => {
            let message = &chat.messages[index];
            if message.role == "thought" {
                (!message.text.trim().is_empty()).then_some(ProcessEntry::Thought(index))
            } else { Some(ProcessEntry::Reply(index)) }
        }
        StreamItem::Tool(index) => {
            let tool = &chat.tools[index];
            (!(tool.cancelled && !crate::tool_ui::visible_output(&tool.content, &tool.output)))
                .then_some(ProcessEntry::Tool(index))
        }
    }))
}

pub(crate) fn process_open(chat: &Conversation, group: &crate::process::ProcessGroup, expanded: &std::collections::HashSet<String>) -> bool {
    group.members().len() == 1 || expanded.contains(&format!("{}/process:{}", chat.id, group.first().key()))
        || group.members().iter().any(|entry| match *entry {
            crate::process::ProcessEntry::Thought(index) => chat.thinking.open(index),
            crate::process::ProcessEntry::Tool(index) => expanded.contains(&format!("{}/{}", chat.id, chat.tools[index].id)),
            _ => false,
        })
}

pub(crate) fn process_member_visible(chat: &Conversation, member: crate::process::ProcessEntry, expanded: &std::collections::HashSet<String>) -> bool {
    render_items(chat).iter().any(|row| matches!(row, RenderItem::Process(group) if group.members().contains(&member) && process_open(chat, group, expanded)))
}

impl ChatPanel {
    pub fn sync_follow(&mut self, cx: &mut Context<Self>) {
        for (i, chat) in self.chats.iter_mut().enumerate() {
            let enabled = self.active_chat == Some(i) && self.visible;
            let open_tools = if enabled {
                render_items(chat).into_iter().flat_map(|row| match row {
                    RenderItem::Process(group) if process_open(chat, &group, &self.expanded_tools) => group.members().iter().filter_map(|member| match member {
                            crate::process::ProcessEntry::Tool(index) if self.expanded_tools.contains(&format!("{}/{}", chat.id, chat.tools[*index].id)) => Some(*index), _ => None,
                        }).collect::<Vec<_>>(),
                    _ => vec![],
                }).collect::<std::collections::HashSet<_>>()
            } else { std::collections::HashSet::new() };
            for message in &chat.messages {
                message.view.update(cx, |view, _| {
                    view.set_scroll_handle(enabled.then(|| self.chat_scroll.clone()))
                });
            }
            for (index, tool) in chat.tools.iter_mut().enumerate() {
                let open = open_tools.contains(&index);
                tool.set_body_open(open, cx);
                if let Some(reader) = &tool.reader {
                    reader.update(cx, |reader, cx| {
                        reader.set_scroll_handle(open.then(|| self.chat_scroll.clone()), cx)
                    });
                }
                if let Some(view) = &tool.view {
                    view.update(cx, |view, _| {
                        view.set_scroll_handle(open.then(|| self.chat_scroll.clone()))
                    });
                }
            }
        }
    }
    pub fn focus_chat(&mut self, index: Option<usize>, cx: &mut Context<Self>) {
        if index.is_some() { self.set_project_composer(None, cx); }
        if self.active_chat != index {
            self.expanded_mcp = None;
            if let Some(chat) = self.active_chat.and_then(|i| self.chats.get_mut(i)) {
                chat.team.dismiss();
                chat.draft = self
                    .composer_restore
                    .clone()
                    .unwrap_or_else(|| self.composer.read(cx).content());
                chat.draft_references = self.composer_state.references.clone();
            }
            self.composer_state = Default::default();
            self.attachments.clear();
            if let Some(chat) = index.and_then(|i| self.chats.get(i)) {
                self.composer_restore = Some(chat.draft.clone());
                self.composer_state.references = chat.draft_references.clone();
            } else {
                self.composer_restore = Some(gpui_kit::component::input::InputContent::new(""));
            }
        }
        let previous = self
            .active_chat
            .and_then(|i| self.chats.get(i))
            .map(|c| c.id.clone());
        self.active_chat = index;
        if self.visible {
            if let Some(chat) = index.and_then(|index| self.chats.get_mut(index)) { chat.notice.read(); }
        }
        let thread_id = index.and_then(|i| self.chats.get(i)).map(|c| c.id.clone());
        if previous != thread_id {
            cx.emit(crate::ChatAction::Selected { thread_id: thread_id.clone() });
            if let Some(thread) = thread_id { self.refresh_artifacts(&thread, cx); }
        }
        self.prepare_chat(cx);
        self.sync_follow(cx);
        cx.notify();
    }
    pub fn delete_chat(&mut self, index: usize, cx: &mut Context<Self>) {
        let Some(chat) = self.chats.get(index) else {
            self.deleting_chat = None;
            cx.notify();
            return;
        };
        if chat.state == SessionState::Draft {
            self.forget_chat(index, cx);
            return;
        }
        let id = chat.id.clone();
        self.command(json!({"action":"delete","thread_id":id}), cx);
    }
    fn forget_chat(&mut self, index: usize, cx: &mut Context<Self>) {
        let Some(chat) = self.chats.get(index) else {
            return;
        };
        let id = chat.id.clone();
        let active = self.active_chat == Some(index);
        self.expanded_tools
            .retain(|key| !key.starts_with(&format!("{id}/")));
        self.chats.remove(index);
        self.active_chat = match self.active_chat {
            Some(current) if current == index => None,
            Some(current) if current > index => Some(current - 1),
            current => current,
        };
        if self.deleting_chat.as_deref() == Some(id.as_str()) {
            self.deleting_chat = None;
        }
        if active {
            self.composer_restore = Some(gpui_kit::component::input::InputContent::new(""));
            self.composer_state = Default::default();
            self.attachments.clear();
            if self.active_chat.is_none() && !self.chats.iter().any(|chat| chat.scope == self.scope) {
                self.note_active_chat_removed();
            }
        }
        self.sync_follow(cx);
        cx.notify();
    }
    pub fn new_chat(&mut self, cx: &mut Context<Self>) {
        let empty = self.chats.iter().enumerate().rposition(|(index, chat)| {
            chat.scope == self.scope
                && chat.workspace == self.workspace
                && chat.can_retarget()
                && if self.active_chat == Some(index) {
                    self.composer.read(cx).value().trim().is_empty() && self.attachments.is_empty()
                } else {
                    chat.draft.text().trim().is_empty() && chat.draft_references.is_empty()
                }
        });
        if let Some(index) = empty {
            self.focus_chat(Some(index), cx);
        } else {
            self.new_draft(cx);
        }
        cx.emit(crate::ChatAction::Activated);
    }

    pub(crate) fn new_draft(&mut self, cx: &mut Context<Self>) {
        let agent = self
            .agents
            .get(self.agent_index)
            .map(|a| a.id.clone())
            .unwrap_or("codex".into());
        let id = self.next_chat_id();
        self.chats
            .push(Conversation::new(id, agent, self.t("chat.new").into()));
        self.chats.last_mut().unwrap().workspace = self.workspace.clone();
        self.chats.last_mut().unwrap().scope = self.scope.clone();
        self.error = None;
        self.focus_chat(Some(self.chats.len() - 1), cx);
    }

    fn next_chat_id(&mut self) -> String {
        self.next_request += 1;
        #[cfg(target_family = "wasm")]
        let now = js_sys::Date::now() as u64;
        #[cfg(not(target_family = "wasm"))]
        let now = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap_or_default()
            .as_millis() as u64;
        format!("chat-{}-{}", now, self.next_request)
    }

    pub(crate) fn prepare_chat(&mut self, cx: &mut Context<Self>) {
        if !self.connected || !self.replayed || !self.visible || self.workspace.is_empty() {
            return;
        }
        if let Some(i) = self.active_chat {
            self.load_thread_history(i, cx);
            if self.chats[i].state == SessionState::Draft
                && self
                    .agents
                    .iter()
                    .any(|agent| agent.id == self.chats[i].agent && agent.available)
            {
                self.chats[i].state = SessionState::Connecting;
                self.chats[i].workspace = self.workspace.clone();
                self.command(json!({"action":"new_session","thread_id":self.chats[i].id,"agent_id":self.chats[i].agent,"scope":self.chats[i].scope}),cx);
            }
        }
    }

    pub(crate) fn select_agent(&mut self, index: usize, cx: &mut Context<Self>) {
        let Some(agent) = self.agents.get(index).filter(|agent| agent.available) else {
            return;
        };
        if self.project_composer.scope.is_some() {
            if !self.project_starting() {
                self.agent_index = index;
                cx.notify();
            }
            return;
        }
        let id = agent.id.clone();
        if self
            .active_chat
            .and_then(|i| self.chats.get(i))
            .is_some_and(|chat| !chat.can_retarget())
        {
            return;
        }
        self.agent_index = index;
        if self.active_chat.is_none() {
            self.new_draft(cx);
        } else if self.active_chat.is_some_and(|i| self.chats[i].agent != id) {
            self.replace_empty_session(id, cx);
        }
        self.prepare_chat(cx);
        cx.notify();
    }

    pub(crate) fn retry_chat(&mut self, cx: &mut Context<Self>) {
        let Some(chat) = self.active_chat.and_then(|i| self.chats.get(i)) else {
            return;
        };
        if chat.can_retry() {
            self.replace_empty_session(chat.agent.clone(), cx);
        }
    }

    pub(crate) fn reconnect_chat(&mut self, cx: &mut Context<Self>) {
        let Some(chat) = self.active_chat.and_then(|i| self.chats.get(i)) else { return; };
        if self.connected && chat.can_reconnect() {
            cx.emit(crate::ChatAction::Command(pero_contracts::HostCommand::ReconnectSession {
                thread_id: chat.id.clone(),
            }));
        }
    }

    pub fn replacement_thread(&self, id: &str) -> Option<&str> {
        self.retired_chats.get(id).map(String::as_str)
    }

    fn replace_empty_session(&mut self, agent: String, cx: &mut Context<Self>) {
        let Some(index) = self.active_chat else {
            return;
        };
        if !self.chats[index].can_retarget() {
            return;
        }
        let mut replacement =
            Conversation::new(self.next_chat_id(), agent, self.t("chat.new").into());
        replacement.workspace = self.workspace.clone();
        replacement.scope = self.chats[index].scope.clone();
        replacement.draft = self
            .composer_restore
            .clone()
            .unwrap_or_else(|| self.composer.read(cx).content());
        replacement.draft_references = self.composer_state.references.clone();
        let old = std::mem::replace(&mut self.chats[index], replacement);
        for replacement in self.retired_chats.values_mut() {
            if *replacement == old.id {
                *replacement = self.chats[index].id.clone();
            }
        }
        self.retired_chats
            .insert(old.id.clone(), self.chats[index].id.clone());
        for insertion in &mut self.pending_prompts {
            if insertion.thread_id == old.id {
                insertion.thread_id = self.chats[index].id.clone();
            }
        }
        for selected in self.scope_selection.values_mut() {
            if *selected == old.id {
                *selected = self.chats[index].id.clone();
            }
        }
        cx.emit(crate::ChatAction::Selected {
            thread_id: Some(self.chats[index].id.clone()),
        });
        if old.state != SessionState::Draft {
            self.command(json!({"action":"delete","thread_id":old.id}), cx);
        }
        self.prepare_chat(cx);
        cx.notify();
    }
    pub fn send_chat(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if self.composer_state.loading && self.composer_state.resolve_range.is_some() {
            return;
        }
        let draft = self.current_composer_draft(cx);
        let text = draft.content.text().trim_end().to_owned();
        let contexts = crate::conversation::ComposerDraft::contexts(&draft.content, &draft.references);
        if !self.verify_composer_selection(&text, &contexts, cx) { return; }
        if self.project_composer.scope.is_some() {
            if self.validate_submission(&text, &contexts, cx) { self.start_project_from_composer(draft, cx); }
            return;
        }
        if !self.submit_prompt(text, contexts, cx) {
            return;
        }
        self.attachments.clear();
        self.composer_state = Default::default();
        if let Some(chat) = self.active_chat.and_then(|i| self.chats.get_mut(i)) {
            if chat.queued.is_some() {
                chat.queued_draft = Some(draft);
            }
            chat.draft = gpui_kit::component::input::InputContent::new("");
            chat.draft_references.clear();
        }
        self.composer
            .update(cx, |input, cx| input.set_value("", window, cx));
        crate::stream::scroll_after_layout(&self.chat_scroll, window);
    }

    fn restore_queued_prompt(&mut self, index: usize, cx: &mut Context<Self>) {
        let current_draft = (self.active_chat == Some(index)).then(|| self.current_composer_draft(cx));
        let chat = &mut self.chats[index];
        let Some(text) = chat.queued.take() else {
            return;
        };
        let contexts = std::mem::take(&mut chat.queued_contexts);
        if let Some(draft) = chat.queued_draft.take() {
            let active = current_draft.is_some();
            let tail = current_draft.unwrap_or_else(|| crate::conversation::ComposerDraft {
                content: chat.draft.clone(),
                references: chat.draft_references.clone(),
            });
            let restored = draft.prepend_to(tail);
            chat.draft = restored.content.clone();
            chat.draft_references = restored.references.clone();
            if active {
                self.composer_restore = Some(restored.content);
                self.composer_state = Default::default();
                self.composer_state.references = restored.references;
            }
        } else {
            self.pending_prompts.push(crate::panel::ComposerInsertion {
                thread_id: chat.id.clone(),
                text,
                contexts,
                replace: false,
                surface_request: None,
            });
        }
    }

    pub fn submit_prompt(
        &mut self,
        text: String,
        contexts: Vec<pero_contracts::context::ContextReference>,
        cx: &mut Context<Self>,
    ) -> bool {
        if self.project_composer.scope.is_some() || !self.validate_submission(&text, &contexts, cx) {
            return false;
        }
        if self.active_chat.is_none() {
            self.new_chat(cx);
        }
        self.submit_prompt_to(self.active_chat.unwrap(), text, contexts, cx)
    }

    fn validate_submission(
        &mut self,
        text: &str,
        contexts: &[pero_contracts::context::ContextReference],
        cx: &mut Context<Self>,
    ) -> bool {
        if text.trim().is_empty() && contexts.is_empty()
            || !self.connected
        {
            return false;
        }
        if let Err(error) = pero_contracts::context::validate_prompt_text(text)
            .and_then(|()| pero_contracts::context::ContextReference::validate_all(contexts))
        {
            self.error = Some(error.into());
            cx.notify();
            return false;
        }
        true
    }

    pub(crate) fn submit_prompt_to(
        &mut self,
        index: usize,
        text: String,
        contexts: Vec<pero_contracts::context::ContextReference>,
        cx: &mut Context<Self>,
    ) -> bool {
        if !self
            .agents
            .iter()
            .any(|agent| agent.id == self.chats[index].agent && agent.available)
        {
            return false;
        }
        let chat = &mut self.chats[index];
        if !chat.can_submit() {
            return false;
        }
        if contexts
            .iter()
            .any(|r| r.kind == pero_contracts::context::ContextKind::Image)
            && !chat.session_id.is_empty()
            && !chat.capabilities.images
        {
            chat.error =
                Some(pero_contracts::i18n::text(&self.locale, "composer.image_unsupported").into());
            cx.notify();
            return false;
        }
        if chat.messages.is_empty() {
            chat.title.prompt(&text);
        }
        chat.error = None;
        let value = if matches!(chat.state, SessionState::Draft | SessionState::AwaitingApp | SessionState::Connecting) {
            chat.queued = Some(text);
            chat.queued_contexts = contexts;
            None
        } else {
            chat.state = SessionState::Running;
            Some(json!({"action":"prompt","thread_id":chat.id,"text":text,"contexts":contexts}))
        };
        if let Some(value) = value {
            self.command(value, cx);
        } else {
            self.prepare_chat(cx);
        }
        cx.notify();
        true
    }
    pub fn receive_chat(&mut self, event: &HostEvent, cx: &mut Context<Self>) -> bool {
        if self.changes_event(event,cx) {return true;}
        if matches!(event.kind.as_str(), "thread_history" | "thread_history_error") {
            self.receive_thread_history(event, cx);
            return true;
        }
        if event
            .thread_id
            .as_ref()
            .is_some_and(|id| self.retired_chats.contains_key(id))
        {
            return true;
        }
        if event.kind == "replay" {
            // A refresh is a history snapshot, not a reset of the retained editor
            // or of newer live events that this surface has already observed.
            let selected = self
                .active_chat
                .and_then(|index| self.chats.get(index))
                .map(|chat| chat.id.clone());
            let retained = self
                .chats
                .iter()
                .map(|chat| chat.id.clone())
                .collect::<std::collections::HashSet<_>>();
            let Ok(replay) = serde_json::from_value::<SessionReplay>(event.data.clone()) else { return true; };
            for replayed in replay.events {
                if replayed.thread_id.as_ref().is_some_and(|id| !retained.contains(id)) {
                    self.receive_chat(&replayed, cx);
                }
            }
            if let Some(catalog) = replay.catalog {
                let brief_title = self.t("chat.brief_title").to_string();
                for summary in catalog {
                    if retained.contains(&summary.thread_id) {
                        continue;
                    }
                    if let Some(chat) = self.chats.iter_mut().find(|chat| chat.id == summary.thread_id) {
                        if !summary.has_messages && chat.project_agent.is_none() {
                            continue;
                        }
                        chat.history = HistoryLoad::Deferred;
                        if let Some(prompt) = summary.prompt_title {
                            chat.title = crate::conversation_title::ConversationTitle::new(prompt);
                            if chat.brief.is_some() {
                                chat.title.prompt(&brief_title);
                            }
                        }
                        chat.title.report(summary.reported_title.as_deref());
                    }
                }
            }
            let active: std::collections::HashSet<_> = replay.active.iter().map(String::as_str).collect();
            for chat in &mut self.chats {
                if !retained.contains(&chat.id) { chat.notice.read(); }
                let live = active.contains(chat.id.as_str());
                if live && chat.state == SessionState::Draft {
                    chat.state = SessionState::Connecting;
                }
                if !live && chat.state != SessionState::Draft {
                    chat.state = SessionState::Closed;
                    chat.permission = None;
                    chat.user_questions.clear();
                    chat.pending_model = None;
                    chat.pending_setting = None;
                    chat.flush(cx);
                }
            }
            let archived: Vec<usize> = self
                .chats
                .iter()
                .enumerate()
                .filter_map(|(index, chat)| {
                    (chat.state == SessionState::Closed && !active.contains(chat.id.as_str()))
                        .then_some(index)
                })
                .collect();
            for index in archived {
                self.seal_archived_mcp_views(index);
            }
            let interrupted = self
                .chats
                .iter()
                .enumerate()
                .filter_map(|(index, chat)| {
                    (chat.state == SessionState::Closed && chat.queued.is_some()).then_some(index)
                })
                .collect::<Vec<_>>();
            for index in interrupted {
                self.restore_queued_prompt(index, cx);
            }
            // Preparing a draft must not turn unused sessions into history entries
            // after a Host restart. Retained drafts still own their local input.
            self.chats.retain(|chat| {
                retained.contains(&chat.id)
                    || !chat.messages.is_empty()
                    || !chat.history.complete()
                    || chat.project_agent.is_some()
                    || active.contains(chat.id.as_str())
            });
            let initial_empty = !self.replayed
                && self.pending_prompts.is_empty()
                && self.composer.read(cx).value().is_empty()
                && selected
                    .as_ref()
                    .and_then(|id| self.chats.iter().find(|chat| &chat.id == id))
                    .is_some_and(|chat| {
                        chat.state == SessionState::Draft && chat.draft.text().is_empty()
                    });
            let restored = initial_empty
                .then(|| {
                    self.chats.iter().rposition(|chat| {
                        chat.scope == self.scope && chat.state != SessionState::Draft
                    })
                })
                .flatten();
            let next = restored
                .or_else(|| {
                    selected
                        .as_ref()
                        .and_then(|id| self.chats.iter().position(|chat| &chat.id == id))
                })
                .or_else(|| self.chats.iter().rposition(|chat| chat.scope == self.scope));
            let first_replay = !self.replayed;
            self.replayed = true;
            if self.project_composer.scope.is_none() {
                self.focus_chat(next, cx);
                if first_replay && self.visible {
                    self.retry_chat(cx);
                }
            }
            self.ensure_conversation_target(cx);
            cx.notify();
            return true;
        }
        if event.kind == "agents" {
            let selected = self
                .agents
                .get(self.agent_index)
                .map(|agent| agent.id.clone());
            self.agents = serde_json::from_value(event.data.clone()).unwrap_or_default();
            self.agent_index = selected
                .and_then(|id| {
                    self.agents
                        .iter()
                        .position(|agent| agent.id == id && agent.available)
                })
                .or_else(|| self.agents.iter().position(|agent| agent.available))
                .unwrap_or(0);
            self.workspace = event.text.clone();
            if let Some(index) = self.active_chat {
                if self.chats[index].state == SessionState::Draft {
                    if let Some(agent) = self.agents.get(self.agent_index) {
                        self.chats[index].agent = agent.id.clone();
                    }
                }
            }
            self.prepare_chat(cx);
            self.ensure_conversation_target(cx);
            cx.notify();
            return true;
        }
        if event.kind == "context_files" {
            self.next_request += 1;
            self.composer_state.pending_files = event
                .data
                .as_array()
                .into_iter()
                .flatten()
                .filter_map(|file| {
                    let source = file["path"].as_str()?.to_string();
                    Some(pero_contracts::context::ContextReference {
                        id: format!("file:{}:{source}", self.next_request),
                        kind: pero_contracts::context::ContextKind::File,
                        label: file["name"].as_str()?.into(),
                        source,
                        content: pero_contracts::context::ContextContent::Text {
                            text: file["text"].as_str()?.into(),
                        },
                    })
                })
                .collect();
            cx.notify();
            return true;
        }
        if event.kind == "workspace" {
            self.workspace = event.text.clone();
            if let Some(chat) = self.active_chat.and_then(|i| self.chats.get_mut(i)) {
                if chat.state == SessionState::Draft && chat.workspace.is_empty() {
                    // Initial Host discovery binds the retained draft, not a new conversation.
                    chat.workspace = self.workspace.clone();
                } else if chat.workspace != self.workspace && chat.can_retarget() {
                    let agent = chat.agent.clone();
                    self.replace_empty_session(agent, cx);
                }
            }
            self.prepare_chat(cx);
            self.ensure_conversation_target(cx);
            cx.notify();
            return true;
        }
        let Some(id) = event.thread_id.as_ref() else {
            return false;
        };
        if event.kind == "session_created" && !self.chats.iter().any(|c| &c.id == id) {
            self.chats.push(Conversation::new(
                id.clone(),
                event.data["agent"].as_str().unwrap_or("ACP").into(),
                self.t("chat.new").into(),
            ));
        }
        let Some(index) = self.chats.iter().position(|c| &c.id == id) else {
            return true;
        };
        if event.kind == "session_deleted" {
            self.forget_chat(index, cx);
            return true;
        }
        if recorded_kind(&event.kind) && !self.chats[index].history.complete() {
            // The Host writer will include this event in the requested body.
            if matches!(self.chats[index].history, HistoryLoad::Failed) {
                self.chats[index].history = HistoryLoad::Deferred;
            }
            self.load_thread_history(index, cx);
            return true;
        }
        let brief_title = self.t("chat.brief_title").to_string();
        let brief_request = self.t("chat.brief_request").to_string();
        let brief_context = self.t("chat.brief_context").to_string();
        let active = self.active_chat == Some(index);
        let chat = &mut self.chats[index];
        chat.notice.observe(&event.kind, self.visible && self.active_chat == Some(index));
        let mut followup = None;
        let mut restore_queue = false;
        let mut refresh_team = false;
        match event.kind.as_str() {
            "session_created" => {
                chat.state = SessionState::Connecting;
                chat.ordinary_origin = pero_contracts::session_history::OrdinarySessionOrigin::read(&event.data).is_some();
                chat.acp_load_supported = false;
                chat.archived_reconnect = None;
                chat.project_agent = event.data.get("projectAgent").and_then(|value| serde_json::from_value(value.clone()).ok());
                chat.workspace = event.data["workspace"].as_str().unwrap_or_default().into();
                chat.scope = event
                    .data
                    .get("scope")
                    .and_then(|value| serde_json::from_value(value.clone()).ok());
                chat.brief = crate::brief_conversation::BriefConversation::from_origin(
                    chat.scope.as_ref(), event.data["appBinding"]["app"].as_str(),
                    event.data["appBinding"]["run"].is_object(),
                );
            }
            "agent_info" => {
                chat.capabilities =
                    pero_contracts::composer_capabilities::AgentCapabilities::from_initialize(
                        &event.data,
                    )
                    .unwrap_or_default();
                chat.auth_methods =
                    serde_json::from_value(event.data["authMethods"].clone()).unwrap_or_default()
            }
            "session_authenticated" => {
                chat.state = SessionState::Idle;
                chat.error = None;
            }
            "session_auth_required" | "session_auth_error" => {
                if let Ok(methods) = serde_json::from_value(event.data["authMethods"].clone()) {
                    chat.auth_methods = methods;
                }
                chat.error = Some(event.text.clone());
                chat.state = SessionState::AuthRequired;
            }
            "user_message" => {
                if chat.messages.is_empty() {
                    chat.title.prompt(if chat.brief.is_some() { &brief_title } else { &event.text });
                }
                chat.push_user(event.text.clone(), cx);
                if let Some(message) = chat.messages.last_mut() {
                    let contexts = event.data["contexts"].as_array().map(Vec::as_slice).unwrap_or(&[]);
                    message.attached_files = crate::message_attachments::attachment_labels(&event.text, contexts);
                }
                if chat.brief.is_some() && chat.messages.len() == 1 {
                    let message = &mut chat.messages[0];
                    message.view.update(cx, |view, cx| view.replace(&brief_request, cx));
                    message.attached_files = vec![brief_context];
                }
            }
            "session_preparing" => {
                chat.state = SessionState::AwaitingApp;
                chat.error = None;
            }
            "session_connecting" => {
                chat.team.connect(None);
                if chat.can_reconnect() { chat.mcp = None; }
                chat.state = SessionState::Connecting;
            },
            "session_ready" => {
                chat.team.connect(event.data["peroTeamBoard"]["incarnation"].as_u64());
                chat.team.details_available = event.data["peroTeamBoard"]["details"].as_bool() == Some(true);
                chat.session_id = event.data["sessionId"].as_str().unwrap_or_default().into();
                chat.acp_load_supported = pero_contracts::session_history::ordinary_reconnect_id(&chat.agent, &event.data).is_some();
                if chat.mcp.is_none() { chat.mcp = serde_json::from_value(event.data["peroMcp"].clone()).ok(); }
                chat.config(&event.data);
                chat.state = SessionState::Idle;
                chat.error = None;
                if chat.queued.is_some()
                    && !chat.capabilities.images
                    && chat
                        .queued_contexts
                        .iter()
                        .any(|r| r.kind == pero_contracts::context::ContextKind::Image)
                {
                    chat.error = Some(
                        pero_contracts::i18n::text(&self.locale, "composer.image_unsupported")
                            .into(),
                    );
                    restore_queue = true;
                } else if let Some(text) = chat.queued.take() {
                    chat.state = SessionState::Running;
                    chat.queued_draft = None;
                    let contexts = std::mem::take(&mut chat.queued_contexts);
                    let value = json!({"action":"prompt","thread_id":chat.id,"text":text,"contexts":contexts});
                    followup = Some(value);
                }
            }
            "team_board" | "team_board_error" | "team_board_changed" | "team_task_detail" if active => {
                refresh_team = chat.team.receive(event);
            }
            "mcp_runtime" => {
                if let Ok(snapshot) = serde_json::from_value::<pero_contracts::mcp_runtime::McpRuntimeSession>(event.data.clone()) {
                    if chat.mcp.as_ref().is_none_or(|current| snapshot.can_replace(current)) { chat.mcp = Some(snapshot); }
                }
            }
            "session_update" => {
                if !chat.update(&event.data, cx) {
                    return true;
                }
            }
            "model_changed" => {
                chat.config(&event.data);
                chat.pending_model = None;
            }
            "configuration_changed" => {
                if let Ok(settings) = serde_json::from_value(event.data.clone()) {
                    chat.settings = settings;
                }
                chat.pending_setting = None;
            }
            "session_usage" => {
                if let Ok(usage) = serde_json::from_value(event.data.clone()) {
                    chat.usage = Some(usage);
                }
            }
            "turn_started" => chat.state = SessionState::Running,
            "turn_finished" => {
                chat.thinking.streaming(None);
                let reply = chat.timeline.last().and_then(|entry| match entry {
                    StreamItem::Message(index) if chat.messages[*index].role == "assistant" && !chat.messages[*index].text.trim().is_empty() => Some(*index),
                    _ => None,
                });
                chat.reply_actions.finish(reply, event.data["stopReason"] == "end_turn");
                chat.flush(cx);
                chat.state = SessionState::Idle;
                chat.permission = None;
                chat.user_questions.clear();
            }
            "user_questions" => {
                if let Ok(batch)=serde_json::from_value::<pero_contracts::user_questions::PendingQuestions>(event.data.clone()) {
                    if batch.request.validate().is_ok() && !chat.user_questions.iter().any(|form|form.batch.request_id==batch.request_id) {
                        chat.user_questions.push(crate::user_questions::QuestionForm::new(batch));
                    }
                }
            }
            "user_questions_resolved" => {
                if let Some(id)=event.data["request_id"].as_str() {chat.user_questions.retain(|form|form.batch.request_id!=id);}
            }
            "user_questions_error" => {
                if let Some(form)=chat.user_questions.iter_mut().find(|form|Some(form.batch.request_id.as_str())==event.data["request_id"].as_str()) {
                    form.submitted=false;
                    form.error=Some(event.text.clone());
                }
            }
            "permission" => {
                chat.permission_bounds = event.data["options"]
                    .as_array()
                    .into_iter()
                    .flatten()
                    .map(|_| Default::default())
                    .collect();
                chat.permission = Some(event.data.clone());
            }
            "session_error" => {
                chat.thinking.streaming(None);
                chat.pending_setting = None;
                chat.pending_model = None;
                chat.flush(cx);
                chat.error = Some(Self::localized_notice(&self.locale, event));
                chat.state = if chat.session_id.is_empty() || chat.state == SessionState::Closed {
                    SessionState::Closed
                } else {
                    SessionState::Idle
                };
                chat.permission = None;
                chat.user_questions.clear();
            }
            "session_closed" => {
                chat.team.connect(None);
                chat.thinking.streaming(None);
                chat.pending_setting = None;
                chat.pending_model = None;
                chat.flush(cx);
                chat.state = SessionState::Closed;
                chat.permission = None;
                chat.user_questions.clear();
            }
            _ => {}
        }
        restore_queue |= matches!(
            chat.state,
            SessionState::Closed | SessionState::AuthRequired
        );
        if restore_queue {
            self.restore_queued_prompt(index, cx);
        }
        if let Some(value) = followup {
            self.command(value, cx);
        }
        if refresh_team {
            self.refresh_team(cx);
        } else if active && event.kind == "team_board" {
            self.refresh_team_detail(cx);
        }
        if self.active_chat == Some(index)
            && (matches!(event.kind.as_str(), "session_ready" | "mcp_runtime" | "session_closed")
                || event.data["sessionUpdate"] == "available_commands_update")
        {
            if event.kind == "session_ready" && self.composer_state.open {
                self.request_composer_catalog(cx);
            }
            self.refresh_composer_shortcuts();
        }
        self.sync_follow(cx);
        cx.notify();
        true
    }
    fn localized_notice(locale: &str, event: &HostEvent) -> String {
        event
            .message_key
            .as_deref()
            .map(|key| pero_contracts::i18n::text(locale, key))
            .filter(|text| *text != "[missing translation]")
            .map(str::to_string)
            .unwrap_or_else(|| event.text.clone())
    }

    pub fn chat_view(&self, window: &mut Window, cx: &mut Context<Self>) -> AnyElement {
        if self.project_composer.scope.is_some() {
            let appearance = pero_theme::UiAppearance::global(cx).clone();
            let starting = self.project_starting();
            let hint = self.t(if starting {
                "project.agent.starting"
            } else if self.connected && !self.agents.iter().any(|agent| agent.available) {
                "chat.install_agent"
            } else {
                "project.agent.composer_hint"
            });
            return div().id("project-first-composer").flex_1().size_full().min_w_0().min_h_0()
                .flex().flex_col().justify_end().items_center().pb(px(pero_theme::SPACE_12))
                .child(self.composer_view(window, cx))
                .child(div().id("project-first-composer-hint").text_size(appearance.text(pero_theme::TextRole::Caption))
                    .when(starting, |el| el.role(Role::Status))
                    .text_color(appearance.palette.text_muted)
                    .px(px(pero_theme::SPACE_16)).child(hint))
                .into_any_element();
        }
        if crate::stream::near_bottom(&self.chat_scroll) {
            crate::stream::scroll_after_layout(&self.chat_scroll, window);
        }
        let p = &pero_theme::UiAppearance::global(cx).palette.clone();
        let credential_text = self.t("chat.credential_required");
        let chat = self.active_chat.and_then(|i| self.chats.get(i));
        let busy = chat.is_some_and(|c| c.busy());
        let id = chat.map(|c| c.id.clone()).unwrap_or_default();
        let credential_reminder = chat
            .is_some_and(|c| c.messages.is_empty() && c.error.as_deref() == Some(credential_text));
        let tools_unavailable = chat.filter(|c| c.state != SessionState::Closed)
            .and_then(|c| c.mcp.as_ref()).map(|mcp| mcp.failed_servers())
            .filter(|servers| !servers.is_empty())
            .map(|servers| self.t("chat.tools_unavailable").replace("{servers}", &servers.join(", ")));
        // Fill comes from the workbench content surface, dock, or float wrapper so
        // those owners can keep the leading content corner rounded.
        div().flex_1().min_h_0().min_w_0().flex().flex_col()
            .when(self.show_return_to_review,|el|el.child(
                div().px(px(12.)).py(px(8.)).border_b_1().border_color(p.border).child(
                    Button::new("contribution-return").outline().small().label(self.t("contribution.return_review")).on_click(cx.listener(|_,_,_,cx|{
                        cx.emit(crate::ChatAction::ReturnToReview);
                    })))))
            .when(!self.compact, |el| el.child(div().id("messages").flex_1().min_h_0().overflow_y_scroll().track_scroll(&self.chat_scroll).py(px(8.))
                .child(div().id("session-column").w_full().max_w(px(pero_theme::COMPOSER_MAX)).min_w_0().mx_auto().px(px(12.)).overflow_x_scroll()
                .when(chat.is_some_and(|chat| chat.state == SessionState::AwaitingApp), |el| el.child(
                    div().py(px(8.)).text_color(p.text_muted).child(self.t("chat.preparing_app"))))
                .when(chat.is_some_and(|c| !c.history.complete()), |el| {
                    let failed = chat.is_some_and(|c| matches!(c.history, HistoryLoad::Failed));
                    el.child(div().p(px(12.)).text_color(p.text_muted)
                        .child(self.t(if failed { "chat.panel_timeout" } else { "chat.panel_loading" }))
                        .when(failed, |el| el.child(Button::new("retry-thread-history").small().label(self.t("chat.retry"))
                            .on_click(cx.listener(|this, _, _, cx| this.retry_thread_history(cx)))))
                    )
                })
                .when(chat.is_none_or(|c|c.history.complete() && c.messages.is_empty()),|el|el.child(pero_theme::empty_state(
                    self.t("chat.welcome"),
                    Some(self.t(if self.connected && !self.agents.iter().any(|agent|agent.available){"chat.install_agent"}else if credential_reminder{"chat.credential_required"}else{"chat.description"}).into()),
                    pero_theme::Chrome::from_app(cx))))
                .children(chat.into_iter().flat_map(render_items).enumerate().map(|(row, item)| {
                    let conversation = chat.unwrap();
                    match item {
                        RenderItem::Reply(index) => self.reply_view(conversation, index, row, cx),
                        RenderItem::Process(group) => div()
                            .child(self.process_view(conversation, &group, row, cx))
                            .children(self.delivery_links(conversation, &group, cx))
                            .into_any_element(),
                    }
                }))
                .children(chat.and_then(|chat| self.inline_artifact_tail(chat, cx)))
                .when(busy,|el|el.child(div()
                    .text_size(pero_theme::UiAppearance::global(cx).text(pero_theme::TextRole::Body))
                    .text_color(p.text_muted)
                    .child(self.t(if chat.is_some_and(|c|c.state==SessionState::Connecting){"chat.preparing"}else{"chat.thinking"}))))
                .when_some(tools_unavailable.clone(), |el, warning| el.child(div().p(px(12.)).bg(p.warning_bg).text_color(p.warning).rounded(px(4.)).child(warning)))
                .when(chat.is_some_and(|c|c.error.is_some() && c.state!=SessionState::AuthRequired) && !credential_reminder,|el|el.child(div().p(px(14.)).bg(p.error_bg).text_color(p.error).rounded(px(6.)).child(chat.and_then(|c|c.error.clone()).unwrap_or_default()))))))
            .children(chat.filter(|c|c.state==SessionState::AuthRequired).into_iter().map(|chat|{
                div().w_full().max_w(px(pero_theme::COMPOSER_MAX)).min_w_0().mx_auto().mb(px(10.)).p(px(12.)).bg(p.warning_bg).rounded(px(4.))
                    .child(div().font_weight(FontWeight::MEDIUM).child(self.t("chat.signin")))
                    .when_some(chat.error.clone(),|el,error|el.child(div().mt(px(4.)).text_size(pero_theme::UiAppearance::global(cx).text(pero_theme::TextRole::Caption)).child(error)))
                    .child(div().mt(px(8.)).flex().gap(px(8.)).children(chat.auth_methods.iter().enumerate().map(|(i,method)|{
                        let method_id=method.id.clone();let thread=chat.id.clone();let interactive=method.kind.as_deref()==Some("terminal");
                        let command=method.terminal_command();
                        div().flex().flex_col().gap(px(8.))
                            .when_some(command,|el,command|el
                                .child(self.t("chat.login_in_terminal"))
                                .child(div().font_family("monospace").child(command)))
                            .when(command.is_none() && !method.description.is_empty(),|el|el.child(method.description.clone()))
                            .child(Button::new(("auth-method",i)).outline().small()
                                .relative().child(self.composer_bounds.authentication.probe())
                                .label(if command.is_some(){self.t("chat.login_complete").to_string()}else if interactive{self.t("chat.terminal_login").to_string()}else{method.name.clone()})
                                .disabled(interactive && command.is_none())
                                .on_click(cx.listener(move|this,_,_,cx|this.command(json!({"action":"authenticate","thread_id":thread,"method_id":method_id}),cx))))
                    })))
            }))
            .children(self.approval(&id, crate::approvals::ApprovalPlacement::Thread, cx))
            .children(self.user_questions(window, cx))
            .when_some(tools_unavailable.filter(|_| self.compact), |el, warning| {
                el.child(div().px(px(12.)).py(px(6.)).bg(p.warning_bg).text_color(p.warning).child(warning))
            })
            .when(self.compact && chat.is_some_and(|c| c.error.is_some() && c.state != SessionState::AuthRequired), |el| {
                el.child(div().px(px(12.)).py(px(6.)).bg(p.error_bg).text_color(p.error).child(chat.and_then(|c|c.error.clone()).unwrap_or_default()))
            })
            .when(!self.compact, |el| el.children(self.team_panel(cx)))
            .child(self.composer_view(window, cx))
            .into_any_element()
    }
}
