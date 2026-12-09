//! Read-only impact from the shared control plane. The project never marks
//! an old result as failed or starts a new attempt simply by opening this view.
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
    selected: Option<(String, String)>,
    unavailable: bool,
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
    affected_run: RunRef,
    run_status: String,
}

#[derive(Deserialize, Serialize)]
struct Version {
    version: String,
    sha256: String,
}

#[derive(Deserialize, Serialize)]
struct RunRef {
    task_id: String,
    run_id: String,
    generation: u64,
}

impl Workbench {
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
        let current = self.shared_web_source_target(cx);
        let view = &mut self.research.dataset_impacts;
        if view.pending.is_none() || view.pending != event.request_id {
            return true;
        }
        view.pending = None;
        if current.is_none() || view.target != current {
            *view = Default::default();
            return true;
        }
        view.page = (event.data["ok"] == true)
            .then(|| serde_json::from_value::<ImpactPage>(event.data["value"].clone()).ok())
            .flatten()
            .filter(|page| {
                current
                    .as_ref()
                    .is_some_and(|target| target.project_id == page.project_id)
            });
        // Drop the previous snapshot when access or verification is unavailable.
        view.unavailable = view.page.is_none();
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
        json!({"page":view.page,"selected":view.selected,"unavailable":view.unavailable,"pending":view.pending.is_some()})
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
            self.t("apps.refresh"),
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
                [refresh.into_any_element()],
                chrome,
            ));
        let Some(page) = view.page.as_ref().filter(|_| loaded) else {
            let label = if loaded && view.pending.is_some() {
                "research.impact.loading"
            } else if loaded && view.unavailable {
                "research.impact.unavailable"
            } else {
                "research.impact.scope"
            };
            return section.child(self.t(label)).into_any_element();
        };
        let muted = pero_theme::UiAppearance::global(cx).palette.text_muted;
        section
            .child(
                div()
                    .text_sm()
                    .text_color(muted)
                    .child(self.t(if page.notices.is_empty() {
                        "research.impact.empty"
                    } else {
                        "research.impact.scope"
                    })),
            )
            .when(page.truncated, |el| {
                el.child(self.t("research.impact.truncated"))
            })
            .children(page.notices.iter().enumerate().map(|(index, item)| {
                let key = (item.dataset.clone(), item.to.version.clone());
                let expanded = view.selected.as_ref() == Some(&key);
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
                    let selected = &mut this.research.dataset_impacts.selected;
                    *selected = (selected.as_ref() != Some(&key)).then(|| key.clone());
                    cx.notify();
                }));
                div()
                    .flex()
                    .flex_col()
                    .gap(px(4.))
                    .child(
                        div()
                            .flex()
                            .flex_wrap()
                            .items_center()
                            .gap(px(8.))
                            .child(format!(
                                "{} · {} → {}",
                                item.dataset, item.from.version, item.to.version
                            ))
                            .child(pero_theme::badge(self.t("research.impact.review"), chrome))
                            .child(inspect),
                    )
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
                        el.child(div().text_sm().text_color(muted).child(reason))
                            .child(div().text_sm().child(format!(
                                "{} · #{} · {}",
                                brief, item.affected_run.generation, item.run_status
                            )))
                            .child(
                                action_button(
                                    ("dataset-impact-copy", index),
                                    self.t("research.impact.copy"),
                                    ActionKind::Ghost,
                                    chrome,
                                    cx,
                                )
                                .on_click(move |_, _, cx| {
                                    cx.write_to_clipboard(ClipboardItem::new_string(
                                        receipt.clone(),
                                    ))
                                }),
                            )
                    })
            }))
            .into_any_element()
    }
}
