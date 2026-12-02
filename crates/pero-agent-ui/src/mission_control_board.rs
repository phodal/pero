//! Fleet, chart, and inbox for Mission Control. The clock lives in `mission_control`.

macro_rules! keep { ($($it:item)*) => { $($it)* }; }
#[rustfmt::skip]
keep! {
use std::f32::consts::{FRAC_PI_2, TAU};

use gpui_kit::prelude::*;
use gpui_kit::*;

use super::gallery::Gallery;
use crate::look::Look;
use super::mission_control::*;

pub(crate) fn fleet_panel(
    state: &MissionControlState, sk: &Skin, cx: &mut Context<Gallery>,
) -> AnyElement {
    let h = card_h(sk.clean);
    let roots = visible_roots(state);
    let open = branch(state, h, stack_h(sk.clean, true));
    let body = open.as_ref().map(|b| b.body).unwrap_or_else(|| list_h(&roots, h, stack_h(sk.clean, false)));
    let sum = summary(state);
    let body = if state.pop.is_some() { body + 150. } else { body };
    let mut panel = div().id("mc-fleet").w(px(PANEL_W)).flex_shrink_0(); panel = panel.rounded(px(if sk.clean { 10. } else { 16. }));
    panel = panel.bg(sk.card).shadow(stroke_shadow(sk.clean));
    panel .child(fleet_bar(state, sk, &sum)) .child(fleet_body(state, sk, &roots, open.as_ref(), h, body, cx)) .into_any_element()
}

fn list_h(roots: &[u8], h: f32, empty: f32) -> f32 {
    if roots.is_empty() {
        empty
    } else {
        roots.len() as f32 * h + (roots.len().saturating_sub(1) as f32) * LIST_GAP
    }
}

fn fleet_bar(state: &MissionControlState, sk: &Skin, sum: &Summary) -> AnyElement {
    let mut bits = div() .ml_auto() .flex() .flex_wrap() .justify_end() .items_center() .gap_x(px(if sk.clean { 10. } else { 12. })) .gap_y(px(4.)) .text_size(px(if sk.clean { 12. } else { 12.5 }))
        .line_height(px(if sk.clean { 16. } else { 18. })) .text_color(sk.muted) .font_features(nums()) .child(sum.head.clone());
    if let Some(running) = &sum.running {
        bits = bits.child(running.clone());
    }
    if let Some(needs) = &sum.needs {
        bits = bits.child(needs.clone());
    }
    bits = bits.child(
        div() .min_w(px(if sk.clean { 44. } else { 46. })) .font_weight(if sk.clean { FontWeight::MEDIUM } else { FontWeight::SEMIBOLD })
            .text_color(shine(sk.ink, state.ms, sum.live)) .font_features(nums()) .child(sum.cost.clone()),
    );
    let mut bar = div() .px(px(16.)) .py(px(14.)) .flex() .items_center() .gap(px(8.));
    bar = if sk.clean {
        bar.shadow(vec![BoxShadow::new(px(0.), px(-0.5), sk.line).inset()])
    } else {
        bar.border_b_1().border_color(sk.line)
    };
    let spark = div().size(px(16.)).flex().items_center().justify_center().flex_shrink_0().child(mark_el(Mark::Spark, 14., sk.accent, 0.));
    bar.child(spark).child(title("Agents", sk, true)).child(bits).into_any_element()
}

fn fleet_body(
    state: &MissionControlState, sk: &Skin, roots: &[u8], open: Option<&Branch>, h: f32, body: f32, cx: &mut Context<Gallery>,
) -> AnyElement {
    let mut list = div().w(px(MAIN_W)).flex().flex_col().gap(px(LIST_GAP)).flex_shrink_0();
    if roots.is_empty() {
        list = list.child(empty_line("No agents at work", sk, true));
    }
    for &id in roots {
        list = list.child(main_card(state, sk, id, h, cx));
    }
    let mut row = div().relative().mx(px(16.)).mt(px(16.)).mb(px(16.)).h(px(body));
    if let Some(branch) = open {
        let links = elbows(state, branch, h, if sk.clean { 21. } else { 26. });
        let sk_link = sk.link;
        let sk_muted = sk.link_muted;
        let sk_card = sk.card;
        let stroke = if sk.clean { 1.5 } else { 1.75 }; row = row.child(
            canvas(
                |_, _, _| {}, move |bounds, _, window, _| paint_links(bounds, &links, sk_link, sk_muted, sk_card, stroke, window),
            ) .absolute() .top_0() .left_0() .w(px(MAIN_W + COL_GAP + SUB_W)) .h(px(body)),
        );
    }
    row = row.child(list);
    if let Some(branch) = open {
        row = row.child(side_col(state, sk, branch, h, cx));
    }
    row.into_any_element()
}

struct Elbow {
    x0: f32, y0: f32, x1: f32, y1: f32, p: f32, muted: bool,
}

fn elbows(state: &MissionControlState, branch: &Branch, h: f32, aim: f32) -> Vec<Elbow> {
    let y0 = branch.index as f32 * (h + LIST_GAP) + h / 2.;
    let n = branch.kids.len(); branch .kids .iter() .enumerate() .map(|(k, &id)| {
            let y1 = branch.top + k as f32 * (h + KID_GAP) + aim;
            let muted = state.hover.is_some_and(|hover| !on_path(id, hover));
            Elbow { x0: MAIN_W, y0, x1: MAIN_W + COL_GAP, y1, p: link_in(state, k, n), muted }
        }) .collect()
}

fn side_col(
    state: &MissionControlState, sk: &Skin, branch: &Branch, h: f32, cx: &mut Context<Gallery>,
) -> AnyElement {
    let n = branch.kids.len();
    let mut col = div() .absolute() .left(px(MAIN_W + COL_GAP)) .top(px(branch.top)) .w(px(SUB_W)) .flex() .flex_col() .gap(px(KID_GAP));
    if branch.kids.is_empty() {
        col = col.child(empty_line("No sub-agents yet", sk, false));
    }
    for (k, &id) in branch.kids.iter().enumerate() {
        col = col.child(sub_card(state, sk, id, k, n, h, cx));
    }
    if !state.leaving {
        if let Some(id) = state.pop {
            if let Some(k) = branch.kids.iter().position(|&kid| kid == id) {
                col = col.child(pop(state, sk, id, k, h, cx));
            }
        }
    }
    col.into_any_element()
}

fn empty_line(text: &'static str, sk: &Skin, none: bool) -> AnyElement {
    let size = px(if sk.clean { 12. } else { 12.5 });
    let line = px(if sk.clean { 16. } else { 17. });
    if none {
        let mut el = div().w_full().py(px(28.)).px(px(12.)).text_center().text_size(size).line_height(line).text_color(sk.muted)
            .rounded(px(if sk.clean { 10. } else { 16. }));
        el = if sk.clean {
            el.shadow(vec![BoxShadow::new(px(0.), px(0.), sk.line).spread_radius(px(0.5)).inset()])
        } else {
            el.bg(sk.track)
        };
        el.child(text).into_any_element()
    } else {
        div().w_full().py(px(10.)).px(px(if sk.clean { 2. } else { 4. })).text_size(size).line_height(line).text_color(sk.muted).child(text).into_any_element()
    }
}

fn main_card(
    state: &MissionControlState, sk: &Skin, id: u8, h: f32, cx: &mut Context<Gallery>,
) -> AnyElement {
    let faded = state.hover.is_some_and(|hover| !on_path(id, hover));
    let dim = state.goal.is_some() && state.goal != Some(id);
    let alpha = if faded || dim { 0.5 } else { 1. };
    let mut card = div().id(format!("mc-agent-{id}")).w(px(MAIN_W)).h(px(h)).opacity(alpha);
    card = card.cursor_pointer().on_click(cx.listener(move |g, _, _, cx| {
        g.mission_control.pick(id); cx.notify();
    }));
    if dim && !faded {
        card = card.hover(|el| el.opacity(0.85));
    }
    card.child(face(state, sk, id, true, h, cx)).into_any_element()
}

fn sub_card(
    state: &MissionControlState, sk: &Skin, id: u8, index: usize, kids: usize, h: f32, cx: &mut Context<Gallery>,
) -> AnyElement {
    let status = state.status[id as usize];
    let ask = matches!(status, Status::Waiting | Status::Failed);
    let mut alpha = child_in(state, index, kids).max(0.02);
    if state.hover.is_some_and(|hover| !on_path(id, hover)) {
        alpha *= 0.5;
    }
    let mut card = div().id(format!("mc-sub-{id}")).w(px(SUB_W)).h(px(h)).opacity(alpha);
    if ask {
        card = card.cursor_pointer().on_click(cx.listener(move |g, _, _, cx| {
            g.mission_control.toggle_pop(id); cx.notify();
        }));
    }
    card.child(face(state, sk, id, false, h, cx)).into_any_element()
}

fn face(
    state: &MissionControlState, sk: &Skin, id: u8, main: bool, h: f32, cx: &mut Context<Gallery>,
) -> AnyElement {
    let node = node(id);
    let status = state.status[id as usize];
    let kids = visible_kids(state, id);
    let live = live_here(state, id);
    let mut top = div().flex().items_center().gap(px(8.)).min_w(px(0.)); top = top.child(avatar(node.face, sk));
    top = top.child(who(node.name, node.model, sk)); top = top.child(status_pill(status, sk, spin_phase(state.ms)));
    let mut task = div().flex().items_center().gap(px(6.)).min_w(px(0.));
    if !node.tools.is_empty() {
        task = task.child(tools(node.tools, sk));
    }
    task = task.child(
        div() .flex_1() .min_w(px(0.)) .text_size(px(if sk.clean { 12. } else { 12.5 })) .line_height(px(if sk.clean { 16. } else { 17. })) .text_color(sk.text)
            .whitespace_nowrap() .text_ellipsis() .child(node.task),
    );
    let ask = !main && matches!(state.status[id as usize], Status::Waiting | Status::Failed);
    let popped = ask && state.pop == Some(id);
    let lift = lift_shadow(sk.clean);
    let mut inner = div().flex().flex_col().gap(px(6.)).px(px(10.)).bg(sk.card).child(top).child(task);
    let foot = if main {
        main_foot(state, sk, id, &kids, live)
    } else {
        sub_meta(state, sk, id, live, cx)
    };
    let mut shell = div().h(px(h)).w_full().overflow_hidden().flex().flex_col();
    if sk.clean {
        inner = inner.pt(px(10.));
        shell = shell.rounded(px(if main { 10. } else { 8. })).bg(sk.card).pb(px(8.)).shadow(if popped { lift.clone() } else { card_shadow(true) });
        if main || ask {
            shell = shell.hover(move |el| el.shadow(lift));
        }
        shell.child(inner).child(foot).into_any_element()
    } else {
        inner = inner.pt(px(9.)).pb(px(10.)).rounded(px(12.)).shadow(if popped { lift.clone() } else { card_shadow(false) });
        if main || ask {
            inner = inner.hover(move |el| el.shadow(lift));
        }
        shell.p(px(4.)).rounded(px(16.)).bg(sk.track).child(inner).child(foot).into_any_element()
    }
}

fn who(name: &'static str, model: &'static str, sk: &Skin) -> AnyElement {
    div() .flex_1() .min_w(px(0.)) .flex() .flex_col() .child(
            div() .text_size(px(13.)) .line_height(px(if sk.clean { 16. } else { 17. })) .font_weight(if sk.clean { FontWeight::MEDIUM } else { FontWeight::SEMIBOLD })
                .text_color(if sk.clean { sk.strong } else { sk.ink }) .whitespace_nowrap() .text_ellipsis() .child(name),
        ) .child(
            div() .text_size(px(if sk.clean { 11. } else { 11.5 })) .line_height(px(if sk.clean { 14. } else { 15. })) .text_color(sk.muted) .whitespace_nowrap()
                .text_ellipsis() .child(model),
        ) .into_any_element()
}

fn main_foot(
    state: &MissionControlState, sk: &Skin, id: u8, kids: &[u8], live: bool,
) -> AnyElement {
    let mut say_row = div() .flex() .items_center() .gap(px(5.)) .min_w(px(0.)) .text_size(px(if sk.clean { 11. } else { 12. })) .line_height(px(16.)) .font_weight(FontWeight::MEDIUM)
        .text_color(sk.muted);
    if let Some(ratio) = ring_ratio(state, id) {
        say_row = say_row.child(ring(ratio, sk.muted, state.ms));
    }
    say_row = say_row.child(
        div() .min_w(px(0.)) .whitespace_nowrap() .text_ellipsis() .child(say(state, kids)),
    );
    let mut foot = div().h(px(if sk.clean { 20. } else { 30. })).flex().items_center().gap(px(8.));
    foot = if sk.clean { foot.mt(px(6.)).px(px(10.)) } else { foot.pl(px(8.)).pr(px(6.)) };
    foot.child(say_row).child(cost_line(state, sk, id, live)).into_any_element()
}

fn sub_meta(
    state: &MissionControlState, sk: &Skin, id: u8, live: bool, cx: &mut Context<Gallery>,
) -> AnyElement {
    let status = state.status[id as usize];
    let mut row = div().h(px(if sk.clean { 20. } else { 30. })).flex().items_center().gap(px(8.)).child(cost_line(state, sk, id, live));
    row = if sk.clean { row.mt(px(6.)).px(px(10.)) } else { row.pl(px(8.)).pr(px(4.)) };
    if matches!(status, Status::Waiting | Status::Failed) {
        let label = if status == Status::Waiting { "Answer" } else { "Resolve" }; row = row.child(review_btn(id, label, sk, cx));
    }
    row.into_any_element()
}

fn cost_line(state: &MissionControlState, sk: &Skin, id: u8, live: bool) -> AnyElement {
    div() .ml_auto() .flex() .items_center() .flex_shrink_0() .text_size(px(if sk.clean { 11. } else { 12. })) .line_height(px(16.))
        .font_weight(if sk.clean { FontWeight::MEDIUM } else { FontWeight::SEMIBOLD })
        .text_color(shine(sk.ink, state.ms, live)) .font_features(nums()) .whitespace_nowrap() .child(money(tree_cost(state, id))) .child(
            div() .font_weight(FontWeight::NORMAL) .text_color(sk.muted) .child(format!(" · {}", fleet_time(state, id))),
        ) .into_any_element()
}

fn live_here(state: &MissionControlState, i: u8) -> bool {
    state.status[i as usize] == Status::Running
        || visible_kids(state, i).iter().any(|&k| live_here(state, k))
}

fn review_btn(
    id: u8, label: &'static str, sk: &Skin, cx: &mut Context<Gallery>,
) -> AnyElement {
    let h = if sk.clean { 20. } else { 22. };
    let chip = sk.chip;
    let mut btn = div() .id(format!("mc-review-{id}")) .ml_auto() .h(px(h)) .px(px(if sk.clean { 8. } else { 9. })) .rounded(px(if sk.clean { 5. } else { 999. })) .flex()
        .items_center() .bg(sk.card) .text_size(px(if sk.clean { 11. } else { 12. })) .line_height(px(h))
        .font_weight(FontWeight::MEDIUM) .text_color(sk.ink) .cursor_pointer() .hover(move |el| el.bg(chip));
    btn = if sk.clean { btn.mr(px(-2.)).shadow(card_shadow(true)) } else { btn.shadow(stroke_shadow(false)) };
    btn.on_click(cx.listener(move |g, _, _, cx| {
            cx.stop_propagation(); g.mission_control.toggle_pop(id); cx.notify();
        })) .child(label) .into_any_element()
}

fn status_pill(status: Status, sk: &Skin, phase: f32) -> AnyElement {
    let (bg, fg) = tone(status, sk);
    let h = if sk.clean { 18. } else { 20. };
    let mark = match status {
        Status::Running => Mark::Spin, Status::Waiting => Mark::Clock, Status::Done => Mark::Check, Status::Failed => Mark::Alert,
    };
    div() .h(px(h)) .pl(px(if sk.clean { 4. } else { 5. })) .pr(px(if sk.clean { 6. } else { 7. })) .rounded(px(if sk.clean { 4. } else { 999. })) .flex()
        .flex_shrink_0() .items_center() .gap(px(if sk.clean { 4. } else { 3. })) .bg(bg) .text_size(px(11.)) .line_height(px(h)) .font_weight(FontWeight::MEDIUM)
        .text_color(fg) .whitespace_nowrap() .child(mark_el(mark, 12., fg, phase)) .child(status_word(status)) .into_any_element()
}

fn tone(status: Status, sk: &Skin) -> (Hsla, Hsla) {
    match status {
        Status::Running => (sk.brand_bg, sk.brand_fg), Status::Waiting => (sk.warn_bg, sk.warn_fg), Status::Done => (sk.ok_bg, sk.ok_fg),
        Status::Failed => (sk.danger_bg, sk.danger_fg),
    }
}

fn avatar(logo: Logo, sk: &Skin) -> AnyElement {
    let s = if sk.clean { 22. } else { 24. };
    let glyph = if sk.clean { 13. } else { 14. };
    div() .size(px(s)) .rounded(px(if sk.clean { 6. } else { 8. })) .flex() .flex_shrink_0() .items_center() .justify_center() .overflow_hidden() .bg(sk.card)
        .shadow(mark_shadow(sk.clean)) .child(logo_el(logo, glyph)) .into_any_element()
}

fn tools(logos: &[Logo], sk: &Skin) -> AnyElement {
    let s = if sk.clean { 16. } else { 17. };
    let mut row = div().flex().flex_shrink_0();
    for (i, logo) in logos.iter().enumerate() {
        let mut tile = div().size(px(s)).rounded(px(if sk.clean { 4. } else { 5. }));
        tile = tile.flex().items_center().justify_center().overflow_hidden().bg(sk.card).shadow(mark_shadow(sk.clean));
        if i > 0 {
            tile = tile.ml(px(if sk.clean { -4. } else { -5. }));
        }
        row = row.child(tile.child(logo_el(*logo, 10.)));
    }
    row.into_any_element()
}

fn pop(
    state: &MissionControlState, sk: &Skin, id: u8, index: usize, h: f32, cx: &mut Context<Gallery>,
) -> AnyElement {
    let p = pop_in(state).max(0.02);
    let status = state.status[id as usize];
    let waiting = status == Status::Waiting;
    let label = if waiting { "Needs your answer" } else { "Failed" };
    let text = blame(state, id);
    let y = index as f32 * (h + KID_GAP) + h + 6. - (1. - p) * 4.;
    let mut actions = div().mt(px(10.)).flex().justify_end().gap(px(6.));
    if waiting {
        actions = actions.child(act_btn(id, Act::Reject, "Reject", false, sk, cx));
        actions = actions.child(act_btn(id, Act::Approve, "Approve", true, sk, cx));
    } else {
        actions = actions.child(act_btn(id, Act::Dismiss, "Dismiss", false, sk, cx));
        actions = actions.child(act_btn(id, Act::Retry, "Retry", true, sk, cx));
    }
    div() .absolute() .left(px(0.)) .top(px(y)) .w(px(if sk.clean { 312. } else { 320. })) .rounded(px(if sk.clean { 10. } else { 16. })) .bg(sk.card)
        .shadow(pop_shadow(sk.clean)) .opacity(p) .pt(px(if sk.clean { 10. } else { 12. })) .px(px(if sk.clean { 12. } else { 14. })) .pb(px(if sk.clean { 14. } else { 16. })) .child(
            div() .text_size(px(if sk.clean { 12. } else { 13. })) .line_height(px(if sk.clean { 16. } else { 17. }))
                .font_weight(if sk.clean { FontWeight::MEDIUM } else { FontWeight::SEMIBOLD }) .text_color(sk.ink) .child(label),
        ) .child(
            div() .mt(px(4.)) .text_size(px(if sk.clean { 12. } else { 12.5 })) .line_height(px(if sk.clean { 16. } else { 17. })) .text_color(sk.text) .whitespace_normal() .child(text),
        ) .child(actions) .into_any_element()
}

fn pop_shadow(clean: bool) -> Vec<BoxShadow> {
    if clean {
        vec![
            shade(0., 0., 0., 0.5, 0x00000014), shade(0., 12., 28., -10., 0x0000002e), shade(0., 1., 2., 0., 0x0000000d),
        ]
    } else {
        vec![shade(0., 0., 0., 1., 0xecececff), shade(0., 16., 32., -12., 0x00000033)]
    }
}

fn act_btn(
    id: u8, act: Act, label: &'static str, primary: bool, sk: &Skin, cx: &mut Context<Gallery>,
) -> AnyElement {
    let h = if sk.clean { 20. } else { 22. };
    let name = match act {
        Act::Approve => "approve", Act::Reject => "reject", Act::Retry => "retry", Act::Dismiss => "dismiss",
    };
    let mut btn = div().id(format!("mc-act-{id}-{name}")); btn = btn.h(px(h)).px(px(if sk.clean { 8. } else { 9. }));
    btn = btn.rounded(px(if sk.clean { 5. } else { 999. })); btn = btn.flex().items_center().cursor_pointer();
    btn = btn.text_size(px(if sk.clean { 11. } else { 12. })); btn = btn.line_height(px(h)).font_weight(FontWeight::MEDIUM);
    if primary {
        btn = btn.bg(sk.solid).text_color(sk.on_solid).hover(|el| el.opacity(0.88));
    } else {
        let chip = sk.chip; btn = btn.bg(sk.card).text_color(sk.ink).shadow(if sk.clean { card_shadow(true) } else { stroke_shadow(false) }); btn = btn.hover(move |el| el.bg(chip));
    }
    btn.on_click(cx.listener(move |g, _, _, cx| {
        cx.stop_propagation(); g.mission_control.act(id, act); cx.notify();
    })) .child(label) .into_any_element()
}

pub(crate) fn inbox_panel(
    state: &MissionControlState, sk: &Skin, min_h: f32, cx: &mut Context<Gallery>,
) -> AnyElement {
    let tasks = inbox_tasks(state);
    let hi = state.hover.filter(|id| tasks.contains(id));
    let ink = if sk.clean { hue(0x1c1c1fff) } else { sk.ink };
    let text = if sk.clean { hue(0x55555cff) } else { sk.text };
    let muted = if sk.clean { hue(0x8e8e96ff) } else { sk.muted };
    let mut cards = div().flex().flex_col().gap(px(if sk.clean { 6. } else { 4. }));
    if tasks.is_empty() {
        let mut empty = div().pt(px(18.)).pb(px(20.)).w_full().text_center().text_size(px(if sk.clean { 12.5 } else { 13. }))
            .text_color(if sk.clean { hue(0xb4b4bbff) } else { muted });
        if !sk.clean {
            empty = empty.rounded(px(16.)).shadow(vec![BoxShadow::new(px(0.), px(0.), hue(0xe6e6e6ff)).spread_radius(px(1.)).inset()]);
        }
        cards = cards.child(empty.child("Nothing here"));
    }
    for id in tasks {
        cards = cards.child(inbox_card(state, sk, id, hi, ink, text, muted, cx));
    }
    let lane = if sk.clean { sk.lane } else { sk.track };
    div() .id("mc-inbox") .w(px(ROOT_W - PANEL_W - 16.)) .min_h(px(min_h)) .flex_shrink_0() .rounded(px(if sk.clean { 14. } else { 20. })) .bg(lane) .p(px(4.)) .flex()
        .flex_col() .child(lane_head(state, sk, ink, muted)) .child(cards) .into_any_element()
}

fn inbox_tasks(state: &MissionControlState) -> Vec<u8> {
    (0..7u8) .filter(|&i| {
            matches!(state.status[i as usize], Status::Waiting | Status::Failed)
                && match state.filter {
                    Filter::All => true, Filter::Running => false, Filter::Needs => true,
                    Filter::Failed => state.status[i as usize] == Status::Failed,
                }
        }) .collect()
}

fn lane_head(state: &MissionControlState, sk: &Skin, ink: Hsla, muted: Hsla) -> AnyElement {
    let n = inbox_tasks(state).len();
    let name = if sk.clean { "NEEDS YOU" } else { "Needs you" };
    let head_h = if sk.clean { 34. } else { 32. };
    let mut head = div().h(px(head_h)).flex().items_center();
    head = if sk.clean { head.pl(px(10.)).pr(px(8.)) } else { head.px(px(10.)).gap(px(8.)) };
    let spark = mark_el(Mark::Spark, 14., if sk.clean { hue(0x4fb0feff).opacity(0.7) } else { sk.amber }, 0.);
    head = if sk.clean {
        head.child(div().w(px(20.)).flex().items_center().child(spark))
    } else {
        head.child(spark)
    };
    let mut label = div().text_size(px(if sk.clean { 11. } else { 13. })).line_height(px(head_h)).font_weight(if sk.clean { FontWeight::MEDIUM } else { FontWeight::SEMIBOLD })
        .text_color(if sk.clean { muted } else { ink }).child(name);
    if sk.clean {
        label = label.flex_1().text_center();
    }
    let count_h = if sk.clean { 18. } else { 20. };
    let mut count = div().h(px(count_h)).min_w(px(20.)).px(px(if sk.clean { 5. } else { 6. })).rounded(px(if sk.clean { 6. } else { 999. })).flex().items_center().justify_center()
        .text_size(px(if sk.clean { 11. } else { 11.5 })).line_height(px(count_h)).font_weight(FontWeight::MEDIUM).font_features(nums()).child(n.to_string());
    count = if sk.clean {
        count.bg(hue(0xa651f00f)).text_color(hue(0x55555cff))
    } else {
        count.bg(sk.card).text_color(sk.text).shadow(vec![shade(0., 0., 0., 1., 0xecececff)])
    };
    head.child(label).child(count).into_any_element()
}

fn inbox_card(
    state: &MissionControlState, sk: &Skin, id: u8, hi: Option<u8>, ink: Hsla, text: Hsla, muted: Hsla, cx: &mut Context<Gallery>,
) -> AnyElement {
    let node = node(id);
    let status = state.status[id as usize];
    let waiting = status == Status::Waiting;
    let faded = hi.is_some() && hi != Some(id);
    let open = state.inbox == Some(id);
    let fold = if open { fold_in(state) } else { 0. };
    let lift = inbox_lift(sk.clean);
    let mut card = div().id(format!("mc-inbox-{id}")).rounded(px(if sk.clean { 10. } else { 16. }));
    card = card.bg(sk.card).shadow(inbox_rest(sk.clean)).overflow_hidden();
    if faded {
        card = card.opacity(0.4);
    }
    card = card.hover(move |el| el.shadow(lift.clone()));
    let main = div() .id(format!("mc-inbox-main-{id}")) .px(px(12.)) .py(px(10.)) .flex() .flex_col() .gap(px(4.)) .cursor_pointer()
        .on_click(cx.listener(move |g, _, _, cx| {
            g.mission_control.toggle_inbox(id); cx.notify();
        })) .child(inbox_title(node.task, ink, if waiting { sk.amber } else { hue(0xf04438ff) }, sk)) .child(inbox_desc(blame(state, id), text, sk)) .child(inbox_foot(state, sk, id, waiting, text));
    card.child(main).child(inbox_fold(state, sk, id, fold, muted, cx)).into_any_element()
}

fn inbox_title(task: &'static str, ink: Hsla, spark: Hsla, sk: &Skin) -> AnyElement {
    let mark = div().w(px(16.)).h(px(20.)).flex().flex_shrink_0().items_center().justify_center().child(mark_el(Mark::Spark, 14., spark, 0.));
    div() .flex() .items_start() .gap(px(10.)) .min_w(px(0.)) .child(mark) .child(
            div() .flex_1() .min_w(px(0.)) .text_size(px(13.)) .line_height(px(18.)) .font_weight(if sk.clean { FontWeight::MEDIUM } else { FontWeight::SEMIBOLD })
                .text_color(ink) .whitespace_nowrap() .text_ellipsis() .child(task),
        ) .into_any_element()
}

fn inbox_desc(text: &'static str, color: Hsla, sk: &Skin) -> AnyElement {
    div() .pl(px(26.)) .text_size(px(if sk.clean { 12. } else { 12.5 })) .line_height(px(if sk.clean { 16. } else { 17. })) .text_color(color) .whitespace_normal()
        .child(text) .into_any_element()
}

fn inbox_foot(
    state: &MissionControlState, sk: &Skin, id: u8, waiting: bool, text: Hsla,
) -> AnyElement {
    let word = if waiting { "Waiting for you ·" } else { "Failed" };
    let mut row = div().pl(px(26.)).mt(px(2.)).flex().items_center();
    if sk.clean {
        let color = if waiting { sk.amber } else { hue(0xf04438ff) };
        let icon = if waiting { Mark::Clock } else { Mark::Alert };
        row = row.gap(px(8.)).text_size(px(12.5)).line_height(px(16.)).text_color(text).child(mark_el(icon, 12., color, spin_phase(state.ms))).child(word);
        if waiting {
            row = row.child(
                div() .font_features(nums()) .child(inbox_time(state, id)),
            );
        }
    } else {
        let (bg, fg) = if waiting { (sk.warn_bg, sk.warn_fg) } else { (sk.danger_bg, sk.danger_fg) };
        row = row.gap(px(10.));
        let mut pill = div().h(px(24.)).pl(px(8.)).pr(px(10.)).rounded(px(999.)); pill = pill.flex().items_center().gap(px(6.)).bg(bg).text_color(fg);
        pill = pill.text_size(px(12.5)).line_height(px(24.)).font_weight(FontWeight::MEDIUM);
        pill = pill.child(mark_el(if waiting { Mark::Clock } else { Mark::Alert }, 12., fg, 0.)); pill = pill.child(word);
        if waiting {
            pill = pill.child(div().font_features(nums()).child(inbox_time(state, id)));
        }
        row = row.child(pill);
    }
    row.into_any_element()
}

fn inbox_fold(
    state: &MissionControlState, sk: &Skin, id: u8, fold: f32, muted: Hsla, cx: &mut Context<Gallery>,
) -> AnyElement {
    let status = state.status[id as usize];
    let name = node(id).name;
    let who = if status == Status::Waiting {
        format!("Asked by {name}")
    } else {
        format!("Stopped in {name}")
    };
    let mut actions = div().flex().flex_shrink_0().gap(px(6.));
    if status == Status::Waiting {
        actions = actions.child(in_btn(id, Act::Reject, "Reject", false, sk, cx));
        actions = actions.child(in_btn(id, Act::Approve, "Approve", true, sk, cx));
    } else {
        actions = actions.child(in_btn(id, Act::Retry, "Retry", true, sk, cx));
    }
    div() .h(px(48. * fold)) .opacity(fold.max(0.001)) .overflow_hidden() .child(
            div() .mx(px(10.)) .mb(px(10.)) .h(px(38.)) .pl(px(10.)).pr(px(6.)) .rounded(px(8.)) .bg(sk.track) .flex() .items_center() .gap(px(10.)) .child(
                    div() .flex_1() .min_w(px(0.)) .text_size(px(if sk.clean { 12. } else { 12.5 })) .font_weight(if sk.clean { FontWeight::NORMAL } else { FontWeight::MEDIUM })
                        .text_color(muted) .whitespace_nowrap() .text_ellipsis() .child(who),
                ) .child(actions),
        ) .into_any_element()
}

fn in_btn(
    id: u8, act: Act, label: &'static str, primary: bool, sk: &Skin, cx: &mut Context<Gallery>,
) -> AnyElement {
    let name = match act {
        Act::Approve => "approve", Act::Reject => "reject", Act::Retry => "retry", Act::Dismiss => "dismiss",
    };
    let ink = if sk.clean { hue(0x1c1c1fff) } else { sk.solid };
    let mut btn = div().id(format!("mc-in-{id}-{name}")).h(px(26.)).px(px(10.)); btn = btn.rounded(px(if sk.clean { 8. } else { 10. }));
    btn = btn.flex().items_center().cursor_pointer(); btn = btn.text_size(px(12.)).line_height(px(26.)).font_weight(FontWeight::MEDIUM);
    if primary {
        btn = btn.bg(ink).text_color(if sk.clean { hue(0xffffffff) } else { sk.on_solid });
        btn = if sk.clean {
            let hover = hue(0x33333aff); btn.hover(move |el| el.bg(hover))
        } else {
            btn.hover(|el| el.opacity(0.88))
        };
    } else if sk.clean {
        btn = btn.bg(sk.card).text_color(ink).shadow(vec![shade(0., 0., 0., 1., 0xe9e9ecff).inset()]); btn = btn.hover(|el| el.bg(hue(0xf4f4f5ff)));
    } else {
        btn = btn.bg(sk.card).text_color(sk.ink).shadow(stroke_shadow(false)); btn = btn.hover(|el| el.bg(hue(0xf5f5f5ff)));
    }
    btn.on_click(cx.listener(move |g, _, _, cx| {
        cx.stop_propagation(); g.mission_control.act(id, act); cx.notify();
    })) .child(label) .into_any_element()
}

fn inbox_rest(clean: bool) -> Vec<BoxShadow> {
    if clean {
        vec![shade(0., 0., 0., 1., 0xe9e9ecff), shade(0., 1., 2., 0., 0xa651f00a)]
    } else {
        stroke_shadow(false)
    }
}

fn inbox_lift(clean: bool) -> Vec<BoxShadow> {
    if clean {
        vec![shade(0., 0., 0., 1., 0xdcdce1ff), shade(0., 4., 14., -6., 0xa651f01f)]
    } else {
        vec![shade(0., 0., 0., 1., 0xe0e0e0ff), shade(0., 6., 16., -8., 0x00000024)]
    }
}

fn ring(ratio: f32, color: Hsla, ms: u32) -> AnyElement {
    let shown = ratio * ease((ms as f32 / 600.).min(1.)); canvas(
        |_, _, _| {}, move |bounds, _, window, _| paint_ring(bounds, shown, color, window),
    ) .size(px(10.)) .flex_shrink_0() .into_any_element()
}

#[derive(Clone, Copy)] enum Mark {
    Spark, Spin, Clock, Check, Alert,
}

