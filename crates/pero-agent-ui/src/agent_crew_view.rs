//! Cards, switcher, panel, and connectors for the Agent Crew preview.

use std::time::Duration;

use gpui_kit::prelude::*;
use gpui_kit::*;

use super::agent_crew::{
    colors_of, crew, depth, edge, elapsed, layout_of, money, node_h, resting, seed_counts,
    show_foot, status_kind, status_label, tokens, tool_kind, tool_name, walk_links, Act,
    AgentCrewState, Slot, Status, Tool, PROJECTS, TREE,
};
use super::agent_crew_draw::*;
use super::gallery::Gallery;
use crate::look::Look;

struct Skin {
    clean: bool,
    card: Hsla,
    tray: Hsla,
    strong: Hsla,
    ink: Hsla,
    text: Hsla,
    muted: Hsla,
    line: Hsla,
    fill: Hsla,
    tag: Hsla,
    brand_bg: Hsla,
    brand_fg: Hsla,
    ok_bg: Hsla,
    ok_fg: Hsla,
    warn_bg: Hsla,
    warn_fg: Hsla,
    danger_bg: Hsla,
    danger_fg: Hsla,
    orange: Hsla,
    red: Hsla,
    text_u: u32,
    strong_u: u32,
    shadow: Vec<BoxShadow>,
    lift: Vec<BoxShadow>,
    pop: Vec<BoxShadow>,
    mark_shadow: Vec<BoxShadow>,
    card_w: f32,
    indent: f32,
    node_r: f32,
    face_r: f32,
    font: f32,
    name: f32,
    name_w: FontWeight,
    model: f32,
    act: f32,
    num: f32,
    status_h: f32,
    avatar: f32,
    avatar_r: f32,
    tool: f32,
    tool_r: f32,
    tool_olap: f32,
    btn_h: f32,
    btn_r: f32,
    chip_h: f32,
    panel_r: f32,
    panel_pad: f32,
    menu_w: f32,
    menu_r: f32,
    menu_pad: f32,
    item_h: f32,
    item_r: f32,
    item_font: f32,
    proj_h: f32,
    bar_mb: f32,
    bar_mx: f32,
    sum: f32,
    sum_gap: f32,
    link_w: f32,
    value_w: FontWeight,
    hook: f32,
    join: f32,
}

