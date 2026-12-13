//! ChatPanel shell for the shared completion surface. Context I/O stays in Host.
use crate::session_state::SessionState;
use crate::conversation::ComposerDraft;
use crate::{composer_picker::PickerItem, composer_state::*, panel::ChatPanel};
use base64::Engine as _;
use gpui_kit::*;
use pero_contracts::{
    HostEvent,
    context::{ContextContent, ContextKind, ContextReference},
};
use serde_json::json;

impl ChatPanel {
    pub fn select_chat_model(&mut self, thread: &str, model: &str, cx: &mut Context<Self>) {
        let Some(chat) = self.chats.iter_mut().find(|c| c.id == thread) else { return };
        if chat.model == model || chat.state != SessionState::Idle || chat.pending_model.is_some()
            || chat.pending_setting.is_some() || !chat.models.iter().any(|(id, _)| id == model) { return; }
        chat.pending_model = Some(model.to_owned());
        chat.error = None;
        self.command(json!({"action":"model","thread_id":thread,"model_id":model}), cx);
    }

    pub(crate) fn select_session_setting(
        &mut self,
        thread: &str,
        config_id: &str,
        value: &str,
        cx: &mut Context<Self>,
    ) {
        let Some(chat) = self.chats.iter_mut().find(|chat| chat.id == thread) else {
            return;
        };
        if chat.state != SessionState::Idle || chat.busy() || chat.pending_setting.is_some() || chat.pending_model.is_some() {
            return;
        }
        let Ok(pending) = chat.settings.select(config_id, value) else {
            return;
        };
        chat.pending_setting = Some(pending);
        chat.error = None;
        self.command(
            json!({"action":"configure","thread_id":thread,"config_id":config_id,"value":value}),
            cx,
        );
    }

    pub fn composer_picker_items(&self) -> Vec<PickerItem> {
        self.composer_state
            .choices
            .iter()
            .map(|choice| match choice {
                ComposerChoice::PickScreen | ComposerChoice::Capability(_) | ComposerChoice::RemoteTask(_) | ComposerChoice::OpenDesktop | ComposerChoice::OpenCompute | ComposerChoice::Browse(_) => self.catalog_item(choice),
                ComposerChoice::Source(kind) => PickerItem {
                    icon: Self::context_kind_icon(*kind),
                    label: self.context_kind_label(*kind).into(),
                    detail: String::new(),
                    group: self.t("composer.context").into(),
                },
                ComposerChoice::Context(candidate) => PickerItem {
                    icon: Self::context_kind_icon(candidate.kind),
                    label: candidate.label.clone(),
                    detail: candidate.detail.clone(),
                    group: self.context_kind_label(candidate.kind).into(),
                },
                ComposerChoice::Command { name, description } => PickerItem {
                    icon: "icons/terminal.svg",
                    label: name.clone(),
                    detail: description.clone(),
                    group: self.t("composer.commands").into(),
                },
            })
            .collect()
    }

    pub fn close_composer_picker(&mut self, cx: &mut Context<Self>) {
        self.composer_state.open = false;
        self.composer_state.add_anchor = None;
        self.composer_state.request = None;
        cx.notify();
    }