fn mark_el(mark: Mark, size: f32, color: Hsla, phase: f32) -> AnyElement {
    canvas(
        |_, _, _| {}, move |bounds, _, window, _| paint_mark(mark, bounds, color, phase, window),
    ) .size(px(size)) .flex_shrink_0() .into_any_element()
}

fn logo_el(logo: Logo, size: f32) -> AnyElement {
    canvas(
        |_, _, _| {}, move |bounds, _, window, _| paint_logo(logo, bounds, window),
    ) .size(px(size)) .into_any_element()
}

struct Map {
    ox: f32, oy: f32, s: f32,
}

impl Map {
    fn new(bounds: Bounds<Pixels>, vb: f32) -> Self {
        Self {
            ox: bounds.origin.x.as_f32(), oy: bounds.origin.y.as_f32(), s: bounds.size.width.as_f32() / vb.max(0.001),
        }
    }
    fn p(&self, x: f32, y: f32) -> Point<Pixels> {
        point(px(self.ox + x * self.s), px(self.oy + y * self.s))
    }
    fn r(&self, v: f32) -> f32 {
        v * self.s
    }
}

fn paint(path: PathBuilder, color: Hsla, window: &mut Window) {
    if let Ok(path) = path.build() {
        window.paint_path(path, color);
    }
}

