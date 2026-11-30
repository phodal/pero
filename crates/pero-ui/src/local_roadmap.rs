use crate::app::Workbench;
use crate::cloud::Tone;
use crate::remote_view::phase_tag;
use crate::workspace::{ConversationTab, WorkbenchPage};
use gpui_kit::{
    component::{
        button::*,
        input::Input,
        menu::{DropdownMenu, PopupMenuItem},
        *,
    },
    prelude::*,
    *,
};
use pero_contracts::{
    HostEvent,
    roadmap::{LocalRoadmap, RoadmapError, RoadmapItem},
};
use pero_theme::{
    ActionKind, Chrome, SettingMessage, action_button, inspector_page, section_header, section_message,
    settings_actions, settings_message, settings_panel,
};
use serde::Serialize;
use serde_json::json;

#[derive(Default, Serialize)]
pub(crate) struct RoadmapState {
    pub data: Option<LocalRoadmap>,
    pub selected_line: Option<usize>,
    pub show_cloud: bool,
    pub show_completed: bool,
    pub loading: bool,
    #[serde(skip)]
    sessions: Vec<RoadmapSession>,
    #[serde(skip)]
    expanded_sections: std::collections::BTreeMap<(String, Vec<String>), bool>,
}

struct RoadmapSession {
    workspace: String,
    path: String,
    goal: String,
    thread_id: String,
}

/// Local checklist state. A missing session is not a Cloud queue.
fn roadmap_item_status(session: Option<&str>, checked: bool) -> (Tone, &'static str) {
    match session {
        Some("running" | "connecting") => (Tone::Info, "cloud.phase.running"),
        Some("stopping") => (Tone::Warning, "cloud.phase.stopping"),
        Some("idle" | "closed") => (Tone::Success, "settings.dismiss"),
        Some("auth_required" | "awaiting_app") => (Tone::Warning, "insights.attention"),
        Some(_) => (Tone::Warning, "insights.attention"),
        None if checked => (Tone::Success, "settings.dismiss"),
        None => (Tone::Muted, "project.ready"),
    }
}

impl Workbench {
    pub(crate) fn receive_roadmap(&mut self, event: &HostEvent, cx: &mut Context<Self>) -> bool {
        if event.kind != "local_roadmap" {
            return false;
        }
        if let Ok(data) = serde_json::from_value::<LocalRoadmap>(event.data.clone()) {
            self.local_roadmap.data = Some(data);
            self.local_roadmap.loading = false;
            self.local_roadmap.selected_line = None;
        }
        cx.notify();
        true
    }

    pub(crate) fn project_tasks(&self, narrow: bool, cx: &mut Context<Self>) -> impl IntoElement {
        if self.current_project(cx).is_some_and(|project| {
            project.research_id().is_some()
                && project.workspace.is_none()
                && project.shared_id.is_none()
        }) {
            let chrome = Chrome::from_app(cx);
            let edit = action_button("research-add-directory", self.t("project.open_folder"),
                ActionKind::Primary, chrome, cx)
                .on_click(cx.listener(|this, _, window, cx| {
                    this.select_project_view(crate::projects::ProjectTab::Overview, cx);
                    this.edit_research_project(crate::research_projects::ProjectEdit::Details, window, cx);
                }));
            return inspector_page("project-tasks", chrome)
                .child(section_header("project-tasks-heading", self.t("nav.tasks"), [], chrome))
                .child(settings_panel(div()
                    .child(pero_theme::empty_state_icon(
                        "icons/folder.svg",
                        self.t("research.directory_needed"),
                        None,
                        chrome,
                    ))
                    .child(settings_actions([edit.into_any_element()], chrome))
                    .into_any_element(), chrome));
        }
        let local = self
            .current_project(cx)
            .is_some_and(|project| project.workspace.is_some());
        let chrome = Chrome::from_app(cx);
        div().id("project-tasks")
            .flex_1()
            .min_h_0()
            .flex()
            .flex_col()
            .when(local, |el| {
                let sources = [self.t("roadmap.local"), self.t("roadmap.cloud")];
                let cloud = self.local_roadmap.show_cloud;
                let owner = cx.weak_entity();
                el.child(
                    div()
                        .px(chrome.geo(pero_theme::SPACE_16))
                        .pt(chrome.geo(pero_theme::SPACE_12))
                        .pb(chrome.geo(pero_theme::SPACE_8))
                        .flex()
                        .items_center()
                        .gap(chrome.geo(pero_theme::SPACE_4))
                        .when(!cloud && self.local_roadmap.selected_line.is_some(), |el| {
                            el.child(
                                pero_theme::ghost_icon_button(
                                    "local-roadmap-back",
                                    pero_theme::Chrome::from_app(cx),
                                    cx,
                                )
                                .icon(Icon::default().path("icons/arrow-left.svg"))
                                .accessibility_label(self.t("project.back_tasks"))
                                .tooltip(self.t("project.back_tasks"))
                                .on_click(cx.listener(
                                    |this, _, _, cx| {
                                        this.local_roadmap.selected_line = None;
                                        cx.notify();
                                    },
                                )),
                            )
                        })
                        .child(pero_theme::segmented_track(chrome).children(
                            sources.into_iter().enumerate().map(|(index, label)| {
                                let owner = owner.clone();
                                pero_theme::segmented_option(
                                    ("task-location", index),
                                    label,
                                    (index == 1) == cloud,
                                    chrome,
                                    cx,
                                )
                                .on_click(move |_, _, cx| {
                                    let _ = owner.update(cx, |this, cx| {
                                        this.local_roadmap.show_cloud = index == 1;
                                        cx.notify();
                                    });
                                })
                            }),
                        ))
                        .child(div().flex_1())
                        .when(!cloud, |el| {
                            el.child(
                                Button::new("local-roadmap-refresh")
                                    .ghost()
                                    .small()
                                    .icon(Icon::default().path("icons/refresh.svg"))
                                    .tooltip(self.t("remote.refresh"))
                                    .accessibility_label(self.t("remote.refresh"))
                                    .disabled(self.local_roadmap.loading || !self.connected)
                                    .on_click(cx.listener(|this, _, _, cx| {
                                        this.local_roadmap.loading = true;
                                        this.command(json!({"action":"load_roadmap"}), cx);
                                    })),
                            )
                        }),
                )
            })
            .when(local && !self.local_roadmap.show_cloud, |el| {
                el.child(self.local_roadmap_view(cx))
            })
            .when(!local || self.local_roadmap.show_cloud, |el| {
                el.child(self.remote_view(narrow, cx))
            })
    }

