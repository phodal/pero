use super::*;
use pero_theme::{Chrome, TextRole, UiAppearance, list_row, list_surface};
use std::collections::BTreeSet;

fn servers_for<'a>(worker: &'a Value, binding: &Value) -> Option<&'a Vec<Value>> {
    worker["mcp_inventory"].as_array()?.iter().find(|entry| {
        ["project_id", "workspace_key", "agent_id"]
            .iter()
            .all(|key| entry[key] == binding[key])
    })?["mcp_servers"]
        .as_array()
}

impl Workbench {
    pub fn workers_view(&self, cx: &mut Context<Self>) -> impl IntoElement {
        if self.local_execution.editing && self.remote.configured() {
            return div()
                .id("worker-setup")
                .p(px(16.))
                .child(self.local_execution_setup_view(cx));
        }
        let workers = self.remote.workers();
        let page = div()
            .id("workers")
            .flex()
            .flex_col()
            .gap(px(12.))
            .p(px(16.));
        if let Some(worker) = self
            .remote
            .inspected_worker
            .as_deref()
            .and_then(|id| workers.iter().find(|worker| string(worker, "id") == id))
        {
            return page.child(self.worker_details(worker, cx));
        }
        let toolbar = div()
            .flex()
            .items_start()
            .gap(px(8.))
            .child(
                div()
                    .flex_1()
                    .min_w_0()
                    .child(self.local_execution_setup_view(cx)),
            )
            .when(self.remote.configured(), |el| {
                el.child(
                    Button::new("workers-refresh")
                        .ghost()
                        .small()
                        .label(self.t("remote.refresh"))
                        .disabled(self.remote.loading())
                        .on_click(cx.listener(|this, _, _, cx| {
                            this.command(json!({"action":"remote_refresh"}), cx)
                        })),
                )
            });
        let chrome = Chrome::from_app(cx);
        page.child(toolbar)
            .when(workers.is_empty() && self.remote.configured(), |el| {
                el.child(div().text_color(chrome.palette.text_muted).child(self.t(
                    if self.remote.loading() {
                        "composer.loading"
                    } else {
                        "cloud.no_workers"
                    },
                )))
            })
            .when(!workers.is_empty(), |el| {
                el.child(
                    list_surface(chrome).children(workers.iter().enumerate().map(
                        |(index, worker)| {
                            let id = string(worker, "id").to_owned();
                            let name = string(worker, "name");
                            let (agent_label, bindings) = self.worker_agents(worker);
                            let agents = bindings
                                .iter()
                                .map(|binding| string(binding, "agent_id"))
                                .collect::<BTreeSet<_>>();
                            let tools = bindings
                                .iter()
                                .filter_map(|binding| servers_for(worker, binding))
                                .flatten()
                                .flat_map(|server| {
                                    server["tools"]
                                        .as_array()
                                        .into_iter()
                                        .flatten()
                                        .filter_map(Value::as_str)
                                        .map(move |tool| (string(server, "name"), tool))
                                })
                                .collect::<BTreeSet<_>>();
                            let mut summary = if agents.is_empty() {
                                agent_label.to_owned()
                            } else {
                                format!(
                                    "{agent_label} · {}",
                                    agents.into_iter().collect::<Vec<_>>().join(", ")
                                )
                            };
                            if !tools.is_empty() {
                                summary.push_str(&format!(
                                    "  ·  {}",
                                    self.t("cloud.worker.tools_found")
                                        .replace("{count}", &tools.len().to_string())
                                ));
                            }
                            let description =
                                format!("{name}, {}, {summary}", self.t(worker_status(worker)));
                            div()
                                .when(index != 0, |el| {
                                    el.border_t(px(0.5)).border_color(pero_theme::directory_border(chrome))
                                })
                                .child(
                                    Button::new(("worker-open", index))
                                        .ghost()
                                        .w_full()
                                        .h(px(pero_theme::ROW_NAV))
                                        .p_0()
                                        .accessibility_label(description)
                                        .child(list_row(
                                            ("worker-row", index),
                                            name.to_owned(),
                                            Some(summary.into()),
                                            None,
                                            false,
                                            Some(
                                                div()
                                                    .flex()
                                                    .items_center()
                                                    .gap(px(6.))
                                                    .child(self.worker_badge(worker, chrome))
                                                    .child(
                                                        Icon::new(IconName::ChevronRight)
                                                            .text_color(chrome.palette.text_muted),
                                                    )
                                                    .into_any_element(),
                                            ),
                                            chrome,
                                        ))
                                        .on_click(cx.listener(move |this, _, _, cx| {
                                            this.remote.inspected_worker = Some(id.clone());
                                            this.remote.expanded_worker_server = None;
                                            cx.notify();
                                        })),
                                )
                        },
                    )),
                )
            })
    }

