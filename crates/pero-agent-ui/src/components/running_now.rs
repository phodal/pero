//! Controlled views for a background activity summary and task popover.

use std::f32::consts::{FRAC_PI_2, TAU};
use std::rc::Rc;
use std::time::Duration;

use gpui_kit::prelude::*;
use gpui_kit::*;
use pero_agent_ui::{ActivityCount, ActivityMarker};

use crate::look::Look;

mod skin;

use skin::{Skin, hue, lift, mix, nums, pop_shadow, skin, tone_color};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum RunningStatus {
    Running,
    Needs,
    Paused,
    Done,
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub(crate) enum ProgressTone {
    Orange,
    Amber,
    Teal,
    Blue,
    Muted,
}

pub(crate) struct TextSwap {
    pub(crate) current: SharedString,
    pub(crate) previous: SharedString,
    pub(crate) generation: u32,
    pub(crate) blend: Option<f32>,
    pub(crate) pump: Duration,
}

pub(crate) struct RunningCount {
    pub(crate) value: TextSwap,
    pub(crate) label: SharedString,
}

pub(crate) struct RunningSummary {
    pub(crate) running: Option<RunningCount>,
    pub(crate) needs: Option<RunningCount>,
    pub(crate) paused: Option<RunningCount>,
    pub(crate) idle: SharedString,
}

pub(crate) struct ProgressMark {
    pub(crate) ratio: f32,
    pub(crate) from: ProgressTone,
    pub(crate) to: ProgressTone,
    pub(crate) tint_blend: f32,
    pub(crate) pump: Option<Duration>,
    pub(crate) generation: u16,
}

pub(crate) struct RunningTask {
    pub(crate) id: usize,
    pub(crate) title: SharedString,
    pub(crate) status: RunningStatus,
    pub(crate) completed: u8,
    pub(crate) total: u8,
    pub(crate) step: TextSwap,
    pub(crate) mark: ProgressMark,
    pub(crate) attention_generation: u16,
}

pub(crate) struct RunningNowIcons {
    pub(crate) expanded: SharedString,
    pub(crate) collapsed: SharedString,
    pub(crate) pause: SharedString,
    pub(crate) resume: SharedString,
    pub(crate) done: SharedString,
    pub(crate) open_tasks: SharedString,
    pub(crate) disclose_tasks: SharedString,
}

pub(crate) struct RunningNowSnapshot {
    pub(crate) brand: AnyElement,
    pub(crate) icons: RunningNowIcons,
    pub(crate) open: bool,
    pub(crate) open_generation: u16,
    pub(crate) summary: RunningSummary,
    pub(crate) tasks: Vec<RunningTask>,
    pub(crate) heading: SharedString,
    pub(crate) needs_badge: SharedString,
    pub(crate) open_task: SharedString,
    pub(crate) open_tasks: SharedString,
}

#[derive(Clone, Copy)]
pub(crate) enum RunningNowEvent {
    TogglePanel,
    Pause(usize),
    Resume(usize),
    OpenTask(usize),
    OpenTasks,
}

type RunningNowHandler = Rc<dyn Fn(&RunningNowEvent, &mut Window, &mut App)>;

#[derive(gpui_kit::IntoElement)]
pub(crate) struct RunningNow {
    snapshot: RunningNowSnapshot,
    look: Look,
    on_event: Option<RunningNowHandler>,
}

impl RunningNow {
    pub(crate) fn new(snapshot: RunningNowSnapshot, look: Look) -> Self {
        Self {
            snapshot,
            look,
            on_event: None,
        }
    }

    pub(crate) fn on_event(
        mut self,
        listener: impl Fn(&RunningNowEvent, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_event = Some(Rc::new(listener));
        self
    }

    fn click(
        &self,
        event: RunningNowEvent,
    ) -> impl Fn(&ClickEvent, &mut Window, &mut App) + 'static {
        let listener = self.on_event.clone();
        move |_, window, cx| {
            if let Some(listener) = &listener {
                listener(&event, window, cx);
            }
        }
    }
}

impl RenderOnce for RunningNow {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let sk = skin(self.look);
        let lift = 6. - (48. - sk.trigger_h) * 0.5;
        let trigger = trigger(&self, &sk);
        let panel = self.snapshot.open.then(|| {
            div()
                .w_full()
                .flex()
                .justify_end()
                .pr(px(10.))
                .mt(px(lift))
                .child(panel(&self, &sk))
        });
        div()
            .w(px(720.))
            .flex()
            .flex_col()
            .font_family("Inter")
            .text_size(px(13.))
            .line_height(px(20.))
            .font_weight(FontWeight::NORMAL)
            .text_color(if sk.clean { sk.ink } else { sk.text })
            .child(bar(self.snapshot.brand, trigger, &sk))
            .children(panel)
    }
}