fn skin_of(look: Look) -> Skin {
    let clean = look == Look::Clean;
    if clean {
        Skin {
            clean,
            card: hue(0xffff_ffff),
            tray: hue(0xffff_ffff),
            strong: hue(0x0000_00ff),
            ink: hue(0x0000_00e0),
            text: hue(0x0000_009c),
            muted: hue(0x0000_0073),
            line: hue(0x0000_000f),
            fill: hue(0x0000_000f),
            tag: hue(0x0000_0009),
            brand_bg: hue(0x008f_f519),
            brand_fg: hue(0x006d_cbf2),
            ok_bg: hue(0x00a4_3319),
            ok_fg: hue(0x007d_2ee0),
            warn_bg: hue(0xff9c_0029),
            warn_fg: hue(0xb25e_00ff),
            danger_bg: hue(0xf52b_0018),
            danger_fg: hue(0xd724_00da),
            orange: hue(0xf28a_2eff),
            red: hue(0xf044_38ff),
            text_u: 0x0000_009c,
            strong_u: 0x0000_00ff,
            shadow: vec![
                shade(0., 0., 0., 0.5, 0x0000_000f),
                shade(0., 1., 1., -1., 0x0000_001a),
                shade(0., 1., 2., 0., 0x0000_000d),
            ],
            lift: vec![
                shade(0., 0., 0., 0.5, 0x0000_001a),
                shade(0., 2., 6., -2., 0x0000_001f),
            ],
            pop: vec![
                shade(0., 0., 0., 0.5, 0x0000_0014),
                shade(0., 12., 28., -10., 0x0000_002e),
                shade(0., 1., 2., 0., 0x0000_000d),
            ],
            mark_shadow: vec![
                shade(0., 0., 0., 0.5, 0x0000_000f),
                shade(0., 1., 1., -1., 0x0000_001a),
                shade(0., 1., 2., 0., 0x0000_000d),
            ],
            card_w: 208.,
            indent: 28.,
            node_r: 8.,
            face_r: 8.,
            font: 13.,
            name: 13.,
            name_w: FontWeight::MEDIUM,
            model: 11.,
            act: 12.,
            num: 11.,
            status_h: 18.,
            avatar: 22.,
            avatar_r: 6.,
            tool: 16.,
            tool_r: 4.,
            tool_olap: 4.,
            btn_h: 26.,
            btn_r: 6.,
            chip_h: 22.,
            panel_r: 8.,
            panel_pad: 10.,
            menu_w: 300.,
            menu_r: 10.,
            menu_pad: 4.,
            item_h: 32.,
            item_r: 6.,
            item_font: 13.,
            proj_h: 28.,
            bar_mb: 16.,
            bar_mx: 0.,
            sum: 12.,
            sum_gap: 10.,
            link_w: 1.5,
            value_w: FontWeight::MEDIUM,
            hook: 21.,
            join: 21.,
        }
    } else {
        Skin {
            clean,
            card: hue(0xffff_ffff),
            tray: hue(0xf0f0_f0ff),
            strong: hue(0x1717_17ff),
            ink: hue(0x1717_17ff),
            text: hue(0x6b6b_6bff),
            muted: hue(0x8a8a_8aff),
            line: hue(0xecec_ecff),
            fill: hue(0xf5f5_f5ff),
            tag: hue(0xf7f7_f7ff),
            brand_bg: hue(0xeaf1_ffff),
            brand_fg: hue(0x2456_d6ff),
            ok_bg: hue(0xe6f6_edff),
            ok_fg: hue(0x1e8a_4fff),
            warn_bg: hue(0xfff1_e0ff),
            warn_fg: hue(0xb25e_00ff),
            danger_bg: hue(0xfdec_eaff),
            danger_fg: hue(0xc432_0aff),
            orange: hue(0xf28a_2eff),
            red: hue(0xf044_38ff),
            text_u: 0x6b6b_6bff,
            strong_u: 0x1717_17ff,
            shadow: vec![
                shade(0., 0., 0., 1., 0xecec_ecff),
                shade(0., 1., 2., 0., 0x0000_000a),
            ],
            lift: vec![
                shade(0., 0., 0., 1., 0xe0e0_e0ff),
                shade(0., 4., 12., -4., 0x0000_001a),
            ],
            pop: vec![
                shade(0., 0., 0., 1., 0xecec_ecff),
                shade(0., 16., 32., -12., 0x0000_0033),
            ],
            mark_shadow: vec![
                shade(0., 0., 0., 1., 0xecec_ecff),
                shade(0., 1., 2., 0., 0x0000_000f),
            ],
            card_w: 222.,
            indent: 24.,
            node_r: 16.,
            face_r: 12.,
            font: 14.,
            name: 13.,
            name_w: FontWeight::SEMIBOLD,
            model: 11.5,
            act: 12.5,
            num: 11.5,
            status_h: 20.,
            avatar: 24.,
            avatar_r: 8.,
            tool: 17.,
            tool_r: 5.,
            tool_olap: 5.,
            btn_h: 30.,
            btn_r: 10.,
            chip_h: 24.,
            panel_r: 16.,
            panel_pad: 12.,
            menu_w: 310.,
            menu_r: 16.,
            menu_pad: 6.,
            item_h: 34.,
            item_r: 10.,
            item_font: 13.5,
            proj_h: 30.,
            bar_mb: 18.,
            bar_mx: 4.,
            sum: 12.5,
            sum_gap: 12.,
            link_w: 1.75,
            value_w: FontWeight::SEMIBOLD,
            hook: 17.,
            join: 25.,
        }
    }
}

fn at(x: f32, y: f32, w: f32, h: f32) -> Div {
    div().absolute().left(px(x)).top(px(y)).w(px(w)).h(px(h))
}

fn clip(
    text: impl Into<String>,
    size: f32,
    lh: f32,
    color: Hsla,
    weight: FontWeight,
) -> AnyElement {
    div()
        .min_w(px(0.))
        .overflow_hidden()
        .text_ellipsis()
        .whitespace_nowrap()
        .text_size(px(size))
        .line_height(px(lh))
        .text_color(color)
        .font_weight(weight)
        .child(text.into())
        .into_any_element()
}

fn status_paint(sk: &Skin, status: Status) -> (Hsla, Hsla) {
    match status {
        Status::Active => (sk.brand_bg, sk.brand_fg),
        Status::Waiting => (sk.warn_bg, sk.warn_fg),
        Status::Done => (sk.ok_bg, sk.ok_fg),
        Status::Failed => (sk.danger_bg, sk.danger_fg),
        _ => (sk.fill, sk.text),
    }
}

fn act_color(sk: &Skin, status: Status) -> Hsla {
    match status {
        Status::Waiting => sk.warn_fg,
        Status::Failed => sk.danger_fg,
        _ => sk.text,
    }
}

struct Stack {
    top_y: f32,
    top_h: f32,
    act_y: f32,
    act_h: f32,
    ctx_y: f32,
    foot_y: f32,
}