    fn worker_agents<'a>(&self, worker: &'a Value) -> (&str, &'a [Value]) {
        let (key, bindings) = if let Some(observed) = worker["available_capabilities"].as_array() {
            (
                if observed.is_empty() {
                    "cloud.worker.agents_empty"
                } else {
                    "cloud.worker.agents_available"
                },
                observed.as_slice(),
            )
        } else if let Some(registered) = worker["capabilities"]
            .as_array()
            .filter(|items| !items.is_empty())
        {
            ("cloud.worker.agents_registered", registered.as_slice())
        } else {
            ("cloud.worker.agents_unreported", &[][..])
        };
        (self.t(key), bindings)
    }

    fn worker_badge(&self, worker: &Value, chrome: Chrome) -> impl IntoElement {
        let key = worker_status(worker);
        let tone = match key {
            "cloud.worker.idle" => Tone::Success,
            "cloud.worker.busy" => Tone::Info,
            "cloud.worker.attention" => Tone::Warning,
            _ => Tone::Muted,
        };
        phase_tag(chrome.palette, self.t(key), tone)
    }

    fn worker_details(&self, worker: &Value, cx: &mut Context<Self>) -> Div {
        let chrome = Chrome::from_app(cx);
        let muted = chrome.palette.text_muted;
        let caption = UiAppearance::global(cx).text(TextRole::Caption);
        let (agent_label, bindings) = self.worker_agents(worker);
        let projects = worker["projects"]
            .as_array()
            .into_iter()
            .flatten()
            .filter_map(Value::as_str)
            .collect::<Vec<_>>()
            .join(", ");
        let last_seen = local_time(string(&worker["presence"], "last_seen_at"));
        let task = self
            .remote
            .tasks()
            .iter()
            .find(|task| string(task, "id") == string(worker, "current_task_id"));
        div()
            .flex()
            .flex_col()
            .gap(px(12.))
            .child(
                Button::new("workers-back")
                    .ghost()
                    .small()
                    .self_start()
                    .icon(IconName::ChevronLeft)
                    .label(self.t("nav.workers"))
                    .on_click(cx.listener(|this, _, _, cx| {
                        this.remote.inspected_worker = None;
                        this.remote.expanded_worker_server = None;
                        cx.notify();
                    })),
            )
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap(px(8.))
                    .child(
                        div()
                            .flex_1()
                            .min_w_0()
                            .font_weight(FontWeight::SEMIBOLD)
                            .text_size(UiAppearance::global(cx).text(TextRole::Heading))
                            .whitespace_normal()
                            .child(string(worker, "name").to_owned()),
                    )
                    .child(self.worker_badge(worker, chrome)),
            )
            .when(!projects.is_empty(), |el| {
                el.child(
                    div()
                        .text_size(caption)
                        .text_color(muted)
                        .whitespace_normal()
                        .child(format!("{} · {projects}", self.t("cloud.col.projects"))),
                )
            })
            .when(!last_seen.is_empty(), |el| {
                el.child(div().text_size(caption).text_color(muted).child(format!(
                    "{} · {last_seen}",
                    self.t("cloud.worker.last_contact")
                )))
            })
            .when_some(task, |el, task| {
                el.child(div().text_size(caption).whitespace_normal().child(format!(
                    "{} · {}",
                    self.t("cloud.col.current"),
                    string(task, "title")
                )))
            })
            .child(
                div()
                    .text_size(caption)
                    .text_color(muted)
                    .child(agent_label.to_owned()),
            )
            .children(bindings.iter().enumerate().map(|(index, binding)| {
                let scope = format!(
                    "{} / {}",
                    string(binding, "project_id"),
                    string(binding, "workspace_key")
                );
                let servers = servers_for(worker, binding);
                list_surface(chrome)
                    .id(("worker-binding", index))
                    .child(list_row(
                        ("worker-agent", index),
                        string(binding, "agent_id").to_owned(),
                        Some(scope.into()),
                        None,
                        false,
                        None,
                        chrome,
                    ))
                    .when(servers.is_none_or(|items| items.is_empty()), |el| {
                        el.child(
                            div()
                                .px(px(12.))
                                .pb(px(8.))
                                .text_size(caption)
                                .text_color(muted)
                                .child(self.t(if servers.is_some() {
                                    "cloud.worker.mcp_empty"
                                } else {
                                    "cloud.worker.mcp_unreported"
                                })),
                        )
                    })
                    .children(servers.into_iter().flatten().enumerate().map(
                        |(server_index, server)| {
                            let name = string(server, "name");
                            let key = ["project_id", "workspace_key", "agent_id"]
                                .map(|key| string(binding, key).to_owned());
                            let key = [
                                key[0].clone(),
                                key[1].clone(),
                                key[2].clone(),
                                name.to_owned(),
                            ];
                            let tools = server["tools"].as_array();
                            let expanded =
                                self.remote.expanded_worker_server.as_ref() == Some(&key);
                            let count = tools.map(Vec::len).unwrap_or_default();
                            let summary = if count > 0 {
                                self.t("cloud.worker.tools_found")
                                    .replace("{count}", &count.to_string())
                            } else {
                                self.t(if tools.is_some() {
                                    "cloud.worker.mcp_no_tools"
                                } else {
                                    "cloud.worker.mcp_unavailable"
                                })
                                .to_owned()
                            };
                            let row = list_row(
                                ("worker-server", server_index),
                                name.to_owned(),
                                Some(summary.clone().into()),
                                None,
                                expanded,
                                (count > 0).then(|| {
                                    Icon::new(if expanded {
                                        IconName::ChevronDown
                                    } else {
                                        IconName::ChevronRight
                                    })
                                    .text_color(muted)
                                    .into_any_element()
                                }),
                                chrome,
                            );
                            div()
                                .id(("worker-server-group", server_index))
                                .border_t(px(0.5))
                                .border_color(pero_theme::directory_border(chrome))
                                .child(if count == 0 {
                                    row.into_any_element()
                                } else {
                                    Button::new(("worker-server-toggle", server_index))
                                        .ghost()
                                        .w_full()
                                        .h(px(pero_theme::ROW_NAV))
                                        .p_0()
                                        .accessibility_label(format!(
                                            "{name}, {summary}, {}",
                                            self.t(if expanded {
                                                "cloud.worker.tools_expanded"
                                            } else {
                                                "cloud.worker.tools_collapsed"
                                            })
                                        ))
                                        .toggled(expanded)
                                        .child(row)
                                        .on_click(cx.listener(move |this, _, _, cx| {
                                            this.remote.expanded_worker_server =
                                                (!expanded).then(|| key.clone());
                                            cx.notify();
                                        }))
                                        .into_any_element()
                                })
                                .when(expanded, |el| {
                                    el.child(
                                        div()
                                            .px(px(16.))
                                            .pb(px(8.))
                                            .flex()
                                            .flex_col()
                                            .gap(px(4.))
                                            .text_size(caption)
                                            .text_color(muted)
                                            .children(
                                                tools
                                                    .into_iter()
                                                    .flatten()
                                                    .filter_map(Value::as_str)
                                                    .map(|tool| {
                                                        div()
                                                            .whitespace_normal()
                                                            .child(tool.to_owned())
                                                    }),
                                            ),
                                    )
                                })
                        },
                    ))
            }))
    }
}
