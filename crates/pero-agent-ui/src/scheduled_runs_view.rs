//! Drawing for the Scheduled Runs preview.

use gpui_kit::prelude::*;
use gpui_kit::*;

use super::{
    card_shadow, ease_css, ease_sch, fly_shadow, hue, info_shadow, live_at, manual_board, metrics,
    mode_shadow, nums, open_shadow, skin, stack_tasks, Agent, Chip, Fly, Live, Mark, Met, Open,
    Piece, ScheduledRunsState, Skin, Task, CHIP_GAP, CHIP_H, COL, CREW, DAYS, GUT, LIMIT, NOW,
    STACK_W, TASKS, TILE_W, TILE_X, TIMES, TIME_W, WEEK_H, WEEK_W,
};
use crate::deep_research_progress_mark::{logo_mark, Logo as Brand};
use crate::gallery::Gallery;
use crate::handoff_relay_mark::{logo as tool_logo, Logo as Tool};
use crate::look::Look;

#[path = "scheduled_runs_mark.rs"]
mod mark;

pub(crate) fn scheduled_runs_view(
    state: &ScheduledRunsState,
    look: Look,
    cx: &mut Context<Gallery>,
) -> AnyElement {
    let sk = skin(look == Look::Clean);
    let met = metrics(&sk);
    let board = if state.manual {
        manual_board()
    } else {
        live_at(state.clock)
    };
    let mut root = div()
        .id("scheduled-runs")
        .relative()
        .w(px(met.w))
        .flex_shrink_0()
        .font_family("Inter")
        .font_features(nums())
        .text_size(px(sk.font))
        .line_height(px(20.))
        .text_color(sk.text)
        .on_hover(cx.listener(|g, on: &bool, _, cx| {
            g.scheduled_runs.hot = *on;
            cx.notify();
        }))
        .on_click(cx.listener(|g, _, _, cx| {
            g.scheduled_runs.dismiss();
            cx.notify();
        }));
    if !sk.clean {
        root = root.rounded(px(20.)).bg(sk.tray);
    }
    let flow = div()
        .m(px(sk.root_pad))
        .w(px(met.w - sk.root_pad * 2.))
        .child(bar(state, &sk, cx))
        .child(body(state, &sk, &board, cx));
    root = root.child(flow);
    if let Some(fly) = &board.fly {
        root = root.child(flier(state, fly, &sk, &met));
    }
    if let Some(open) = state.open {
        root = root.child(popover(state, open, &sk, &met, &board));
    }
    root.into_any_element()
}

fn bar(state: &ScheduledRunsState, sk: &Skin, cx: &mut Context<Gallery>) -> AnyElement {
    let mut row = div()
        .h(px(sk.bar_h))
        .mb(px(sk.bar_gap))
        .flex()
        .items_center()
        .justify_between()
        .gap(px(12.))
        .child(
            div()
                .flex()
                .items_baseline()
                .gap(px(8.))
                .min_w_0()
                .child(
                    div()
                        .text_size(px(15.))
                        .line_height(px(24.))
                        .font_weight(sk.title_w)
                        .text_color(sk.strong)
                        .whitespace_nowrap()
                        .child("This week"),
                )
                .child(
                    div()
                        .text_size(px(sk.note))
                        .line_height(px(20.))
                        .text_color(sk.muted)
                        .whitespace_nowrap()
                        .overflow_hidden()
                        .text_ellipsis()
                        .child("5-hour sessions"),
                ),
        )
        .child(
            div()
                .flex()
                .items_center()
                .gap(px(12.))
                .flex_shrink_0()
                .child(crew(state, sk, cx))
                .child(
                    div()
                        .text_size(px(12.))
                        .line_height(px(20.))
                        .text_color(sk.muted)
                        .whitespace_nowrap()
                        .font_features(nums())
                        .child(total_label(state)),
                )
                .child(modes(state, sk, cx)),
        );
    if !sk.clean {
        row = row.pt(px(6.)).pr(px(8.)).pb(px(8.)).pl(px(12.));
    }
    row.into_any_element()
}