fn stack_of(sk: &Skin, small: bool) -> Stack {
    let top_h = if small {
        if sk.clean {
            22.
        } else {
            24.
        }
    } else if sk.clean {
        30.
    } else {
        32.
    };
    let act_h = if sk.clean { 16. } else { 17. };
    let top_y = if sk.clean { 10. } else { 9. };
    let act_y = top_y + top_h + 6.;
    let ctx_y = act_y + act_h + 6.;
    Stack {
        top_y,
        top_h,
        act_y,
        act_h,
        ctx_y,
        foot_y: ctx_y + 20.,
    }
}

fn activity_line(
    text: &str,
    status: Status,
    sk: &Skin,
    label: String,
    y: f32,
    w: f32,
    h: f32,
) -> AnyElement {
    let color = act_color(sk, status);
    let line = at(10., y, w, h)
        .overflow_hidden()
        .text_ellipsis()
        .whitespace_nowrap()
        .text_size(px(sk.act))
        .line_height(px(h))
        .text_color(color)
        .child(text.to_string());
    if status == Status::Active {
        let (from, to) = (sk.text_u, sk.strong_u);
        line.with_animation(
            format!("crew-shine-{label}"),
            Animation::new(Duration::from_millis(2000)).repeat(),
            move |el, t| {
                let w = (1. - (t - 0.55).abs() * 3.2).clamp(0., 1.);
                el.text_color(hue(mix_u(from, to, 0.15 + 0.85 * w)))
            },
        )
        .into_any_element()
    } else {
        line.into_any_element()
    }
}

fn tool_row(tools: &[Tool], sk: &Skin) -> AnyElement {
    let mut row = div().flex().items_center().flex_shrink_0();
    for (i, tool) in tools.iter().enumerate() {
        let mut chip = div()
            .size(px(sk.tool))
            .rounded(px(sk.tool_r))
            .bg(sk.card)
            .shadow(sk.mark_shadow.clone())
            .flex()
            .items_center()
            .justify_center()
            .flex_shrink_0()
            .child(tool_icon(tool_kind(*tool), sk.strong));
        if i > 0 {
            chip = chip.ml(px(-sk.tool_olap));
        }
        row = row.child(chip);
    }
    row.into_any_element()
}

fn last_row(from: &str, text: &str, sk: &Skin) -> AnyElement {
    let lh = if sk.clean { 14. } else { 15. };
    div()
        .flex_1()
        .min_w(px(0.))
        .flex()
        .items_center()
        .gap(px(4.))
        .child(arrow_icon(sk.muted))
        .child(
            div()
                .flex_shrink_0()
                .max_w(relative(0.6))
                .min_w(px(0.))
                .overflow_hidden()
                .text_ellipsis()
                .whitespace_nowrap()
                .text_size(px(sk.num))
                .line_height(px(lh))
                .text_color(sk.text)
                .font_weight(FontWeight::MEDIUM)
                .child(from.to_string()),
        )
        .child(
            div()
                .flex_1()
                .min_w(px(0.))
                .overflow_hidden()
                .text_ellipsis()
                .whitespace_nowrap()
                .text_size(px(sk.num))
                .line_height(px(lh))
                .text_color(sk.muted)
                .child(text.to_string()),
        )
        .into_any_element()
}