    fn start_roadmap_item(&mut self, cx: &mut Context<Self>) {
        let Some(data) = &self.local_roadmap.data else {
            return;
        };
        let Some(item) = data
            .items
            .iter()
            .find(|item| Some(item.line) == self.local_roadmap.selected_line)
        else {
            return;
        };
        if item.checked
            || self.workspace != data.workspace
            || !self.connected
            || self.local_roadmap.loading
        {
            return;
        }
        if let Some(index) = self
            .local_roadmap
            .sessions
            .iter()
            .find(|session| {
                session.workspace == data.workspace
                    && session.path == data.path
                    && session.goal == item.text
            })
            .and_then(|session| {
                self.chat
                    .read(cx)
                    .chats
                    .iter()
                    .position(|chat| chat.id == session.thread_id)
            })
        {
            self.navigate(WorkbenchPage::Conversation, cx);
            self.focus_chat(Some(index), ConversationTab::Chat, cx);
            return;
        }
        if !self
            .chat
            .read(cx)
            .agents
            .get(self.chat.read(cx).agent_index)
            .is_some_and(|agent| agent.available)
        {
            return;
        }
        let prompt = item.prompt(&data.path);
        let workspace = data.workspace.clone();
        let path = data.path.clone();
        let goal = item.text.clone();
        self.new_chat(cx);
        let thread_id = self.chat.update(cx, |panel, cx| {
            panel.submit_prompt(prompt, vec![], cx);
            panel.chats[panel.active_chat.expect("new roadmap chat")]
                .id
                .clone()
        });
        self.local_roadmap.sessions.push(RoadmapSession {
            workspace,
            path,
            goal,
            thread_id,
        });
    }

