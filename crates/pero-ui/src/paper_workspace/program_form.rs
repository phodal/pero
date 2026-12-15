//! Plan creation and its form.
use super::*;
use super::super::super::model::program_create_request;
use gpui_kit::component::input::Textarea;

impl PaperWorkspace {
    pub(super) fn program_form(&self, cx: &mut Context<Self>) -> AnyElement {
        let budget = self.program_budget(cx);
        let papers = self.program_paper_picker(cx);
        let chrome = Chrome::from_app(cx);
        let sources = [PlanSource::SavedOnly, PlanSource::PublicPdf, PlanSource::PublicFulltext];
        div()
            .flex()
            .flex_col()
            .gap(chrome.geo(SPACE_12))
            .px(chrome.geo(SPACE_16))
            .py(chrome.geo(SPACE_12))
            .child(div().text_size(chrome.text(TYPE_HEADING)).child(self.t("paper.program.draft").to_string()))
            .child(div().whitespace_normal().text_color(chrome.palette.text_muted).child(self.t("paper.program.draft_note").to_string()))
            .child(
                div()
                    .flex()
                    .gap(chrome.geo(SPACE_12))
                    .child(
                        div()
                            .flex_1()
                            .min_w_0()
                            .flex()
                            .flex_col()
                            .gap(chrome.geo(SPACE_12))
                            .child(self.plan_field(
                                self.t("paper.program.question"),
                                Some(self.t("paper.program.question_hint")),
                                &self.programs.question,
                                120.,
                                chrome,
                            ))
                            .child(div().text_size(chrome.text(TYPE_HEADING)).child(self.t("paper.program.criteria").to_string()))
                            .child(self.plan_field(
                                self.t("paper.program.scope"),
                                Some(self.t("paper.program.scope_example")),
                                &self.programs.scope,
                                96.,
                                chrome,
                            ))
                            .child(self.plan_field(self.t("paper.program.include"), None, &self.programs.inclusion, 72., chrome))
                            .child(self.plan_field(self.t("paper.program.exclude"), None, &self.programs.exclusion, 72., chrome)),
                    )
                    .child(
                        div()
                            .flex_1()
                            .min_w_0()
                            .flex()
                            .flex_col()
                            .gap(chrome.geo(SPACE_8))
                            .child(
                                div()
                                    .flex()
                                    .items_center()
                                    .justify_between()
                                    .gap(chrome.geo(SPACE_8))
                                    .child(div().text_size(chrome.text(TYPE_HEADING)).child(self.t("paper.program.seeds").to_string()))
                                    .child(div().text_size(chrome.text(TYPE_CAPTION)).text_color(chrome.palette.text_muted).child(format!("{}/5", self.programs.seeds.len()))),
                            )
                            .child(div().whitespace_normal().text_size(chrome.text(TYPE_CAPTION)).text_color(chrome.palette.text_muted).child(self.t("paper.program.seed_hint").to_string()))
                            .child(papers),
                    ),
            )
            .child(div().child(self.t("paper.program.acquisition").to_string()))
            .child(segmented_track(chrome).children(sources.into_iter().enumerate().map(|(index, source)| {
                segmented_option(("paper-program-source", index), self.t(source.key()), self.programs.source == source, chrome, cx).disabled(self.programs.saving).on_click(
                    cx.listener(move |this, _, _, cx| {
                        if this.programs.saving {
                            return;
                        }
                        this.programs.source = source;
                        cx.notify();
                    }),
                )
            })))
            .child(budget)
            .child(div().whitespace_normal().text_color(chrome.palette.text_muted).child(self.t("paper.program.save_note").to_string()))
            .when(self.programs.seeds.is_empty(), |el| {
                el.child(div().whitespace_normal().text_color(chrome.palette.text_muted).child(self.t("paper.program.select_first").to_string()))
            })
            .when_some(self.programs.form_error.clone(), |el, error| {
                el.child(feedback("paper-program-form-error", self.t("paper.program.failed"), error, pero_theme::FeedbackKind::Error, chrome))
            })
            .child(
                action_button("paper-program-save", self.t(if self.programs.saving { "paper.program.saving" } else { "paper.program.save" }), ActionKind::Primary, chrome, cx)
                    .disabled(self.programs.saving || self.programs.seeds.is_empty())
                    .on_click(cx.listener(|this, _, _, cx| this.save_program(cx))),
            )
            .into_any_element()
    }

    fn plan_field(&self, label: &str, hint: Option<&str>, state: &Entity<TextareaState>, height: f32, chrome: Chrome) -> AnyElement {
        div()
            .flex()
            .flex_col()
            .gap(chrome.geo(SPACE_8))
            .child(div().child(label.to_string()))
            .when_some(hint.map(str::to_string), |el, hint| {
                el.child(div().whitespace_normal().text_size(chrome.text(TYPE_CAPTION)).text_color(chrome.palette.text_muted).child(hint))
            })
            .child(Textarea::new(state).h(px(height)).w_full().disabled(self.programs.saving))
            .into_any_element()
    }

    fn save_program(&mut self, cx: &mut Context<Self>) {
        if self.programs.saving {
            return;
        }
        if self.programs.request_id.is_empty() {
            self.programs.request_id = uuid::Uuid::new_v4().to_string();
        }
        let question = self.programs.question.read(cx).value().to_string();
        let scope = self.programs.scope.read(cx).value().to_string();
        let inclusion = self.programs.inclusion.read(cx).value().to_string();
        let exclusion = self.programs.exclusion.read(cx).value().to_string();
        let body = match program_create_request(&self.programs.request_id, &question, &scope, &inclusion, &exclusion, &self.programs.seeds, self.programs.source, self.programs.budget) {
            Ok(body) => body,
            Err(key) => {
                let message = self.t(key).to_string();
                self.programs.form_error = Some(message);
                cx.notify();
                return;
            }
        };
        self.programs.saving = true;
        self.programs.form_error = None;
        let apps = crate::native::apps();
        cx.spawn(async move |this, cx| {
            let loaded = cx
                .background_executor()
                .spawn(async move {
                    let bytes = apps.app_api("paper-agent", "POST", "/api/programs", body).map_err(|error| error.to_string())?;
                    parse_program(&bytes)
                })
                .await;
            let _ = this.update(cx, |this, cx| {
                this.programs.saving = false;
                match loaded {
                    Ok(detail) => {
                        this.programs.open_generation = this.programs.open_generation.wrapping_add(1);
                        this.programs.reading_ticket = this.programs.reading_ticket.wrapping_add(1);
                        this.programs.claim_ticket = this.programs.claim_ticket.wrapping_add(1);
                        this.programs.reading = false;
                        this.programs.opening_claim = false;
                        this.programs.open_error = None;
                        this.programs.failed_open = None;
                        this.reset_program_run();
                        let id = detail.id.clone();
                        this.keep_program(detail);
                        this.refresh_run(id, cx);
                        this.programs.draft = false;
                        this.programs.budget_open = false;
                        this.programs.request_id.clear();
                        this.programs.seeds.clear();
                        this.programs.form_error = None;
                        this.programs.loaded = false;
                        this.load_programs(cx);
                    }
                    Err(error) => {
                        this.programs.form_error = Some(error);
                        cx.notify();
                    }
                }
            });
        })
        .detach();
        cx.notify();
    }
}
