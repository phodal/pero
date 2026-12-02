//! Retain structured answers until the live session accepts or cancels them.
use crate::panel::ChatPanel;
use gpui_kit::{
    component::{
        button::*,
        input::{Input, InputEvent, InputState},
        *,
    },
    prelude::*,
    *,
};
use pero_agent_ui::{DecisionOptionContent, DecisionOptionLayout};
use pero_contracts::{
    HostCommand,
    project_agent::ProjectQuestion,
    user_questions::{PendingQuestions, QuestionAnswer, QuestionReply, QuestionRequest},
};
use pero_theme::{SPACE_4, SPACE_8, TextRole, UiAppearance};
use serde::Serialize;
use std::{cell::OnceCell, rc::Rc};

#[derive(Clone, Serialize)]
pub(crate) struct QuestionForm {
    pub batch: PendingQuestions,
    pub selected: Vec<Vec<usize>>,
    pub submitted: bool,
    pub error: Option<String>,
    #[serde(skip)]
    controls: Rc<OnceCell<QuestionControls>>,
}

struct QuestionControls {
    inputs: Vec<Entity<InputState>>,
    options: Vec<Vec<crate::view_bounds::ViewBounds>>,
    input_bounds: Vec<crate::view_bounds::ViewBounds>,
    submit: crate::view_bounds::ViewBounds,
    cancel: crate::view_bounds::ViewBounds,
    _subscriptions: Vec<Subscription>,
}

impl QuestionForm {
    pub fn new(batch: PendingQuestions) -> Self {
        Self {
            selected: vec![vec![]; batch.request.questions.len()],
            batch,
            submitted: false,
            error: None,
            controls: Rc::new(OnceCell::new()),
        }
    }

    fn controls(
        &self,
        thread: &str,
        locale: &str,
        window: &mut Window,
        cx: &mut Context<ChatPanel>,
    ) -> &QuestionControls {
        self.controls.get_or_init(|| {
            let mut inputs = Vec::new();
            let mut subscriptions = Vec::new();
            for (index, question) in self.batch.request.questions.iter().enumerate() {
                let input = cx.new(|cx| {
                    InputState::new(window, cx)
                        .placeholder(pero_contracts::i18n::text(locale, "chat.question_other"))
                });
                let thread = thread.to_owned();
                let request = self.batch.request_id.clone();
                let multiple = question.multi_select;
                subscriptions.push(cx.subscribe(
                    &input,
                    move |this, input, event: &InputEvent, cx| {
                        if matches!(event, InputEvent::PressEnter { .. }) {
                            this.answer_user_questions(&thread, &request, false, cx);
                            return;
                        }
                        if !matches!(event, InputEvent::Change) {
                            return;
                        }
                        let text = input.read(cx).value().to_string();
                        if let Some(form) = this
                            .chats
                            .iter_mut()
                            .find(|chat| chat.id == thread)
                            .and_then(|chat| {
                                chat.user_questions
                                    .iter_mut()
                                    .find(|form| form.batch.request_id == request)
                            })
                        {
                            if !multiple && !text.trim().is_empty() {
                                form.selected[index].clear();
                            }
                            form.error = None;
                        }
                        cx.notify();
                    },
                ));
                inputs.push(input);
            }
            QuestionControls {
                inputs,
                options: self
                    .batch
                    .request
                    .questions
                    .iter()
                    .map(|question| {
                        question
                            .options
                            .iter()
                            .map(|_| Default::default())
                            .collect()
                    })
                    .collect(),
                input_bounds: self
                    .batch
                    .request
                    .questions
                    .iter()
                    .map(|_| Default::default())
                    .collect(),
                submit: Default::default(),
                cancel: Default::default(),
                _subscriptions: subscriptions,
            }
        })
    }

    fn reply(&self, cx: &App) -> QuestionReply {
        QuestionReply::Answered {
            answers: self
                .selected
                .iter()
                .enumerate()
                .map(|(index, selected)| QuestionAnswer {
                    question_index: index,
                    selected_options: selected.clone(),
                    text: self
                        .controls
                        .get()
                        .map(|controls| controls.inputs[index].read(cx).value().to_string())
                        .unwrap_or_default(),
                })
                .collect(),
        }
    }