fn total_label(state: &ScheduledRunsState) -> String {
    let n = match state.agent {
        Some(agent) => TASKS.iter().filter(|task| task.agent == agent).count(),
        None => TASKS.len(),
    };
    if n == 1 {
        "1 task".into()
    } else {
        format!("{n} tasks")
    }
}

fn crew(state: &ScheduledRunsState, sk: &Skin, cx: &mut Context<Gallery>) -> AnyElement {
    let margin = -9. + 13. * state.spread();
    let mut x = 9. + margin;
    let mut placed = Vec::new();
    for agent in CREW {
        let w = 26. + (agent.name_w() + 9.) * state.name_mix(agent, 380., ease_sch);
        placed.push((agent, x, w));
        x += w + margin;
    }
    let width = x - margin;
    let mut row = div().relative().h(px(26.)).w(px(width.max(60.)));
    for (agent, left, w) in placed.into_iter().rev() {
        let fade = state.name_mix(agent, 240., ease_css);
        let name_w = (agent.name_w() + 9.) * state.name_mix(agent, 380., ease_sch);
        row = row.child(
            div()
                .id(format!("sch-agent-{}", agent.slug()))
                .absolute()
                .left(px(left))
                .top(px(0.))
                .h(px(26.))
                .w(px(w))
                .px(px(5.))
                .rounded(px(7.))
                .flex()
                .items_center()
                .bg(sk.card)
                .shadow(card_shadow(sk.clean))
                .opacity(state.tile_opacity_agent(agent))
                .cursor_pointer()
                .on_click(cx.listener(move |g, _, _, cx| {
                    cx.stop_propagation();
                    g.scheduled_runs.toggle_agent(agent);
                    cx.notify();
                }))
                .child(
                    div()
                        .size(px(16.))
                        .flex_shrink_0()
                        .flex()
                        .items_center()
                        .justify_center()
                        .child(crew_logo(agent)),
                )
                .child(
                    div()
                        .w(px(name_w))
                        .h(px(26.))
                        .overflow_hidden()
                        .flex()
                        .items_center()
                        .opacity(fade)
                        .child(
                            div()
                                .pl(px(6.))
                                .pr(px(3.))
                                .text_size(px(12.))
                                .line_height(px(16.))
                                .font_weight(FontWeight::MEDIUM)
                                .text_color(sk.ink)
                                .whitespace_nowrap()
                                .child(agent.name()),
                        ),
                ),
        );
    }
    row.into_any_element()
}

impl ScheduledRunsState {
    fn tile_opacity_agent(&self, agent: Agent) -> f32 {
        let spread = self.spread();
        let selected = self.agent.or(self.agent_prev);
        if selected == Some(agent) {
            1.
        } else {
            1. - 0.4 * spread
        }
    }
}

fn crew_logo(agent: Agent) -> AnyElement {
    match agent {
        Agent::Claude => logo_mark(Brand::Claude, 14.),
        Agent::Codex => logo_mark(Brand::OpenAi, 14.),
        Agent::Gemini => logo_mark(Brand::Gemini, 14.),
    }
}

fn modes(state: &ScheduledRunsState, sk: &Skin, cx: &mut Context<Gallery>) -> AnyElement {
    div()
        .p(px(sk.mode_pad))
        .rounded(px(sk.r_mode))
        .flex()
        .bg(sk.mode_bg)
        .child(mode_button("Auto", true, state, sk, cx))
        .child(mode_button("Manual", false, state, sk, cx))
        .into_any_element()
}

