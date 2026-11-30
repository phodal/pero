use super::*;

impl Workbench {
    pub(crate) fn research_editor(&self, cx: &mut Context<Self>) -> AnyElement {
        let Some(editor) = self.active_research_editor() else {
            return div().into_any_element();
        };
        let chrome = Chrome::from_app(cx);
        let p = chrome.palette;
        let saving = (self.research.pending.is_some()
            || self.research.resolving_workspace.is_some())
            && self.error.is_none();
        let goal_only = editor.mode == ProjectEdit::Goal;
        let field = |label: &str, id: &str, element: AnyElement| {
            pero_theme::settings_field(
                label.to_owned(), None,
                div().relative().child(element)
                    .child(self.view_bounds.projects.probe(id.to_string())).into_any_element(),
                chrome,
            )
        };
        let body = div().id("research-editor").flex().flex_col()
            .when(!goal_only, |el| {
                el.child(field(
                    self.t("research.title"),
                    "research-title",
                    pero_theme::settings_input(Input::new(&editor.title), chrome, cx)
                        .aria_label(self.t("research.title"))
                        .disabled(saving)
                        .into_any_element(),
                ))
            })
            .when(editor.mode != ProjectEdit::Details, |el| {
                el.child(div().px(chrome.geo(pero_theme::SPACE_16)).child(
                    div()
                        .flex()
                        .items_center()
                        .gap(px(8.))
                        .child(
                            div()
                                .flex_1()
                                .font_weight(FontWeight::SEMIBOLD)
                                .child(self.t("research.goal")),
                        )
                        .child(
                            div()
                                .text_size(px(pero_theme::TYPE_CAPTION))
                                .text_color(p.text_muted)
                                .child("Markdown"),
                        )
                        .when(goal_only, |el| {
                            el.child(
                                Button::new("goal-preview")
                                    .ghost()
                                    .small()
                                    .label(self.t(if editor.preview {
                                        "menu.edit"
                                    } else {
                                        "content.preview"
                                    }))
                                    .relative()
                                    .child(self.view_bounds.projects.probe("goal-preview".into()))
                                    .on_click(cx.listener(|this, _, window, cx| {
                                        if let Some(editor) =
                                            this.selected_project.as_ref().and_then(|key| {
                                                this.research.saved_editors.get_mut(key)
                                            })
                                        {
                                            editor.preview = !editor.preview;
                                            if !editor.preview {
                                                editor.goal.update(cx, |input, cx| {
                                                    input.focus(window, cx)
                                                });
                                            }
                                            cx.notify();
                                        }
                                    })),
                            )
                        }),
                )
                .child(if editor.preview {
                    gpui_kit::component::text::TextView::markdown(
                        "goal-preview-body",
                        editor.goal.read(cx).value(),
                    )
                    .selectable(true)
                    .into_any_element()
                } else {
                    div()
                        .relative()
                        .child(
                            Editor::new(&editor.goal)
                                .aria_label(self.t("research.goal"))
                                .h(px(if goal_only { 240. } else { 110. }))
                                .disabled(saving),
                        )
                        .child(self.view_bounds.projects.probe("research-goal".into()))
                        .into_any_element()
                }))
            })
            .when(!goal_only, |el| {
                el.child(field(
                    self.t("research.workspace"),
                    "research-workspace",
                    pero_theme::settings_input(Input::new(&editor.workspace), chrome, cx)
                        .aria_label(self.t("research.workspace"))
                        .disabled(saving)
                        .into_any_element(),
                ))
            })
            .when_some(
                self.research
                    .error
                    .clone()
                    .or_else(|| self.error.as_ref().map(|error| self.t(error).to_string())),
                |el, error| {
                    el.child(
                        div()
                            .id("research-alert")
                            .role(Role::Alert)
                            .text_color(p.error)
                            .whitespace_normal()
                            .child(error),
                    )
                },
            )
            .child(pero_theme::settings_actions([
                        action_button("research-save", self.t(if goal_only {
                                "content.save"
                            } else {
                                "research.save"
                            }), ActionKind::Primary, chrome, cx)
                            .loading(saving)
                            .disabled(saving)
                            .relative()
                            .child(self.view_bounds.projects.probe("save".into()))
                            .on_click(cx.listener(|this, _, _, cx| this.save_research_editor(cx)))
                            .into_any_element(),
                        action_button("research-cancel", self.t("worker.local.cancel"),
                            ActionKind::Ghost, chrome, cx)
                            .relative()
                            .child(self.view_bounds.projects.probe("edit-cancel".into()))
                            .disabled(saving)
                            .on_click(cx.listener(|this, _, _, cx| {
                                let source = this
                                    .active_research_editor()
                                    .and_then(|editor| editor.source_key.clone());
                                if let Some(key) = source.as_ref().filter(|key| {
                                    this.research.saved_editors.contains_key(key.as_str())
                                }) {
                                    this.research.saved_editors.remove(key);
                                } else {
                                    this.research.transient_editor = None;
                                }
                                this.research.error = None;
                                if this
                                    .research
                                    .pending
                                    .as_ref()
                                    .is_some_and(|(_, key, _)| key == &source)
                                {
                                    this.research.pending = None;
                                }
                                if this
                                    .research
                                    .resolving_workspace
                                    .as_ref()
                                    .is_some_and(|(_, key)| key == &source)
                                {
                                    this.research.resolving_workspace = None;
                                }
                                cx.notify();
                            })).into_any_element(),
            ], chrome));
        settings_panel(body.into_any_element(), chrome).into_any_element()
    }
}
