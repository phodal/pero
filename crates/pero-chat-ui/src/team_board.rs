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
use pero_contracts::team_board::TeamTaskStatus;
use pero_contracts::{HostEvent, team_board::TeamBoard};
use serde_json::json;
use std::sync::atomic::{AtomicU64, Ordering};

#[derive(Clone, Default)]
pub(crate) struct TeamPanel {
    pub incarnation: Option<u64>,
    pub open: bool,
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
                ..Self::default()
            };
        }
    }

    pub fn dismiss(&mut self) {
        self.open = false;
        self.pending = None;
        self.announced = 0;
        self.snapshot = None;
        self.failed = false;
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

    #[cfg(any(target_family = "wasm", feature = "native"))]
    pub(crate) fn diagnostics(&self) -> serde_json::Value {
        json!({
            "open": self.open,
            "pending": self.open && self.pending.is_some(),
            "failed": self.open && self.failed,
            "board": self.snapshot.as_ref().filter(|_| self.open),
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
                        .child(
                            div()
                                .font_weight(FontWeight::MEDIUM)
                                .child(self.t("chat.team_board")),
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
                    team.snapshot
                        .as_ref()
                        .filter(|board| board.enabled && !board.tasks.is_empty())
                        .map(|board| {
                            div()
                                .id("team-board-tasks")
                                .max_h(px(170.))
                                .overflow_y_scroll()
                                .children(board.tasks.iter().map(|task| {
                                    let label = match task.status {
                                        TeamTaskStatus::Pending if task.ready => "chat.team_ready",
                                        TeamTaskStatus::Pending => "chat.team_pending",
                                        TeamTaskStatus::InProgress => "chat.team_running",
                                        TeamTaskStatus::Completed => "chat.team_completed",
                                    };
                                    let owner = task.owner_name.clone().or_else(|| task.owner.clone());
                                    div()
                                        .flex()
                                        .items_start()
                                        .justify_between()
                                        .gap(px(pero_theme::SPACE_8))
                                        .border_b_1()
                                        .border_color(p.palette.border)
                                        .py(px(pero_theme::SPACE_4))
                                        .child(
                                            div()
                                                .min_w_0()
                                                .child(format!("#{} {}", task.id, task.subject))
                                                .when_some(owner, |subject, owner| {
                                                    subject.child(
                                                        div()
                                                            .text_size(caption)
                                                            .text_color(p.palette.text_muted)
                                                            .child(owner),
                                                    )
                                                }),
                                        )
                                        .child(
                                            div()
                                                .flex_shrink_0()
                                                .text_size(caption)
                                                .text_color(p.palette.text_muted)
                                                .child(self.t(label)),
                                        )
                                }))
                        }),
                )
                .into_any_element(),
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;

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
