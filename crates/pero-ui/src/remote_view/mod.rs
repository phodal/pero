//! Cloud task screens: the grouped task list, a Task's delegation detail and
//! the Worker list. State and commands stay in `remote.rs`.
mod detail;
mod form;
mod list;
mod targets;
mod workers;
use crate::{
    app::Workbench,
    cloud::{Phase, Tone},
    remote::{
        dispatchable, observed_source, remote_event_summary, source_changed, source_closed,
        source_context, source_label, string, task_tags,
    },
    theme::Palette,
    workspace::{WorkbenchPage, WorkspaceItem},
};
use gpui_kit::{
    component::{
        button::*,
        input::{Editor, Input},
        *,
    },
    prelude::*,
    *,
};
use serde_json::{Value, json};
use targets::worker_status;

pub(crate) fn phase(task: &Value) -> Phase {
    Phase::of(string(task, "state"), source_closed(task))
}

pub(crate) fn tone_colors(tone: Tone) -> (&'static str, &'static str) {
    match tone {
        Tone::Muted => ("surface-muted", "text-muted"),
        Tone::Info => ("info-bg", "info"),
        Tone::Warning => ("warning-bg", "warning"),
        Tone::Success => ("success-bg", "success"),
        Tone::Danger => ("error-bg", "error"),
    }
}

pub(crate) fn phase_tag(p: &Palette, label: &str, tone: Tone) -> Div {
    let (bg, fg) = tone_colors(tone);
    div()
        .flex()
        .flex_shrink_0()
        .items_center()
        .h(px(18.))
        .px(px(6.))
        .rounded(px(pero_theme::RADIUS_KBD))
        .text_size(px(pero_theme::TYPE_CAPTION))
        .font_weight(FontWeight::MEDIUM)
        .line_height(px(18.))
        .bg(p.color(bg))
        .text_color(p.color(fg))
        .child(label.to_string())
}

/// Local wall-clock time of an RFC 3339 timestamp, or nothing when absent.
pub(crate) fn local_time(iso: &str) -> String {
    #[cfg(not(target_family = "wasm"))]
    {
        return chrono::DateTime::parse_from_rfc3339(iso)
            .map(|date| {
                date.with_timezone(&chrono::Local)
                    .format("%H:%M")
                    .to_string()
            })
            .unwrap_or_default();
    }
    #[cfg(target_family = "wasm")]
    {
        if iso.is_empty() {
            return String::new();
        }
        let date = js_sys::Date::new(&wasm_bindgen::JsValue::from_str(iso));
        if date.get_time().is_nan() {
            return String::new();
        }
        format!("{:02}:{:02}", date.get_hours(), date.get_minutes())
    }
}

pub(crate) fn section_title(p: &Palette, text: &str, font_size: Pixels) -> Div {
    div()
        .text_size(font_size)
        .font_weight(FontWeight::SEMIBOLD)
        .text_color(p.text_muted)
        .child(text.to_string())
}

impl Workbench {
    pub(crate) fn worker_count(&self) -> usize {
        self.remote.workers().len()
    }
    pub(crate) fn worker_name(&self, id: &str) -> String {
        self.remote
            .workers()
            .iter()
            .find(|w| string(w, "id") == id)
            .map(|w| string(w, "name").to_string())
            .filter(|name| !name.is_empty())
            .unwrap_or_else(|| id.to_string())
    }

    /// The task open beside the list. Host selection wins; a restored task tab
    /// still names its task until that tab is folded back into the list.
    pub(crate) fn viewed_task_id(&self) -> Option<&str> {
        self.remote.data["selected_task_id"]
            .as_str()
            .filter(|id| !id.is_empty())
            .or_else(|| match self.navigation.current() {
                Some(WorkspaceItem::Task(id)) if !id.is_empty() => Some(id.as_str()),
                _ => None,
            })
    }

    pub(crate) fn viewing_task(&self, id: &str) -> bool {
        self.viewed_task_id() == Some(id)
            && self.navigation.page() == WorkbenchPage::Tasks
            && self.project_tab == crate::projects::ProjectTab::Tasks
    }

