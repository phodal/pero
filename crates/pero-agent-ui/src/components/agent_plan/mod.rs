//! Controlled plan card. Layout uses the current snapshot and publishes typed input events.

mod controls;
mod marks;
mod rows;

use std::rc::Rc;

use gpui_kit::prelude::*;
use gpui_kit::*;

use crate::look::Look;

pub(crate) use self::marks::{ease_css, ease_out, reveal_at, whole};
use self::{
    controls::foot,
    marks::{Mark, Skin, card_shadow, caret, glyph, hue, icon_box, nums, skin_of},
    rows::list,
};

#[derive(Clone, Copy, PartialEq, Eq)]
pub(crate) enum Phase {
    Pending,
    Active,
    Failed,
    Done,
    Skipped,
}

pub(crate) enum PlanFooterMode {
    Draft,
    Running,
    Failed,
    Done,
}

pub(crate) struct PlanFooter {
    pub(crate) mode: PlanFooterMode,
    pub(crate) label: String,
    pub(crate) elapsed: Option<String>,
    pub(crate) reveal: f32,
    pub(crate) can_run: bool,
}

pub(crate) struct PlanCopy {
    pub(crate) add: &'static str,
    pub(crate) skipped: &'static str,
    pub(crate) step_failed: &'static str,
    pub(crate) run: &'static str,
    pub(crate) cancel: &'static str,
    pub(crate) again: &'static str,
    pub(crate) retry: &'static str,
    pub(crate) reorder_hint: &'static str,
}

pub(crate) struct PlanRow {
    pub(crate) id: u32,
    pub(crate) title: String,
    pub(crate) detail: SharedString,
    pub(crate) tool: SharedString,
    pub(crate) phase: Phase,
    pub(crate) error: String,
    pub(crate) active_elapsed: Option<f32>,
    pub(crate) duration: Option<f32>,
    pub(crate) check_reveal: f32,
    pub(crate) rail_generation: i32,
    pub(crate) top: f32,
    pub(crate) height: f32,
    pub(crate) opacity: f32,
    pub(crate) dragging: bool,
    pub(crate) focused: bool,
    pub(crate) arriving: bool,
    pub(crate) leaving: bool,
}

pub(crate) struct AgentPlanSnapshot {
    pub(crate) title: SharedString,
    pub(crate) draft_estimate: Option<SharedString>,
    pub(crate) rows: Vec<PlanRow>,
    pub(crate) draft: bool,
    pub(crate) dragging: bool,
    pub(crate) list_height: f32,
    pub(crate) inset: f32,
    pub(crate) rail: f32,
    pub(crate) step_summary: String,
    pub(crate) edit: Option<(u32, String)>,
    pub(crate) add: String,
    pub(crate) add_on: bool,
    pub(crate) tail_height: f32,
    pub(crate) tail_opacity: f32,
    pub(crate) footer: PlanFooter,
    pub(crate) copy: PlanCopy,
}

pub(crate) enum AgentPlanEvent {
    TakeOver,
    NameDown { id: u32, clicks: usize },
    RowKey { id: u32, key: KeyDownEvent },
    AddDown,
    AddKey(KeyDownEvent),
    GripDown { id: u32, y: f32 },
    DragMove(f32),
    DragEnd,
    Remove(u32),
    Run,
    Cancel,
    Retry(u32),
}

type PlanHandler = Rc<dyn Fn(&AgentPlanEvent, &mut Window, &mut App)>;

#[derive(Default)]
struct PlanEvents(Option<PlanHandler>);

