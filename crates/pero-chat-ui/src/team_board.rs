//! The panel borrows a specific selected Host conversation and incarnation.
#[cfg(any(target_family = "wasm", feature = "native"))]
use crate::{panel::ChatPanel, theme::WorkbenchStyle as W};
#[cfg(any(target_family = "wasm", feature = "native"))]
use gpui_kit::{
    component::{button::*, *},
    prelude::*,
    *,
};
#[cfg(any(target_family = "wasm", feature = "native"))]
use pero_agent_ui::{ActivityCount, ActivityMarker};
use pero_contracts::{HostEvent, team_board::{TeamBoard, TeamTaskDetail, TeamTaskRef, TeamTaskStatus, TeamTaskSummary}};
use serde_json::json;
use std::sync::atomic::{AtomicU64, Ordering};

#[derive(Clone)]
struct ExpandedTask {
    target: TeamTaskRef,
    pending: Option<String>,
    detail: Option<TeamTaskDetail>,
    failed: bool,
}

impl ExpandedTask {
    fn new(target: TeamTaskRef) -> Self {
        Self { target, pending: None, detail: None, failed: false }
    }
}

// Desktop presentation only: never reorder the Host snapshot or model pagination.
struct TeamBoardRows<'a> {
    items: Vec<&'a TeamTaskSummary>,
    completed: usize,
    running: usize,
    pending: usize,
    hidden: usize,
}

impl<'a> TeamBoardRows<'a> {
    fn new(tasks: &'a [TeamTaskSummary], show_all: bool) -> Self {
        let mut running = Vec::new();
        let mut pending = Vec::new();
        let mut completed = Vec::new();
        for task in tasks {
            match task.status {
                TeamTaskStatus::InProgress => running.push(task),
                TeamTaskStatus::Pending => pending.push(task),
                TeamTaskStatus::Completed => completed.push(task),
            }
        }
        let (running_count, pending_count, completed_count) =
            (running.len(), pending.len(), completed.len());
        // DSH keeps all six rows visible rather than folding a single row.
        let hidden = if tasks.len() >= 7 { tasks.len() - 5 } else { 0 };
        running.extend(pending);
        running.extend(completed.into_iter().rev());
        if hidden > 0 && !show_all {
            running.truncate(5);
        }
        Self { items: running, completed: completed_count, running: running_count, pending: pending_count, hidden }
    }
}

#[derive(Clone, Default)]
pub(crate) struct TeamPanel {
    pub incarnation: Option<u64>,
    pub open: bool,
    pub details_available: bool,
    show_all: bool,
    expanded: Option<ExpandedTask>,
    // The revision wanted when the request began, independently of later hints.
    pending: Option<(String, u64)>,
    announced: u64,
    snapshot: Option<TeamBoard>,
    failed: bool,
}

impl TeamPanel {
    pub fn connect(&mut self, incarnation: Option<u64>) {
        if self.incarnation != incarnation {
            *self = Self {
                incarnation,
                show_all: self.show_all,
                ..Self::default()
            };
        }
    }

    pub fn dismiss(&mut self) {
        self.open = false;
        self.pending = None;
        self.announced = 0;
        self.expanded = None;
        self.snapshot = None;
        self.failed = false;
    }