    pub fn update_composer_completion(&mut self, cx: &mut Context<Self>) {
        let editor = self.composer.read(cx);
        self.attachments = ComposerDraft::contexts(&editor.content(), &self.composer_state.references);
        let rows = editor.value().split('\n').count();
        let wrapped_rows = editor.display_map().wrap_row_count();
        self.context_preview_bounds.retain(|id, _| self.attachments.iter().any(|reference| &reference.id == id));
        for reference in &self.attachments {
            self.context_preview_bounds.entry(reference.id.clone()).or_default();
        }
        let value = editor.value();
        let cursor = editor.cursor();
        let add = self.composer_state.add_anchor.as_ref().and_then(|(prefix, suffix)| {
            let query = value.get(prefix.len()..cursor)?;
            (value.starts_with(prefix) && value.get(cursor..) == Some(suffix) && !query.contains('\n')).then(|| CompletionQuery {
                kind: CompletionKind::Add, query: query.into(), range: prefix.len()..cursor,
            })
        });
        if add.is_none() { self.composer_state.add_anchor = None; }
        let completion = add.or_else(|| CompletionQuery::at(&editor.value(), editor.cursor())).filter(|q| {
            !editor
                .tokens()
                .iter()
                .any(|span| span.range().contains(&q.range.start))
        });
        if self.compact && (wrapped_rows > rows || self.attachments.len() >= 2 || rows >= 3 || rows >= 2 && !self.attachments.is_empty()) {
            cx.emit(crate::ChatAction::CompactNeedsSpace);
        }
        if completion == self.composer_state.completion {
            return;
        }
        self.composer_state.completion = completion.clone();
        self.composer_state.request = None;
        self.composer_state.resolve_range = None;
        self.composer_state.loading = false;
        self.composer_state.error = None;
        self.composer_state.selected = 0;
        self.composer_state.navigated = false;
        self.composer_state.choices.clear();
        let Some(completion) = completion else {
            self.composer_state.open = false;
            return;
        };
        if !self.composer_state.open { self.request_composer_catalog(cx); }
        self.composer_state.open = true;
        if self.compact {
            cx.emit(crate::ChatAction::CompactNeedsSpace);
        }
        match completion.kind {
            CompletionKind::Add | CompletionKind::Mention(None) => {
                self.composer_state.title = self.t("composer.add").into();
                self.refresh_composer_shortcuts();
                let images = self
                    .active_chat
                    .and_then(|i| self.chats.get(i))
                    .is_some_and(|c| c.capabilities.images);
                let sources = [
                    ContextKind::File,
                    ContextKind::Directory,
                    ContextKind::Symbol,
                    ContextKind::Thread,
                    ContextKind::Skill,
                    ContextKind::Image,
                    ContextKind::Fetch,
                    ContextKind::BranchDiff,
                ]
                .into_iter()
                .filter(|kind| {
                    (*kind != ContextKind::Image || images)
                        && self
                            .context_kind_label(*kind)
                            .to_lowercase()
                            .contains(&completion.query.to_lowercase())
                })
                .map(ComposerChoice::Source)
                .collect::<Vec<_>>();
                self.composer_state.choices.extend(sources);
                if completion.kind == CompletionKind::Add && completion.query.is_empty() {
                    self.composer_state.choices.extend([ContextKind::File, ContextKind::Image, ContextKind::Directory]
                        .into_iter().filter(|kind| *kind != ContextKind::Image || images).map(ComposerChoice::Browse));
                }
                // Unqualified @foo also searches workspace files.
                if !completion.query.is_empty() {
                    self.search_composer_context(ContextKind::File, &completion.query, cx);
                }
            }
            CompletionKind::Mention(Some(kind)) => {
                self.composer_state.title = self.context_kind_label(kind).into();
                if kind == ContextKind::Image
                    && !self
                        .active_chat
                        .and_then(|i| self.chats.get(i))
                        .is_some_and(|c| c.capabilities.images)
                {
                    self.composer_state.error = Some(self.t("composer.image_unsupported").into());
                    return;
                }
                self.search_composer_context(kind, &completion.query, cx);
            }
            CompletionKind::Slash => {
                self.composer_state.title = self.t("composer.add").into();
                self.refresh_composer_shortcuts();
                self.search_composer_context(ContextKind::Skill, &completion.query, cx);
            }
        }
    }

    fn search_composer_context(&mut self, kind: ContextKind, query: &str, cx: &mut Context<Self>) {
        self.next_request += 1;
        let id = format!("context-{}", self.next_request);
        self.composer_state.request = Some(id.clone());
        self.composer_state.loading = true;
        let command = json!({"action":"search_context","request_id":id,"kind":kind,"query":query,
            "project_id":self.composer_project_id()});
        self.command(command, cx);
    }

    pub(crate) fn browse_composer_context(&mut self, kind: ContextKind, cx: &mut Context<Self>) {
        self.next_request += 1;
        let request = format!("browse-{}", self.next_request);
        self.composer_state.paste_requests.insert(request.clone());
        self.close_composer_picker(cx);
        self.command(
            json!({"action":"choose_context","kind":kind,"request_id":request}),
            cx,
        );
    }

    pub(crate) fn open_context_source(
        &mut self,
        kind: ContextKind,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if kind == ContextKind::Selection {
            return;
        }
        let name = kind.keyword();
        let range = self
            .composer_state
            .completion
            .as_ref()
            .filter(|_| self.composer_state.open)
            .map(|q| q.range.clone())
            .unwrap_or_else(|| self.composer.read(cx).selected_range());
        let prefix = if range.start > 0
            && !self.composer.read(cx).value()[..range.start].ends_with(char::is_whitespace)
        {
            " "
        } else {
            ""
        };
        self.replace_composer_range(range, &format!("{prefix}@{name} "), window, cx);
        self.update_composer_completion(cx);
        self.composer
            .update(cx, |input, cx| input.focus(window, cx));
    }

