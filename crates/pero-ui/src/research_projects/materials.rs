use crate::app::Workbench;
use gpui_kit::{component::{button::*, *}, prelude::*, *};
use pero_contracts::{project_resources::ProjectResourceSummary, research_project::ProjectResourceRef};
use pero_theme::{
    ActionKind, Chrome, SettingMessage, action_button, empty_state_icon, ghost_icon_button,
    inspector_page, section_header, settings_message, settings_panel, settings_rows,
};

impl Workbench {
    pub(crate) fn research_resources(&self, cx: &mut Context<Self>) -> AnyElement {
        let chrome = Chrome::from_app(cx);
        let page = inspector_page("research-resources", chrome);
        let Some(project) = self.saved_research_project() else {
            return page.children(self.project_web_sources(cx)).into_any_element();
        };
        let references = &project.resources;
        let saving = self.research.pending.is_some() && self.error.is_none();
        let choosing = self.research.choosing;
        let link = action_button(
            "research-link", self.t(if choosing { "worker.local.cancel" } else { "research.link" }),
            if choosing { ActionKind::Ghost } else { ActionKind::Primary }, chrome, cx,
        ).disabled(saving)
            .relative().child(self.view_bounds.projects.probe("link".into()))
            .on_click(cx.listener(|this, _, _, cx| {
                this.research.choosing = !this.research.choosing;
                cx.notify();
            }));
        let refresh = (!references.is_empty()).then(|| {
            ghost_icon_button("research-refresh", chrome, cx)
                .icon(Icon::default().path("icons/refresh.svg"))
                .accessibility_label(self.t("remote.refresh")).tooltip(self.t("remote.refresh"))
                .disabled(saving || !self.research.loading.is_empty())
                .relative().child(self.view_bounds.projects.probe("refresh".into()))
                .on_click(cx.listener(|this, _, _, cx| this.refresh_project_resources(cx)))
                .into_any_element()
        });
        let materials = div().flex().flex_col().gap(chrome.geo(pero_theme::SPACE_8))
            .child(section_header("project-materials-heading", self.t("research.linked"),
                refresh.into_iter().chain([link.into_any_element()]), chrome))
            .when_some(self.error.as_ref().filter(|_| self.active_research_editor().is_none()), |body, error| {
                body.child(settings_message(self.t(error), SettingMessage::Error, chrome)
                    .id("research-alert").role(Role::Alert))
            })
            .when(choosing, |body| body.child(settings_panel(self.research_resource_picker(cx), chrome)))
            .when(references.is_empty() && !choosing, |body| body.child(empty_state_icon(
                "icons/external-link.svg", self.t("research.links_empty"), None, chrome,
            )))
            .when(!references.is_empty(), |body| body.child(settings_rows(
                references.iter().enumerate().map(|(index, reference)| {
                    let catalog = self.research.catalogs.get(&reference.app);
                    let item = catalog.and_then(|catalog| catalog.resources.iter().find(|item| {
                        item.reference.kind == reference.kind && item.reference.id == reference.id
                    }));
                    self.research_resource_row(index, reference, item, catalog.and_then(|catalog| catalog.error.as_deref()), cx)
                }), chrome,
            )));
        page.child(materials).children(self.project_web_sources(cx)).into_any_element()
    }