fn arc_span(path: &mut PathBuilder, c: Point<Pixels>, r: f32, a0: f32, a1: f32) {
    let sweep = a1 - a0;
    if r <= 0. || sweep.abs() < 0.01 {
        return;
    }
    let steps = ((sweep.abs() / FRAC_PI_2).ceil() as i32).clamp(1, 8);
    let da = sweep / steps as f32; path.move_to(point(c.x + px(r * a0.cos()), c.y + px(r * a0.sin())));
    let mut a = a0;
    for _ in 0..steps {
        let a2 = a + da; path.arc_to(
            point(px(r), px(r)), px(0.), da.abs() > FRAC_PI_2, da > 0., point(c.x + px(r * a2.cos()), c.y + px(r * a2.sin())),
        ); a = a2;
    }
}

fn disc(window: &mut Window, c: Point<Pixels>, r: f32, color: Hsla) {
    if r <= 0.2 {
        return;
    }
    let mut path = PathBuilder::fill(); arc_span(&mut path, c, r, 0., TAU - 0.02); path.close(); paint(path, color, window);
}

fn stroke_xy(window: &mut Window, map: &Map, pts: &[(f32, f32)], width: f32, color: Hsla) {
    let mut path = PathBuilder::stroke(px(map.r(width)));
    for (i, (x, y)) in pts.iter().enumerate() {
        if i == 0 {
            path.move_to(map.p(*x, *y));
        } else {
            path.line_to(map.p(*x, *y));
        }
    }
    paint(path, color, window);
}