    pub fn remote_view(&self, narrow: bool, cx: &mut Context<Self>) -> impl IntoElement {
        let p = &pero_theme::UiAppearance::global(cx).palette.clone();
        let configured = self.remote.configured();
        let editing = self.remote.connection.editing;
        div()
            .flex_1()
            .min_w_0()
            .h_full()
            .flex()
            .flex_col()
            .when(self.remote.data["error"].is_string(), |el| {
                el.child(
                    div()
                        .id("remote-error")
                        .role(Role::Alert)
                        .aria_label(string(&self.remote.data, "error").to_string())
                        .flex()
                        .items_center()
                        .gap(px(8.))
                        .px(px(20.))
                        .py(px(10.))
                        .bg(p.error_bg)
                        .text_color(p.error)
                        .whitespace_normal()
                        .child(string(&self.remote.data, "error").to_string()),
                )
            })
            .when(
                self.remote.operator()
                    && !self.remote.data["error"].is_string()
                    && (self.remote.data["github"]["errors"]
                        .as_array()
                        .is_some_and(|e| !e.is_empty())
                        || self.remote.repositories().iter().any(|r| {
                            r["partial"].as_bool().unwrap_or(false)
                                || !string(r, "error").is_empty()
                        })),
                |el| {
                    el.child(
                        div()
                            .id("remote-source-error")
                            .role(Role::Alert)
                            .aria_label(self.t("remote.sync_incomplete"))
                            .px(px(20.))
                            .py(px(10.))
                            .bg(p.warning_bg)
                            .text_color(p.warning)
                            .whitespace_normal()
                            .child(self.t("remote.sync_incomplete")),
                    )
                },
            )
            .when(editing, |el| el.child(self.remote_connection_view(cx)))
            .when(!configured && !editing,|el|el.child(div().p(px(pero_theme::WorkbenchStyle::PAGE)).flex().flex_col().items_start().gap(px(12.))
                .child(div().text_color(p.text_muted).child(self.t("project.connect_tasks")))
                .child(Button::new("project-connect").outline().label(self.t("settings.connections"))
                    .on_click(cx.listener(|this,_,window,cx|{this.show_settings_page(WorkbenchPage::Connections,window,cx);} )))))
            .when(
                configured && !editing && self.remote.public_contributions && self.remote.client(),
                |el| el.child(self.contribution_view(narrow, cx)),
            )
            .when(
                configured
                    && !editing
                    && (!self.remote.public_contributions || !self.remote.client()),
                |el| {
                    // The list stays mounted. Selecting a task opens its detail
                    // beside or under the list instead of replacing the page.
                    let detail_open = self.remote.creating || self.viewed_task_id().is_some();
                    let list_narrow = narrow || detail_open;
                    el.child(
                        div()
                            .flex_1()
                            .min_h_0()
                            .overflow_hidden()
                            .flex()
                            .when(detail_open && !narrow, |el| el.flex_row())
                            .when(!detail_open || narrow, |el| el.flex_col())
                            .child(
                                div()
                                    .min_w_0()
                                    .min_h_0()
                                    .overflow_hidden()
                                    .flex()
                                    .flex_col()
                                    .when(!detail_open, |el| el.flex_1())
                                    .when(detail_open && narrow, |el| {
                                        el.flex_grow(1.)
                                            .flex_shrink(1.)
                                            .flex_basis(px(0.))
                                            .min_h(px(168.))
                                    })
                                    .when(detail_open && !narrow, |el| {
                                        el.w(px(360.))
                                            .h_full()
                                            .flex_shrink_0()
                                            .border_r_1()
                                            .border_color(p.border)
                                    })
                                    .child(self.remote_list(list_narrow, cx)),
                            )
                            .when(detail_open, |el| {
                                el.child(
                                    div()
                                        .flex_1()
                                        .min_w_0()
                                        .min_h_0()
                                        .flex()
                                        .flex_col()
                                        .overflow_hidden()
                                        .when(narrow, |el| {
                                            el.border_t_1().border_color(p.border).flex_grow(2.)
                                        })
                                        .when(self.remote.creating, |el| {
                                            el.child(self.remote_form(narrow, cx))
                                        })
                                        .when(!self.remote.creating, |el| {
                                            el.child(self.remote_detail(narrow, cx))
                                        }),
                                )
                            }),
                    )
                },
            )
    }
}