    fn local_roadmap_view(&self, cx: &mut Context<Self>) -> impl IntoElement {
        let chrome = Chrome::from_app(cx);
        let p = chrome.palette;
        let agents = self.chat.read(cx).agents.clone();
        let agent_index = self.chat.read(cx).agent_index;
        let workspace = self
            .current_project(cx)
            .and_then(|project| project.workspace)
            .unwrap_or_default();
        let data = self
            .local_roadmap
            .data
            .as_ref()
            .filter(|data| data.workspace == workspace);
        let loading = self.local_roadmap.loading || data.is_none();
        let selected = data.and_then(|data| {
            data.items
                .iter()
                .find(|item| Some(item.line) == self.local_roadmap.selected_line)
        });
        let query = self.remote.search.read(cx).value().to_lowercase();
        let items = data.map(|data| data.items.as_slice()).unwrap_or(&[]);
        let visible = items
            .iter()
            .filter(|item| {
                (self.local_roadmap.show_completed || !item.checked)
                    && (query.is_empty()
                        || format!("{} {}", item.text, item.headings.join(" "))
                            .to_lowercase()
                            .contains(&query))
            })
            .collect::<Vec<_>>();
        // Omit a shared document title, while retaining all section levels below it.
        let skip_title = items.first().is_some_and(|first| {
            first.headings.first().is_some_and(|title| title.eq_ignore_ascii_case("roadmap"))
                && items.iter().all(|item| item.headings.len() > 1
                && item.headings.first() == first.headings.first())
        });
        div()
            .flex_1()
            .min_h_0()
            .flex()
            .flex_col()
            .when(loading, |el| {
                el.child(
                    settings_message(self.t("roadmap.loading"), SettingMessage::Status, chrome)
                        .id("local-roadmap-loading").role(Role::Status),
                )
            })
            .when_some(data.and_then(|data| data.error.as_ref()), |el, error| {
                el.child(
                    div().px(chrome.geo(pero_theme::SPACE_16)).child(
                        section_message(self.t(match error {
                            RoadmapError::NotFound => "roadmap.not_found",
                            RoadmapError::Read => "roadmap.read_error",
                            RoadmapError::Invalid => "roadmap.invalid",
                        }), SettingMessage::Error, chrome).id("local-roadmap-error").role(Role::Alert),
                    ),
                )
            })
            .when(
                selected.is_none() && data.is_some_and(|data| data.error.is_none()),
                |el| {
                    el.child(
                        div()
                            .px(chrome.geo(pero_theme::SPACE_16))
                            .pb(chrome.geo(pero_theme::SPACE_12))
                            .flex()
                            .items_center()
                            .gap(px(8.))
                            .child(
                                div().flex_1().min_w_0().child(
                                    pero_theme::search_field(
                                        Input::new(&self.remote.search),
                                        pero_theme::Chrome::from_app(cx),
                                    )
                                    .prefix(self.icon("search"))
                                    .w_full(),
                                ),
                            )
                            .child(
                                Button::new("local-roadmap-completed")
                                    .ghost()
                                    .small()
                                    .label(self.t("roadmap.show_completed"))
                                    .selected(self.local_roadmap.show_completed)
                                    .toggled(self.local_roadmap.show_completed)
                                    .on_click(cx.listener(|this, _, _, cx| {
                                        this.local_roadmap.show_completed =
                                            !this.local_roadmap.show_completed;
                                        cx.notify();
                                    })),
                            ),
                    )
                    .child(
                        div()
                            .id("local-roadmap-list")
                            .flex_1()
                            .min_h_0()
                            .overflow_y_scroll()
                            .px(chrome.geo(pero_theme::SPACE_16))
                            .when(visible.is_empty(), |el| el.child(pero_theme::empty_state_icon(
                                "icons/search.svg", self.t("roadmap.empty"), None, chrome,
                            )))
                            .when(!visible.is_empty(), |el| el.child(
                                pero_theme::list_surface(chrome).children(
                                    self.roadmap_rows(&visible, &workspace, !query.is_empty(), usize::from(skip_title), 0, true, p, cx),
                                ),
                            )),
                    )
                },
            )
            .when_some(selected, |el, item| {
                let session = data
                    .and_then(|data| {
                        self.local_roadmap.sessions.iter().find(|session| {
                            session.workspace == data.workspace
                                && session.path == data.path
                                && session.goal == item.text
                        })
                    })
                    .and_then(|session| {
                        self.chat
                            .read(cx)
                            .chats
                            .iter()
                            .find(|chat| chat.id == session.thread_id)
                            .map(|chat| chat.state.as_str().to_owned())
                    });
                let chrome = pero_theme::Chrome::from_app(cx);
                let (description, acceptance) = item.detail_text();
                let agent_label = agents.get(agent_index).map(|agent| agent.name.clone())
                    .unwrap_or_else(|| self.t("field.agent").to_owned());
                el.child(
                    div().id("local-roadmap-detail").flex_1().min_h_0().overflow_y_scroll()
                        .p(chrome.geo(pero_theme::SPACE_16))
                        .child({
                            let (tone, status_key) = self.roadmap_status(item, &workspace, cx);
                            div()
                                .flex()
                                .items_center()
                                .gap(px(8.))
                                .min_w_0()
                                .child(
                                    div()
                                        .flex_1()
                                        .min_w_0()
                                        .text_ellipsis()
                                        .text_size(chrome.text(pero_theme::TYPE_BODY))
                                        .font_weight(FontWeight::MEDIUM)
                                        .child(item.title.clone()),
                                )
                                .child(
                                    div()
                                        .min_w_0()
                                        .max_w(relative(0.4))
                                        .text_ellipsis()
                                        .text_size(chrome.text(pero_theme::TYPE_CAPTION))
                                        .text_color(p.text_muted)
                                        .child(format!("{}:{}", data.unwrap().path, item.line)),
                                )
                                .child(phase_tag(p, &self.t(status_key), tone))
                        })
                        .when(!description.is_empty(), |el| el.child(div().mt(px(8.))
                            .whitespace_normal().child(description.to_owned())))
                        .when_some(acceptance, |el, criterion| el.child(div().mt(px(16.)).flex().flex_col().gap(px(4.))
                            .child(pero_theme::eyebrow(self.t("remote.acceptance"), chrome))
                            .child(div().whitespace_normal().child(criterion.to_owned()))))
                        .when(item.checked, |el| {
                            el.child(
                                div()
                                    .mt(px(16.))
                                    .text_color(p.text_muted)
                                    .child(self.t("roadmap.source_completed")),
                            )
                        })
                        .when(!item.checked, |el| {
                            el.child(
                                div()
                                    .mt(px(20.))
                                    .flex()
                                    .flex_wrap()
                                    .gap(px(8.))
                                    .items_center()
                                    .when(session.is_none(), |el| {
                                        let owner = cx.weak_entity();
                                        let options = agents.iter().map(|agent| (agent.name.clone(), agent.available)).collect::<Vec<_>>();
                                        el.child(div().text_size(chrome.text(pero_theme::TYPE_CAPTION)).text_color(p.text_muted)
                                            .child(self.t("field.agent")))
                                            .child(Button::new("roadmap-agent").ghost().small().label(agent_label)
                                                .dropdown_caret(true)
                                                .dropdown_menu_with_anchor(Anchor::BottomLeft, move |menu, _, _| {
                                                    options.iter().enumerate().fold(menu, |menu, (index, (name, available))| {
                                                        let owner = owner.clone();
                                                        menu.item(PopupMenuItem::new(name.clone()).checked(index == agent_index)
                                                            .disabled(!available).on_click(move |_, _, cx| {
                                                                let _ = owner.update(cx, |this, cx| {
                                                                    this.chat.update(cx, |chat, _| chat.agent_index = index);
                                                                    cx.notify();
                                                                });
                                                            }))
                                                    })
                                                }))
                                    })
                                    .child(div().flex_1())
                                    .child(
                                        Button::new("local-roadmap-start")
                                            .primary()
                                            .label(self.t(if session.is_some() {
                                                "roadmap.open_chat"
                                            } else {
                                                "roadmap.execute"
                                            }))
                                            .disabled(
                                                loading
                                                    || !self.connected
                                                    || self.workspace != workspace
                                                    || session.is_none()
                                                        && !agents
                                                            .get(agent_index)
                                                            .is_some_and(|agent| agent.available),
                                            )
                                            .on_click(cx.listener(|this, _, _, cx| {
                                                this.start_roadmap_item(cx)
                                            })),
                                    ),
                            )
                            .when(
                                session.is_none() && !agents.iter().any(|agent| agent.available),
                                |el| {
                                    el.child(
                                        div()
                                            .mt(px(12.))
                                            .whitespace_normal()
                                            .child(self.t("roadmap.no_agent")),
                                    )
                                },
                            )
                        }),
                )
            })
    }