fn paint_mark(mark: Mark, bounds: Bounds<Pixels>, color: Hsla, phase: f32, window: &mut Window) {
    let map = Map::new(bounds, 24.);
    let c = map.p(12., 12.);
    match mark {
        Mark::Spark => {
            let mut path = PathBuilder::fill(); path.move_to(map.p(12., 2.)); path.line_to(map.p(14.2, 9.8)); path.line_to(map.p(22., 12.));
            path.line_to(map.p(14.2, 14.2)); path.line_to(map.p(12., 22.)); path.line_to(map.p(9.8, 14.2)); path.line_to(map.p(2., 12.));
            path.line_to(map.p(9.8, 9.8)); path.close(); paint(path, color, window);
        }
        Mark::Spin => {
            let mut track = PathBuilder::stroke(px(map.r(2.5))); arc_span(&mut track, c, map.r(8.5), 0., TAU - 0.02);
            paint(track, color.opacity(0.25), window);
            let a = phase * TAU;
            let mut arm = PathBuilder::stroke(px(map.r(2.5))); arc_span(&mut arm, c, map.r(8.5), -FRAC_PI_2 + a, a); paint(arm, color, window);
        }
        Mark::Clock => {
            let mut ring = PathBuilder::stroke(px(map.r(2.))); arc_span(&mut ring, c, map.r(10.), 0., TAU - 0.02); paint(ring, color, window);
            stroke_xy(window, &map, &[(12., 7.5), (12., 12.), (14.5, 14.5)], 2., color);
        }
        Mark::Check => stroke_xy(window, &map, &[(5., 14.), (8.5, 17.5), (19., 6.5)], 2.4, color), Mark::Alert => {
            stroke_xy(window, &map, &[(12., 4.), (21., 20.), (3., 20.), (12., 4.)], 2., color);
            stroke_xy(window, &map, &[(12., 9.), (12., 13.)], 2.2, color); disc(window, map.p(12., 17.), map.r(1.3), color);
        }
    }
}

