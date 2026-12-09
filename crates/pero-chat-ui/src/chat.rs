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
    pub(crate) fn forget_chat(&mut self, index: usize, cx: &mut Context<Self>) {
        let Some(chat) = self.chats.get(index) else {
            return;
        };
        let id = chat.id.clone();
        let active = self.active_chat == Some(index);
        self.expanded_tools
            .retain(|key| !key.starts_with(&format!("{id}/")));
        self.chats.remove(index);
        self.artifacts.conversations.remove(&id);
        self.files.conversations.remove(&id);
        cx.emit(crate::ChatAction::ResourceTabsChanged);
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

    pub(crate) fn replace_empty_session(&mut self, agent: String, cx: &mut Context<Self>) {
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

    pub(crate) fn restore_queued_prompt(&mut self, index: usize, cx: &mut Context<Self>) {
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
            .when(self.compact, |el| el.justify_center())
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