    fn rows(&self) -> Option<TeamBoardRows<'_>> {
        let board = self.snapshot.as_ref().filter(|board| self.open && board.enabled && !board.tasks.is_empty())?;
        Some(TeamBoardRows::new(&board.tasks, self.show_all))
    }

    fn begin(&mut self) -> Option<(u64, String)> {
        let incarnation = self.incarnation?;
        if !self.open || self.pending.is_some() {
            return None;
        }
        static NEXT: AtomicU64 = AtomicU64::new(1);
        let id = format!("team-{}", NEXT.fetch_add(1, Ordering::Relaxed));
        self.pending = Some((id.clone(), self.announced));
        self.failed = false;
        Some((incarnation, id))
    }

    fn toggle_task(&mut self, target: TeamTaskRef) {
        self.expanded = if self.expanded.as_ref().is_some_and(|row| row.target.id == target.id) {
            None
        } else {
            Some(ExpandedTask::new(target))
        };
    }

    fn begin_detail(&mut self) -> Option<(u64, String, TeamTaskRef)> {
        let incarnation = self.incarnation?;
        if !self.open || !self.details_available || self.pending.is_some()
            || self.snapshot.as_ref().is_none_or(|board| board.revision < self.announced)
        {
            return None;
        }
        let expanded = self.expanded.as_mut()?;
        if expanded.pending.is_some() || expanded.failed || expanded.detail.is_some() {
            return None;
        }
        static NEXT: AtomicU64 = AtomicU64::new(1);
        let id = format!("team-detail-{}", NEXT.fetch_add(1, Ordering::Relaxed));
        expanded.pending = Some(id.clone());
        Some((incarnation, id, expanded.target.clone()))
    }

    #[cfg(any(target_family = "wasm", feature = "native"))]
    pub(crate) fn diagnostics(&self) -> serde_json::Value {
        json!({
            "open": self.open,
            "pending": self.open && self.pending.is_some(),
            "failed": self.open && self.failed,
            "board": self.snapshot.as_ref().filter(|_| self.open),
            "rows": self.rows().map(|rows| json!({
                "ids": rows.items.iter().map(|task| &task.id).collect::<Vec<_>>(),
                "completed": rows.completed, "running": rows.running, "pending": rows.pending,
                "hiddenWhenFolded": rows.hidden, "showAll": self.show_all,
            })),
            "expanded": self.expanded.as_ref().map(|row| json!({
                "task": row.target, "pending": row.pending.is_some(), "failed": row.failed, "detail": row.detail,
            })),
        })
    }

    // True means the live panel needs another read, never that the hint itself
    // is a snapshot. A newer hint can overtake a pending snapshot response.
    pub fn receive(&mut self, event: &HostEvent) -> bool {
        if !self.open || self.incarnation.is_none()
            || event.data["incarnation"].as_u64() != self.incarnation
        {
            return false;
        }
        if event.kind == "team_board_changed" {
            let Some(revision) = event.data["revision"].as_u64() else { return false };
            if revision <= self.announced
                || self.snapshot.as_ref().is_some_and(|board| revision <= board.revision)
            {
                return false;
            }
            self.announced = revision;
            return self.pending.is_none();
        }
        if let Some(row) = self.expanded.as_mut()
            && row.pending.is_some()
            && row.pending == event.request_id
        {
            row.pending = None;
            if self.snapshot.as_ref().is_some_and(|board| board.revision >= self.announced) {
                if event.kind == "team_task_detail"
                    && let Ok(detail) = serde_json::from_value::<TeamTaskDetail>(event.data["task"].clone())
                    && detail.id == row.target.id && detail.revision == row.target.revision
                {
                    row.detail = Some(detail);
                } else {
                    row.failed = true;
                }
            }
            return false;
        }
        let Some((id, requested)) = self.pending.as_ref() else { return false };
        if event.request_id.as_ref() != Some(id) {
            return false;
        }
        let requested = *requested;
        self.pending = None;
        if event.kind == "team_board"
            && let Ok(next) = serde_json::from_value::<TeamBoard>(event.data["board"].clone())
            && next.revision >= requested
            && self.snapshot.as_ref().is_none_or(|board| next.revision >= board.revision)
        {
            let behind = next.revision < self.announced;
            if !behind {
                if let Some(row) = self.expanded.take()
                    && let Some(task) = next.tasks.iter().find(|task| next.enabled && task.id == row.target.id)
                {
                    self.expanded = Some(if task.revision == row.target.revision {
                        row
                    } else {
                        ExpandedTask::new(TeamTaskRef { id: task.id.clone(), revision: task.revision })
                    });
                }
                self.snapshot = Some(next);
            }
            return behind;
        }
        self.failed = true;
        self.announced > requested
    }
}