fn mode_button(
    label: &'static str,
    auto: bool,
    state: &ScheduledRunsState,
    sk: &Skin,
    cx: &mut Context<Gallery>,
) -> AnyElement {
    let on = state.manual != auto;
    let mut button = div()
        .id(if auto {
            "sch-mode-auto"
        } else {
            "sch-mode-manual"
        })
        .h(px(sk.mode_h))
        .px(px(sk.mode_px))
        .rounded(px(sk.r_mode_btn))
        .flex()
        .items_center()
        .gap(px(5.))
        .text_size(px(sk.mode_font))
        .line_height(px(sk.mode_h))
        .font_weight(FontWeight::MEDIUM)
        .cursor_pointer()
        .on_click(cx.listener(move |g, _, _, cx| {
            cx.stop_propagation();
            g.scheduled_runs.set_manual(!auto);
            cx.notify();
        }));
    if on {
        button = button
            .bg(sk.card)
            .text_color(sk.strong)
            .shadow(mode_shadow(sk.clean));
    } else {
        button = button.text_color(sk.text);
    }
    if auto {
        button = button.child(mark::spark(if on { sk.strong } else { sk.text }));
    }
    button.child(label).into_any_element()
}

fn body(
    state: &ScheduledRunsState,
    sk: &Skin,
    board: &Live,
    cx: &mut Context<Gallery>,
) -> AnyElement {
    let mut row = div()
        .flex()
        .gap(px(12.))
        .items_start()
        .child(stack(state, sk, board, cx))
        .child(week(state, sk, board, cx));
    if !sk.clean {
        row = row
            .p(px(10.))
            .rounded(px(16.))
            .bg(sk.card)
            .shadow(card_shadow(false));
    }
    row.into_any_element()
}

fn stack(
    state: &ScheduledRunsState,
    sk: &Skin,
    board: &Live,
    cx: &mut Context<Gallery>,
) -> AnyElement {
    let ids = stack_tasks();
    let mut column = div()
        .relative()
        .w(px(STACK_W))
        .h(px(WEEK_H))
        .overflow_hidden()
        .rounded(px(sk.r_stack))
        .bg(sk.lane)
        .child(
            div()
                .absolute()
                .left(px(4.))
                .top(px(4.))
                .w(px(212.))
                .h(px(30.))
                .pl(px(8.))
                .pr(px(6.))
                .flex()
                .items_center()
                .justify_between()
                .text_size(px(11.5))
                .line_height(px(30.))
                .font_weight(FontWeight::MEDIUM)
                .text_color(sk.muted)
                .child("To schedule")
                .child(
                    div()
                        .h(px(18.))
                        .min_w(px(20.))
                        .px(px(5.))
                        .rounded(px(sk.r_count))
                        .flex()
                        .items_center()
                        .justify_center()
                        .bg(sk.count_bg)
                        .text_size(px(11.))
                        .line_height(px(18.))
                        .text_color(sk.text)
                        .font_features(nums())
                        .child(board.waiting.to_string()),
                ),
        );
    column = column.child(
        div()
            .absolute()
            .left(px(4.))
            .right(px(4.))
            .top(px(34.))
            .bottom(px(4.))
            .flex()
            .items_center()
            .justify_center()
            .opacity(board.empty)
            .text_size(px(12.))
            .line_height(px(20.))
            .text_color(sk.faint)
            .child("Everything's scheduled"),
    );
    let mut y = 38.;
    for (slot, task_index) in ids.iter().enumerate() {
        let h = board.slots[slot];
        if h > 0.5 {
            let flying = board
                .fly
                .as_ref()
                .is_some_and(|fly| fly.task == *task_index as u8);
            let mut slot_el = div()
                .absolute()
                .left(px(TILE_X))
                .top(px(y))
                .w(px(TILE_W))
                .h(px(h))
                .overflow_hidden();
            if !flying {
                slot_el = slot_el.child(task_face(
                    state,
                    *task_index as u8,
                    None,
                    TILE_W,
                    sk,
                    true,
                    cx,
                ));
            }
            column = column.child(slot_el);
        }
        y += h;
    }
    column.into_any_element()
}