fn card(
    state: &AgentCrewState,
    sk: &Skin,
    index: usize,
    slot: Slot,
    color: u32,
    cx: &mut Context<Gallery>,
) -> AnyElement {
    let project = state.project;
    let member = &crew(project).team[index];
    let status = state.shown_status(index);
    let activity = state.shown_activity(index);
    let context = state.shown_context(index);
    let last = state.shown_last(index);
    let small = depth(project, index) >= 2;
    let foot = show_foot(project, index, last.is_some());
    let raised = state.hot == Some(index) || state.open == Some(index);
    let play = state.play;
    let stack = stack_of(sk, small);
    let face_w = if sk.clean { slot.w } else { slot.w - 8. };
    let inner = face_w - 20.;
    let (bg, fg) = status_paint(sk, status);
    let pct = (context.clamp(0., 1.) * 100.).round();
    let tone = if pct >= 95. {
        Some(sk.red)
    } else if pct >= 80. {
        Some(sk.orange)
    } else {
        None
    };
    let bar = tone.unwrap_or(hue(color));
    let num_color = if tone.is_some() { sk.warn_fg } else { sk.muted };
    let used = context.clamp(0., 1.) * member.limit;
    let meter = state.base[index].meter.clamp(0., 1.);
    let name_lh = if sk.clean { 16. } else { 17. };
    let model_lh = if sk.clean { 14. } else { 15. };

    let mut who = div()
        .flex_1()
        .min_w(px(0.))
        .flex()
        .flex_col()
        .justify_center()
        .child(clip(
            member.name,
            sk.name,
            name_lh,
            if sk.clean { sk.strong } else { sk.ink },
            sk.name_w,
        ));
    if !small {
        who = who.child(clip(
            member.model,
            sk.model,
            model_lh,
            sk.muted,
            FontWeight::NORMAL,
        ));
    }
    let mut pill = div()
        .h(px(sk.status_h))
        .flex_shrink_0()
        .flex()
        .items_center()
        .justify_center()
        .gap(px(if sk.clean { 4. } else { 3. }))
        .bg(bg)
        .text_color(fg)
        .text_size(px(11.))
        .line_height(px(sk.status_h))
        .font_weight(FontWeight::MEDIUM)
        .child(status_icon(
            format!("{play}-{index}"),
            status_kind(status),
            fg,
        ));
    pill = if small {
        pill.w(px(sk.status_h))
    } else {
        pill.px(px(if sk.clean { 4. } else { 5. }))
            .pr(px(if sk.clean { 6. } else { 7. }))
            .self_start()
            .child(status_label(status).to_string())
    };
    pill = if sk.clean {
        pill.rounded(px(4.))
    } else {
        pill.rounded_full()
    };
    let top = at(10., stack.top_y, inner, stack.top_h)
        .flex()
        .items_center()
        .gap(px(8.))
        .child(
            div()
                .size(px(sk.avatar))
                .rounded(px(sk.avatar_r))
                .bg(sk.card)
                .shadow(sk.mark_shadow.clone())
                .flex()
                .items_center()
                .justify_center()
                .flex_shrink_0()
                .child(pixel_mark(
                    format!("{play}-{}", member.id),
                    member.id,
                    color,
                    status == Status::Active,
                )),
        )
        .child(who)
        .child(pill);

    let mut meter_row = at(10., stack.ctx_y, inner, 14.)
        .flex()
        .items_center()
        .gap(px(8.));
    let mut track = div()
        .flex_1()
        .h(px(3.))
        .rounded(px(2.))
        .bg(sk.fill)
        .overflow_hidden();
    if meter > 0.004 {
        track = track.child(div().h_full().w(relative(meter)).rounded(px(2.)).bg(bar));
    }
    meter_row = meter_row.child(track).child(
        div()
            .text_size(px(sk.num))
            .line_height(px(14.))
            .text_color(num_color)
            .child(format!("{} / {}", tokens(used), tokens(member.limit))),
    );

    let label = format!("{play}-{index}");
    let mut node = div()
        .id(format!("crew-card-{label}"))
        .absolute()
        .left(px(slot.x))
        .top(px(slot.y))
        .w(px(slot.w))
        .h(px(slot.h))
        .rounded(px(sk.node_r))
        .bg(if sk.clean { sk.card } else { sk.tray })
        .cursor_pointer()
        .on_hover(cx.listener(move |g, on: &bool, _, cx| {
            if *on {
                if g.agent_crew.hot != Some(index) {
                    g.agent_crew.hot = Some(index);
                    cx.notify();
                }
            } else if g.agent_crew.hot == Some(index) {
                g.agent_crew.hot = None;
                cx.notify();
            }
        }))
        .on_click(cx.listener(move |g, _, _, cx| {
            g.agent_crew.open_card(index);
            cx.stop_propagation();
            cx.notify();
        }));
    if sk.clean {
        node = node.shadow(if raised {
            sk.lift.clone()
        } else {
            sk.shadow.clone()
        });
    }

    let mut face_rows: Vec<AnyElement> = Vec::new();
    if let Some(floor) = state.floors.iter().find(|f| f.agent as usize == index) {
        face_rows.push(floor_wash(floor.key, color, floor.side, sk.face_r));
    }
    face_rows.push(top.into_any_element());
    face_rows.push(activity_line(
        activity,
        status,
        sk,
        label.clone(),
        stack.act_y,
        inner,
        stack.act_h,
    ));
    face_rows.push(meter_row.into_any_element());
    if sk.clean {
        if foot {
            face_rows.push(
                at(10., stack.foot_y, inner, 18.)
                    .pt(px(2.))
                    .child(foot_contents(member.tools, &last, sk))
                    .into_any_element(),
            );
        }
        node = node.children(face_rows);
    } else {
        let face_h = slot.h - 8. - if foot { 28. } else { 0. };
        node = node.child(
            div()
                .absolute()
                .left(px(4.))
                .top(px(4.))
                .w(px(face_w))
                .h(px(face_h))
                .rounded(px(sk.face_r))
                .bg(sk.card)
                .shadow(if raised {
                    sk.lift.clone()
                } else {
                    sk.shadow.clone()
                })
                .children(face_rows),
        );
        if foot {
            node = node.child(
                at(4., slot.h - 32., slot.w - 8., 28.)
                    .px(px(6.))
                    .pt(px(2.))
                    .flex()
                    .items_center()
                    .child(foot_contents(member.tools, &last, sk)),
            );
        }
    }

    let (y, clean) = (slot.y, sk.clean);
    node.with_animation(
        format!("crew-in-{label}"),
        Animation::new(Duration::from_millis(380)),
        move |el, t| {
            let e = ease_look(clean, t);
            el.top(px(y + (1. - e) * 6.)).opacity(e)
        },
    )
    .into_any_element()
}