fn bez(t: f32, x1: f32, y1: f32, x2: f32, y2: f32) -> f32 {
    let t = t.clamp(0., 1.);
    let mut u = t;
    for _ in 0..6 {
        let a = 1. - u;
        let x = 3. * a * a * u * x1 + 3. * a * u * u * x2 + u * u * u;
        let dx = 3. * a * a * x1 + 6. * a * u * (x2 - x1) + 3. * u * u * (1. - x2);
        if dx.abs() < 1e-4 {
            break;
        }
        u = (u - (x - t) / dx).clamp(0., 1.);
    }
    let a = 1. - u;
    3. * a * a * u * y1 + 3. * a * u * u * y2 + u * u * u
}
fn ease_clean(t: f32) -> f32 {
    bez(t, 0.22, 1., 0.36, 1.)
}
fn ease_default(t: f32) -> f32 {
    bez(t, 0.32, 0.72, 0.24, 1.)
}
pub(crate) fn ease_css(t: f32) -> f32 {
    bez(t, 0.25, 0.1, 0.25, 1.)
}
pub(crate) fn ease_fn(clean: bool) -> fn(f32) -> f32 {
    if clean { ease_clean } else { ease_default }
}

fn bar(brand: AnyElement, trigger: AnyElement, sk: &Skin) -> AnyElement {
    div()
        .w_full()
        .h(px(48.))
        .flex_shrink_0()
        .pl(px(14.))
        .pr(px(10.))
        .flex()
        .items_center()
        .justify_between()
        .gap(px(12.))
        .rounded(px(sk.bar_r))
        .bg(hue(0xffffffff))
        .shadow(lift(sk.clean))
        .child(brand)
        .child(trigger)
        .into_any_element()
}
fn trigger(view: &RunningNow, sk: &Skin) -> AnyElement {
    let open = view.snapshot.open;
    let bg = if !sk.clean && open {
        sk.tray_hover
    } else {
        sk.trigger_bg
    };
    let hover = sk.trigger_hover;
    let icon = sk.icon;
    let icons = &view.snapshot.icons;
    let disclosure = if open {
        &icons.expanded
    } else {
        &icons.collapsed
    };
    let mut el = div()
        .id("running-trigger")
        .h(px(sk.trigger_h))
        .pl(px(sk.trigger_pl))
        .pr(px(sk.trigger_pr))
        .flex()
        .flex_shrink_0()
        .items_center()
        .gap(px(8.))
        .rounded(px(sk.trigger_r))
        .bg(bg)
        .text_size(px(12.))
        .line_height(px(sk.trigger_h))
        .text_color(sk.word)
        .cursor_pointer()
        .whitespace_nowrap();
    if sk.clean {
        el = el.shadow(lift(true));
    }
    el.hover(move |style| style.bg(hover))
        .on_click(view.click(RunningNowEvent::TogglePanel))
        .child(summary(&view.snapshot.summary, sk))
        .child(
            div()
                .ml(px(-2.))
                .flex_shrink_0()
                .child(glyph(disclosure, 12., icon)),
        )
        .into_any_element()
}

fn summary(summary: &RunningSummary, sk: &Skin) -> AnyElement {
    if summary.running.is_some() || summary.needs.is_some() {
        let mut row = div().flex().items_center().gap(px(8.));
        if let Some(running) = &summary.running {
            row = row.child(part(
                ActivityMarker::Halo(sk.teal),
                Some(running),
                &running.label,
                sk,
                "run",
            ));
        }
        if summary.running.is_some() && summary.needs.is_some() {
            row = row.child(
                div()
                    .flex_shrink_0()
                    .h(px(sk.trigger_h))
                    .flex()
                    .items_center()
                    .text_size(px(12.))
                    .line_height(px(sk.trigger_h))
                    .text_color(sk.faint)
                    .child("·"),
            );
        }
        if let Some(needs) = &summary.needs {
            row = row.child(part(
                ActivityMarker::Dot(sk.amber),
                Some(needs),
                &needs.label,
                sk,
                "need",
            ));
        }
        row.into_any_element()
    } else if let Some(paused) = &summary.paused {
        part(
            ActivityMarker::Halo(sk.faint),
            Some(paused),
            &paused.label,
            sk,
            "pause",
        )
        .into_any_element()
    } else {
        part(
            ActivityMarker::Halo(sk.faint),
            None,
            &summary.idle,
            sk,
            "idle",
        )
        .into_any_element()
    }
}