fn week(
    state: &ScheduledRunsState,
    sk: &Skin,
    board: &Live,
    cx: &mut Context<Gallery>,
) -> AnyElement {
    let mut head = div()
        .h(px(30.))
        .flex()
        .items_center()
        .gap(px(GUT))
        .child(div().w(px(TIME_W)));
    for (name, date) in DAYS {
        head = head.child(
            div()
                .w(px(COL))
                .h(px(26.))
                .px(px(8.))
                .pt(px(5.))
                .rounded(px(sk.r_day))
                .flex()
                .items_baseline()
                .gap(px(4.))
                .bg(sk.well)
                .shadow(vec![inset(sk.inset, sk.cell_edge)])
                .text_size(px(sk.day))
                .line_height(px(16.))
                .font_weight(FontWeight::MEDIUM)
                .text_color(sk.muted)
                .child(name.to_uppercase())
                .child(
                    div()
                        .text_size(px(12.))
                        .line_height(px(16.))
                        .font_weight(FontWeight::MEDIUM)
                        .text_color(sk.text)
                        .font_features(nums())
                        .child(date),
                ),
        );
    }
    let mut grid = div()
        .w(px(WEEK_W))
        .flex()
        .flex_col()
        .gap(px(GUT))
        .child(head);
    for session in 0..3 {
        let mut row = div().h(px(156.)).flex().items_start().gap(px(GUT)).child(
            div()
                .w(px(TIME_W))
                .pt(px(6.))
                .text_size(px(11.))
                .line_height(px(16.))
                .text_color(sk.faint)
                .font_features(nums())
                .child(TIMES[session]),
        );
        for day in 0..3 {
            row = row.child(cell(state, sk, board, (day * 3 + session) as u8, cx));
        }
        grid = grid.child(row);
    }
    grid.into_any_element()
}

fn cell(
    state: &ScheduledRunsState,
    sk: &Skin,
    board: &Live,
    index: u8,
    cx: &mut Context<Gallery>,
) -> AnyElement {
    let past = index < NOW;
    let mut chips = div()
        .absolute()
        .left(px(4.))
        .top(px(4.))
        .w(px(COL - 8.))
        .flex()
        .flex_col()
        .gap(px(CHIP_GAP));
    if past {
        chips = chips.opacity(0.45);
    }
    for chip in board.chips.iter().filter(|chip| chip.piece.cell == index) {
        if chip.hidden {
            chips = chips.child(div().h(px(CHIP_H)).w(px(COL - 8.)));
        } else {
            chips = chips.child(chip_face(state, chip, sk, cx));
        }
    }
    let mut well = div()
        .relative()
        .w(px(COL))
        .h(px(156.))
        .rounded(px(sk.r_cell))
        .shadow(vec![inset(sk.inset, sk.cell_edge)])
        .child(chips);
    if !past {
        well = well.bg(sk.well);
    }
    let shown = board.meters[index as usize] / 100.;
    let mut fill = div()
        .h(px(4.))
        .w(px((172. * shown).max(0.)))
        .rounded(px(2.))
        .bg(sk.meter);
    if past {
        fill = fill.opacity(0.5);
    }
    well = well.child(
        div()
            .absolute()
            .left(px(8.))
            .bottom(px(9.))
            .w(px(172.))
            .h(px(4.))
            .rounded(px(2.))
            .overflow_hidden()
            .bg(sk.track)
            .child(fill),
    );
    if index == NOW {
        well = well
            .child(
                div()
                    .absolute()
                    .top(px(-2.75))
                    .left(px(0.))
                    .right(px(0.))
                    .h(px(1.5))
                    .bg(sk.now),
            )
            .child(
                div()
                    .absolute()
                    .top(px(-6.))
                    .left(px(-4.))
                    .size(px(8.))
                    .rounded(px(4.))
                    .bg(sk.now),
            );
    }
    well.into_any_element()
}

fn chip_face(
    state: &ScheduledRunsState,
    chip: &Chip,
    sk: &Skin,
    cx: &mut Context<Gallery>,
) -> AnyElement {
    let dy = -6. * (1. - chip.drop);
    let scale = 0.96 + 0.04 * chip.drop;
    div()
        .relative()
        .h(px(CHIP_H))
        .w(px(COL - 8.))
        .child(
            div()
                .absolute()
                .left(px((1. - scale) * (COL - 8.) * 0.5))
                .top(px(dy + (1. - scale) * CHIP_H * 0.5))
                .w(px((COL - 8.) * scale))
                .opacity(chip.drop.max(0.001))
                .child(task_face(
                    state,
                    chip.piece.task,
                    Some(chip.piece),
                    (COL - 8.) * scale,
                    sk,
                    false,
                    cx,
                )),
        )
        .into_any_element()
}