fn foot_contents(tools: &[Tool], last: &Option<(String, String)>, sk: &Skin) -> Div {
    let mut row = div().flex().items_center().gap(px(8.)).size_full();
    if !tools.is_empty() {
        row = row.child(tool_row(tools, sk));
    }
    if let Some((from, text)) = last {
        row = row.child(last_row(from, text, sk));
    }
    row
}

fn press(
    id: String,
    label: &str,
    primary: bool,
    enabled: bool,
    icon: bool,
    sk: &Skin,
    cx: &mut Context<Gallery>,
    index: usize,
    act: Act,
) -> AnyElement {
    let mut el = div()
        .id(id)
        .h(px(sk.btn_h))
        .rounded(px(sk.btn_r))
        .flex()
        .items_center()
        .justify_center()
        .text_size(px(sk.act))
        .line_height(px(sk.btn_h))
        .font_weight(FontWeight::MEDIUM);
    if icon {
        el = el.w(px(sk.btn_h)).child(send_icon(hue(0xfcfc_fcff)));
    } else {
        el = el
            .flex_1()
            .px(px(if sk.clean { 8. } else { 10. }))
            .child(label.to_string());
    }
    if primary {
        el = el.bg(sk.ink).text_color(hue(0xfcfc_fcff));
        if enabled {
            el = el.hover(|s| s.opacity(0.88));
        }
    } else {
        el = el.bg(sk.card).text_color(sk.ink).shadow(sk.shadow.clone());
        if enabled {
            el = el.hover(|s| s.bg(sk.fill));
        }
    }
    if enabled {
        el = el
            .cursor_pointer()
            .on_click(cx.listener(move |g, _, _, cx| {
                g.agent_crew.steer(index, act);
                cx.stop_propagation();
                cx.notify();
            }));
    } else {
        el = el.opacity(0.4);
    }
    el.into_any_element()
}

fn chip(sk: &Skin, icon: AnyElement, text: &str) -> AnyElement {
    let mut el = div()
        .h(px(sk.chip_h))
        .flex()
        .items_center()
        .gap(px(5.))
        .bg(sk.tag)
        .text_color(sk.text)
        .text_size(px(sk.act))
        .line_height(px(sk.chip_h))
        .child(
            div()
                .size(px(12.))
                .flex()
                .items_center()
                .justify_center()
                .flex_shrink_0()
                .child(icon),
        )
        .child(
            div()
                .overflow_hidden()
                .text_ellipsis()
                .whitespace_nowrap()
                .child(text.to_string()),
        );
    el = if sk.clean {
        el.rounded(px(6.)).pl(px(5.)).pr(px(7.))
    } else {
        el.rounded_full().pl(px(7.)).pr(px(9.))
    };
    el.into_any_element()
}

fn usage_cell(label: &str, value: String, sk: &Skin) -> AnyElement {
    div()
        .flex_1()
        .min_w(px(0.))
        .flex()
        .flex_col()
        .gap(px(1.))
        .child(
            div()
                .text_size(px(11.))
                .line_height(px(14.))
                .text_color(sk.muted)
                .child(label.to_string()),
        )
        .child(
            div()
                .overflow_hidden()
                .text_ellipsis()
                .whitespace_nowrap()
                .font_weight(sk.value_w)
                .text_color(sk.ink)
                .text_size(px(sk.act))
                .child(value),
        )
        .into_any_element()
}