fn paint_ring(bounds: Bounds<Pixels>, ratio: f32, color: Hsla, window: &mut Window) {
    let map = Map::new(bounds, 12.);
    let c = map.p(6., 6.);
    let mut edge = PathBuilder::stroke(px(map.r(1.5))); arc_span(&mut edge, c, map.r(5.25), 0., TAU - 0.02); paint(edge, color, window);
    if ratio > 0.02 {
        let mut pie = PathBuilder::fill(); pie.move_to(c); arc_span(&mut pie, c, map.r(3.5), -FRAC_PI_2, -FRAC_PI_2 + TAU * ratio.min(0.999));
        pie.close(); paint(pie, color, window);
    }
}

fn paint_logo(logo: Logo, bounds: Bounds<Pixels>, window: &mut Window) {
    let map = Map::new(bounds, 24.);
    let c = map.p(12., 12.);
    let ink = hue(0x111111ff);
    match logo {
        Logo::Claude => paint_mark(Mark::Spark, bounds, hue(0xd97757ff), 0., window),
        Logo::OpenAi => for i in 0..6 {
            let a = i as f32 * TAU / 6. - FRAC_PI_2;
            disc(window, point(c.x + px(map.r(4.2) * a.cos()), c.y + px(map.r(4.2) * a.sin())), map.r(3.1), ink);
        },
        Logo::Gemini => { disc(window, c, map.r(7.), hue(0x1c69ffff)); disc(window, map.p(14., 10.), map.r(4.), hue(0xb04dffff)); }
        Logo::Slack => {
            disc(window, map.p(8., 8.), map.r(3.2), hue(0x36c5f0ff)); disc(window, map.p(16., 8.), map.r(3.2), hue(0x2eb67dff));
            disc(window, map.p(8., 16.), map.r(3.2), hue(0xecb22eff)); disc(window, map.p(16., 16.), map.r(3.2), hue(0xe01e5aff));
        }
        Logo::Notion => {
            stroke_xy(window, &map, &[(7., 4.), (7., 20.)], 2.2, ink); stroke_xy(window, &map, &[(17., 4.), (17., 20.)], 2.2, ink); stroke_xy(window, &map, &[(7., 4.), (17., 20.)], 2.2, ink);
        }
        Logo::Figma => for (x, y, col) in [(8., 7., 0xf24e1eff), (16., 7., 0xff7262ff), (8., 15., 0xa259ffff), (16., 15., 0x1abcfeff), (12., 19., 0x0acf83ff)] {
            disc(window, map.p(x, y), map.r(3.2), hue(col));
        },
        Logo::HubSpot => { disc(window, c, map.r(8.), hue(0xff7a59ff)); disc(window, map.p(12., 13.), map.r(2.4), hue(0xffffffff)); }
        Logo::Stripe => { disc(window, c, map.r(8.), hue(0x635bffff)); stroke_xy(window, &map, &[(8., 14.), (12., 8.), (16., 14.)], 1.6, hue(0xffffffff)); }
        Logo::GitHub => disc(window, c, map.r(8.), hue(0x181717ff)),
    }
}

