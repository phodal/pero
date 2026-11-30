//! Host event fold for an open chat panel.
use crate::session_state::SessionState;
use crate::{
    conversation::{Conversation, StreamItem},
    history_recovery::HistoryLoad,
    panel::ChatPanel,
};
use gpui_kit::prelude::*;
use pero_contracts::{HostEvent, session_history::{SessionReplay, recorded_kind}};
use serde_json::json;

impl ChatPanel {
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
                if let Some(id)=event.data["request_id"].as_str() { chat.resolve_question(id); }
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
}