impl PlanEvents {
    fn click(
        &self,
        event: AgentPlanEvent,
    ) -> impl Fn(&ClickEvent, &mut Window, &mut App) + 'static {
        self.emit(event)
    }

    fn emit<E>(&self, event: AgentPlanEvent) -> impl Fn(&E, &mut Window, &mut App) + 'static {
        let handler = self.0.clone();
        move |_, window, cx| {
            if let Some(handler) = &handler {
                handler(&event, window, cx);
            }
        }
    }

    fn input<E>(
        &self,
        event: impl Fn(&E) -> AgentPlanEvent + 'static,
    ) -> impl Fn(&E, &mut Window, &mut App) + 'static {
        let handler = self.0.clone();
        move |input, window, cx| {
            if let Some(handler) = &handler {
                handler(&event(input), window, cx);
            }
        }
    }

    fn keystroke(
        &self,
        event: impl Fn(KeyDownEvent) -> AgentPlanEvent + 'static,
    ) -> impl Fn(&KeyDownEvent, &mut Window, &mut App) + 'static {
        let handler = self.input(move |input: &KeyDownEvent| event(input.clone()));
        move |input, window, cx| {
            handler(input, window, cx);
            cx.stop_propagation();
        }
    }
}

#[derive(gpui_kit::IntoElement)]
pub(crate) struct AgentPlan {
    snapshot: AgentPlanSnapshot,
    look: Look,
    events: PlanEvents,
}

impl AgentPlan {
    pub(crate) fn new(snapshot: AgentPlanSnapshot, look: Look) -> Self {
        Self { snapshot, look, events: PlanEvents::default() }
    }

    pub(crate) fn on_event(
        mut self,
        listener: impl Fn(&AgentPlanEvent, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.events = PlanEvents(Some(Rc::new(listener)));
        self
    }
}

impl RenderOnce for AgentPlan {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let state = &self.snapshot;
        let clean = self.look == Look::Clean;
        let sk = skin_of(clean);
        let card_w = if clean { 440. } else { 452. };
        let mut root = div()
            .id("agent-plan")
            .w(px(if clean { 440. } else { 460. }))
            .relative()
            .font_family("Inter")
            .text_size(px(if clean { 13. } else { 14. }))
            .line_height(px(20.))
            .text_color(if clean { sk.ink } else { sk.text })
            .focusable()
            .on_mouse_down(MouseButton::Left, self.events.emit(AgentPlanEvent::TakeOver))
            .on_key_down(self.events.emit(AgentPlanEvent::TakeOver));
        if !clean {
            root = root.p(px(4.)).rounded(px(20.)).bg(sk.tray);
        }
        if state.dragging {
            root = track_drag(root.cursor(CursorStyle::ClosedHand), &self.events);
        }
        let card = div()
            .w(px(card_w))
            .rounded(px(if clean { 10. } else { 16. }))
            .bg(sk.card)
            .shadow(card_shadow(&sk))
            .flex()
            .flex_col()
            .child(head(state, &sk))
            .child(list(state, &sk, card_w - 12., &self.events))
            .child(tail(state, &sk, &self.events))
            .child(foot(&state.footer, &state.copy, &sk, &self.events));
        root = root.child(card);
        if state.dragging {
            root = root.child(track_drag(
                div().id("plan-drag").absolute().inset_0().bg(hue(0x00000000)),
                &self.events,
            ));
        }
        root
    }
}

fn track_drag(root: Stateful<Div>, events: &PlanEvents) -> Stateful<Div> {
    root.on_mouse_move(
        events.input(|ev: &MouseMoveEvent| AgentPlanEvent::DragMove(f32::from(ev.position.y))),
    )
    .on_mouse_up(MouseButton::Left, events.emit(AgentPlanEvent::DragEnd))
    .on_mouse_up_out(MouseButton::Left, events.emit(AgentPlanEvent::DragEnd))
}