fn panel(
    state: &AgentCrewState,
    sk: &Skin,
    index: usize,
    slot: Slot,
    cx: &mut Context<Gallery>,
) -> AnyElement {
    let member = &crew(state.project).team[index];
    let status = state.shown_status(index);
    let context = state.shown_context(index);
    let last = state.shown_last(index);
    let say = state.say;
    let draft = state.draft.clone();
    let name = member.name;
    let used = context.clamp(0., 1.) * member.limit;
    let cost = context.clamp(0., 1.) * member.limit * member.price / 1_000_000.;
    let time = {
        let live = &state.base[index];
        let running = live.ended.is_none() && !resting(status);
        live.started.map(|started| {
            let end = live
                .ended
                .unwrap_or(if running { state.clock } else { started });
            (
                if running { "Running" } else { "Time" },
                elapsed(end - started),
            )
        })
    };
    let pad_b = if sk.clean { 11. } else { sk.panel_pad };
    let mut body = div()
        .id(format!("crew-panel-{index}"))
        .occlude()
        .focusable()
        .absolute()
        .left(px(slot.x))
        .top(px(slot.y + slot.h + 6.))
        .w(px(slot.w))
        .flex()
        .flex_col()
        .gap(px(8.))
        .pt(px(sk.panel_pad))
        .pb(px(pad_b))
        .px(px(sk.panel_pad))
        .rounded(px(sk.panel_r))
        .bg(sk.card)
        .shadow(sk.pop.clone())
        .text_size(px(sk.act))
        .line_height(px(if sk.clean { 16. } else { 17. }))
        .text_color(sk.text)
        .on_key_down(cx.listener(move |g, ev: &KeyDownEvent, _, cx| {
            let key = ev.keystroke.key.as_str();
            let command = ev.keystroke.modifiers.control || ev.keystroke.modifiers.platform;
            g.agent_crew
                .on_panel_key(key, ev.keystroke.key_char.as_deref(), command);
            cx.stop_propagation();
            cx.notify();
        }))
        .child(
            div()
                .flex()
                .items_center()
                .gap(px(8.))
                .child(clip(
                    name,
                    if sk.clean { sk.act } else { sk.name },
                    if sk.clean { 16. } else { 17. },
                    if sk.clean { sk.strong } else { sk.ink },
                    sk.name_w,
                ))
                .child(
                    div()
                        .id(format!("crew-x-{index}"))
                        .ml_auto()
                        .mt(px(-2.))
                        .mr(px(-3.))
                        .mb(px(-2.))
                        .size(px(20.))
                        .rounded(px(5.))
                        .flex()
                        .items_center()
                        .justify_center()
                        .flex_shrink_0()
                        .cursor_pointer()
                        .hover(|s| s.bg(sk.fill))
                        .on_click(cx.listener(move |g, _, _, cx| {
                            g.agent_crew.steer(index, Act::Close);
                            cx.stop_propagation();
                            cx.notify();
                        }))
                        .child(close_icon(sk.muted)),
                ),
        )
        .child(
            div()
                .max_h(px(if sk.clean { 48. } else { 51. }))
                .overflow_hidden()
                .line_height(px(if sk.clean { 16. } else { 17. }))
                .text_color(sk.text)
                .child(member.task.to_string()),
        )
        .child(chip(sk, model_icon(), member.model));

    let mut usage = div()
        .flex()
        .gap(px(8.))
        .py(px(8.))
        .border_t(px(if sk.clean { 0.5 } else { 1. }))
        .border_b(px(if sk.clean { 0.5 } else { 1. }))
        .border_color(sk.line);
    if let Some((label, value)) = time {
        usage = usage.child(usage_cell(label, value, sk));
    }
    usage = usage
        .child(usage_cell("Cost", money(cost), sk))
        .child(usage_cell(
            "Tokens",
            format!("{} / {}", tokens(used), tokens(member.limit)),
            sk,
        ));
    body = body.child(usage);
    if !member.tools.is_empty() {
        let mut tools = div().flex().flex_wrap().gap(px(4.));
        for tool in member.tools {
            tools = tools.child(chip(
                sk,
                tool_icon(tool_kind(*tool), sk.strong),
                tool_name(*tool),
            ));
        }
        body = body.child(tools);
    }
    if let Some((from, text)) = last {
        body = body.child(
            div()
                .flex()
                .gap(px(5.))
                .child(div().mt(px(2.)).flex_shrink_0().child(arrow_icon(sk.muted)))
                .child(
                    div()
                        .flex_1()
                        .min_w(px(0.))
                        .flex()
                        .gap(px(4.))
                        .child(
                            div()
                                .font_weight(FontWeight::MEDIUM)
                                .text_color(sk.text)
                                .flex_shrink_0()
                                .child(from),
                        )
                        .child(
                            div()
                                .flex_1()
                                .min_w(px(0.))
                                .overflow_hidden()
                                .text_ellipsis()
                                .whitespace_nowrap()
                                .text_color(sk.muted)
                                .child(text),
                        ),
                ),
        );
    }
    let mut acts = div().flex().gap(px(6.)).mt(px(2.));
    if say {
        let empty = draft.trim().is_empty();
        let shown = if empty {
            format!("Tell {name}…")
        } else {
            draft
        };
        let color = if empty { sk.muted } else { sk.ink };
        let edge = if sk.clean {
            hue(0x0000_002e)
        } else {
            hue(0xcfcf_cfff)
        };
        acts = acts
            .child(
                div()
                    .flex_1()
                    .h(px(sk.btn_h))
                    .px(px(if sk.clean { 8. } else { 10. }))
                    .rounded(px(sk.btn_r))
                    .bg(if sk.clean { sk.tag } else { sk.card })
                    .border_1()
                    .border_color(edge)
                    .flex()
                    .items_center()
                    .overflow_hidden()
                    .text_size(px(12.))
                    .line_height(px(sk.btn_h))
                    .text_color(color)
                    .text_ellipsis()
                    .whitespace_nowrap()
                    .child(shown),
            )
            .child(press(
                format!("crew-send-{index}"),
                "",
                true,
                !empty,
                true,
                sk,
                cx,
                index,
                Act::Send,
            ));
    } else {
        acts = acts.child(press(
            format!("crew-msg-{index}"),
            "Message",
            false,
            true,
            false,
            sk,
            cx,
            index,
            Act::Message,
        ));
        let buttons: &[(&str, Act, bool)] = match status {
            Status::Waiting => &[
                ("Decline", Act::Decline, false),
                ("Approve", Act::Approve, true),
            ],
            Status::Active => &[("Pause", Act::Pause, false), ("Stop", Act::Stop, false)],
            Status::Paused => &[("Stop", Act::Stop, false), ("Resume", Act::Resume, true)],
            Status::Failed => &[("Retry", Act::Retry, true)],
            _ => &[],
        };
        for (label, act, primary) in buttons {
            acts = acts.child(press(
                format!("crew-{label}-{index}"),
                label,
                *primary,
                true,
                false,
                sk,
                cx,
                index,
                *act,
            ));
        }
    }
    body = body.child(acts);
    let (top, clean) = (slot.y + slot.h + 6., sk.clean);
    body.with_animation(
        format!("crew-pop-{index}"),
        Animation::new(Duration::from_millis(200)),
        move |el, t| {
            let e = ease_look(clean, t);
            el.top(px(top + (1. - e) * -4.)).opacity(e)
        },
    )
    .into_any_element()
}