    fn roadmap_status(&self, item: &RoadmapItem, workspace: &str, cx: &Context<Self>) -> (Tone, &'static str) {
        let session = self.local_roadmap.data.as_ref().filter(|data| data.workspace == workspace).and_then(|data| {
            self.local_roadmap.sessions.iter().find(|session| {
                session.workspace == data.workspace && session.path == data.path && session.goal == item.text
            })
        }).and_then(|session| {
            self.chat.read(cx).chats.iter().find(|chat| chat.id == session.thread_id).map(|chat| chat.state.as_str())
        });
        roadmap_item_status(session, item.checked)
    }

    fn roadmap_rows(
        &self,
        items: &[&RoadmapItem],
        workspace: &str,
        searching: bool,
        depth: usize,
        indent: usize,
        first_branch: bool,
        p: &pero_theme::Palette,
        cx: &Context<Self>,
    ) -> Vec<AnyElement> {
        let chrome = Chrome::from_app(cx);
        let mut rows = Vec::new();
        for (index, group) in items
            .chunk_by(|left, right| left.headings.get(depth) == right.headings.get(depth))
            .enumerate()
        {
            let first = group[0];
            if let Some(section) = first.headings.get(depth) {
                let key = (workspace.to_owned(), first.headings[..=depth].to_vec());
                let expanded = searching
                    || self
                        .local_roadmap
                        .expanded_sections
                        .get(&key)
                        .copied()
                        .unwrap_or(first_branch && index == 0);
                let header = div()
                    .w_full()
                    .flex()
                    .items_center()
                    .gap(px(4.))
                    .text_color(p.text_muted)
                    .child(
                        Icon::default().path(if expanded {
                            "icons/chevron-down.svg"
                        } else {
                            "icons/chevron-right.svg"
                        })
                        .size(px(12.)),
                    )
                    .child(
                        pero_theme::eyebrow(section.clone(), chrome)
                            .flex_1()
                            .min_w_0()
                            .truncate(),
                    )
                    .child(
                        div()
                            .flex_shrink_0()
                            .text_size(chrome.text(pero_theme::TYPE_EYEBROW))
                            .font_weight(FontWeight::MEDIUM)
                            .child(group.len().to_string()),
                    );
                rows.push(
                    div()
                        .id(SharedString::from(format!("roadmap-heading-{}-{depth}", first.line)))
                        .pl(px(indent as f32 * 12.))
                        .pt(chrome.geo(pero_theme::SPACE_8))
                        .role(Role::Heading)
                        .aria_level(2 + depth)
                        .child(if searching {
                            header.into_any_element()
                        } else {
                            Button::new(SharedString::from(format!("roadmap-section-{}-{depth}", first.line)))
                                .ghost()
                                .w_full()
                                .h(px(20.))
                                .px(px(0.))
                                .justify_start()
                                .accessibility_label(format!("{section} ({})", group.len()))
                                .tooltip(first.headings[..=depth].join(" / "))
                                .child(header)
                                .on_click(cx.listener(move |this, _, _, cx| {
                                    this.local_roadmap
                                        .expanded_sections
                                        .insert(key.clone(), !expanded);
                                    cx.notify();
                                }))
                                .into_any_element()
                        })
                        .into_any_element(),
                );
                if expanded {
                    rows.extend(self.roadmap_rows(group, workspace, searching, depth + 1, indent + 1,
                        first_branch && index == 0, p, cx));
                }
                continue;
            }
            for item in group {
                let line = item.line;
                let (tone, label) = self.roadmap_status(item, workspace, cx);
                rows.push(
                    div()
                        .child(
                            Button::new(("local-roadmap-item", line))
                                .ghost()
                                .w_full()
                                .h(px(pero_theme::ROW_NAV))
                                .justify_start()
                                .tooltip(format!("{} · L{line}", item.title))
                                .accessibility_label(format!("{} · {}", item.title, self.t(label)))
                                .child(
                                    div()
                                        .flex_1()
                                        .min_w_0()
                                        .flex()
                                        .items_center()
                                        .gap(px(8.))
                                        .pl(px(indent as f32 * 12. + if item.parent_line.is_some() { 12. } else { 0. }))
                                        .child(
                                            div()
                                                .flex_1()
                                                .min_w_0()
                                                .text_ellipsis()
                                                .when(item.checked, |el| {
                                                    el.text_color(p.text_muted)
                                                })
                                                .child(item.title.clone()),
                                        )
                                        .child(phase_tag(p, self.t(label), tone)),
                                )
                                .on_click(cx.listener(move |this, _, _, cx| {
                                    this.local_roadmap.selected_line = Some(line);
                                    cx.notify();
                                })),
                        )
                        .into_any_element(),
                );
            }
        }
        rows
    }
}

#[cfg(test)]
mod tests {
    use super::roadmap_item_status;
    use crate::cloud::Tone;

    #[test]
    fn local_items_stay_out_of_the_cloud_queue() {
        for (session, checked, tone, label) in [
            (None, false, Tone::Muted, "project.ready"),
            (None, true, Tone::Success, "settings.dismiss"),
            (Some("running"), false, Tone::Info, "cloud.phase.running"),
            (Some("connecting"), false, Tone::Info, "cloud.phase.running"),
            (Some("stopping"), false, Tone::Warning, "cloud.phase.stopping"),
            (Some("idle"), false, Tone::Success, "settings.dismiss"),
            (Some("closed"), true, Tone::Success, "settings.dismiss"),
            (Some("auth_required"), false, Tone::Warning, "insights.attention"),
            (Some("awaiting_app"), false, Tone::Warning, "insights.attention"),
            (Some("failed"), false, Tone::Warning, "insights.attention"),
        ] {
            assert_eq!(roadmap_item_status(session, checked), (tone, label));
        }
    }
}