fn head(state: &AgentPlanSnapshot, sk: &Skin) -> AnyElement {
    let icon = if sk.clean { 16. } else { 13. };
    let mut meta = div()
        .flex()
        .items_center()
        .gap(px(10.))
        .min_h(px(if sk.clean { 16. } else { 18. }))
        .text_size(px(if sk.clean { 12. } else { 12.5 }))
        .line_height(px(if sk.clean { 16. } else { 18. }))
        .text_color(sk.muted)
        .child(
            div()
                .flex()
                .items_center()
                .gap(px(if sk.clean { 6. } else { 7. }))
                .flex_none()
                .font_features(nums())
                .child(icon_box(
                    icon,
                    glyph(Mark::List, if sk.clean { 1.1 } else { 1.5 }, sk.icon, sk.icon, 1.),
                ))
                .child(state.step_summary.clone()),
        );
    if let Some(estimate) = state.draft_estimate.as_ref().filter(|_| state.draft) {
        meta = meta.child(
            div()
                .ml_auto()
                .flex()
                .items_center()
                .gap(px(if sk.clean { 6. } else { 5. }))
                .flex_none()
                .font_features(nums())
                .child(icon_box(
                    icon,
                    glyph(Mark::Clock, if sk.clean { 1.1 } else { 1.4 }, sk.icon, sk.icon, 1.),
                ))
                .child(estimate.clone()),
        );
    }
    div()
        .flex()
        .flex_col()
        .gap(px(4.))
        .px(px(if sk.clean { 16. } else { 18. }))
        .pt(px(16.))
        .pb(px(if sk.clean { 10. } else { 8. }))
        .child(meta)
        .child(
            div()
                .text_size(px(15.))
                .line_height(px(if sk.clean { 24. } else { 22. }))
                .font_weight(if sk.clean { FontWeight::MEDIUM } else { FontWeight::SEMIBOLD })
                .text_color(if sk.clean { sk.strong } else { sk.ink })
                .child(state.title.clone()),
        )
        .into_any_element()
}

fn tail(state: &AgentPlanSnapshot, sk: &Skin, events: &PlanEvents) -> AnyElement {
    let clean = sk.clean;
    let full = if clean { 36. } else { 44. };
    let h = full * state.tail_height;
    let mut boxen = div().h(px(h)).opacity(state.tail_opacity);
    if h < full - 1. {
        boxen = boxen.overflow_hidden();
    }
    let icon = if clean { 16. } else { 12. };
    let mut plus = div()
        .size(px(if clean { 20. } else { 22. }))
        .flex()
        .items_center()
        .justify_center()
        .flex_none();
    if !clean {
        plus = plus.rounded_full().border_1().border_dashed().border_color(sk.faint);
    }
    plus = plus.child(icon_box(
        icon,
        glyph(
            Mark::Plus,
            if clean { 1.1 } else { 1.6 },
            if clean { sk.icon } else { sk.muted },
            sk.icon,
            1.,
        ),
    ));
    let empty = state.add.is_empty();
    let add = div()
        .id("plan-add")
        .ml(px(6.))
        .mr(px(6.))
        .mb(px(8.))
        .mt(px(if clean { -4. } else { 0. }))
        .pl(px(state.inset))
        .pr(px(10.))
        .py(px(if clean { 6. } else { 7. }))
        .rounded(px(if clean { 6. } else { 10. }))
        .flex()
        .items_center()
        .gap(px(if clean { 10. } else { 12. }))
        .focusable()
        .on_key_down(events.keystroke(AgentPlanEvent::AddKey))
        .on_mouse_down(MouseButton::Left, events.emit(AgentPlanEvent::AddDown))
        .hover(|el| el.bg(if clean { sk.wash } else { sk.fill }))
        .child(plus)
        .child(
            div()
                .flex_1()
                .min_w(px(0.))
                .h(px(if clean { 20. } else { 22. }))
                .flex()
                .items_center()
                .line_height(px(if clean { 20. } else { 22. }))
                .text_color(if empty && !state.add_on {
                    if clean { sk.faint } else { sk.muted }
                } else {
                    sk.ink
                })
                .child(if empty && !state.add_on {
                    state.copy.add.to_owned()
                } else {
                    state.add.clone()
                })
                .children(state.add_on.then(|| caret("ap-add-caret".into(), sk.ink))),
        );
    let add = if state.add_on { add.bg(if clean { sk.wash } else { sk.fill }) } else { add };
    boxen.child(add).into_any_element()
}