    fn research_resource_row(
        &self,
        index: usize,
        reference: &ProjectResourceRef,
        current: Option<&ProjectResourceSummary>,
        error: Option<&str>,
        cx: &Context<Self>,
    ) -> AnyElement {
        let p = &pero_theme::UiAppearance::global(cx).palette.clone();
        let loading = self.research.loading.contains(&reference.app);
        let saving =
            (self.research.pending.is_some() || self.research.resolving_workspace.is_some()) && self.error.is_none();
        let missing =
            current.is_none() && !loading && error.is_none() && self.research.catalogs.contains_key(&reference.app);
        let changed = current.is_some_and(|record| record.reference.revision != reference.revision);
        let title = current
            .map(|record| record.title.clone())
            .unwrap_or_else(|| self.t("research.missing_title").to_string());
        let app_label = if reference.app == "paper-agent" {
            self.t("nav.papers")
        } else if reference.app == "control-lab" {
            "Control Lab"
        } else if reference.app == "notebook" {
            "Notebook"
        } else if reference.is_data_dataset() {
            self.t("nav.data")
        } else {
            "Lab"
        };
        let href = if reference.is_notebook_entry() {
            reference.notebook_revision_location()
        } else if reference.is_data_dataset() {
            reference.data_version_location()
        } else {
            current.map(|record| record.location.clone())
        };
        let open_label = format!("{} {title}", self.t("project.open"));
        let linked_identity = if reference.is_notebook_entry() {
            format!("{app_label} · v{}", reference.revision)
        } else if reference.is_data_dataset() {
            format!("{app_label} · {}", reference.revision.get(..12).unwrap_or(&reference.revision))
        } else {
            app_label.to_string()
        };
        let detail = current.filter(|_| !reference.is_data_dataset() || !changed).and_then(|record| {
            let summary = match record.summary.as_str() {
                "simulation" => self.t("research.simulation").to_owned(),
                "import" => String::new(),
                _ => record.summary.clone(),
            };
            let show_summary = !summary.is_empty() && reference.app != "control-lab";
            let status = (!record.status.is_empty()).then(|| self.research_status(&record.status));
            match (show_summary, status) {
                (false, None) => None,
                (true, None) => Some(summary),
                (false, Some(status)) => Some(status),
                (true, Some(status)) => Some(format!("{summary} · {status}")),
            }
        });
        let trailing = detail.unwrap_or(linked_identity);
        let remove = reference.clone();
        let chrome = Chrome::from_app(cx);
        div()
            .id(("linked-material", index))
            .px(chrome.geo(pero_theme::SPACE_16))
            .py(chrome.geo(pero_theme::SPACE_8))
            .flex()
            .flex_col()
            .gap(px(4.))
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap(px(8.))
                    .child(
                        div()
                            .flex_1()
                            .min_w_0()
                            .text_ellipsis()
                            .font_weight(FontWeight::MEDIUM)
                            .child(title),
                    )
                    .child(
                        div()
                            .min_w_0()
                            .max_w(relative(0.4))
                            .text_ellipsis()
                            .text_size(px(pero_theme::TYPE_CAPTION))
                            .text_color(p.text_muted)
                            .child(trailing),
                    )
                    .when_some(href, |el, href| {
                        el.child(
                            Button::new(("resource-open", index))
                                .ghost()
                                .label(self.t("project.open"))
                                .accessibility_label(open_label)
                                .relative()
                                .child(self.view_bounds.projects.probe(format!("resource-open:{index}")))
                                .on_click(
                                    cx.listener(move |this, _, window, cx| this.open_workspace_link(&href, window, cx)),
                                ),
                        )
                    })
                    .child(
                        Button::new(("resource-unlink", index))
                            .ghost()
                            .label(self.t("research.unlink"))
                            .disabled(saving)
                            .relative()
                            .child(self.view_bounds.projects.probe(format!("unlink:{index}")))
                            .on_click(
                                cx.listener(move |this, _, _, cx| {
                                    this.link_research_resource(remove.clone(), true, cx)
                                }),
                            ),
                    ),
            )
            .when_some(
                current.and_then(|record| record.verification.as_ref()),
                |el, verdict| {
                    el.child(
                        div()
                            .whitespace_normal()
                            .text_color(if verdict == "FAIL" { p.error } else { p.text })
                            .child(format!("{}: {}", self.t("research.verification"), verdict)),
                    )
                },
            )
            .when(loading, |el| {
                el.child(div().text_color(p.text_muted).child(self.t("research.loading")))
            })
            .when_some(error, |el, error| {
                let app = reference.app.clone();
                el.child(
                    div()
                        .id("research-alert")
                        .role(Role::Alert)
                        .text_color(p.warning)
                        .whitespace_normal()
                        .child(error.to_string()),
                )
                .child(
                    Button::new(("resource-retry", index))
                        .ghost()
                        .label(self.t("research.retry"))
                        .on_click(cx.listener(move |this, _, _, cx| this.load_research_catalog(&app, cx))),
                )
            })
            .when(missing, |el| {
                el.child(
                    div()
                        .id("research-alert")
                        .role(Role::Alert)
                        .text_color(p.warning)
                        .child(self.t("research.missing")),
                )
            })
            .when(changed, |el| {
                let updated = current.unwrap().reference.clone();
                el.child(
                    div()
                        .text_color(p.warning)
                        .whitespace_normal()
                        .child(self.t(if reference.is_notebook_entry() || reference.is_data_dataset() { "research.pinned_changed" } else { "research.changed" })),
                )
                .child(
                    Button::new(("resource-update", index))
                        .ghost()
                        .label(self.t("research.update_reference"))
                        .relative()
                        .child(self.view_bounds.projects.probe(format!("update:{index}")))
                        .disabled(saving)
                        .on_click(
                            cx.listener(move |this, _, _, cx| this.link_research_resource(updated.clone(), false, cx)),
                        ),
                )
            })
            .into_any_element()
    }

    fn research_status(&self, status: &str) -> String {
        let key = match status {
            "idle" => "research.idle",
            "completed" => "research.completed",
            "running" => "filter.running",
            "failed" => "research.failed",
            "draft" => "research.draft",
            "unverified" => "research.unverified",
            "abstract" => "research.abstract",
            "full-text" | "pdf" => "research.full_text",
            "study-saved" => "research.study_saved",
            "report-saved" => "research.report_saved",
            "budget-exhausted" => "research.budget_exhausted",
            "no-trials" => "research.no_trials",
            _ => return status.to_string(),
        };
        self.t(key).into()
    }
}