    pub fn replace_composer_range(
        &mut self,
        range: std::ops::Range<usize>,
        text: &str,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.composer.update(cx, |input, cx| {
            let value = input.value();
            let range = value[..range.start].encode_utf16().count()
                ..value[..range.end].encode_utf16().count();
            input.replace_text_in_range(Some(range), text, window, cx);
        });
    }

    pub fn select_composer_candidate(
        &mut self,
        index: usize,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if self.composer_state.loading && self.composer_state.resolve_range.is_some() {
            return;
        }
        let Some(choice) = self.composer_state.choices.get(index).cloned() else {
            return;
        };
        match choice {
            ComposerChoice::Capability(capability) => {
                if let Some(query) = self.composer_state.completion.clone() {
                    let label = self.catalog_item(&ComposerChoice::Capability(capability.clone())).label;
                    self.insert_composer_reference(capability.selection.reference(label), query.range, window, cx);
                }
            }
            ComposerChoice::PickScreen => {
                let query = self.composer_state.completion.clone();
                self.close_composer_picker(cx);
                if let Some(query) = query {
                    self.replace_composer_range(query.range, "", window, cx);
                }
                cx.emit(crate::PickScreen);
            }
            ComposerChoice::Browse(kind) => self.browse_composer_context(kind, cx),
            ComposerChoice::RemoteTask(project_id) => {
                if let Some(query) = self.composer_state.completion.clone() {
                    self.close_composer_picker(cx);
                    self.replace_composer_range(query.range, "", window, cx);
                    let content = self.composer.read(cx).content();
                    let mut prompt = content.text().to_string();
                    for span in content.tokens().iter().rev() {
                        prompt.replace_range(span.range(), "");
                    }
                    cx.emit(crate::ChatAction::PrepareRemoteTask { project_id, prompt });
                }
            }
            ComposerChoice::OpenDesktop | ComposerChoice::OpenCompute => {
                if let Some(query) = self.composer_state.completion.clone() {
                    self.close_composer_picker(cx);
                    self.replace_composer_range(query.range, "", window, cx);
                    cx.emit(if matches!(choice, ComposerChoice::OpenDesktop) {crate::ChatAction::OpenDesktop} else {crate::ChatAction::OpenCompute});
                }
            }
            ComposerChoice::Source(kind) => self.open_context_source(kind, window, cx),
            ComposerChoice::Command { name, .. } => {
                if let Some(query) = self.composer_state.completion.clone() {
                    self.close_composer_picker(cx);
                    self.replace_composer_range(query.range, &format!("/{name} "), window, cx);
                }
            }
            ComposerChoice::Context(candidate) => {
                self.next_request += 1;
                let id = format!("resolve-{}", self.next_request);
                self.composer_state.request = Some(id.clone());
                self.composer_state.resolve_range = self
                    .composer_state
                    .completion
                    .as_ref()
                    .map(|q| q.range.clone());
                self.composer_state.loading = true;
                let command = json!({"action":"resolve_context","request_id":id,"kind":candidate.kind,
                    "source":candidate.source,"project_id":self.composer_project_id()});
                self.command(command, cx);
            }
        }
    }

