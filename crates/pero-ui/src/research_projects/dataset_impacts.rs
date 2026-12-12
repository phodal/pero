//! Read-only impact from the shared control plane. The project never marks
//! an old result as failed or starts a new attempt simply by opening this view.
mod notebook;

use crate::{app::Workbench, projects::ProjectTab, workspace::WorkbenchPage};
use gpui_kit::{component::Disableable, prelude::*, *};
use pero_contracts::{HostEvent, project_source::SharedWebSourceTarget};
use pero_theme::{ActionKind, Chrome, action_button, section_header};
use serde::{Deserialize, Serialize};
use serde_json::json;
use std::time::Duration;

#[derive(Default)]
pub(super) struct DatasetImpactView {
    target: Option<SharedWebSourceTarget>,
    pending: Option<String>,
    poll: Option<Task<()>>,
    page: Option<ImpactPage>,
    selected: Option<ImpactKey>,
    unavailable: bool,
    stale: bool,
    run_request: Option<(String, DatasetRunRef)>,
    run: Option<HistoricalRun>,
    notebook: Option<notebook::NotebookImpact>,
    notebook_visible: bool,
    parked_notebooks: Vec<notebook::NotebookImpact>,
}

impl DatasetImpactView {
    fn clear_evidence(&mut self) {
        self.page = None;
        self.unavailable = true;
        self.stale = false;
        self.clear_selection();
        self.notebook = None;
        self.notebook_visible = false;
        self.parked_notebooks.clear();
    }

    fn clear_selection(&mut self) {
        self.selected = None;
        self.run = None;
        self.run_request = None;
    }
}

#[derive(Deserialize, Serialize)]
struct ImpactPage {
    project_id: String,
    notices: Vec<Impact>,
    truncated: bool,
}

#[derive(Deserialize, Serialize)]
struct Impact {
    dataset: String,
    from: Version,
    to: Version,
    affected_run: DatasetRunRef,
    run_status: String,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    lineage: Vec<String>,
    #[serde(default)]
    lineage_limited: bool,
}

#[derive(Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
struct ImpactKey {
    dataset: String,
    version: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    source_version: Option<String>,
}

impl Impact {
    fn key(&self) -> ImpactKey {
        ImpactKey {
            dataset: self.dataset.clone(),
            version: self.to.version.clone(),
            source_version: (!self.lineage.is_empty()).then(|| self.from.version.clone()),
        }
    }
}

#[derive(Deserialize, Serialize)]
struct Version {
    version: String,
    sha256: String,
}

#[derive(Clone, Deserialize, Serialize, PartialEq, Eq)]
pub(crate) struct DatasetRunRef {
    task_id: String,
    run_id: String,
    generation: u64,
}

impl DatasetRunRef {
    #[cfg(feature = "native")]
    pub(crate) fn path(&self) -> Option<String> {
        let valid = |id: &str| {
            !id.is_empty()
                && id.len() <= 128
                && id
                    .bytes()
                    .all(|b| b.is_ascii_alphanumeric() || b"_-".contains(&b))
        };
        (valid(&self.task_id)
            && valid(&self.run_id)
            && (1..=i64::MAX as u64).contains(&self.generation))
        .then(|| {
            format!(
                "/api/client/v1/tasks/{}/runs/{}?generation={}",
                self.task_id, self.run_id, self.generation
            )
        })
    }
}

#[derive(Deserialize, Serialize)]
struct HistoricalRun {
    id: String,
    task_id: String,
    generation: u64,
    status: String,
    summary: String,
    spec: HistoricalRunSpec,
}

#[derive(Deserialize, Serialize)]
struct HistoricalRunSpec {
    project_id: String,
    title: String,
}

impl Workbench {
    fn toggle_dataset_run(&mut self, key: &ImpactKey, pin: &DatasetRunRef, cx: &mut Context<Self>) {
        let Some(target) = self.shared_web_source_target(cx) else {
            return;
        };
        let view = &mut self.research.dataset_impacts;
        if view.target.as_ref() != Some(&target) {
            return;
        }
        view.notebook_visible = false;
        view.run = None;
        view.run_request = None;
        if view.selected.as_ref() == Some(key) {
            view.selected = None;
        } else {
            view.selected = Some(key.clone());
            let id = uuid::Uuid::new_v4().to_string();
            view.run_request = Some((id.clone(), pin.clone()));
            self.command(
                json!({"method":"shared_project_dataset_impacts","request_id":id,"request":target,"run":pin}),
                cx,
            );
        }
        cx.notify();
    }