    pub fn bounds(&self) -> serde_json::Value {
        self.controls.get().map(|controls|serde_json::json!({
            "request_id":self.batch.request_id,
            "options":controls.options.iter().map(|question|question.iter().map(|bounds|bounds.snapshot()).collect::<Vec<_>>()).collect::<Vec<_>>(),
            "inputs":controls.input_bounds.iter().map(|bounds|bounds.snapshot()).collect::<Vec<_>>(),
            "submit":controls.submit.snapshot(),"cancel":controls.cancel.snapshot(),
        })).unwrap_or_default()
    }
}

impl crate::conversation::Conversation {
    /// Remember a resolved request. A later roster render must not open it from a stale snapshot.
    pub(crate) fn resolve_question(&mut self, request_id: &str) {
        if request_id.is_empty() { return; }
        if !self.resolved_questions.iter().any(|id| id == request_id) {
            self.resolved_questions.push(request_id.to_owned());
        }
        self.user_questions.retain(|form| form.batch.request_id != request_id);
    }

    pub(crate) fn accepts_project_question(&self, request_id: &str) -> bool {
        self.project_agent.as_ref().is_some_and(|binding| binding.parent_thread.is_some())
            && !self.resolved_questions.iter().any(|id| id == request_id)
            && !self.user_questions.iter().any(|form| form.batch.request_id == request_id)
    }
}