fn part(
    marker: ActivityMarker,
    count: Option<&RunningCount>,
    label: &SharedString,
    sk: &Skin,
    slot: &str,
) -> ActivityCount {
    let line = sk.trigger_h;
    let ty = Type {
        size: 12.,
        h: line,
        color: sk.ink,
        medium: true,
        nums: true,
        clip: false,
    };
    ActivityCount {
        marker,
        counter: count.map(|count| slide(&count.value, ty, &format!("rn-{slot}"))),
        label: label.clone(),
        color: sk.word,
        size: px(12.),
        line_height: px(line),
    }
}
fn panel(view: &RunningNow, sk: &Skin) -> AnyElement {
    let width = sk.panel_w;
    let easing = ease_fn(sk.clean);
    let ms = sk.pop_ms;
    let open_n = view.snapshot.open_generation;
    div()
        .w(px(width))
        .flex()
        .flex_shrink_0()
        .flex_col()
        .p(px(4.))
        .rounded(px(sk.panel_r))
        .bg(if sk.clean { sk.card } else { sk.tray })
        .shadow(pop_shadow(sk.clean))
        .child(head(
            view.snapshot.tasks.len(),
            view.snapshot.heading.clone(),
            sk,
        ))
        .child(body(view, sk))
        .child(foot(view, sk))
        .with_animation(
            format!("running-panel-{open_n}"),
            Animation::new(Duration::from_millis(ms)).with_easing(easing),
            move |el, t| {
                el.opacity(t.max(0.001))
                    .w(px(width * (0.98 + 0.02 * t)))
                    .mt(px(-4. * (1. - t)))
            },
        )
        .into_any_element()
}
fn head(count: usize, label: SharedString, sk: &Skin) -> AnyElement {
    div()
        .h(px(sk.head_h))
        .px(px(sk.head_px))
        .pb(px(sk.head_pb))
        .flex()
        .items_center()
        .gap(px(6.))
        .child(
            div()
                .h(px(sk.label_lh))
                .flex()
                .items_center()
                .text_size(px(sk.label_size))
                .line_height(px(sk.label_lh))
                .font_weight(FontWeight::MEDIUM)
                .text_color(if sk.clean { sk.muted } else { sk.strong })
                .child(label),
        )
        .child(
            div()
                .h(px(sk.label_lh))
                .flex()
                .items_center()
                .text_size(px(sk.count_size))
                .line_height(px(sk.label_lh))
                .font_weight(if sk.clean {
                    FontWeight::MEDIUM
                } else {
                    FontWeight::NORMAL
                })
                .text_color(if sk.clean { sk.faint } else { sk.muted })
                .font_features(nums())
                .child(count.to_string()),
        )
        .into_any_element()
}
fn body(view: &RunningNow, sk: &Skin) -> AnyElement {
    let list = task_list(view, sk);
    if sk.clean {
        list
    } else {
        div()
            .p(px(4.))
            .rounded(px(12.))
            .bg(sk.card)
            .shadow(lift(false))
            .child(list)
            .into_any_element()
    }
}
fn task_list(view: &RunningNow, sk: &Skin) -> AnyElement {
    div()
        .id("running-list")
        .w_full()
        .max_h(px(286.))
        .overflow_y_scroll()
        .flex()
        .flex_col()
        .children(view.snapshot.tasks.iter().map(|task| row(view, task, sk)))
        .into_any_element()
}
fn row(view: &RunningNow, task: &RunningTask, sk: &Skin) -> AnyElement {
    let hover = sk.hover;
    div()
        .w_full()
        .h(px(52.))
        .rounded(px(sk.row_r))
        .flex()
        .flex_none()
        .items_center()
        .hover(move |style| style.bg(hover))
        .child(main_cell(view, task, sk))
        .child(act(view, task, sk))
        .into_any_element()
}
fn main_cell(view: &RunningNow, task: &RunningTask, sk: &Skin) -> AnyElement {
    let index = task.id;
    let title_color = if task.status == RunningStatus::Done {
        sk.text
    } else {
        sk.ink
    };
    let step_ty = Type {
        size: 12.,
        h: 16.,
        color: sk.muted,
        medium: false,
        nums: false,
        clip: true,
    };
    let mut cell = div()
        .id(format!("running-row-{index}"))
        .flex_1()
        .min_w(px(0.))
        .h_full()
        .pl(px(9.))
        .pr(px(6.))
        .flex()
        .items_center()
        .gap(px(10.))
        .cursor_pointer()
        .on_click(view.click(RunningNowEvent::OpenTask(index)))
        .child(mark_el(index, &task.mark, sk))
        .child(
            div()
                .flex_1()
                .min_w(px(0.))
                .flex()
                .flex_col()
                .overflow_hidden()
                .child(title_el(task.title.clone(), title_color))
                .child(slide(&task.step, step_ty, &format!("rn-step-{index}"))),
        );
    cell = if task.status == RunningStatus::Needs {
        cell.child(badge(
            index,
            task.attention_generation,
            view.snapshot.needs_badge.clone(),
            sk,
        ))
    } else {
        cell.child(fraction(task.completed, task.total, sk))
    };
    cell.into_any_element()
}
fn title_el(title: SharedString, color: Hsla) -> AnyElement {
    div()
        .w_full()
        .h(px(20.))
        .overflow_hidden()
        .whitespace_nowrap()
        .text_ellipsis()
        .text_size(px(13.))
        .line_height(px(20.))
        .font_weight(FontWeight::MEDIUM)
        .text_color(color)
        .child(title)
        .into_any_element()
}
fn badge(index: usize, n: u16, label: SharedString, sk: &Skin) -> AnyElement {
    let (h, font, pad, easing) = (sk.badge_h, sk.badge_font, sk.badge_px, ease_fn(sk.clean));
    div()
        .h(px(h))
        .px(px(pad))
        .rounded(px(5.))
        .flex()
        .flex_shrink_0()
        .items_center()
        .justify_center()
        .bg(sk.badge_wash)
        .text_size(px(font))
        .line_height(px(h))
        .font_weight(FontWeight::MEDIUM)
        .text_color(sk.badge)
        .text_center()
        .whitespace_nowrap()
        .child(label)
        .with_animation(
            format!("running-badge-{index}-{n}"),
            Animation::new(Duration::from_millis(260)).with_easing(easing),
            move |el, t| {
                let s = 0.92 + 0.08 * t;
                el.opacity(t.max(0.001))
                    .h(px(h * s))
                    .px(px(pad * s))
                    .text_size(px(font * s))
                    .line_height(px(h * s))
            },
        )
        .into_any_element()
}
fn fraction(shown: u8, total: u8, sk: &Skin) -> AnyElement {
    div()
        .flex_shrink_0()
        .h(px(16.))
        .text_size(px(12.))
        .line_height(px(16.))
        .text_color(sk.muted)
        .font_features(nums())
        .whitespace_nowrap()
        .child(format!("{shown}/{total}"))
        .into_any_element()
}
fn act(view: &RunningNow, task: &RunningTask, sk: &Skin) -> AnyElement {
    div()
        .min_w(px(40.))
        .pr(px(6.))
        .flex()
        .flex_shrink_0()
        .items_center()
        .justify_end()
        .child(action(view, task, sk))
        .into_any_element()
}
fn action(view: &RunningNow, task: &RunningTask, sk: &Skin) -> AnyElement {
    let index = task.id;
    if task.status == RunningStatus::Needs {
        open_button(view, index, task.attention_generation, sk)
    } else if matches!(task.status, RunningStatus::Running | RunningStatus::Paused) {
        let paused = task.status == RunningStatus::Paused;
        let (press, ink, mark) = (sk.press, sk.ink, sk.icon);
        let group = format!("running-toggle-{index}");
        let icons = &view.snapshot.icons;
        let asset = if paused { &icons.resume } else { &icons.pause };
        div()
            .id(group.clone())
            .group(group.clone())
            .size(px(28.))
            .rounded(px(sk.btn_r))
            .flex()
            .items_center()
            .justify_center()
            .flex_shrink_0()
            .cursor_pointer()
            .text_color(mark)
            .hover(move |style| style.bg(press).text_color(ink))
            .on_click(view.click(if paused {
                RunningNowEvent::Resume(index)
            } else {
                RunningNowEvent::Pause(index)
            }))
            .child(
                icon(asset, 14.)
                    .text_color(mark)
                    .group_hover(group, move |style| style.text_color(ink)),
            )
            .into_any_element()
    } else {
        div()
            .size(px(28.))
            .rounded(px(sk.btn_r))
            .flex()
            .items_center()
            .justify_center()
            .flex_shrink_0()
            .child(glyph(&view.snapshot.icons.done, 14., sk.blue))
            .into_any_element()
    }
}
fn open_button(view: &RunningNow, index: usize, n: u16, sk: &Skin) -> AnyElement {
    let hover = sk.open_hover;
    let easing = ease_fn(sk.clean);
    let (h, font, pad, lh) = (28., 12., sk.open_px, 28.);
    let mut btn = div()
        .id(format!("running-open-{index}"))
        .h(px(h))
        .px(px(pad))
        .rounded(px(sk.btn_r))
        .flex()
        .items_center()
        .justify_center()
        .flex_shrink_0()
        .cursor_pointer()
        .bg(sk.open_bg)
        .text_size(px(font))
        .line_height(px(lh))
        .font_weight(FontWeight::MEDIUM)
        .text_color(sk.ink)
        .text_center()
        .whitespace_nowrap();
    if sk.clean {
        btn = btn.shadow(lift(true));
    }
    btn.hover(move |style| style.bg(hover))
        .on_click(view.click(RunningNowEvent::OpenTask(index)))
        .child(view.snapshot.open_task.clone())
        .with_animation(
            format!("running-open-pop-{index}-{n}"),
            Animation::new(Duration::from_millis(260)).with_easing(easing),
            move |el, t| {
                let s = 0.92 + 0.08 * t;
                el.opacity(t.max(0.001))
                    .h(px(h * s))
                    .px(px(pad * s))
                    .text_size(px(font * s))
                    .line_height(px(lh * s))
            },
        )
        .into_any_element()
}
fn foot(view: &RunningNow, sk: &Skin) -> AnyElement {
    let clean = sk.clean;
    let icon = sk.icon;
    let hover_bg = if clean { sk.hover } else { sk.tray_hover };
    let ink = sk.ink;
    let btn = div()
        .id("running-all")
        .group("running-all")
        .w_full()
        .h(px(32.))
        .pl(px(sk.foot_pl))
        .pr(px(sk.foot_pr))
        .flex()
        .items_center()
        .gap(px(8.))
        .rounded(px(sk.foot_r))
        .cursor_pointer()
        .text_size(px(13.))
        .line_height(px(32.))
        .text_color(if clean { sk.ink } else { sk.text })
        .hover(move |style| {
            let style = style.bg(hover_bg);
            if clean { style } else { style.text_color(ink) }
        })
        .on_click(view.click(RunningNowEvent::OpenTasks))
        .child(glyph(&view.snapshot.icons.open_tasks, 14., icon))
        .child(
            div()
                .flex_1()
                .h(px(32.))
                .flex()
                .items_center()
                .line_height(px(32.))
                .font_weight(if clean {
                    FontWeight::NORMAL
                } else {
                    FontWeight::MEDIUM
                })
                .child(view.snapshot.open_tasks.clone()),
        )
        .child(
            div()
                .group_hover("running-all", |el| el.ml(px(2.)))
                .child(glyph(&view.snapshot.icons.disclose_tasks, 12., icon)),
        );
    let mut wrap = div().w_full();
    wrap = if clean {
        wrap.mt(px(4.))
            .ml(px(-4.))
            .mr(px(-4.))
            .mb(px(-4.))
            .p(px(4.))
            .border_t(px(0.5))
            .border_color(sk.line)
    } else {
        wrap.pt(px(4.))
    };
    wrap.child(btn).into_any_element()
}