    // The same Workbench powers Electron and Native. Keep one outstanding read
    // and only arm a new one while the scoped Overview can actually be shown.
    pub(crate) fn sync_dataset_impact_poll(&mut self, cx: &mut Context<Self>) {
        let current = self.shared_web_source_target(cx);
        let visible = self.project_tab == ProjectTab::Overview
            && self.active_research_editor().is_none()
            && self.layout.content_visible
            && if self.project_agent_active() {
                self.project_inspector_visible(cx)
            } else {
                self.navigation.page() == WorkbenchPage::Tasks
            };
        let view = &mut self.research.dataset_impacts;
        if view.target != current {
            *view = DatasetImpactView {
                target: current.clone(),
                ..Default::default()
            };
        }
        if !visible || current.is_none() {
            view.poll = None;
            return;
        }
        if view.poll.is_some() || view.pending.is_some() {
            return;
        }
        let interval = if view.page.is_none() && !view.unavailable {
            Duration::ZERO
        } else {
            Duration::from_secs(5)
        };
        let timer = cx.background_executor().timer(interval);
        view.poll = Some(cx.spawn(async move |this, cx| {
            timer.await;
            let _ = this.update(cx, |this, cx| {
                this.research.dataset_impacts.poll = None;
                if this.shared_web_source_target(cx) == current {
                    this.refresh_dataset_impacts(cx);
                }
            });
        }));
    }

    pub(crate) fn refresh_dataset_impacts(&mut self, cx: &mut Context<Self>) {
        let Some(target) = self.shared_web_source_target(cx) else {
            self.research.dataset_impacts = Default::default();
            return;
        };
        let view = &mut self.research.dataset_impacts;
        if view.target.as_ref() != Some(&target) {
            *view = DatasetImpactView {
                target: Some(target.clone()),
                ..Default::default()
            };
        }
        if view.pending.is_some() {
            return;
        }
        view.poll = None;
        let id = uuid::Uuid::new_v4().to_string();
        view.pending = Some(id.clone());
        self.command(
            json!({"method":"shared_project_dataset_impacts","request_id":id,"request":target}),
            cx,
        );
        cx.notify();
    }

    pub(crate) fn receive_dataset_impacts(
        &mut self,
        event: &HostEvent,
        cx: &mut Context<Self>,
    ) -> bool {
        if event.kind != "project_dataset_impacts_result" {
            return false;
        }
        if self.receive_impact_notebook(event, cx) {
            return true;
        }
        let current = self.shared_web_source_target(cx);
        let view = &mut self.research.dataset_impacts;
        if view
            .run_request
            .as_ref()
            .is_some_and(|(id, _)| event.request_id.as_ref() == Some(id))
        {
            if event.data["failure"] == "denied" {
                view.pending = None; // Ignore an earlier refresh reply after losing access.
                view.clear_evidence();
                cx.notify();
                return true;
            }
            let (_, pin) = view.run_request.take().expect("matching request");
            view.run = (event.data["ok"] == true && view.target == current && view.page.is_some())
                .then(|| serde_json::from_value::<HistoricalRun>(event.data["value"].clone()).ok())
                .flatten()
                .filter(|run| {
                    run.id == pin.run_id
                        && run.task_id == pin.task_id
                        && run.generation == pin.generation
                        && current
                            .as_ref()
                            .is_some_and(|target| target.project_id == run.spec.project_id)
                });
            cx.notify();
            return true;
        }
        if view.pending.is_none() || view.pending != event.request_id {
            return true;
        }
        view.pending = None;
        if current.is_none() || view.target != current {
            *view = Default::default();
            return true;
        }
        if event.data["failure"] == "retryable" && view.page.is_some() {
            view.stale = true;
            cx.notify();
            return true;
        }
        let page = (event.data["ok"] == true)
            .then(|| serde_json::from_value::<ImpactPage>(event.data["value"].clone()).ok())
            .flatten()
            .filter(|page| {
                current
                    .as_ref()
                    .is_some_and(|target| target.project_id == page.project_id)
            });
        if let Some(page) = page {
            if let Some(key) = &view.selected {
                if !page.notices.iter().any(|item| &item.key() == key) {
                    view.clear_selection();
                }
            }
            view.page = Some(page);
            view.stale = false;
            view.unavailable = false;
            self.refresh_open_impact_findings(cx);
        } else {
            view.clear_evidence();
        }
        cx.notify();
        true
    }