    pub(crate) fn receive_composer(&mut self, event: &HostEvent, cx: &mut Context<Self>) -> bool {
        if event.kind == "composer_catalog" {
            self.receive_composer_catalog(event, cx);
            return true;
        }
        if !matches!(
            event.kind.as_str(),
            "context_candidates" | "context_resolved" | "context_error"
        ) {
            return false;
        }
        if event
            .request_id
            .as_ref()
            .is_some_and(|id| self.composer_state.paste_requests.remove(id))
        {
            if event.kind == "context_resolved" {
                match serde_json::from_value(event.data.clone()) {
                    Ok(reference) => self.composer_state.pending_files.push(reference),
                    Err(error) => self.error = Some(error.to_string()),
                }
            } else {
                self.error = Some(event.text.clone());
            }
            cx.notify();
            return true;
        }
        if event.request_id != self.composer_state.request {
            return true;
        }
        self.composer_state.loading = false;
        match event.kind.as_str() {
            "context_candidates" => match serde_json::from_value::<
                Vec<pero_contracts::context::ContextCandidate>,
            >(event.data.clone())
            {
                Ok(candidates) => {
                    self.composer_state
                        .choices
                        .retain(|c| !matches!(c, ComposerChoice::Context(_)));
                    self.composer_state
                        .choices
                        .extend(candidates.into_iter().map(ComposerChoice::Context));
                }
                Err(error) => self.composer_state.error = Some(error.to_string()),
            },
            "context_resolved" => {
                // The selected text has not changed: its exact completion request is still active.
                match serde_json::from_value::<ContextReference>(event.data.clone()) {
                    Ok(reference) => {
                        self.composer_state.resolved = Some(reference);
                    }
                    Err(error) => self.composer_state.error = Some(error.to_string()),
                }
            }
            _ => {
                self.composer_state.error = Some(event.text.clone());
                if !self.composer_state.open {
                    self.error = Some(event.text.clone());
                }
            }
        }
        cx.notify();
        true
    }

    pub(crate) fn composer_key_down(
        &mut self,
        event: &KeyDownEvent,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if event.keystroke.modifiers.shift {
            return;
        }
        self.composer_action(&event.keystroke.key, window, cx);
    }

