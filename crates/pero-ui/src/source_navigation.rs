//! Citations open an existing owner. They do not create a page per source kind.
use crate::{
    app::Workbench,
    workspace::{ConversationTab, WorkspaceItem},
};
use gpui_kit::{
    component::{Disableable, Sizable},
    gpui::*,
};
use pero_agent_ui::{PlanStepMark, PlanStepMarker};
use pero_contracts::{
    content_link::WorkspaceLink,
    content_origin::ContentOrigin,
    source_target::{
        FileCitation, PlanOutline, PlanRef, SourceTarget, line_span, relative_path_of,
    },
    workbench::LinkClick,
};
use pero_theme::{SPACE_4, SPACE_8, TextRole, UiAppearance};
use std::path::PathBuf;

pub(crate) struct PendingCitation {
    pub citation: FileCitation,
    pub preview: bool,
}

impl Workbench {
    pub(crate) fn follow_link(
        &mut self,
        href: &str,
        click: LinkClick,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if let Some(target) = SourceTarget::parse(href) {
            self.open_source(target.resolve_remote(false), click, window, cx);
            return;
        }
        if let Some(target) = WorkspaceLink::parse(href) {
            self.open_link_target(target, click, window, cx);
        }
    }

    pub(crate) fn open_source(
        &mut self,
        target: SourceTarget,
        click: LinkClick,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        match target {
            SourceTarget::PullRequest(reference) => {
                if self.preferences.layout.link_surface.opens_externally(click) {
                    cx.open_url(reference.url());
                } else {
                    self.open_pull_request(reference, window, cx);
                }
            }
            SourceTarget::File(citation) => self.open_cited_file(citation, window, cx),
            SourceTarget::Plan(plan) => self.open_cited_file(plan.citation(), window, cx),
            SourceTarget::Output { thread_id, tool_id } => {
                let found = self.chat.update(cx, |chat, cx| {
                    chat.reveal_tool(&thread_id, &tool_id, cx)
                });
                if found {
                    let index = self
                        .chat
                        .read(cx)
                        .chats
                        .iter()
                        .position(|chat| chat.id == thread_id);
                    self.focus_chat(index, ConversationTab::Chat, cx);
                    self.set_chat_dock(true, cx);
                } else {
                    self.error = Some(self.t("source.unavailable").into());
                }
            }
            SourceTarget::Terminal { id } => {
                if !self.reveal_terminal(id, window, cx) {
                    self.error = Some(self.t("source.unavailable").into());
                }
            }
            SourceTarget::Changes {
                thread_id,
                scope,
                path,
            } => {
                let found = self.chat.update(cx, |chat, cx| {
                    chat.reveal_change(&thread_id, scope, path.as_deref(), cx)
                });
                if found {
                    let index = self
                        .chat
                        .read(cx)
                        .chats
                        .iter()
                        .position(|chat| chat.id == thread_id);
                    self.focus_chat(index, ConversationTab::Chat, cx);
                    self.set_chat_dock(true, cx);
                } else if let Some(path) = path.and_then(|path| FileCitation::parse(&path)) {
                    self.open_cited_file(path, window, cx);
                } else {
                    self.error = Some(self.t("source.unavailable").into());
                }
            }
            SourceTarget::AgentFile { path, .. } | SourceTarget::Unavailable { path } => {
                let _ = path;
                self.error = Some(self.t("source.unavailable").into());
            }
        }
        cx.notify();
    }

    fn open_cited_file(
        &mut self,
        citation: FileCitation,
        _window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let Some(path) = absolute_citation(&self.workspace, &citation) else {
            self.error = Some(self.t("source.unavailable").into());
            return;
        };
        self.next_request += 1;
        let request_id = format!("source-{}", self.next_request);
        self.pending_citations.push((
            request_id.clone(),
            PendingCitation {
                citation,
                preview: true,
            },
        ));
        self.command(
            serde_json::json!({"method":"documents","action":"open","request_id":request_id,"path":path}),
            cx,
        );
    }

    pub(crate) fn take_pending_citation(&mut self, request_id: &str) -> Option<PendingCitation> {
        self.pending_citations
            .iter()
            .position(|(id, _)| id == request_id)
            .map(|index| self.pending_citations.remove(index).1)
    }

    pub(crate) fn reveal_cited_lines(
        &mut self,
        source: &str,
        citation: &FileCitation,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let Some(line) = citation.line else {
            return;
        };
        let Some(span) = line_span(source, line, citation.end_line) else {
            return;
        };
        let Some(item) = self.navigation.current().cloned() else {
            return;
        };
        let Some(view) = self.active_document_view(&item) else {
            return;
        };
        view.update(cx, |view, cx| {
            let mut state = view.reading_state(cx);
            state.selection = span;
            state.source = true;
            view.restore_reading_state(state, window, cx);
        });
    }

    pub(crate) fn execute_plan(&mut self, path: &str, cx: &mut Context<Self>) {
        let Some(plan) = PlanRef::from_file(&self.workspace, path).or_else(|| PlanRef::parse(path))
        else {
            return;
        };
        if let Some((_, thread)) = self
            .plan_sessions
            .iter()
            .find(|(saved, _)| saved == plan.path())
        {
            let thread = thread.clone();
            if let Some(index) = self
                .chat
                .read(cx)
                .chats
                .iter()
                .position(|chat| chat.id == thread)
            {
                self.focus_chat(Some(index), ConversationTab::Chat, cx);
                return;
            }
        }
        let item = self.navigation.current().cloned();
        let text = item
            .as_ref()
            .and_then(|item| self.active_document_view(item))
            .map(|view| {
                let reader = view.read(cx);
                reader
                    .draft(cx)
                    .unwrap_or_else(|| reader.document.source().to_owned())
            })
            .unwrap_or_default();
        let prompt = plan.prompt(&text);
        let path = plan.path().to_owned();
        self.new_chat(cx);
        let submitted = self
            .chat
            .update(cx, |panel, cx| panel.submit_prompt(prompt, vec![], cx));
        if !submitted {
            return;
        }
        let thread = {
            let chat = self.chat.read(cx);
            chat.active_chat
                .and_then(|index| chat.chats.get(index))
                .map(|chat| chat.id.clone())
        };
        if let Some(thread) = thread {
            self.plan_sessions.push((path, thread));
        }
    }