#[derive(Clone, Copy)]
struct Type {
    size: f32,
    h: f32,
    color: Hsla,
    medium: bool,
    nums: bool,
    clip: bool,
}
fn typed(text: &SharedString, ty: Type, opacity: f32) -> Div {
    let mut el = div()
        .h(px(ty.h))
        .text_size(px(ty.size))
        .line_height(px(ty.h))
        .text_color(ty.color)
        .whitespace_nowrap()
        .opacity(opacity.max(0.001));
    if ty.medium {
        el = el.font_weight(FontWeight::MEDIUM);
    }
    if ty.nums {
        el = el.font_features(nums());
    }
    if ty.clip {
        el = el.w_full().min_w(px(0.)).overflow_hidden().text_ellipsis();
    }
    el.child(text.clone())
}
fn slide(text: &TextSwap, ty: Type, id: &str) -> AnyElement {
    let cur = &text.current;
    let Some(t) = text.blend else {
        return typed(cur, ty, 1.).into_any_element();
    };
    let y = 16. * 0.6;
    let mut row = div()
        .relative()
        .h(px(ty.h))
        .flex()
        .items_center()
        .overflow_hidden();
    if ty.clip {
        row = row.w_full().min_w(px(0.));
    } else {
        row = row.flex_shrink_0();
    }
    let ghost = Type {
        color: hue(0x00000000),
        ..ty
    };
    let mut out = typed(&text.previous, ty, (1. - t).max(0.001))
        .absolute()
        .left(px(0.))
        .top(px(-y * t));
    let mut incoming = typed(cur, ty, t.max(0.001))
        .absolute()
        .left(px(0.))
        .top(px(y * (1. - t)));
    if ty.clip {
        out = out.right(px(0.));
        incoming = incoming.right(px(0.));
    }
    row.child(typed(cur, ghost, 1.))
        .child(out)
        .child(incoming)
        .with_animation(
            format!("{id}-swap-{}", text.generation),
            Animation::new(text.pump),
            |el, _| el,
        )
        .into_any_element()
}
fn mark_el(index: usize, mark: &ProgressMark, sk: &Skin) -> AnyElement {
    let color = mix(
        tone_color(mark.from, sk),
        tone_color(mark.to, sk),
        mark.tint_blend,
    );
    let drawn = ring(mark.ratio, color);
    let Some(duration) = mark.pump else {
        return drawn;
    };
    let n = mark.generation;
    div()
        .flex_shrink_0()
        .child(drawn)
        .with_animation(
            format!("rn-mark-{index}-{n}"),
            Animation::new(duration),
            |el, _| el,
        )
        .into_any_element()
}
fn ring(ratio: f32, color: Hsla) -> AnyElement {
    let ratio = ratio.clamp(0., 1.);
    canvas(
        |_, _, _| {},
        move |bounds, _, window, _| {
            let s = f32::from(bounds.size.width) / 14.;
            let c = point(bounds.origin.x + px(7. * s), bounds.origin.y + px(7. * s));
            let mut edge = PathBuilder::stroke(px(1.5 * s));
            arc_span(&mut edge, c, 6. * s, 0., TAU, true);
            edge.close();
            paint(edge, color, window);
            if ratio >= 0.999 {
                disc(window, c, 4. * s, color);
            } else if ratio > 0.001 {
                let mut pie = PathBuilder::fill();
                pie.move_to(c);
                arc_span(
                    &mut pie,
                    c,
                    4. * s,
                    -FRAC_PI_2,
                    -FRAC_PI_2 + TAU * ratio,
                    false,
                );
                pie.close();
                paint(pie, color, window);
            }
        },
    )
    .size(px(14.))
    .flex_shrink_0()
    .into_any_element()
}
fn arc_span(path: &mut PathBuilder, c: Point<Pixels>, r: f32, a0: f32, a1: f32, jump: bool) {
    let sweep = a1 - a0;
    if r <= 0. || sweep.abs() < 0.01 {
        return;
    }
    let steps = ((sweep.abs() / FRAC_PI_2).ceil() as i32).clamp(1, 8);
    let da = sweep / steps as f32;
    let start = point(c.x + px(r * a0.cos()), c.y + px(r * a0.sin()));
    if jump {
        path.move_to(start);
    } else {
        path.line_to(start);
    }
    let mut a = a0;
    for _ in 0..steps {
        let a2 = a + da;
        path.arc_to(
            point(px(r), px(r)),
            px(0.),
            da.abs() > FRAC_PI_2,
            da > 0.,
            point(c.x + px(r * a2.cos()), c.y + px(r * a2.sin())),
        );
        a = a2;
    }
}
fn disc(window: &mut Window, c: Point<Pixels>, r: f32, color: Hsla) {
    let mut path = PathBuilder::fill();
    arc_span(&mut path, c, r, 0., TAU, true);
    path.close();
    paint(path, color, window);
}
fn paint(path: PathBuilder, color: Hsla, window: &mut Window) {
    if let Ok(path) = path.build() {
        window.paint_path(path, color);
    }
}
fn glyph(asset: &SharedString, size: f32, color: Hsla) -> AnyElement {
    icon(asset, size).text_color(color).into_any_element()
}
fn icon(asset: &SharedString, size: f32) -> Svg {
    svg().data(asset.as_bytes()).size(px(size)).flex_shrink_0()
}