fn task_face(
    state: &ScheduledRunsState,
    task_index: u8,
    piece: Option<Piece>,
    width: f32,
    sk: &Skin,
    stack_card: bool,
    cx: &mut Context<Gallery>,
) -> AnyElement {
    let task = &TASKS[task_index as usize];
    let open = if stack_card {
        Open::Stack(task_index)
    } else {
        Open::Chip(task_index, piece.map(|p| p.cell).unwrap_or(0))
    };
    let opened = state.open == Some(open);
    let id = if stack_card {
        format!("sch-stack-{task_index}")
    } else {
        format!(
            "sch-chip-{task_index}-{}",
            piece.map(|p| p.cell).unwrap_or(0)
        )
    };
    let share = piece.map(|p| p.usage).unwrap_or(task.usage);
    let mut top = div()
        .flex()
        .items_center()
        .gap(px(6.))
        .min_w_0()
        .child(mark_box(task.mark, 18., 12., 5., sk))
        .child(
            div()
                .flex_1()
                .min_w_0()
                .overflow_hidden()
                .text_ellipsis()
                .whitespace_nowrap()
                .text_size(px(sk.tile_title))
                .line_height(px(15.))
                .font_weight(FontWeight::MEDIUM)
                .text_color(sk.ink)
                .child(task.title),
        );
    if let Some(piece) = piece.filter(|p| p.parts > 1) {
        top = top.child(
            div()
                .flex_shrink_0()
                .text_size(px(10.))
                .line_height(px(15.))
                .text_color(sk.muted)
                .font_features(nums())
                .child(format!("{}/{}", piece.part, piece.parts)),
        );
    }
    let shadow = if opened {
        open_shadow(
            sk.clean,
            hue(if sk.clean { 0x0060e266 } else { 0x0190fe73 }),
        )
    } else {
        card_shadow(sk.clean)
    };
    div()
        .id(id)
        .w(px(width))
        .h(px(CHIP_H))
        .pl(px(6.))
        .pr(px(8.))
        .rounded(px(sk.r_tile))
        .flex()
        .flex_col()
        .justify_center()
        .gap(px(3.))
        .overflow_hidden()
        .bg(sk.card)
        .shadow(shadow)
        .opacity(state.tile_opacity(task.agent))
        .cursor_pointer()
        .on_click(cx.listener(move |g, _, _, cx| {
            cx.stop_propagation();
            g.scheduled_runs.toggle_open(open);
            cx.notify();
        }))
        .child(top)
        .child(
            div()
                .pl(px(24.))
                .overflow_hidden()
                .text_ellipsis()
                .whitespace_nowrap()
                .text_size(px(sk.tile_meta))
                .line_height(px(14.))
                .text_color(sk.muted)
                .child(format!("{} · {}", task.agent.name(), task.detail)),
        )
        .child(stats_row(task, share, sk))
        .into_any_element()
}

fn stats_row(task: &Task, share: u16, sk: &Skin) -> AnyElement {
    let mut row = div()
        .h(px(16.))
        .pl(px(24.))
        .flex()
        .items_center()
        .gap(px(10.))
        .text_size(px(sk.tile_meta))
        .line_height(px(16.))
        .text_color(sk.muted)
        .font_features(nums());
    for stat in task.stats.iter().take(2) {
        row = row.child(
            div()
                .flex()
                .items_center()
                .gap(px(3.))
                .child(mark::stat_icon(stat.icon, sk.muted))
                .child(stat.value.to_string()),
        );
    }
    row.child(
        div()
            .ml_auto()
            .h(px(15.))
            .px(px(5.))
            .rounded(px(sk.r_tag))
            .flex()
            .items_center()
            .bg(sk.track2)
            .text_size(px(10.))
            .line_height(px(15.))
            .text_color(sk.text)
            .child(format!("{share}%")),
    )
    .into_any_element()
}