impl ChatPanel {
    pub(crate) fn user_questions(
        &self,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Option<AnyElement> {
        let chat = self.active_chat.and_then(|index| self.chats.get(index))?;
        let request = chat.user_questions.first()?.batch.request_id.clone();
        let thread = chat.id.clone();
        self.question_card(&thread, &request, false, window, cx)
    }

    /// Render one pending question for `thread_id`. The answer command uses that thread.
    pub fn project_question_card(
        &mut self,
        thread_id: &str,
        question: &ProjectQuestion,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Option<AnyElement> {
        self.ensure_project_question(thread_id, question);
        self.question_card(thread_id, &question.request_id, true, window, cx)
    }

    fn ensure_project_question(&mut self, thread_id: &str, question: &ProjectQuestion) {
        let Some(index) = self.chats.iter().position(|chat| chat.id == thread_id) else { return };
        if !self.chats[index].accepts_project_question(&question.request_id) { return; }
        let session_id = {
            let chat = &self.chats[index];
            if chat.session_id.is_empty() { thread_id.to_owned() } else { chat.session_id.clone() }
        };
        let request = QuestionRequest {
            session_id,
            tool_call_id: question.tool_call_id.clone(),
            questions: question.questions.clone(),
        };
        if request.validate().is_err() { return; }
        self.chats[index].user_questions.push(QuestionForm::new(PendingQuestions {
            request_id: question.request_id.clone(),
            request,
        }));
    }

    fn question_card(
        &self,
        thread: &str,
        request: &str,
        scoped: bool,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Option<AnyElement> {
        let chat = self.chats.iter().find(|chat| chat.id == thread)?;
        let form = chat.user_questions.iter().find(|form| form.batch.request_id == request)?;
        let controls = form.controls(thread, &self.locale, window, cx);
        let valid = form.reply(cx).validate(&form.batch.request).is_ok();
        let appearance = UiAppearance::global(cx);
        let p = appearance.palette.clone();
        let option_title_size = appearance.text(TextRole::Body);
        let option_description_size = appearance.text(TextRole::Caption);
        let thread = thread.to_owned();
        let request = request.to_owned();
        let scope = format!("{thread}-{request}");
        let list_id = if scoped { format!("user-question-list-{scope}") } else { "user-question-list".to_owned() };
        let root_id = if scoped { format!("user-questions-{scope}") } else { "user-questions".to_owned() };
        let submit_id = if scoped { format!("submit-user-questions-{scope}") } else { "submit-user-questions".to_owned() };
        let cancel_id = if scoped { format!("cancel-user-questions-{scope}") } else { "cancel-user-questions".to_owned() };
        let mut questions = div()
            .id(list_id)
            .max_h(px(360.))
            .overflow_y_scroll()
            .flex()
            .flex_col()
            .gap(px(12.));
        for (index, question) in form.batch.request.questions.iter().enumerate() {
            let mut choices = div().flex().flex_col().gap(px(4.));
            for (option_index, option) in question.options.iter().enumerate() {
                let thread = thread.clone();
                let request = request.clone();
                let selected = form.selected[index].contains(&option_index);
                let mut label = format!("{}: {}", question.question, option.label);
                if !option.description.is_empty() {
                    label.push_str(". ");
                    label.push_str(&option.description);
                }
                let mut choice = div()
                    .flex()
                    .flex_col()
                    .gap(px(4.))
                    .child(
                        (if scoped {
                            Button::new(format!("question-option-{scope}-{index}-{option_index}"))
                        } else {
                            Button::new(("question-option", index * 4 + option_index))
                        })
                            .outline()
                            .small()
                            .w_full()
                            .min_w_0()
                            .h_auto()
                            .min_h(px(32.))
                            .px(px(SPACE_8))
                            .py(px(SPACE_4))
                            .relative()
                            .child(controls.options[index][option_index].probe())
                            .selected(selected)
                            .when(selected && !form.submitted, |button| button.bg(p.accent_soft))
                            .toggled(selected)
                            .disabled(form.submitted)
                            .child(DecisionOptionContent {
                                title: option.label.clone().into(),
                                description: option.description.clone().into(),
                                title_size: option_title_size,
                                title_line_height: option_title_size * 1.4,
                                title_color: None,
                                description_size: option_description_size,
                                description_line_height: option_description_size * 1.4,
                                description_color: p.text_muted,
                                layout: DecisionOptionLayout::Wrapped,
                            })
                            .child(div().w(px(16.)).flex_none().when(selected, |el| {
                                el.child(
                                    self.icon("check")
                                        .size(px(16.))
                                        .text_color(if form.submitted { p.text_muted } else { p.text }),
                                )
                            }))
                            .accessibility_label(label)
                            .on_click(cx.listener(move |this, _, window, cx| {
                                let Some(form) = this
                                    .chats
                                    .iter_mut()
                                    .find(|chat| chat.id == thread)
                                    .and_then(|chat| {
                                        chat.user_questions
                                            .iter_mut()
                                            .find(|form| form.batch.request_id == request)
                                    })
                                else {
                                    return;
                                };
                                if form.submitted {
                                    return;
                                }
                                if form.batch.request.questions[index].multi_select {
                                    if form.selected[index].contains(&option_index) {
                                        form.selected[index]
                                            .retain(|choice| *choice != option_index);
                                    } else {
                                        form.selected[index].push(option_index);
                                    }
                                } else {
                                    form.selected[index] = vec![option_index];
                                    if let Some(controls) = form.controls.get() {
                                        controls.inputs[index].update(cx, |input, cx| {
                                            input.set_value("", window, cx)
                                        });
                                    }
                                }
                                form.error = None;
                                cx.notify();
                            })),
                    );
                if selected && !option.preview.is_empty() {
                    choice = choice.child(
                        div()
                            .p(px(8.))
                            .bg(p.surface_muted)
                            .font_family("monospace")
                            .text_size(px(12.))
                            .child(option.preview.clone()),
                    );
                }
                choices = choices.child(choice);
            }
            questions = questions.child(
                div()
                    .flex()
                    .flex_col()
                    .gap(px(6.))
                    .child(
                        div()
                            .text_size(px(14.))
                            .font_weight(FontWeight::SEMIBOLD)
                            .child(question.question.clone()),
                    )
                    .when(question.multi_select, |el| {
                        el.child(
                            div()
                                .text_size(px(12.))
                                .text_color(p.text_muted)
                                .child(self.t("chat.question_multiple")),
                        )
                    })
                    .child(choices)
                    .child(
                        div()
                            .relative()
                            .child(controls.input_bounds[index].probe())
                            .child(
                                Input::new(&controls.inputs[index])
                                    .small()
                                    .disabled(form.submitted)
                                    .aria_label(format!(
                                        "{}: {}",
                                        question.question,
                                        self.t("chat.question_other")
                                    )),
                            ),
                    ),
            );
        }
        let submit_thread = thread.clone();
        let submit_request = request.clone();
        Some(
            div()
                .id(root_id)
                .w_full()
                .max_w(px(pero_theme::COMPOSER_MAX))
                .min_w_0()
                .mx_auto()
                .px(px(12.))
                .py(px(8.))
                .child(questions)
                .when_some(form.error.clone(), |el, error| {
                    el.child(
                        div()
                            .mt(px(6.))
                            .text_size(px(12.))
                            .text_color(p.error)
                            .child(error),
                    )
                })
                .child(
                    div()
                        .mt(px(8.))
                        .flex()
                        .gap(px(8.))
                        .child(
                            Button::new(submit_id)
                                .primary()
                                .small()
                                .label(self.t("chat.question_submit"))
                                .relative()
                                .child(controls.submit.probe())
                                .disabled(form.submitted || !valid)
                                .on_click(cx.listener(move |this, _, _, cx| {
                                    this.answer_user_questions(
                                        &submit_thread,
                                        &submit_request,
                                        false,
                                        cx,
                                    )
                                })),
                        )
                        .child(
                            Button::new(cancel_id)
                                .ghost()
                                .small()
                                .label(self.t("chat.question_cancel"))
                                .relative()
                                .child(controls.cancel.probe())
                                .disabled(form.submitted)
                                .on_click(cx.listener(move |this, _, _, cx| {
                                    this.answer_user_questions(&thread, &request, true, cx)
                                })),
                        ),
                )
                .into_any_element(),
        )
    }

    fn answer_user_questions(
        &mut self,
        thread: &str,
        request: &str,
        cancel: bool,
        cx: &mut Context<Self>,
    ) {
        let Some(form) = self
            .chats
            .iter_mut()
            .find(|chat| chat.id == thread)
            .and_then(|chat| {
                chat.user_questions
                    .iter_mut()
                    .find(|form| form.batch.request_id == request)
            })
        else {
            return;
        };
        if form.submitted {
            return;
        }
        let reply = if cancel {
            QuestionReply::Cancelled {}
        } else {
            form.reply(cx)
        };
        if reply.validate(&form.batch.request).is_err() {
            return;
        }
        form.submitted = true;
        form.error = None;
        cx.emit(crate::ChatAction::Command(
            HostCommand::AnswerUserQuestions {
                thread_id: thread.into(),
                request_id: request.into(),
                reply,
            },
        ));
        cx.notify();
    }
}

#[cfg(test)]
mod tests {
    use super::{QuestionForm, QuestionRequest};
    use crate::conversation::Conversation;
    use pero_contracts::project_agent::ProjectSessionBinding;
    use pero_contracts::user_questions::PendingQuestions;

    fn form(id: &str) -> QuestionForm {
        QuestionForm::new(PendingQuestions {
            request_id: id.into(),
            request: QuestionRequest {
                session_id: "session".into(),
                tool_call_id: "call".into(),
                questions: vec![],
            },
        })
    }

    #[test]
    fn resolved_child_question_stays_closed_while_the_snapshot_is_stale() {
        for (name, is_child, resolve, present, request, want) in [
            ("open child request hydrates", true, None, None, "q1", true),
            ("resolved request stays closed", true, Some("q1"), Some("q1"), "q1", false),
            ("a later request still hydrates", true, Some("q1"), None, "q2", true),
            ("empty resolution does not close a request", true, Some(""), None, "q2", true),
            ("an open form is not duplicated", true, None, Some("q1"), "q1", false),
            ("the coordinator does not take a child question", false, None, None, "q1", false),
        ] {
            let mut chat = Conversation::new("thread".into(), "pero".into(), "Work".into());
            let binding = ProjectSessionBinding::primary("p".into(), "Primary".into()).unwrap();
            chat.project_agent = Some(if is_child {
                binding.child("primary".into(), "Work".into()).unwrap()
            } else {
                binding
            });
            if let Some(id) = present {
                chat.user_questions.push(form(id));
            }
            if let Some(id) = resolve {
                chat.resolve_question(id);
            }
            assert_eq!(chat.accepts_project_question(request), want, "{name}");
            if resolve == Some(request) && !request.is_empty() {
                assert!(chat.user_questions.iter().all(|item| item.batch.request_id != request), "{name}");
            }
        }
    }
}