fn paint_links(bounds: Bounds<Pixels>, links: &[Elbow], hot: Hsla, muted: Hsla, fill: Hsla, stroke: f32, window: &mut Window) {
    for link in links {
        if link.p < 0.02 { continue; }
        let color = if link.muted { muted } else { hot }; paint_elbow(bounds.origin, link, color, stroke, window);
        if link.p > 0.85 {
            let c = point(bounds.origin.x + px(link.x0), bounds.origin.y + px(link.y0)); disc(window, c, 3.25, fill);
            let mut edge = PathBuilder::stroke(px(stroke)); arc_span(&mut edge, c, 3.25, 0., TAU - 0.02); paint(edge, color, window);
        }
    }
}

fn paint_elbow(origin: Point<Pixels>, link: &Elbow, color: Hsla, stroke: f32, window: &mut Window) {
    let pts = elbow_pts(link.x0, link.y0, link.x1, link.y1);
    let n = pts.len() - 1;
    let mut total = 0.;
    let mut lens = [0.; 16];
    for i in 0..n {
        lens[i] = (pts[i + 1].0 - pts[i].0).hypot(pts[i + 1].1 - pts[i].1); total += lens[i];
    }
    let mut remain = total * link.p;
    let mut path = PathBuilder::stroke(px(stroke));
    let at = |x: f32, y: f32| point(origin.x + px(x), origin.y + px(y)); path.move_to(at(pts[0].0, pts[0].1));
    for i in 0..n {
        if remain <= 0. { break; }
        let t = (remain / lens[i].max(0.001)).min(1.);
        let x = pts[i].0 + (pts[i + 1].0 - pts[i].0) * t;
        let y = pts[i].1 + (pts[i + 1].1 - pts[i].1) * t; path.line_to(at(x, y)); remain -= lens[i];
    }
    paint(path, color, window);
}

pub(crate) fn mission_control_view(
    state: &MissionControlState, look: Look, cx: &mut Context<Gallery>,
) -> AnyElement {
    let sk = skin(look == Look::Clean);
    let h = card_h(sk.clean);
    let roots = visible_roots(state);
    let body = branch(state, h, stack_h(sk.clean, true)).map(|b| b.body).unwrap_or_else(|| list_h(&roots, h, stack_h(sk.clean, false)));
    let side_h = (65. + body + 16.).max(240.);
    div() .w(px(ROOT_W)) .font_family("Inter") .text_size(px(if sk.clean { 13. } else { 14. })) .text_color(sk.ink) .flex() .flex_col() .gap(px(16.))
        .child(header(state, &sk, cx)) .child(recap(state, &sk, cx)) .child(
            div() .flex() .items_stretch() .gap(px(16.)) .child(fleet_panel(state, &sk, cx)) .child(inbox_panel(state, &sk, side_h, cx)),
        ) .into_any_element()
}