    #[cfg(target_family = "wasm")]
    pub(crate) fn dataset_impact_snapshot(&self, cx: &App) -> serde_json::Value {
        let view = &self.research.dataset_impacts;
        let target = self.shared_web_source_target(cx);
        if target.is_none() || view.target != target {
            return serde_json::Value::Null;
        }
        json!({"page":view.page,"selected":view.selected,"unavailable":view.unavailable,"stale":view.stale,"pending":view.pending.is_some(),"run":view.run,"runPending":view.run_request.is_some(),"notebook":self.impact_notebook_snapshot()})
    }

    pub(super) fn project_dataset_impacts(&self, cx: &mut Context<Self>) -> AnyElement {
        let Some(target) = self.shared_web_source_target(cx) else {
            return div().into_any_element();
        };
        let view = &self.research.dataset_impacts;
        let loaded = view.target.as_ref() == Some(&target);
        let chrome = Chrome::from_app(cx);
        let refresh = action_button(
            "dataset-impact-refresh",
            self.t(if loaded && view.stale {
                "research.retry"
            } else {
                "apps.refresh"
            }),
            ActionKind::Ghost,
            chrome,
            cx,
        )
        .disabled(loaded && view.pending.is_some())
        .relative()
        .child(
            self.view_bounds
                .projects
                .probe("dataset-impact:refresh".into()),
        )
        .on_click(cx.listener(|this, _, _, cx| this.refresh_dataset_impacts(cx)));
        let section = div()
            .id("dataset-impacts")
            .flex()
            .flex_col()
            .gap(px(8.))
            .child(section_header(
                "dataset-impact-heading",
                self.t("research.impact.title"),
                [
                    pero_theme::badge(
                        self.t(if loaded && view.stale {
                            "research.impact.stale"
                        } else {
                            "research.impact.explicit_links"
                        }),
                        chrome,
                    )
                    .into_any_element(),
                    refresh.into_any_element(),
                ],
                chrome,
            ));
        let Some(page) = view.page.as_ref().filter(|_| loaded) else {
            let label = if loaded && view.unavailable {
                "research.impact.unavailable"
            } else {
                "research.impact.loading"
            };
            return section
                .child(div().p(px(8.)).child(self.t(label)))
                .into_any_element();
        };
        let muted = pero_theme::UiAppearance::global(cx).palette.text_muted;
        section
            .when(page.notices.is_empty(), |el| {
                el.child(
                    div()
                        .p(px(8.))
                        .text_sm()
                        .text_color(muted)
                        .child(self.t("research.impact.empty")),
                )
            })
            .when(page.truncated, |el| {
                el.child(self.t("research.impact.truncated"))
            })
            .when(page.notices.iter().any(|item| item.lineage_limited), |el| {
                el.child(self.t("research.impact.lineage_limited"))
            })
            .children(page.notices.iter().enumerate().map(|(index, item)| {
                let key = item.key();
                let expanded = view.selected.as_ref() == Some(&key);
                let pin = item.affected_run.clone();
                let notebook_key = key.clone();
                let switching_blocked = view
                    .notebook
                    .as_ref()
                    .is_some_and(|draft| !draft.matches(item) && draft.write_unresolved());
                let notebook_open = view.notebook_visible
                    && view
                        .notebook
                        .as_ref()
                        .is_some_and(|draft| draft.matches(item));
                let inspect = action_button(
                    ("dataset-original-run", index),
                    self.t("research.impact.original"),
                    ActionKind::Ghost,
                    chrome,
                    cx,
                )
                .relative()
                .child(
                    self.view_bounds
                        .projects
                        .probe(format!("dataset-impact:original:{index}")),
                )
                .on_click(cx.listener(move |this, _, _, cx| {
                    this.toggle_dataset_run(&key, &pin, cx);
                }));
                let findings = action_button(
                    ("dataset-impact-notebook", index),
                    self.t(if notebook_open {
                        "research.impact.hide_findings"
                    } else {
                        "research.impact.notebook"
                    }),
                    if notebook_open {
                        ActionKind::Ghost
                    } else {
                        ActionKind::Primary
                    },
                    chrome,
                    cx,
                )
                .disabled(switching_blocked)
                .relative()
                .child(
                    self.view_bounds
                        .projects
                        .probe(format!("dataset-impact:notebook:{index}")),
                )
                .on_click(cx.listener(move |this, _, window, cx| {
                    this.toggle_impact_notebook(notebook_key.clone(), window, cx);
                }));
                div()
                    .min_w_0()
                    .flex()
                    .flex_col()
                    .gap(px(8.))
                    .p(px(10.))
                    .border_1()
                    .border_color(chrome.palette.border)
                    .rounded_md()
                    .bg(chrome.palette.surface)
                    .child(
                        div()
                            .flex()
                            .items_center()
                            .flex_wrap()
                            .gap(px(6.))
                            .justify_between()
                            .child(
                                div()
                                    .font_weight(FontWeight::MEDIUM)
                                    .child(item.dataset.clone()),
                            )
                            .child(pero_theme::badge(self.t("research.impact.review"), chrome)),
                    )
                    .child(
                        div()
                            .flex()
                            .items_center()
                            .flex_wrap()
                            .gap(px(6.))
                            .children(
                                std::iter::once(&item.from.version)
                                    .chain(item.lineage.iter())
                                    .flat_map(|v| {
                                        [
                                            pero_theme::badge(v.clone(), chrome).into_any_element(),
                                            div().text_color(muted).child("→").into_any_element(),
                                        ]
                                    }),
                            )
                            .child(
                                div()
                                    .rounded_md()
                                    .px(px(6.))
                                    .text_sm()
                                    .bg(chrome.palette.accent_soft)
                                    .text_color(chrome.palette.accent_text)
                                    .child(item.to.version.clone()),
                            ),
                    )
                    .child(
                        div()
                            .flex()
                            .items_center()
                            .flex_wrap()
                            .gap(px(4.))
                            .child(findings)
                            .child(inspect),
                    )
                    .when(notebook_open, |el| {
                        el.child(
                            div()
                                .border_t_1()
                                .border_color(chrome.palette.border)
                                .pt(px(8.))
                                .child(self.impact_notebook_panel(item, cx)),
                        )
                    })
                    .when(expanded, |el| {
                        let receipt =
                            serde_json::to_string_pretty(item).expect("serializable impact");
                        let reason = self
                            .t("research.impact.reason")
                            .replace("{version}", &item.from.version);
                        let id = item
                            .affected_run
                            .run_id
                            .strip_prefix("run_")
                            .unwrap_or(&item.affected_run.run_id);
                        let brief: String = id.chars().take(12).collect();
                        let detail = if let Some(run) = &view.run {
                            div()
                                .flex()
                                .flex_col()
                                .gap(px(4.))
                                .child(div().text_sm().child(run.spec.title.clone()))
                                .child(div().text_sm().child(format!(
                                    "{} · #{} · {}",
                                    brief, run.generation, run.status
                                )))
                                .when(!run.summary.is_empty(), |el| {
                                    let summary: String = run.summary.chars().take(500).collect();
                                    el.child(div().text_sm().child(summary))
                                })
                        } else {
                            div().text_sm().text_color(muted).child(self.t(
                                if view.run_request.is_some() {
                                    "research.impact.run_loading"
                                } else {
                                    "research.impact.run_unavailable"
                                },
                            ))
                        };
                        el.child(
                            div()
                                .border_t_1()
                                .border_color(chrome.palette.border)
                                .pt(px(8.))
                                .flex()
                                .flex_col()
                                .gap(px(4.))
                                .child(div().text_sm().text_color(muted).child(reason))
                                .child(detail)
                                .child(
                                    action_button(
                                        ("dataset-impact-copy", index),
                                        self.t("research.impact.copy"),
                                        ActionKind::Ghost,
                                        chrome,
                                        cx,
                                    )
                                    .on_click(
                                        move |_, _, cx| {
                                            cx.write_to_clipboard(ClipboardItem::new_string(
                                                receipt.clone(),
                                            ))
                                        },
                                    ),
                                ),
                        )
                    })
            }))
            .into_any_element()
    }
}
