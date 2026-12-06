use crate::app::Workbench;
use gpui_kit::{
    component::{
        button::*,
        menu::{DropdownMenu, PopupMenuItem},
        *,
    },
    prelude::*,
    *,
};
use pero_contracts::{
    project_resources::ProjectResourceSummary, research_project::ProjectResourceRef,
};
use pero_theme::{
    ActionKind, Chrome, SettingMessage, action_button, ghost_icon_button, inspector_page, list_row,
    section_header, section_message, settings_message, settings_panel, settings_rows,
};

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(super) enum MaterialFilter {
    #[default]
    All,
    Web,
    Paper,
    Experiment,
    Other,
}

impl MaterialFilter {
    fn for_reference(reference: &ProjectResourceRef) -> Self {
        match (reference.app.as_str(), reference.kind.as_str()) {
            ("paper-agent", "paper" | "study") => Self::Paper,
            ("control-lab" | "lab", "experiment") => Self::Experiment,
            _ => Self::Other,
        }
    }

    fn label(self) -> &'static str {
        match self {
            Self::All => "research.materials_all",
            Self::Web => "research.web_sources",
            Self::Paper => "research.paper",
            Self::Experiment => "research.experiment",
            Self::Other => "research.materials_other",
        }
    }
}

impl Workbench {
    pub(crate) fn research_resources(&self, cx: &mut Context<Self>) -> AnyElement {
        let chrome = Chrome::from_app(cx);
        let project = self.saved_research_project();
        let references = project
            .map(|project| project.resources.as_slice())
            .unwrap_or_default();
        let can_read_web = self.can_read_web_sources(cx);
        let web = self.current_web_sources(cx);
        let saving = self.research.pending.is_some() && self.error.is_none();
        let choosing = self.research.choosing;
        let filter = self.research.materials_filter;
        let show_web = matches!(filter, MaterialFilter::All | MaterialFilter::Web);
        let rows = references
            .iter()
            .enumerate()
            .filter_map(|(index, reference)| {
                if filter != MaterialFilter::All
                    && filter != MaterialFilter::for_reference(reference)
                {
                    return None;
                }
                let catalog = self.research.catalogs.get(&reference.app);
                let item = catalog.and_then(|catalog| {
                    catalog.resources.iter().find(|item| {
                        item.reference.kind == reference.kind && item.reference.id == reference.id
                    })
                });
                Some(self.research_resource_row(
                    index,
                    reference,
                    item,
                    catalog.and_then(|catalog| catalog.error.as_deref()),
                    cx,
                ))
            })
            .chain(web.into_iter().filter(|_| show_web).flat_map(|view| {
                view.sources
                    .iter()
                    .enumerate()
                    .map(|(index, source)| self.web_source_row(index, source, view, cx))
            }))
            .collect::<Vec<_>>();
        let refresh = (can_read_web || !references.is_empty()).then(|| {
            ghost_icon_button("research-refresh", chrome, cx)
                .icon(Icon::default().path("icons/refresh.svg"))
                .accessibility_label(self.t("remote.refresh"))
                .tooltip(self.t("remote.refresh"))
                .disabled(
                    saving
                        || !self.research.loading.is_empty()
                        || web.is_some_and(|view| view.pending.is_some()),
                )
                .relative()
                .child(self.view_bounds.projects.probe("refresh".into()))
                .on_click(cx.listener(|this, _, _, cx| this.refresh_project_resources(cx)))
                .into_any_element()
        });
        let add = action_button(
            "research-link",
            self.t(if choosing {
                "worker.local.cancel"
            } else {
                "research.link"
            }),
            if choosing {
                ActionKind::Ghost
            } else {
                ActionKind::Primary
            },
            chrome,
            cx,
        )
        .disabled(saving)
        .relative()
        .child(self.view_bounds.projects.probe("link".into()))
        .on_click(cx.listener(|this, _, _, cx| {
            this.research.choosing = !this.research.choosing;
            cx.notify();
        }));
        let ontology = project.map(|project| {
            let location = format!("pero-app-location://research-ontology/main/project/{}", project.id);
            action_button("project-ontology", self.t("research.ontology"),
                ActionKind::Ghost, chrome, cx)
                .relative().child(self.view_bounds.projects.probe("ontology".into()))
                .on_click(cx.listener(move |this, _, window, cx| {
                    this.open_workspace_link(&location, window, cx);
                }))
                .into_any_element()
        });
        let filters = [
            MaterialFilter::All,
            MaterialFilter::Web,
            MaterialFilter::Paper,
            MaterialFilter::Experiment,
            MaterialFilter::Other,
        ];
        let has_other = filter == MaterialFilter::Other
            || references
                .iter()
                .any(|reference| MaterialFilter::for_reference(reference) == MaterialFilter::Other);
        let web_pending = show_web && web.is_some_and(|view| view.pending.is_some());
        let web_unloaded = show_web && can_read_web && web.is_none();
        let web_error = web
            .filter(|_| show_web)
            .and_then(|view| view.error.as_ref());
        inspector_page("research-resources", chrome)
            .child(section_header(
                "project-materials-heading",
                self.t("research.linked"),
                ontology
                    .into_iter().chain(refresh)
                    .chain((project.is_some() || can_read_web).then(|| add.into_any_element())),
                chrome,
            ))
            .when_some(
                self.error
                    .as_ref()
                    .filter(|_| self.active_research_editor().is_none()),
                |body, error| {
                    body.child(
                        settings_message(self.t(error), SettingMessage::Error, chrome)
                            .id("research-alert")
                            .role(Role::Alert),
                    )
                },
            )
            .when(choosing, |body| {
                body.when(can_read_web, |body| body.child(self.web_source_help(cx)))
                    .when(project.is_some(), |body| {
                        body.child(settings_panel(self.research_resource_picker(cx), chrome))
                    })
            })
            .child(
                div()
                    .flex()
                    .flex_wrap()
                    .gap(chrome.geo(pero_theme::SPACE_4))
                    .children(
                        filters
                            .into_iter()
                            .filter(|choice| *choice != MaterialFilter::Other || has_other)
                            .map(|choice| {
                                Button::new(choice.label())
                                    .ghost()
                                    .small()
                                    .label(self.t(choice.label()))
                                    .selected(filter == choice)
                                    .relative()
                                    .child(
                                        self.view_bounds
                                            .projects
                                            .probe(format!("materials-filter:{}", choice.label())),
                                    )
                                    .on_click(cx.listener(move |this, _, _, cx| {
                                        this.research.materials_filter = choice;
                                        cx.notify();
                                    }))
                            }),
                    ),
            )
            .when(show_web, |body| body.children(self.web_source_scope(cx)))
            .when(web_pending, |body| {
                body.child(
                    section_message(
                        self.t("research.web_sources_loading"),
                        SettingMessage::Status,
                        chrome,
                    )
                    .id("project-web-sources-loading")
                    .role(Role::Status),
                )
            })
            .when(web_unloaded, |body| {
                body.child(section_message(
                    self.t("research.web_sources_unloaded"),
                    SettingMessage::Status,
                    chrome,
                ))
            })
            .when_some(web_error, |body, error| {
                body.child(
                    section_message(error.clone(), SettingMessage::Error, chrome)
                        .id("project-web-sources-error")
                        .role(Role::Alert),
                )
            })
            .when(
                rows.is_empty() && !web_pending && !web_unloaded && web_error.is_none(),
                |body| {
                    body.child(section_message(
                        self.t(match filter {
                            MaterialFilter::All => "research.links_empty",
                            MaterialFilter::Web => "research.web_sources_no_items",
                            _ => "research.materials_no_match",
                        }),
                        SettingMessage::Status,
                        chrome,
                    ))
                },
            )
            .when(!rows.is_empty(), |body| {
                body.child(settings_rows(rows, chrome))
            })
            .when_some(
                web.filter(|_| show_web)
                    .and_then(|view| view.preview.as_ref()),
                |body, source| body.child(self.web_source_preview(source, cx)),
            )
            .into_any_element()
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
        let saving = (self.research.pending.is_some()
            || self.research.resolving_workspace.is_some())
            && self.error.is_none();
        let missing = current.is_none()
            && !loading
            && error.is_none()
            && self.research.catalogs.contains_key(&reference.app);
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
            format!(
                "{app_label} · {}",
                reference.revision.get(..12).unwrap_or(&reference.revision)
            )
        } else {
            app_label.to_string()
        };
        let detail = current
            .filter(|_| !reference.is_data_dataset() || !changed)
            .and_then(|record| {
                let summary = match record.summary.as_str() {
                    "simulation" => self.t("research.simulation").to_owned(),
                    "import" => String::new(),
                    _ => record.summary.clone(),
                };
                let show_summary = !summary.is_empty() && reference.app != "control-lab";
                let status =
                    (!record.status.is_empty()).then(|| self.research_status(&record.status));
                match (show_summary, status) {
                    (false, None) => None,
                    (true, None) => Some(summary),
                    (false, Some(status)) => Some(status),
                    (true, Some(status)) => Some(format!("{summary} · {status}")),
                }
            });
        let kind = self.t(match reference.kind.as_str() {
            "paper" => "research.paper",
            "study" => "research.study",
            "experiment" => "research.experiment",
            _ => MaterialFilter::Other.label(),
        });
        let detail = detail.unwrap_or(linked_identity);
        let trailing = match current.and_then(|record| record.verification.as_ref()) {
            Some(verdict) => format!(
                "{kind} · {} {verdict} · {detail}",
                self.t("research.verification")
            ),
            None => format!("{kind} · {detail}"),
        };
        let remove = reference.clone();
        let chrome = Chrome::from_app(cx);
        let workbench = cx.weak_entity();
        let unlink_label = self.t("research.unlink");
        let object_page = self
            .saved_research_project()
            .filter(|_| reference.is_data_dataset())
            .map(|project| {
                format!(
                    "pero-app-location://research-ontology/main/project/{}/dataset/{}",
                    project.id, reference.id
                )
            });
        let object_label = self.t("research.object_page");
        div()
            .id(("linked-material", index))
            .flex()
            .flex_col()
            .child(
                div()
                    .flex()
                    .min_w_0()
                    .items_center()
                    .pr(chrome.geo(pero_theme::SPACE_8))
                    .child(match href {
                        Some(href) => Button::new(("resource-open", index))
                            .ghost()
                            .flex_1()
                            .min_w_0()
                            .p_0()
                            .h(chrome.geo(pero_theme::ROW_NAV))
                            .accessibility_label(open_label)
                            .tooltip(format!("{title} · {trailing}"))
                            .relative()
                            .child(
                                self.view_bounds
                                    .projects
                                    .probe(format!("resource-open:{index}")),
                            )
                            .child(list_row(
                                ("resource-title", index),
                                title.clone(),
                                Some(trailing.into()),
                                None,
                                false,
                                None,
                                chrome,
                            ))
                            .on_click(cx.listener(move |this, _, window, cx| {
                                this.open_workspace_link(&href, window, cx)
                            }))
                            .into_any_element(),
                        None => div()
                            .flex_1()
                            .min_w_0()
                            .child(pero_theme::settings_row(
                                title.clone(),
                                Some(trailing.into()),
                                None,
                                div().into_any_element(),
                                chrome,
                            ))
                            .into_any_element(),
                    })
                    .child(
                        ghost_icon_button(("resource-menu", index), chrome, cx)
                            .icon(Icon::default().path("icons/dots.svg"))
                            .accessibility_label(format!(
                                "{} {title}",
                                self.t("settings.more_actions")
                            ))
                            .tooltip(self.t("settings.more_actions"))
                            .disabled(saving)
                            .relative()
                            .child(
                                self.view_bounds
                                    .projects
                                    .probe(format!("resource-menu:{index}")),
                            )
                            .dropdown_menu_with_anchor(Anchor::TopRight, move |menu, _, _| {
                                let (workbench, remove) = (workbench.clone(), remove.clone());
                                let menu = match object_page.clone() {
                                    Some(href) => {
                                        let workbench = workbench.clone();
                                        menu.item(PopupMenuItem::new(object_label).on_click(
                                            move |_, window, cx| {
                                                let _ = workbench.update(cx, |this, cx| {
                                                    this.open_workspace_link(&href, window, cx)
                                                });
                                            },
                                        ))
                                    }
                                    None => menu,
                                };
                                menu.item(PopupMenuItem::new(unlink_label).on_click(
                                    move |_, _, cx| {
                                        let _ = workbench.update(cx, |this, cx| {
                                            this.link_research_resource(remove.clone(), true, cx)
                                        });
                                    },
                                ))
                            }),
                    ),
            )
            .when(loading, |el| {
                el.child(
                    div()
                        .px(chrome.geo(pero_theme::SPACE_12))
                        .text_color(p.text_muted)
                        .child(self.t("research.loading")),
                )
            })
            .when_some(error, |el, error| {
                let app = reference.app.clone();
                el.child(
                    div()
                        .id("research-alert")
                        .px(chrome.geo(pero_theme::SPACE_12))
                        .role(Role::Alert)
                        .text_color(p.warning)
                        .whitespace_normal()
                        .child(error.to_string()),
                )
                .child(
                    Button::new(("resource-retry", index))
                        .ghost()
                        .label(self.t("research.retry"))
                        .on_click(
                            cx.listener(move |this, _, _, cx| this.load_research_catalog(&app, cx)),
                        ),
                )
            })
            .when(missing, |el| {
                el.child(
                    div()
                        .id("research-alert")
                        .px(chrome.geo(pero_theme::SPACE_12))
                        .role(Role::Alert)
                        .text_color(p.warning)
                        .child(self.t("research.missing")),
                )
            })
            .when(changed, |el| {
                let updated = current.unwrap().reference.clone();
                el.child(
                    div()
                        .px(chrome.geo(pero_theme::SPACE_12))
                        .text_color(p.warning)
                        .whitespace_normal()
                        .child(self.t(
                            if reference.is_notebook_entry() || reference.is_data_dataset() {
                                "research.pinned_changed"
                            } else {
                                "research.changed"
                            },
                        )),
                )
                .child(
                    Button::new(("resource-update", index))
                        .ghost()
                        .label(self.t("research.update_reference"))
                        .relative()
                        .child(self.view_bounds.projects.probe(format!("update:{index}")))
                        .disabled(saving)
                        .on_click(cx.listener(move |this, _, _, cx| {
                            this.link_research_resource(updated.clone(), false, cx)
                        })),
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