fn header(state: &MissionControlState, sk: &Skin, cx: &mut Context<Gallery>) -> AnyElement {
    let filters = [
        (Filter::All, "All"), (Filter::Running, "Running"), (Filter::Needs, "Needs you"), (Filter::Failed, "Failed"),
    ];
    let mut track = div() .flex() .gap(px(2.)) .p(px(if sk.clean { 2. } else { 3. })) .rounded(px(if sk.clean { 9. } else { 999. })) .bg(sk.track);
    for (filter, label) in filters {
        track = track.child(chip(state, sk, filter, label, cx));
    }
    div() .flex() .flex_wrap() .items_center() .gap_x(px(16.)) .gap_y(px(8.)) .child(
            div() .flex_1() .min_w(px(160.)) .text_size(px(15.)) .line_height(px(22.)) .font_weight(FontWeight::MEDIUM) .text_color(sk.ink) .whitespace_nowrap()
                .text_ellipsis() .child("Mission control"),
        ) .child(track) .into_any_element()
}

fn chip(
    state: &MissionControlState, sk: &Skin, filter: Filter, label: &'static str, cx: &mut Context<Gallery>,
) -> AnyElement {
    let count = tally(state, filter);
    let on = state.filter == filter;
    let off = count == 0 && filter != Filter::All;
    let mut el = div().id(format!("mc-filter-{label}")); el = el.h(px(28.)).px(px(if sk.clean { 10. } else { 12. }));
    el = el.rounded(px(if sk.clean { 7. } else { 999. })); el = el.flex().flex_shrink_0().items_center().gap(px(6.));
    el = el.text_size(px(12.5)).font_weight(FontWeight::MEDIUM).line_height(px(28.));
    el = el.text_color(if on { sk.ink } else { sk.text }).whitespace_nowrap();
    if on {
        el = el.bg(sk.card).shadow(chip_shadow(sk.clean));
    }
    if off {
        el = el.opacity(0.45);
    } else {
        el = el.cursor_pointer().on_click(cx.listener(move |g, _, _, cx| {
            g.mission_control.set_filter(filter); cx.notify();
        }));
        if !on {
            let ink = sk.ink; el = el.hover(move |el| el.text_color(ink));
        }
    }
    el.child(label) .child(
            div() .text_color(sk.muted) .font_features(nums()) .child(count.to_string()),
        ) .into_any_element()
}

fn recap(state: &MissionControlState, sk: &Skin, cx: &mut Context<Gallery>) -> AnyElement {
    let chart_w = if sk.clean { 968. } else { 960. };
    let inner = div() .w_full() .pt(px(16.)) .px(px(16.)) .pb(px(12.)) .child(recap_head(state, sk)) .child(chart(state, sk, chart_w, cx))
        .child(ends(state, sk, chart_w));
    if sk.clean {
        inner .rounded(px(14.)) .bg(sk.card) .shadow(stroke_shadow(true)) .into_any_element()
    } else {
        div() .p(px(4.)) .rounded(px(20.)) .bg(sk.track) .shadow(stroke_shadow(false)) .child(
                inner .rounded(px(16.)) .bg(sk.card) .shadow(stroke_shadow(false)),
            ) .into_any_element()
    }
}

fn recap_head(state: &MissionControlState, sk: &Skin) -> AnyElement {
    let mut counts = [0u32; 3];
    for ev in chart_events(state) {
        match shown_kind(state, ev) {
            Kind::Done => counts[0] += 1, Kind::Needs => counts[1] += 1, Kind::Failed => counts[2] += 1,
        }
    }
    let labels = [(Kind::Done, "done"), (Kind::Needs, "need you"), (Kind::Failed, "failed")];
    let mut row = div().flex().flex_wrap().gap_x(px(if sk.clean { 12. } else { 14. })).gap_y(px(4.)).pt(px(if sk.clean { 4. } else { 3. }));
    for (i, (kind, label)) in labels.into_iter().enumerate() {
        row = row.child(count_item(kind, counts[i], label, sk));
    }
    div() .flex() .flex_wrap() .items_start() .justify_between() .gap_x(px(16.)) .gap_y(px(8.)) .child(
            div() .child(title("Since you looked", sk, true)) .child(
                    div() .mt(px(2.)) .flex() .items_center() .gap(px(6.)) .text_size(px(if sk.clean { 12. } else { 12.5 })) .line_height(px(18.)) .text_color(sk.muted) .font_features(nums())
                        .child(format!("Since {}", clock_at(state.sim - WINDOW))) .child(pill(window_pill(state), sk)),
                ),
        ) .child(row) .into_any_element()
}

fn count_item(_kind: Kind, n: u32, label: &'static str, sk: &Skin) -> AnyElement {
    let mark = if sk.clean { 14. } else { 15. };
    div() .flex() .items_center() .gap(px(5.)) .text_size(px(if sk.clean { 12. } else { 12.5 })) .line_height(px(16.)) .text_color(sk.muted) .whitespace_nowrap()
        .child(div().size(px(mark)).rounded_full().flex_shrink_0().border(px(if sk.clean { 1.2 } else { 1.3 })).border_color(sk.muted)) .child(
            div() .font_weight(if sk.clean { FontWeight::MEDIUM } else { FontWeight::SEMIBOLD }) .text_color(sk.ink) .font_features(nums()) .child(n.to_string()),
        ) .child(label) .into_any_element()
}

fn pill(text: String, sk: &Skin) -> AnyElement {
    let h = if sk.clean { 18. } else { 20. };
    div() .h(px(h)) .px(px(if sk.clean { 6. } else { 7. })) .rounded(px(if sk.clean { 5. } else { 6. })) .bg(sk.soft) .flex() .items_center()
        .text_size(px(if sk.clean { 11.5 } else { 12. })) .line_height(px(h)) .font_weight(FontWeight::MEDIUM) .text_color(sk.text) .font_features(nums()) .child(text)
        .into_any_element()
}

pub(crate) fn title(text: &'static str, sk: &Skin, semibold_default: bool) -> AnyElement {
    div() .text_size(px(if sk.clean { 13. } else { 14. })) .line_height(px(20.)) .font_weight(if sk.clean {
            FontWeight::MEDIUM
        } else if semibold_default {
            FontWeight::SEMIBOLD
        } else {
            FontWeight::MEDIUM
        }) .text_color(sk.strong) .child(text) .into_any_element()
}

fn chart_events(state: &MissionControlState) -> Vec<&Ev> {
    let since = state.sim - WINDOW;
    state .events .iter() .filter(|ev| ev.at >= since && ev.at <= state.sim) .filter(|ev| self_ok(state.status[ev.agent as usize], state.filter)) .collect()
}

struct Plot {
    id: u32, agent: u8, t: f32, y: f32, kind: Kind, title: &'static str, born: u32,
}

fn weight(kind: Kind, count: Option<u32>) -> f32 {
    if kind == Kind::Done {
        0.7 + ((count.unwrap_or(1) as f32) + 1.).log10() * 0.45
    } else {
        1.05
    }
}

fn gauss(bumps: &[(f32, f32)], t: f32) -> f32 {
    let mut v = 0.04;
    for (at, w) in bumps {
        v += w * (-(t - at).powi(2) / (2. * SIGMA * SIGMA)).exp();
    }
    v
}