fn project_counts(state: &AgentCrewState, index: usize) -> (usize, usize) {
    if index == state.project {
        state.live_counts()
    } else {
        seed_counts(index)
    }
}

fn menu(state: &AgentCrewState, sk: &Skin, cx: &mut Context<Gallery>) -> AnyElement {
    let mut list = div()
        .id("crew-menu")
        .occlude()
        .absolute()
        .left(px(sk.bar_mx - 8.))
        .top(px(sk.proj_h + 6.))
        .w(px(sk.menu_w))
        .p(px(sk.menu_pad))
        .rounded(px(sk.menu_r))
        .bg(sk.card)
        .shadow(sk.pop.clone())
        .flex()
        .flex_col()
        .gap(px(1.));
    for index in 0..PROJECTS.len() {
        let (working, needs) = project_counts(state, index);
        let selected = index == state.project;
        let hi = index == state.menu_hi;
        let mut item = div()
            .id(format!("crew-item-{index}"))
            .h(px(sk.item_h))
            .px(px(if sk.clean { 8. } else { 10. }))
            .rounded(px(sk.item_r))
            .flex()
            .items_center()
            .gap(px(8.))
            .cursor_pointer()
            .text_size(px(sk.item_font))
            .line_height(px(sk.item_h))
            .text_color(sk.ink)
            .on_hover(cx.listener(move |g, on: &bool, _, cx| {
                if *on && g.agent_crew.menu_hi != index {
                    g.agent_crew.menu_hi = index;
                    cx.notify();
                }
            }))
            .on_click(cx.listener(move |g, _, _, cx| {
                g.agent_crew.select_project(index);
                cx.stop_propagation();
                cx.notify();
            }))
            .child(folder_icon(sk.muted))
            .child(
                div()
                    .flex_1()
                    .min_w(px(0.))
                    .overflow_hidden()
                    .text_ellipsis()
                    .whitespace_nowrap()
                    .child(PROJECTS[index].name.to_string()),
            );
        if needs > 0 {
            item = item.child(
                div()
                    .text_size(px(11.))
                    .text_color(sk.warn_fg)
                    .flex_shrink_0()
                    .child(format!("{needs} needs you")),
            );
        } else if working > 0 {
            item = item.child(
                div()
                    .text_size(px(11.))
                    .text_color(sk.muted)
                    .flex_shrink_0()
                    .child(format!("{working} working")),
            );
        }
        item = item.child(
            div()
                .size(px(12.))
                .flex_shrink_0()
                .flex()
                .items_center()
                .justify_center()
                .child(if selected {
                    check_icon(sk.ink)
                } else {
                    div().into_any_element()
                }),
        );
        if hi {
            item = item.bg(sk.fill);
        }
        list = list.child(item);
    }
    let (top, clean) = (sk.proj_h + 6., sk.clean);
    list.with_animation(
        "crew-menu",
        Animation::new(Duration::from_millis(180)),
        move |el, t| {
            let e = ease_look(clean, t);
            el.top(px(top + (1. - e) * -4.)).opacity(e)
        },
    )
    .into_any_element()
}

