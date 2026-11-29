use super::*;

impl Workbench {
    pub(crate) fn remote_form(&self, narrow: bool, cx: &mut Context<Self>) -> impl IntoElement {
        let p = &pero_theme::UiAppearance::global(cx).palette.clone();
        let busy = self.remote.loading() || self.remote.submitting;
        let agent = self.remote_agent(cx);
        let project = self.remote.project.read(cx).value().trim().to_string();
        let workspace = self.remote.workspace.read(cx).value().trim().to_string();
        let target = json!({"project_id": project, "workspace_key": workspace, "agent_id": agent});
        let mut agents = self.remote.workers().iter()
            .filter(|worker| worker["enabled"].as_bool() != Some(false))
            .filter_map(|worker| worker["capabilities"].as_array())
            .flatten()
            .filter(|cap| string(cap, "project_id") == project && string(cap, "workspace_key") == workspace)
            .map(|cap| string(cap, "agent_id").to_string())
            .collect::<std::collections::BTreeSet<_>>();
        let chat = self.chat.read(cx);
        let has_legacy_worker = self.remote.workers().iter().any(|worker| {
            worker["enabled"].as_bool() != Some(false)
                && worker["projects"].as_array().is_some_and(|projects| {
                    projects.iter().any(|id| id.as_str() == Some(&project))
                })
                && worker["capabilities"].as_array().is_none_or(Vec::is_empty)
        });
        if agents.is_empty() || has_legacy_worker {
            agents.extend(chat.agents.iter().map(|entry| entry.id.clone()));
        }
        agents.insert(agent.clone());
        let agents = agents.into_iter().map(|id| {
            let label = chat.agents.iter().find(|entry| entry.id == id)
                .map(|entry| entry.name.clone()).unwrap_or_else(|| id.clone());
            (id, label)
        }).collect::<Vec<_>>();
        let caption = pero_theme::UiAppearance::global(cx).text(pero_theme::TextRole::Caption);
        let field = |label: &str, child: AnyElement| {
            div()
                .flex()
                .flex_col()
                .gap(px(6.))
                .child(section_title(p, label, caption))
                .child(child)
        };
        div()
            .id("remote-form")
            .flex_1()
            .min_h_0()
            .overflow_y_scroll()
            .px(px(pero_theme::WorkbenchStyle::PAGE))
            .py(px(6.))
            .child(
                div()
                    .max_w(px(pero_theme::READER_MAX_WIDTH))
                    .flex()
                    .flex_col()
                    .gap(px(pero_theme::WorkbenchStyle::SECTION))
                    .child(
                        div()
                            .text_size(
                                pero_theme::UiAppearance::global(cx)
                                    .text(pero_theme::TextRole::Heading),
                            )
                            .font_weight(FontWeight::BOLD)
                            .child(self.t("remote.new")),
                    )
                    .child(field(
                        self.t("remote.title"),
                        pero_theme::WorkbenchStyle::input(Input::new(&self.remote.title), cx)
                            .aria_label(self.t("remote.title"))
                            .accessibility_id("remote.title")
                            .disabled(busy)
                            .into_any_element(),
                    ))
                    .child(field(
                        self.t("remote.prompt"),
                        Editor::new(&self.remote.prompt)
                            .h(px(132.))
                            .aria_label(self.t("remote.prompt"))
                            .disabled(busy)
                            .into_any_element(),
                    ))
                    .child(field(
                        self.t("remote.acceptance"),
                        Editor::new(&self.remote.acceptance)
                            .h(px(88.))
                            .aria_label(self.t("remote.acceptance"))
                            .disabled(busy)
                            .into_any_element(),
                    ))
                    .child(
                        div()
                            .flex()
                            .when(narrow, |el| el.flex_col())
                            .gap(px(12.))
                            .child(
                                div().flex_1().min_w_0().child(field(
                                    self.t("remote.project"),
                                    pero_theme::WorkbenchStyle::input(
                                        Input::new(&self.remote.project),
                                        cx,
                                    )
                                    .aria_label(self.t("remote.project"))
                                    .disabled(busy)
                                    .into_any_element(),
                                )),
                            )
                            .child(
                                div().flex_1().min_w_0().child(field(
                                    self.t("remote.workspace"),
                                    pero_theme::WorkbenchStyle::input(
                                        Input::new(&self.remote.workspace),
                                        cx,
                                    )
                                    .aria_label(self.t("remote.workspace"))
                                    .disabled(busy)
                                    .into_any_element(),
                                )),
                            ),
                    )
                    .child(field(
                        self.t("remote.agent"),
                        div()
                            .flex()
                            .flex_wrap()
                            .gap(px(6.))
                            .children(agents.into_iter().enumerate().map(|(i, (id, label))| {
                                let selected = agent == id;
                                Button::new(("remote-agent", i))
                                    .outline()
                                    .small()
                                    .label(label)
                                    .toggled(selected)
                                    .when(selected, |b| b.bg(p.accent_soft))
                                    .disabled(busy)
                                    .on_click(cx.listener(move |this, _, _, cx| {
                                        if this.remote.agent.as_deref() != Some(&id) {
                                            this.remote.target_worker = None;
                                        }
                                        this.remote.agent = Some(id.clone());
                                        cx.notify();
                                    }))
                            }))
                            .into_any_element(),
                    ))
                    .child(self.remote_target_picker(&target, busy, cx))
                    .when_some(self.remote.form_error, |el, key| {
                        el.child(
                            div()
                                .id("remote-form-error")
                                .role(Role::Alert)
                                .aria_label(self.t(key))
                                .whitespace_normal()
                                .text_color(p.error)
                                .child(self.t(key)),
                        )
                    })
                    .child(
                        div()
                            .flex()
                            .items_center()
                            .gap(px(10.))
                            .child(
                                Button::new("remote-create")
                                    .primary()
                                    .label(self.t(if busy {
                                        "remote.creating"
                                    } else {
                                        "remote.create"
                                    }))
                                    .disabled(busy)
                                    .on_click(cx.listener(|this, _, _, cx| this.create_remote(cx))),
                            )
                            .child(
                                Button::new("remote-discard")
                                    .ghost()
                                    .label(self.t("remote.close_form"))
                                    .disabled(busy)
                                    .on_click(cx.listener(|this, _, _, cx| {
                                        this.remote.creating = false;
                                        cx.notify();
                                    })),
                            ),
                    )
                    .child(
                        div()
                            .text_size(
                                pero_theme::UiAppearance::global(cx)
                                    .text(pero_theme::TextRole::Caption),
                            )
                            .text_color(p.text_muted)
                            .child(self.t("remote.draft_hint")),
                    ),
            )
    }
}