fn mark_box(mark: Mark, side: f32, icon: f32, radius: f32, sk: &Skin) -> AnyElement {
    let mut tile = div()
        .size(px(side))
        .rounded(px(radius))
        .flex_shrink_0()
        .flex()
        .items_center()
        .justify_center()
        .bg(sk.card)
        .overflow_hidden();
    tile = if sk.clean {
        tile.shadow(card_shadow(true))
    } else {
        tile.shadow(vec![inset(1., sk.line)])
    };
    tile.child(task_logo(mark, icon)).into_any_element()
}

fn task_logo(mark: Mark, size: f32) -> AnyElement {
    match mark {
        Mark::GitHub => logo_mark(Brand::GitHub, size),
        Mark::Notion => logo_mark(Brand::Notion, size),
        Mark::Linear => logo_mark(Brand::Linear, size),
        Mark::Slack => tool_logo(Tool::Slack, size, hue(0x000000ff)),
        Mark::Sheets => tool_logo(Tool::Sheets, size, hue(0x1fa463ff)),
    }
}

fn flier(state: &ScheduledRunsState, fly: &Fly, sk: &Skin, met: &Met) -> AnyElement {
    let (tx, ty) = chip_origin(met, fly.cell, fly.index);
    let x = (met.stack_x + TILE_X) + (tx - (met.stack_x + TILE_X)) * fly.p;
    let y = (met.stack_y + 38.) + (ty - (met.stack_y + 38.)) * fly.p;
    let w = TILE_W + ((COL - 8.) - TILE_W) * fly.p;
    let task = &TASKS[fly.task as usize];
    let state_opacity = state.tile_opacity(task.agent);
    div()
        .absolute()
        .left(px(x))
        .top(px(y))
        .w(px(w))
        .h(px(CHIP_H))
        .pl(px(6.))
        .pr(px(8.))
        .rounded(px(sk.r_tile))
        .flex()
        .flex_col()
        .justify_center()
        .gap(px(3.))
        .overflow_hidden()
        .bg(sk.card)
        .opacity(state_opacity)
        .shadow(fly_shadow(fly.p))
        .child(
            div()
                .flex()
                .items_center()
                .gap(px(6.))
                .child(mark_box(task.mark, 18., 12., 5., sk))
                .child(
                    div()
                        .flex_1()
                        .min_w_0()
                        .overflow_hidden()
                        .text_ellipsis()
                        .whitespace_nowrap()
                        .text_size(px(sk.tile_title))
                        .line_height(px(15.))
                        .font_weight(FontWeight::MEDIUM)
                        .text_color(sk.ink)
                        .child(task.title),
                ),
        )
        .child(
            div()
                .pl(px(24.))
                .overflow_hidden()
                .text_ellipsis()
                .whitespace_nowrap()
                .text_size(px(sk.tile_meta))
                .line_height(px(14.))
                .text_color(sk.muted)
                .child(format!("{} · {}", task.agent.name(), task.detail)),
        )
        .child(stats_row(task, task.usage, sk))
        .into_any_element()
}

fn chip_origin(met: &Met, cell: u8, index: u8) -> (f32, f32) {
    let day = (cell / 3) as f32;
    let session = (cell % 3) as f32;
    let x = met.week_x + TIME_W + GUT + day * (COL + GUT) + 4.;
    let y =
        met.week_y + 30. + GUT + session * (156. + GUT) + 4. + index as f32 * (CHIP_H + CHIP_GAP);
    (x, y)
}