#[cfg(any(target_family = "wasm", feature = "native"))]
impl ChatPanel {
    pub(crate) fn refresh_team(&mut self, cx: &mut Context<Self>) {
        let Some(chat) = self.active_chat.and_then(|i| self.chats.get_mut(i)) else {
            return;
        };
        if let Some((incarnation, request_id)) = chat.team.begin() {
            let thread_id = chat.id.clone();
            self.command(json!({"action":"read_team_board","thread_id":thread_id,"incarnation":incarnation,"request_id":request_id}), cx);
        }
    }

    pub(crate) fn refresh_team_detail(&mut self, cx: &mut Context<Self>) {
        let Some(chat) = self.active_chat.and_then(|i| self.chats.get_mut(i)) else {
            return;
        };
        if let Some((incarnation, request_id, task)) = chat.team.begin_detail() {
            let thread_id = chat.id.clone();
            self.command(json!({"action":"read_team_board","thread_id":thread_id,"incarnation":incarnation,"request_id":request_id,"task":task}), cx);
        }
    }

    pub(crate) fn team_button(&self, cx: &mut Context<Self>) -> Option<AnyElement> {
        let chat = self.active_chat.and_then(|i| self.chats.get(i))?;
        if !self.connected || chat.team.incarnation.is_none() {
            return None;
        }
        Some(
            W::composer_control(Button::new("team-board-toggle").ghost(), cx)
                .relative()
                .child(self.composer_bounds.team.probe())
                .label(self.t("chat.team_board"))
                .on_click(cx.listener(|this, _, _, cx| {
                    if let Some(chat) = this.active_chat.and_then(|i| this.chats.get_mut(i)) {
                        if chat.team.open {
                            chat.team.dismiss();
                        } else {
                            chat.team.open = true;
                            this.refresh_team(cx);
                        }
                        cx.notify();
                    }
                }))
                .into_any_element(),
        )
    }