    pub(crate) fn plan_bar(&self, path: &str, text: &str, cx: &mut Context<Self>) -> AnyElement {
        let path = path.to_owned();
        let connected = self.connected;
        let outline = PlanOutline::parse(text);
        let progress = (!outline.todos.is_empty()).then(|| {
            format!(
                "{} {}/{}",
                self.t("plan.progress"),
                outline.done(),
                outline.todos.len()
            )
        });
        let heading = if outline.title.is_empty() {
            self.t("plan.title").to_owned()
        } else {
            outline.title
        };
        let appearance = UiAppearance::global(cx);
        let p = &appearance.palette;
        let muted = p.text_muted;
        let border = p.border;
        let caption = appearance.text(TextRole::Caption);
        let todos = (!outline.todos.is_empty()).then(|| {
            div()
                .id("plan-todos")
                .role(Role::List)
                .aria_label(self.t("plan.progress"))
                .w_full()
                .min_w_0()
                .max_h(px(180.))
                .overflow_y_scroll()
                .flex()
                .flex_col()
                .gap(px(SPACE_4))
                .children(outline.todos.into_iter().enumerate().map(|(index, todo)| {
                    let (mark, background, foreground, state) = if todo.done {
                        let check = svg()
                            .path("icons/check.svg")
                            .size(px(12.))
                            .text_color(p.accent_text)
                            .into_any_element();
                        (PlanStepMark::Glyph(check), p.accent_soft, p.accent_text, "plan.step_done")
                    } else {
                        (PlanStepMark::Number(index + 1), p.surface_muted, muted, "plan.step_pending")
                    };
                    div()
                        .id(("plan-todo", index))
                        .role(Role::ListItem)
                        .aria_label(format!("{} · {}", todo.text, self.t(state)))
                        .flex()
                        .flex_shrink_0()
                        .min_w_0()
                        .items_start()
                        .gap(px(SPACE_8))
                        .child(PlanStepMarker {
                            mark,
                            background,
                            foreground,
                            margin: Pixels::ZERO,
                            shadows: Vec::new(),
                            dashed_border: None,
                        })
                        .child(
                            div()
                                .flex_1()
                                .min_w_0()
                                .whitespace_normal()
                                .text_size(caption)
                                .line_height(px(20.).max(caption * 1.4))
                                .text_color(muted)
                                .child(todo.text),
                        )
                        .child(self.view_bounds.plan.probe(format!("row-{index}")))
                }))
                .child(self.view_bounds.plan.probe("todos".into()))
        });
        div()
            .flex()
            .flex_col()
            .w_full()
            .min_w_0()
            .gap(px(4.))
            .px(px(12.))
            .py(px(8.))
            .border_b_1()
            .border_color(border)
            .child(
                div()
                    .flex()
                    .w_full()
                    .items_center()
                    .gap(px(8.))
                    .child(
                        div()
                            .flex_1()
                            .min_w_0()
                            .child(heading)
                            .children(progress.map(|progress| {
                                div().text_size(caption).text_color(muted).child(progress)
                            })),
                    )
                    .child(
                        div()
                            .child(
                                gpui_kit::component::button::Button::new("plan-execute")
                                    .small()
                                    .label(self.t("plan.execute"))
                                    .disabled(!connected)
                                    .on_click(cx.listener(move |this, _, _, cx| this.execute_plan(&path, cx))),
                            )
                            .child(self.view_bounds.plan.probe("execute".into())),
                    ),
            )
            .children(todos)
            .child(self.view_bounds.plan.probe("bar".into()))
            .into_any_element()
    }

    /// What the plan bar shows for the plan open in a pane, so a suite can pin
    /// the progress summary without reading pixels.
    pub(crate) fn plan_snapshot(&self, cx: &App) -> serde_json::Value {
        let Some(item) = self.navigation.current().cloned() else {
            return serde_json::Value::Null;
        };
        let WorkspaceItem::Document { origin: ContentOrigin::File { path }, .. } = &item else {
            return serde_json::Value::Null;
        };
        let Some(plan) = PlanRef::from_file(&self.workspace, path) else {
            return serde_json::Value::Null;
        };
        let Some(pane) = self.pane_views.iter().find(|pane| pane.item == item) else {
            return serde_json::Value::Null;
        };
        let reader = pane.view.read(cx);
        let text = reader.draft(cx).unwrap_or_else(|| reader.document.source().to_owned());
        let outline = PlanOutline::parse(&text);
        serde_json::json!({
            "path": plan.path(),
            "title": outline.title,
            "done": outline.done(),
            "total": outline.todos.len(),
            "rows": outline.todos.iter().map(|todo| serde_json::json!({"text": todo.text, "done": todo.done})).collect::<Vec<_>>(),
        })
    }
}

fn absolute_citation(workspace: &str, citation: &FileCitation) -> Option<String> {
    if relative_path_of(workspace, &citation.path).as_deref() != Some(citation.path.as_str()) {
        return None;
    }
    let mut out = PathBuf::from(workspace);
    if workspace.is_empty() || !out.is_absolute() {
        return None;
    }
    for part in citation.path.split('/') {
        out.push(part);
    }
    Some(out.to_string_lossy().into_owned())
}