    pub(crate) fn composer_action(
        &mut self,
        key: &str,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> bool {
        if !self.composer_state.open {
            return false;
        }
        if self.composer.update(cx, |input, cx| {
            input.marked_text_range(window, cx).is_some()
        }) {
            return false;
        }
        match key {
            "up" | "down" => {
                let count = self.composer_state.choices.len();
                if count > 0 {
                    self.composer_state.navigated = true;
                    self.composer_state.selected = if key == "down" {
                        (self.composer_state.selected + 1) % count
                    } else {
                        (self.composer_state.selected + count - 1) % count
                    };
                }
            }
            "enter" | "tab" => {
                self.select_composer_candidate(self.composer_state.selected, window, cx)
            }
            "escape" => self.close_composer_picker(cx),
            _ => return false,
        }
        self.composer_picker_scroll
            .scroll_to_item(self.composer_state.selected);
        window.prevent_default();
        cx.stop_propagation();
        cx.notify();
        true
    }

    pub(crate) fn remove_composer_context(
        &mut self,
        index: usize,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let Some(reference) = self.attachments.get(index) else {
            return;
        };
        let ranges = self
            .composer
            .read(cx)
            .tokens()
            .iter()
            .filter(|span| span.token().id().as_ref() == reference.id)
            .map(|s| s.range())
            .collect::<Vec<_>>();
        self.attachments.remove(index);
        for range in ranges.into_iter().rev() {
            self.replace_composer_range(range, "", window, cx);
        }
        cx.notify();
    }

    pub fn apply_composer_context(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if self.composer_state.validated { self.send_chat(window, cx); }
        if let Some(draft) = self.composer_restore.take() {
            self.composer
                .update(cx, |input, cx| input.set_value(draft, window, cx));
            self.update_composer_completion(cx);
        }
        if let Some(reference) = self.composer_state.resolved.take() {
            let range = self
                .composer_state
                .resolve_range
                .take()
                .unwrap_or_else(|| self.composer.read(cx).selected_range());
            self.insert_composer_reference(reference, range, window, cx);
        }
        let pending = std::mem::take(&mut self.composer_state.pending_files);
        for reference in pending {
            self.insert_composer_reference(
                reference,
                self.composer.read(cx).selected_range(),
                window,
                cx,
            );
        }
    }

    pub fn insert_composer_reference(
        &mut self,
        reference: ContextReference,
        range: std::ops::Range<usize>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let current = ComposerDraft { content: self.composer.read(cx).content(), references: self.composer_state.references.clone() };
        let images = self.active_chat.and_then(|index| self.chats.get(index))
            .is_some_and(|chat| chat.state == SessionState::Draft || chat.capabilities.images);
        let result = current.admit_contexts(std::slice::from_ref(&reference), images)
            .map_err(|error| error.message(&self.locale))
            .and_then(|_| self.insert_admitted_composer_reference(reference, range, window, cx));
        if let Err(error) = result {
            self.composer_state.error = Some(error.clone());
            self.error = Some(error);
            cx.notify();
        }
    }

    fn insert_admitted_composer_reference(&mut self, reference: ContextReference, range: std::ops::Range<usize>, window: &mut Window, cx: &mut Context<Self>) -> Result<(), String> {
        let token = ComposerDraft::reference_token(&reference);
        self.close_composer_picker(cx);
        self.composer.update(cx, |input, cx| {
            input.replace_range_with_token(range, token, window, cx)
        }).map_err(|error| error.to_string())?;
        self.composer_state.references.insert(reference.id.clone(), reference);
        self.composer.update(cx, |input, cx| {
            input.insert(" ", window, cx);
            input.focus(window, cx);
        });
        self.update_composer_completion(cx);
        Ok(())
    }

    /// Floating composers must know whether the destination accepted the draft before closing.
    pub fn try_compose_in_thread(&mut self, thread_id: String, text: String, contexts: Vec<ContextReference>,
        window: &mut Window, cx: &mut Context<Self>) -> Result<(), String> {
        self.apply_composer_context(window, cx);
        self.apply_pending_composer_insertions(window, cx);
        self.apply_insertion(&crate::panel::ComposerInsertion {
            thread_id, text, contexts, replace: false, surface_request: None,
        }, window, cx)?;
        cx.notify();
        Ok(())
    }

    fn apply_insertion(&mut self, insertion: &crate::panel::ComposerInsertion,
        window: &mut Window, cx: &mut Context<Self>) -> Result<(), String> {
        let index = self.chats.iter().position(|chat| chat.id == insertion.thread_id)
            .ok_or_else(|| "This conversation is no longer available".to_string())?;
        let active = self.active_chat == Some(index);
        let chat = &self.chats[index];
        let mut current = ComposerDraft {
            content: if active { self.composer.read(cx).content() } else { chat.draft.clone() },
            references: if active { self.composer_state.references.clone() } else { chat.draft_references.clone() },
        };
        if let [reference] = insertion.contexts.as_slice() {
            if pero_contracts::mcp_resource::is_app_context(reference) {
                if let Some(range) = current.content.tokens().iter()
                    .find(|span| span.token().id().as_ref() == reference.id).map(|span| span.range()) {
                    if matches!(&reference.content, ContextContent::Text { text } if text.is_empty()) {
                        let end = range.end + usize::from(current.content.text()[range.end..].starts_with(' '));
                        if active {
                            self.replace_composer_range(range.start..end, "", window, cx);
                            self.update_composer_completion(cx);
                        } else {
                            let mut text = String::from(current.content.text().as_ref());
                            text.replace_range(range.start..end, "");
                            let mut content = gpui_kit::component::input::InputContent::new(text);
                            for span in current.content.tokens() {
                                let mut other = span.range();
                                if other == range { continue; }
                                if other.start >= end {
                                    other.start -= end - range.start;
                                    other.end -= end - range.start;
                                }
                                content = content.with_token(other, span.token().clone()).map_err(|error| error.to_string())?;
                            }
                            self.chats[index].draft = content;
                        }
                    } else {
                        current.references = current.admit_contexts(&insertion.contexts, false)
                            .map_err(|error| error.message(&self.locale))?;
                        if active {
                            self.composer_state.references = current.references;
                            self.update_composer_completion(cx);
                        } else {
                            self.chats[index].draft_references = current.references;
                        }
                    }
                    return Ok(());
                }
                if matches!(&reference.content, ContextContent::Text { text } if text.is_empty()) {
                    return Ok(());
                }
            }
        }
        let next = current.append(&insertion.text, &insertion.contexts, insertion.replace,
            chat.state == SessionState::Draft || chat.capabilities.images)
            .map_err(|error| error.message(&self.locale))?;
        if active {
            // Admission is complete. Keep the existing edit APIs and their undo history.
            let end = self.composer.read(cx).value().len();
            let start = if insertion.replace { 0 } else { end };
            let added_tokens = next.content.tokens().iter().filter(|span| span.range().start >= start).collect::<Vec<_>>();
            let text_end = added_tokens.first().map_or(next.content.text().len(), |span| span.range().start);
            self.replace_composer_range(start..end, &next.content.text()[start..text_end], window, cx);
            self.update_composer_completion(cx);
            for span in added_tokens {
                let reference = &next.references[span.token().id().as_ref()];
                let end = self.composer.read(cx).value().len();
                self.insert_admitted_composer_reference(reference.clone(), end..end, window, cx)?;
            }
            self.composer.update(cx, |input, cx| input.focus(window, cx));
        } else {
            self.chats[index].draft = next.content;
            self.chats[index].draft_references = next.references;
        }
        Ok(())
    }

    pub(crate) fn apply_pending_composer_insertions(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        for insertion in std::mem::take(&mut self.pending_prompts) {
            let is_artifact = insertion.contexts.iter().any(|reference| reference.source.starts_with("session-artifact:"));
            let error = self.apply_insertion(&insertion, window, cx).err();
            if let Some(state) = self.artifacts.conversations.get_mut(&insertion.thread_id) {
                if error.is_none() || is_artifact && insertion.surface_request.is_none() {
                    state.error = error.clone();
                }
                if error.is_none() && is_artifact {
                    state.return_to_chat(self.artifacts.narrow);
                }
            }
            if let Some(id) = insertion.surface_request {
                cx.emit(crate::ChatAction::ArtifactComposeResult { id, error });
            } else if !is_artifact {
                if let Some(error) = error { self.error = Some(error); }
            }
        }
    }

    pub fn queue_composer_image(
        &mut self,
        data: String,
        mime_type: String,
        cx: &mut Context<Self>,
    ) {
        if !self
            .active_chat
            .and_then(|i| self.chats.get(i))
            .is_some_and(|c| c.capabilities.images)
        {
            self.error = Some(self.t("composer.image_unsupported").into());
            cx.notify();
            return;
        }
        self.next_request += 1;
        let reference = ContextReference {
            id: format!("clipboard-{}", self.next_request),
            kind: ContextKind::Image,
            label: self.t("composer.image").into(),
            source: "clipboard:image".into(),
            content: ContextContent::Image { data, mime_type },
        };
        let mut next = self.attachments.clone();
        next.push(reference.clone());
        match ContextReference::validate_all(&next) {
            Ok(()) => self.composer_state.pending_files.push(reference),
            Err(error) => self.error = Some(error.into()),
        }
        cx.notify();
    }

    pub(crate) fn composer_paste(
        &mut self,
        clipboard: &ClipboardItem,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> bool {
        let mut consumed = false;
        for entry in clipboard.entries() {
            match entry {
                ClipboardEntry::Image(image) => {
                    consumed = true;
                    if !self
                        .active_chat
                        .and_then(|i| self.chats.get(i))
                        .is_some_and(|c| c.capabilities.images)
                    {
                        self.error = Some(self.t("composer.image_unsupported").into());
                        continue;
                    }
                    let mime = match image.format() {
                        ImageFormat::Png => "image/png",
                        ImageFormat::Jpeg => "image/jpeg",
                        ImageFormat::Gif => "image/gif",
                        ImageFormat::Webp => "image/webp",
                        _ => {
                            self.error = Some(self.t("composer.image_format").into());
                            continue;
                        }
                    };
                    self.next_request += 1;
                    let reference = ContextReference {
                        id: format!("clipboard-{}", self.next_request),
                        kind: ContextKind::Image,
                        label: "Image".into(),
                        source: "clipboard:image".into(),
                        content: ContextContent::Image {
                            data: base64::engine::general_purpose::STANDARD.encode(image.bytes()),
                            mime_type: mime.into(),
                        },
                    };
                    let mut next = self.attachments.clone();
                    next.push(reference.clone());
                    if let Err(error) = ContextReference::validate_all(&next) {
                        self.error = Some(error.into());
                        continue;
                    }
                    self.insert_composer_reference(
                        reference,
                        self.composer.read(cx).selected_range(),
                        window,
                        cx,
                    );
                }
                ClipboardEntry::ExternalPaths(paths) => {
                    consumed = true;
                    for path in paths.paths() {
                        self.next_request += 1;
                        let request = format!("paste-file-{}", self.next_request);
                        self.composer_state.paste_requests.insert(request.clone());
                        let image = path.extension().and_then(|s| s.to_str()).is_some_and(|s| {
                            matches!(
                                s.to_ascii_lowercase().as_str(),
                                "png" | "jpg" | "jpeg" | "gif" | "webp"
                            )
                        });
                        self.command(json!({"action":"resolve_context","request_id":request,"kind":if image {ContextKind::Image} else {ContextKind::File},"source":path}),cx);
                    }
                }
                _ => {}
            }
        }
        consumed
    }
}