fn chart(state: &MissionControlState, sk: &Skin, width: f32, cx: &mut Context<Gallery>) -> AnyElement {
    let events = chart_events(state);
    let since = state.sim - WINDOW;
    let bumps: Vec<(f32, f32)> = events .iter() .map(|ev| {
            let t = ((ev.at - since) as f32 / WINDOW as f32).clamp(0., 1.); (t, weight(shown_kind(state, ev), ev.count))
        }) .collect();
    let mut peak = 0.2_f32;
    for i in 0..SAMPLES {
        peak = peak.max(gauss(&bumps, i as f32 / (SAMPLES - 1) as f32));
    }
    let y_of = |t: f32| (98. - gauss(&bumps, t) / peak * 84.) / 100.;
    let pts: Vec<(f32, f32)> = (0..SAMPLES) .map(|i| {
            let t = i as f32 / (SAMPLES - 1) as f32; (t, y_of(t))
        }) .collect();
    let plots: Vec<Plot> = events .iter() .map(|ev| {
            let t = ((ev.at - since) as f32 / WINDOW as f32).clamp(0., 1.); Plot {
                id: ev.id, agent: ev.agent, t, y: y_of(t), kind: shown_kind(state, ev), title: ev.title, born: ev.born,
            }
        }) .collect();
    let mut hours = Vec::new();
    let since_min = 9 * 60 + since.div_euclid(MINUTE);
    let until_min = 9 * 60 + state.sim.div_euclid(MINUTE);
    let mut hour = (since_min.div_euclid(60) + 1) * 60; while hour < until_min {
        let t = (hour - since_min) as f32 / 45.;
        if (0. ..1.).contains(&t) {
            hours.push(t);
        }
        hour += 60;
    }
    let area = sk.area;
    let curve = sk.curve;
    let grid = sk.grid;
    let pts_paint = pts;
    let hours_paint = hours.clone();
    let mut board = div().relative().mt(px(14.)).w(px(width)).h(px(96.));
    board = board.child(canvas(|_, _, _| {}, move |bounds, _, window, _| paint_chart(bounds, &pts_paint, &hours_paint, area, curve, grid, window)).absolute().top_0().left_0().w(px(width)).h(px(96.)));
    board = board.child(div().absolute().top_0().left_0().w(px(width)).h(px(96.)).border_t_1().border_b_1().border_color(sk.grid));
    if let Some(ev) = state.hover_ev {
        if let Some(plot) = plots.iter().find(|p| p.id == ev) {
            board = board.child(div().absolute().top_0().left(px(plot.t * width - 0.5)).w(px(1.)).h(px(96.)).bg(sk.cursor));
        }
    }
    for plot in &plots {
        board = board.child(dot(state, sk, plot, width, cx));
    }
    if let Some(ev) = state.hover_ev {
        if let Some(plot) = plots.iter().find(|p| p.id == ev) {
            board = board.child(tip(state, sk, plot, width));
        }
    }
    board.into_any_element()
}

fn dot(
    state: &MissionControlState, sk: &Skin, plot: &Plot, width: f32, cx: &mut Context<Gallery>,
) -> AnyElement {
    let fade = dot_in(plot.born, state.ms).max(0.02);
    let hot = state.hover_ev == Some(plot.id);
    let rest = if sk.clean { 5. } else { 6. };
    let size = (if hot { if sk.clean { 8. } else { 9. } } else { rest }) * fade;
    let spread = (if sk.clean { 1.5 } else { 2. }) * if hot { if sk.clean { 1.6 } else { 1.5 } } else { 1. };
    let color = match plot.kind {
        Kind::Done => sk.dot, Kind::Needs => sk.dot_needs, Kind::Failed => sk.dot_failed,
    };
    let id = plot.id;
    let agent = plot.agent;
    let hit = rest + 12.;
    let left = plot.t * width - hit * 0.5;
    let top = plot.y * 96. - hit * 0.5;
    div() .id(format!("mc-dot-{id}")) .absolute() .left(px(left)) .top(px(top)) .size(px(hit)) .flex() .items_center() .justify_center()
        .on_hover(cx.listener(move |g, on: &bool, _, cx| {
            if *on {
                g.mission_control.point(Some(agent), Some(id));
            } else if g.mission_control.hover_ev == Some(id) {
                g.mission_control.point(None, None);
            }
            cx.notify();
        })) .child(
            div() .size(px(size)) .rounded_full() .bg(color) .opacity(fade) .shadow(vec![shade(0., 0., 0., spread, 0xffffffff)]),
        ) .into_any_element()
}

fn tip(state: &MissionControlState, sk: &Skin, plot: &Plot, width: f32) -> AnyElement {
    let text = format!("{} · {}", clock_at(state.events.iter().find(|e| e.id == plot.id).map(|e| e.at).unwrap_or(0)), plot.title);
    let h = if sk.clean { 22. } else { 24. };
    let left = (plot.t * width - 70.).clamp(4., width - 160.);
    let top = (plot.y * 96. - h - 12.).max(0.);
    div() .absolute() .left(px(left)) .top(px(top)) .max_w(px(280.)) .px(px(if sk.clean { 8. } else { 9. })) .h(px(h)) .rounded(px(if sk.clean { 6. } else { 8. })) .bg(sk.tip_bg) .flex() .items_center()
        .text_size(px(if sk.clean { 11.5 } else { 12. })) .line_height(px(h)) .text_color(sk.tip_fg) .whitespace_nowrap() .opacity(tip_in(state).max(0.02)) .child(text) .into_any_element()
}

fn ends(state: &MissionControlState, sk: &Skin, width: f32) -> AnyElement {
    div() .mt(px(4.)) .w(px(width)) .flex() .justify_between() .text_size(px(if sk.clean { 10.5 } else { 11. })) .line_height(px(14.)) .text_color(sk.faint) .font_features(nums())
        .child(clock_at(state.sim - WINDOW)) .child(clock_at(state.sim)) .into_any_element()
}

fn paint_chart(bounds: Bounds<Pixels>, pts: &[(f32, f32)], hours: &[f32], area: Hsla, curve: Hsla, grid: Hsla, window: &mut Window) {
    if pts.len() < 2 { return; }
    let origin = bounds.origin;
    let w = bounds.size.width;
    let h = bounds.size.height;
    let at = |t: f32, y: f32| point(origin.x + w * t, origin.y + h * y);
    for frac in [0.25_f32, 0.5, 0.75] {
        let mut path = PathBuilder::stroke(px(1.)); path.move_to(point(origin.x, origin.y + h * frac)); path.line_to(point(origin.x + w, origin.y + h * frac)); paint(path, grid, window);
    }
    for &t in hours {
        let mut path = PathBuilder::stroke(px(1.)); path.move_to(at(t, 0.)); path.line_to(at(t, 1.)); paint(path, grid, window);
    }
    let mut fill = PathBuilder::fill(); fill.move_to(at(pts[0].0, pts[0].1)); for p in &pts[1..] { fill.line_to(at(p.0, p.1)); }
    fill.line_to(point(origin.x + w, origin.y + h)); fill.line_to(point(origin.x, origin.y + h)); fill.close(); paint(fill, area, window);
    let mut line = PathBuilder::stroke(px(1.5)); line.move_to(at(pts[0].0, pts[0].1));
    for p in &pts[1..] { line.line_to(at(p.0, p.1)); }
    paint(line, curve, window);
}
}