pub(super) fn render(state: &AgentCrewState, look: Look, cx: &mut Context<Gallery>) -> AnyElement {
    let sk = skin_of(look);
    let project = state.project;
    let n = crew(project).team.len();
    let heights: Vec<f32> = (0..n)
        .map(|i| {
            node_h(
                sk.clean,
                depth(project, i),
                show_foot(project, i, state.has_last(i)),
            )
        })
        .collect();
    let slots = layout_of(project, &heights, sk.card_w, sk.indent);
    let colors = colors_of(project);
    let rest: Vec<bool> = (0..n).map(|i| resting(state.shown_status(i))).collect();
    let mut links = Vec::new();
    let mut dots = Vec::new();
    walk_links(
        project, 0, &slots, &colors, &rest, &mut links, &mut dots, sk.hook, sk.join,
    );
    let mut lights = Vec::new();
    for flight in &state.flights {
        if flight.hops.is_empty() {
            continue;
        }
        let hops = flight
            .hops
            .iter()
            .map(|hop| HopDraw {
                segs: edge(hop.parent, hop.child, &slots, sk.hook, sk.join),
                color: colors[hop.parent as usize],
                back: hop.back,
                delay: hop.delay,
                dur: hop.dur,
            })
            .collect();
        lights.push(light_layer(flight.key, hops, flight.done));
    }
    let mut cards = Vec::new();
    for index in 0..n {
        cards.push(card(state, &sk, index, slots[index], colors[index], cx));
    }
    let mut tree_h = slots.iter().map(|s| s.y + s.h).fold(0_f32, f32::max);
    let open_panel = state
        .open
        .and_then(|index| (index < n).then(|| panel(state, &sk, index, slots[index], cx)));
    if let Some(index) = state.open {
        if index < n {
            tree_h = tree_h.max(slots[index].y + slots[index].h + 6. + 400.);
        }
    }
    let (working, needs) = state.live_counts();
    let agents = if n == 1 {
        "1 agent".to_string()
    } else {
        format!("{n} agents")
    };
    let mut summary = div()
        .ml_auto()
        .flex()
        .justify_end()
        .gap_x(px(sk.sum_gap))
        .gap_y(px(4.))
        .text_size(px(sk.sum))
        .line_height(px(if sk.clean { 16. } else { 18. }))
        .text_color(sk.muted);
    if working > 0 {
        summary = summary.child(
            div()
                .text_color(sk.brand_fg)
                .child(format!("{working} working")),
        );
    }
    if needs > 0 {
        summary = summary.child(
            div()
                .text_color(sk.warn_fg)
                .child(format!("{needs} needs you")),
        );
    }
    summary = summary.child(div().child(agents));

    let mut button = div()
        .id("crew-proj")
        .focusable()
        .h(px(sk.proj_h))
        .ml(px(-8.))
        .pl(px(if sk.clean { 8. } else { 9. }))
        .pr(px(if sk.clean { 6. } else { 8. }))
        .flex()
        .items_center()
        .gap(px(6.))
        .cursor_pointer()
        .text_size(px(sk.font))
        .line_height(px(sk.proj_h))
        .font_weight(sk.name_w)
        .text_color(if sk.clean { sk.strong } else { sk.ink })
        .on_click(cx.listener(|g, _, _, cx| {
            g.agent_crew.toggle_menu();
            cx.stop_propagation();
            cx.notify();
        }))
        .on_key_down(cx.listener(|g, ev: &KeyDownEvent, _, cx| {
            g.agent_crew.on_proj_key(ev.keystroke.key.as_str());
            cx.stop_propagation();
            cx.notify();
        }))
        .child(folder_icon(sk.muted))
        .child(
            div()
                .max_w(px(240.))
                .overflow_hidden()
                .text_ellipsis()
                .whitespace_nowrap()
                .child(crew(project).name.to_string()),
        )
        .child(chevron_icon(sk.muted, state.menu));
    button = if sk.clean {
        button.rounded(px(6.))
    } else {
        button.rounded_full()
    };
    if state.menu {
        button = button.bg(sk.fill);
    } else {
        button = button.hover(|s| s.bg(sk.fill));
    }

    let mut tree = div()
        .relative()
        .w(px(TREE))
        .h(px(tree_h))
        .child(link_layer(state.play, sk.clean, links, sk.link_w));
    tree = tree
        .children(lights)
        .children(cards)
        .child(dot_layer(state.play, sk.clean, dots, sk.link_w));
    if let Some(panel) = open_panel {
        tree = tree.child(panel);
    }

    let mut root = div()
        .id("agent-crew")
        .relative()
        .w(px(TREE))
        .font_family("Inter")
        .text_size(px(sk.font))
        .line_height(px(20.))
        .text_color(sk.text)
        .child(
            div()
                .flex()
                .items_center()
                .gap(px(8.))
                .mb(px(sk.bar_mb))
                .mx(px(sk.bar_mx))
                .child(button)
                .child(summary),
        )
        .child(tree);
    if state.menu {
        root = root.child(menu(state, &sk, cx));
    }
    root.into_any_element()
}