fn popover(
    state: &ScheduledRunsState,
    open: Open,
    sk: &Skin,
    met: &Met,
    board: &Live,
) -> AnyElement {
    let (task_index, piece, left, top) = match open {
        Open::Stack(task) => {
            let slot = stack_tasks()
                .iter()
                .position(|index| *index == task as usize)
                .unwrap_or(0);
            let mut y = met.stack_y + 38.;
            for i in 0..slot {
                y += board.slots[i];
            }
            (task, None, met.stack_x + TILE_X, y + CHIP_H + 6.)
        }
        Open::Chip(task, cell) => {
            let index = board
                .chips
                .iter()
                .filter(|chip| chip.piece.cell == cell)
                .position(|chip| chip.piece.task == task)
                .unwrap_or(0) as u8;
            let (x, y) = chip_origin(met, cell, index);
            let found = board
                .chips
                .iter()
                .find(|chip| chip.piece.task == task && chip.piece.cell == cell)
                .map(|chip| chip.piece);
            (task, found, x, y + CHIP_H + 6.)
        }
    };
    let task = &TASKS[task_index as usize];
    let p = ease_sch((state.motion - state.open_at) / 180.);
    let left = left.min(met.w - 264.).max(0.);
    let session = if let Some(piece) = piece {
        let day = piece.cell as usize / 3;
        let time = piece.cell as usize % 3;
        format!("{} {} · {}", DAYS[day].0, DAYS[day].1, TIMES[time])
    } else {
        "Not scheduled yet".into()
    };
    let needs = if let Some(piece) = piece {
        if piece.parts > 1 {
            format!(
                "Part {} of {} · {}% of the session",
                piece.part, piece.parts, piece.usage
            )
        } else {
            format!("{}% of the session", piece.usage)
        }
    } else if task.usage > LIMIT {
        format!(
            "{}% · split over {} sessions",
            task.usage,
            (task.usage as f32 / LIMIT as f32).ceil() as u16
        )
    } else {
        format!("{}% of a session", task.usage)
    };
    let past = piece.is_some_and(|piece| piece.cell < NOW);
    let hint = if piece.is_none() {
        "Drag it into a session to book it"
    } else if past {
        "This session is over"
    } else {
        "Drag it to another session to move it"
    };
    let mut rows = div()
        .pt(px(8.))
        .w_full()
        .grid()
        .grid_cols_max_content(2)
        .gap_x(px(12.))
        .gap_y(px(4.))
        .text_size(px(12.))
        .line_height(px(16.))
        .border_t(px(0.5))
        .border_color(sk.line);
    let (label, value) = info_pair("Agent", task.agent.name(), sk);
    rows = rows.child(label).child(value);
    let (label, value) = info_pair("Session", &session, sk);
    rows = rows.child(label).child(value);
    for stat in task.stats.iter().take(2) {
        let (label, value) = info_pair(stat.label, &stat.value.to_string(), sk);
        rows = rows.child(label).child(value);
    }
    let (label, value) = info_pair("Needs", &needs, sk);
    rows = rows.child(label).child(value);
    div()
        .absolute()
        .left(px(left))
        .top(px(top - 4. * (1. - p)))
        .w(px(264.))
        .p(px(12.))
        .rounded(px(sk.r_info))
        .flex()
        .flex_col()
        .gap(px(8.))
        .bg(sk.card)
        .shadow(info_shadow(sk.clean))
        .opacity(p.max(0.001))
        .child(
            div()
                .flex()
                .items_center()
                .gap(px(8.))
                .child(mark_box(task.mark, 18., 12., 5., sk))
                .child(
                    div()
                        .text_size(px(13.))
                        .line_height(px(18.))
                        .font_weight(FontWeight::MEDIUM)
                        .text_color(sk.strong)
                        .child(task.title),
                ),
        )
        .child(
            div()
                .text_size(px(12.))
                .line_height(px(17.))
                .text_color(sk.text)
                .whitespace_normal()
                .child(task.detail),
        )
        .child(rows)
        .child(
            div()
                .text_size(px(11.))
                .line_height(px(15.))
                .text_color(sk.faint)
                .child(hint),
        )
        .into_any_element()
}

fn info_pair(label: &str, value: &str, sk: &Skin) -> (AnyElement, AnyElement) {
    (
        div()
            .text_color(sk.muted)
            .whitespace_nowrap()
            .child(label.to_string())
            .into_any_element(),
        div()
            .min_w(px(0.))
            .text_color(sk.ink)
            .font_features(nums())
            .child(value.to_string())
            .into_any_element(),
    )
}

fn inset(spread: f32, color: Hsla) -> BoxShadow {
    BoxShadow::new(px(0.), px(0.), color)
        .spread_radius(px(spread))
        .inset()
}