    pub(crate) fn team_panel(&self, cx: &mut Context<Self>) -> Option<AnyElement> {
        let team = &self.active_chat.and_then(|i| self.chats.get(i))?.team;
        if !self.connected || !team.open || team.incarnation.is_none() {
            return None;
        }
        let p = pero_theme::Chrome::from_app(cx);
        let caption = pero_theme::UiAppearance::global(cx).text(pero_theme::TextRole::Caption);
        let rows = team.rows();
        let counts = rows.as_ref().map(|rows| {
            let palette = p.palette;
            div()
                .flex()
                .flex_wrap()
                .items_center()
                .gap_x(px(pero_theme::SPACE_8))
                .gap_y(px(pero_theme::SPACE_4))
                .font_weight(FontWeight::NORMAL)
                .children([
                    ("chat.team_count_completed", rows.completed, ActivityMarker::Dot(palette.success)),
                    ("chat.team_count_running", rows.running, ActivityMarker::Halo(palette.info)),
                    ("chat.team_count_pending", rows.pending, ActivityMarker::Dot(palette.text_muted)),
                ].into_iter().filter(|(_, count, _)| *count > 0).map(|(key, count, marker)| ActivityCount {
                    marker,
                    counter: None,
                    label: self.t(key).replace("{count}", &count.to_string()).into(),
                    color: palette.text_muted,
                    size: caption,
                    line_height: caption * 1.4,
                }))
        });
        let status = if team.failed {
            Some("chat.team_unavailable")
        } else if team.pending.is_some() {
            Some("chat.panel_loading")
        } else if team.snapshot.as_ref().is_some_and(|board| !board.enabled) {
            Some("chat.team_off")
        } else if team
            .snapshot
            .as_ref()
            .is_some_and(|board| board.tasks.is_empty())
        {
            Some("chat.team_empty")
        } else {
            None
        };
        Some(
            div()
                .id("team-board")
                .w_full()
                .max_w(px(pero_theme::COMPOSER_MAX))
                .mx_auto()
                .p(px(pero_theme::SPACE_8))
                .rounded(px(6.))
                .border_1()
                .border_color(p.palette.border)
                .flex()
                .flex_col()
                .gap(px(pero_theme::SPACE_4))
                .child(
                    div()
                        .flex()
                        .items_center()
                        .justify_between()
                        .gap(px(pero_theme::SPACE_8))
                        .child(
                            div()
                                .flex_1()
                                .min_w_0()
                                .flex()
                                .flex_col()
                                .font_weight(FontWeight::MEDIUM)
                                .child(self.t("chat.team_board"))
                                .children(counts),
                        )
                        .child(
                            W::composer_control(Button::new("team-board-refresh").ghost(), cx)
                                .relative()
                                .child(self.composer_bounds.team_refresh.probe())
                                .label(self.t("chat.team_refresh"))
                                .disabled(team.pending.is_some())
                                .on_click(cx.listener(|this, _, _, cx| this.refresh_team(cx))),
                        ),
                )
                .when_some(status, |panel, key| {
                    panel.child(
                        div()
                            .text_size(caption)
                            .text_color(p.palette.text_muted)
                            .child(self.t(key)),
                    )
                })
                .children(
                    rows.as_ref().map(|rows| {
                            div()
                                .id("team-board-tasks")
                                .max_h(px(170.))
                                .overflow_y_scroll()
                                .children(rows.items.iter().enumerate().map(|(index, task)| {
                                    let label = match task.status {
                                        TeamTaskStatus::Pending if task.ready => "chat.team_ready",
                                        TeamTaskStatus::Pending => "chat.team_pending",
                                        TeamTaskStatus::InProgress => "chat.team_running",
                                        TeamTaskStatus::Completed => "chat.team_completed",
                                    };
                                    let owner = task.owner_name.clone().or_else(|| task.owner.clone());
                                    let target = TeamTaskRef { id: task.id.clone(), revision: task.revision };
                                    let expanded = team.expanded.as_ref().filter(|row| row.target.id == task.id);
                                    let title = format!("#{} {}", task.id, task.subject);
                                    let subject = if team.details_available {
                                        Button::new(SharedString::from(format!("team-task-disclosure:{}", task.id)))
                                            .ghost()
                                            .small()
                                            .relative()
                                            .min_w_0()
                                            .justify_start()
                                            .toggled(expanded.is_some())
                                            .accessibility_label(title.clone())
                                            .when(index == 0, |button| button.child(self.composer_bounds.team_task.probe()))
                                            .child(self.icon(if expanded.is_some() { "chevron-down" } else { "chevron-right" })
                                                .size(px(12.)).flex_shrink_0().text_color(p.palette.text_muted))
                                            .child(div().min_w_0().truncate().child(title))
                                            .on_click(cx.listener(move |this, _, _, cx| {
                                                if let Some(chat) = this.active_chat.and_then(|i| this.chats.get_mut(i)) {
                                                    chat.team.toggle_task(target.clone());
                                                    this.refresh_team_detail(cx);
                                                    cx.notify();
                                                }
                                            }))
                                            .into_any_element()
                                    } else {
                                        div().child(title).into_any_element()
                                    };
                                    div()
                                        .flex()
                                        .flex_col()
                                        .gap(px(pero_theme::SPACE_4))
                                        .border_b_1()
                                        .border_color(p.palette.border)
                                        .py(px(pero_theme::SPACE_4))
                                        .child(
                                            div().flex().items_center().justify_between().min_w_0()
                                                .child(subject)
                                                .child(div().flex_shrink_0().text_size(caption)
                                                    .text_color(p.palette.text_muted).child(self.t(label))),
                                        )
                                        .when_some(expanded, |row_view, expanded| {
                                            let mut body = div().pl(px(pero_theme::SPACE_8)).text_size(caption);
                                            if let Some(detail) = &expanded.detail {
                                                body = body.whitespace_normal().child(detail.description.clone());
                                            } else {
                                                let key = if expanded.failed { "chat.team_unavailable" } else { "chat.panel_loading" };
                                                body = body.text_color(p.palette.text_muted).child(self.t(key));
                                            }
                                            row_view.child(body)
                                        })
                                        .when_some(owner, |row, owner| {
                                            row.child(div().pl(px(pero_theme::SPACE_8)).text_size(caption)
                                                .text_color(p.palette.text_muted).child(owner))
                                        })
                                }))
                        }),
                )
                .when_some(rows.as_ref().filter(|rows| rows.hidden > 0), |panel, rows| {
                    let label = if team.show_all {
                        self.t("chat.team_show_less").to_owned()
                    } else {
                        self.t("chat.team_show_more").replace("{count}", &rows.hidden.to_string())
                    };
                    panel.child(
                        W::composer_control(Button::new("team-board-fold").ghost(), cx)
                            .relative()
                            .child(self.composer_bounds.team_fold.probe())
                            .label(label)
                            .on_click(cx.listener(|this, _, _, cx| {
                                if let Some(chat) = this.active_chat.and_then(|i| this.chats.get_mut(i)) {
                                    chat.team.show_all = !chat.team.show_all;
                                    cx.notify();
                                }
                            })),
                    )
                })
                .into_any_element(),
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn orders_before_folding_and_counts_blocked_tasks_as_pending() {
        let tasks = [
            ("1", "completed", false, 10), ("2", "pending", false, 2),
            ("3", "in_progress", false, 1), ("4", "completed", false, 9),
            ("5", "pending", true, 3), ("6", "in_progress", false, 4),
            ("7", "completed", false, 2),
        ].map(|(id, status, ready, revision)| serde_json::from_value::<TeamTaskSummary>(json!({
            "id": id, "subject": id, "status": status, "ready": ready, "revision": revision,
        })).unwrap());
        let ids = |rows: &TeamBoardRows<'_>| rows.items.iter().map(|task| task.id.clone()).collect::<Vec<_>>();
        let six = TeamBoardRows::new(&tasks[..6], false);
        assert_eq!(six.hidden, 0);
        assert_eq!(ids(&six), ["3", "6", "2", "5", "4", "1"]);
        let folded = TeamBoardRows::new(&tasks, false);
        assert_eq!((folded.completed, folded.running, folded.pending, folded.hidden), (3, 2, 2, 2));
        assert_eq!(ids(&folded), ["3", "6", "2", "5", "7"]);
        assert_eq!(ids(&TeamBoardRows::new(&tasks, true)), ["3", "6", "2", "5", "7", "4", "1"]);
        assert_eq!(tasks.map(|task| task.id), ["1", "2", "3", "4", "5", "6", "7"]);
    }

    #[test]
    fn newer_hints_are_coalesced_even_if_an_older_read_is_pending() {
        let event = |kind, id, incarnation, revision| {
            let mut event = HostEvent::new(kind, id, String::new());
            event.data = json!({"incarnation": incarnation, "revision": revision,
                "board": {"revision": revision, "enabled": true, "tasks": []}});
            event
        };
        let mut panel = TeamPanel::default();
        panel.connect(Some(3));
        panel.open = true;
        let old = panel.begin().unwrap().1;
        assert!(!panel.receive(&event("team_board_changed", None, 4, 90)));
        assert!(!panel.receive(&event("team_board_changed", None, 3, 5)));
        assert!(!panel.receive(&event("team_board_changed", None, 3, 7)));
        assert!(!panel.receive(&event("team_board_changed", None, 3, 6)));
        assert!(panel.begin().is_none());
        assert!(panel.receive(&event("team_board", Some(old), 3, 4)));
        assert!(panel.snapshot.is_none());
        let next = panel.begin().unwrap().1;
        assert!(!panel.receive(&event("team_board", Some(next), 3, 7)));
        assert_eq!(panel.snapshot.as_ref().unwrap().revision, 7);
        assert!(!panel.receive(&event("team_board_changed", None, 3, 7)));
        assert!(panel.receive(&event("team_board_changed", None, 3, 8)));
        let next = panel.begin().unwrap().1;
        assert!(!panel.receive(&event("team_board", Some(next), 3, 7)));
        assert!(panel.failed, "inconsistent responses must not cause a read loop");
        assert_eq!(panel.snapshot.as_ref().unwrap().revision, 7);
    }

    #[test]
    fn expanded_task_reads_only_the_selected_revision() {
        let mut panel = TeamPanel::default();
        panel.connect(Some(3));
        panel.details_available = true;
        panel.open = true;
        let task = |id: &str, revision| TeamTaskRef { id: id.into(), revision };
        let board = |panel: &mut TeamPanel, revision, task_revision, enabled| {
            let mut e = HostEvent::new("team_board", Some(panel.begin().unwrap().1), String::new());
            let tasks = if enabled {
                json!([{"id":"1","revision":task_revision,"subject":"one","status":"pending","ready":true},
                    {"id":"2","revision":1,"subject":"two","status":"pending","ready":true}])
            } else { json!([]) };
            e.data = json!({"incarnation":3,"board":{"enabled":enabled,"revision":revision,"tasks":tasks}});
            panel.receive(&e);
        };
        let reply = |id, incarnation, task: TeamTaskRef, description| {
            let mut e = HostEvent::new("team_task_detail", Some(id), String::new());
            e.data = json!({"incarnation":incarnation,
                "task":{"id":task.id,"revision":task.revision,"description":description}});
            e
        };
        board(&mut panel, 1, 1, true);
        assert!(panel.begin_detail().is_none());
        panel.toggle_task(task("2",1));
        let (_, old_row, _) = panel.begin_detail().unwrap();
        panel.toggle_task(task("1",1));
        let (_, old_revision, _) = panel.begin_detail().unwrap();
        panel.receive(&reply(old_row,3,task("2",1),"Another task"));
        assert!(panel.expanded.as_ref().unwrap().detail.is_none());
        board(&mut panel, 2, 2, true);
        let (_, current, target) = panel.begin_detail().unwrap();
        assert_eq!(target, task("1",2));
        panel.receive(&reply(old_revision,3,task("1",1),"Old description"));
        panel.receive(&reply(current.clone(),4,task("1",2),"Another conversation"));
        assert!(panel.expanded.as_ref().unwrap().detail.is_none());
        panel.receive(&reply(current,3,target,"New description"));
        assert_eq!(panel.expanded.as_ref().unwrap().detail.as_ref().unwrap().description,"New description");
        board(&mut panel, 3, 2, false);
        assert!(panel.expanded.is_none());
    }

    #[test]
    fn old_requests_cannot_show_after_switch_or_reconnect() {
        let mut panel = TeamPanel::default();
        panel.connect(Some(3));
        panel.open = true;
        let (_, old) = panel.begin().unwrap();
        panel.dismiss();
        panel.open = true;
        let (_, after_switch) = panel.begin().unwrap();
        let mut other = TeamPanel::default();
        other.connect(Some(5));
        other.open = true;
        let (_, other_request) = other.begin().unwrap();
        let reply = |request_id, incarnation, subject: &str| {
            let mut event = HostEvent::new("team_board", Some(request_id), String::new());
            event.data = json!({
                "incarnation": incarnation,
                "board": {"revision": 1, "enabled": true, "tasks": [
                    {"id": "1", "subject": subject, "revision": 1, "status": "pending", "ready": true}
                ]}
            });
            event
        };
        let delayed = reply(old, 3, "Original");
        other.receive(&delayed);
        assert!(other.snapshot.is_none());
        other.receive(&reply(other_request, 5, "Other conversation"));
        assert_eq!(
            other.snapshot.as_ref().unwrap().tasks[0].subject,
            "Other conversation"
        );
        panel.receive(&delayed);
        assert!(panel.snapshot.is_none());
        panel.connect(Some(4));
        panel.open = true;
        let (_, current) = panel.begin().unwrap();
        panel.receive(&reply(after_switch, 3, "Original"));
        panel.receive(&reply(current.clone(), 3, "Original"));
        assert!(panel.snapshot.is_none());
        panel.receive(&reply(current, 4, "Refreshed original"));
        assert_eq!(
            panel.snapshot.as_ref().unwrap().tasks[0].subject,
            "Refreshed original"
        );
        panel.dismiss();
        assert!(!panel.open);
        assert!(panel.snapshot.is_none());
    }
}
