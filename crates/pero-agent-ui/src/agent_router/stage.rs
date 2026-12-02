use std::time::Duration;

use gpui_kit::prelude::*;
use gpui_kit::*;

use super::super::gallery::Gallery;
use super::board::node;
use super::draw::{
    channel_icon, comet, curve_len, ease_default, ease_io, glyph, hop_ms, hue, logo, mark, pixels,
    spin_icon, wires, Curve, Glyph, Logo, Wire,
};
use super::{
    arriving, in_curve, live_router, live_seat, out_curve, pct, text_w, AgentRouterState, Geom,
    Item, Phase, Skin, R, REQS, SEATS, W,
};

pub(super) fn link_layer(
    state: &AgentRouterState,
    list: &[Item],
    incoming: Option<Item>,
    geom: &Geom,
    skin: &Skin,
    reveal: f32,
) -> AnyElement {
    let mut drawn = Vec::new();
    if let Some(item) = incoming {
        let rest = item.status != Phase::Routing;
        let dim = state.picked.is_some() && item.to != state.picked;
        drawn.push(Wire {
            curve: in_curve(geom),
            alpha: if dim {
                0.2
            } else if rest {
                0.55
            } else {
                1.
            },
            ghost: false,
            fade: false,
        });
    } else {
        let alpha = state
            .empty_at
            .map(|at| ((state.motion - at) / 400.).clamp(0., 1.))
            .unwrap_or(1.);
        drawn.push(Wire {
            curve: in_curve(geom),
            alpha,
            ghost: true,
            fade: false,
        });
    }
    for i in 0..3u8 {
        let live = live_seat(list, i as usize);
        let rest = live.status == 0;
        let dim = state.picked.is_some() && state.picked != Some(i);
        drawn.push(Wire {
            curve: out_curve(geom, i),
            alpha: if dim {
                0.2
            } else if rest {
                0.55
            } else {
                1.
            },
            ghost: false,
            fade: false,
        });
    }
    let human_rest = !list
        .iter()
        .any(|item| item.to == Some(3) && item.status == Phase::Escalated);
    let human_dim = state.picked.is_some();
    drawn.push(Wire {
        curve: out_curve(geom, 3),
        alpha: if human_dim {
            0.2
        } else if human_rest {
            0.55
        } else {
            1.
        },
        ghost: false,
        fade: true,
    });
    wires(drawn, reveal, skin.link, skin.ghost, W, geom.map_h)
}

pub(super) fn comets(state: &AgentRouterState, geom: &Geom, skin: &Skin) -> Vec<AnyElement> {
    let mut out = Vec::new();
    let (idx, stage) = state.place;
    if stage == 1 && idx >= 0 && !state.forced[idx as usize] {
        let curve = in_curve(geom);
        push_comet(
            &mut out,
            format!("artr-comet-in-{idx}-{}", state.loop_n),
            curve,
            state.motion - state.stage_at,
            skin,
        );
    }
    if stage == 2 && idx >= 0 && !state.forced[idx as usize] {
        let dest = state.moved[idx as usize].unwrap_or(REQS[idx as usize].to);
        push_comet(
            &mut out,
            format!("artr-comet-out-{idx}-{}", state.loop_n),
            out_curve(geom, dest),
            state.motion - state.stage_at,
            skin,
        );
    }
    if let Some(hop) = state.manual {
        push_comet(
            &mut out,
            format!("artr-comet-m-{}-{}-{}", hop.key, hop.dest, hop.at as u32),
            out_curve(geom, hop.dest),
            state.motion - hop.at,
            skin,
        );
    }
    out
}

fn push_comet(out: &mut Vec<AnyElement>, id: String, curve: Curve, elapsed: f32, skin: &Skin) {
    let dur = hop_ms(curve_len(&curve));
    if elapsed < dur + 60. {
        out.push(comet(id, curve, dur.round() as u64, skin.light, W, 760.));
    }
}

pub(super) fn dots(
    state: &AgentRouterState,
    list: &[Item],
    incoming: Option<Item>,
    geom: &Geom,
    skin: &Skin,
) -> AnyElement {
    let mut row = div()
        .absolute()
        .left(px(0.))
        .top(px(0.))
        .w(px(W))
        .h(px(geom.map_h));
    if let Some(item) = incoming {
        let rest = item.status != Phase::Routing;
        let dim = state.picked.is_some() && item.to != state.picked;
        row = row.child(dot(
            geom.hub.cx(),
            geom.slot.bottom(),
            skin,
            if dim {
                0.2
            } else if rest {
                0.55
            } else {
                1.
            },
            false,
        ));
    } else {
        let alpha = state
            .empty_at
            .map(|at| ((state.motion - at) / 400.).clamp(0., 1.))
            .unwrap_or(1.);
        row = row.child(dot(geom.hub.cx(), geom.slot.bottom(), skin, alpha, true));
    }
    let mut rest = true;
    let mut dim = true;
    for i in 0..3u8 {
        rest &= live_seat(list, i as usize).status == 0;
        dim &= state.picked.is_some() && state.picked != Some(i);
    }
    row = row.child(dot(
        geom.hub.cx(),
        geom.hub.bottom(),
        skin,
        if dim {
            0.2
        } else if rest {
            0.55
        } else {
            1.
        },
        false,
    ));
    let human_rest = !list
        .iter()
        .any(|item| item.to == Some(3) && item.status == Phase::Escalated);
    let human_dim = state.picked.is_some();
    row = row.child(dot(
        geom.hub.right(),
        geom.hub.cy(),
        skin,
        if human_dim {
            0.2
        } else if human_rest {
            0.55
        } else {
            1.
        },
        false,
    ));
    row.into_any_element()
}

fn dot(x: f32, y: f32, skin: &Skin, alpha: f32, ghost: bool) -> AnyElement {
    let stroke = if ghost { skin.ghost } else { skin.link };
    div()
        .absolute()
        .left(px(x - 4.))
        .top(px(y - 4.))
        .size(px(8.))
        .rounded(px(4.))
        .bg(stroke)
        .opacity(alpha)
        .child(
            div()
                .absolute()
                .left(px(1.5))
                .top(px(1.5))
                .size(px(5.))
                .rounded(px(2.5))
                .bg(skin.card),
        )
        .into_any_element()
}

pub(super) fn empty_slot(geom: &Geom, skin: &Skin) -> AnyElement {
    div()
        .absolute()
        .left(px(geom.slot.x))
        .top(px(geom.slot.y))
        .w(px(geom.slot.w))
        .h(px(geom.slot.h))
        .rounded(px(8.))
        .bg(skin.lane)
        .shadow(skin.well.clone())
        .flex()
        .items_center()
        .justify_center()
        .text_size(px(12.))
        .line_height(px(16.))
        .text_color(skin.muted)
        .child("Waiting for the next request")
        .into_any_element()
}

pub(super) fn request_card(
    state: &AgentRouterState,
    item: &Item,
    rect: R,
    skin: &Skin,
    cx: &mut Context<Gallery>,
) -> AnyElement {
    let open = state.open == Some(item.key);
    let dim = state.picked.is_some() && item.to != state.picked;
    let name_color = if item.status == Phase::Routed {
        skin.text
    } else {
        skin.strong
    };
    let pill = (item.status != Phase::Routed)
        .then(|| phase_pill(item.status, &format!("req-{}", item.key), skin));
    let rows = vec![
        who(
            avatar(channel_icon(item.spec.channel, 13., skin.text), skin),
            item.spec.title,
            Some(item.spec.from),
            None,
            pill,
            name_color,
            skin,
        ),
        div()
            .w(px(text_w(skin)))
            .truncate()
            .text_size(px(12.))
            .line_height(px(16.))
            .text_color(skin.text)
            .child(item.spec.preview)
            .into_any_element(),
    ];
    let foot = if let Some(dest) = item.to {
        let rest = item
            .confidence
            .map(|conf| format!("{}% sure", pct(conf)))
            .unwrap_or_default();
        foot_line(true, Some(SEATS[dest as usize].name), &rest, skin)
    } else if item.status == Phase::Routing {
        foot_line(false, None, "Matching an agent…", skin)
    } else {
        foot_line(false, None, "In the queue", skin)
    };
    node(
        format!("req-{}", item.key),
        rect,
        dim,
        open,
        skin,
        rows,
        foot,
        None,
        Hit::Req(item.key),
        cx,
    )
}

pub(super) fn seat_card(
    state: &AgentRouterState,
    list: &[Item],
    seat: Option<u8>,
    rect: R,
    geom: &Geom,
    skin: &Skin,
    cx: &mut Context<Gallery>,
) -> AnyElement {
    let live = match seat {
        Some(i) => live_seat(list, i as usize),
        None => live_router(list),
    };
    let router = seat.is_none();
    let (name, model, color, hit) = match seat {
        Some(i) => (
            SEATS[i as usize].name,
            SEATS[i as usize].model,
            hue(SEATS[i as usize].color),
            Hit::Agent(i),
        ),
        None => ("Router", "Claude Haiku", skin.blue, Hit::None),
    };
    let dim = seat.is_some_and(|i| state.picked.is_some() && state.picked != Some(i));
    let slug = seat
        .map(|i| i.to_string())
        .unwrap_or_else(|| "hub".to_string());
    let act_color = if live.status == 2 {
        skin.warn_fg
    } else {
        skin.text
    };
    let activity = if live.shine {
        shine(
            live.activity,
            act_color,
            text_w(skin),
            format!("artr-shine-{slug}"),
        )
    } else {
        div()
            .w(px(text_w(skin)))
            .truncate()
            .text_size(px(12.))
            .line_height(px(16.))
            .text_color(act_color)
            .child(live.activity)
            .into_any_element()
    };
    let num = if router {
        if live.sure {
            format!("{}% sure", pct(live.meter))
        } else {
            "—".to_string()
        }
    } else {
        format!("{} in queue", live.queue)
    };
    let sub_logo = if router {
        Some(Logo::Claude)
    } else {
        SEATS[seat.unwrap_or(0) as usize].logo
    };
    let rows = vec![
        who(
            avatar(seat_glyph(seat, skin), skin),
            name,
            Some(model),
            sub_logo,
            Some(live_pill(live.status, router, &slug, !router, skin)),
            skin.strong,
            skin,
        ),
        activity,
        meter_row(
            &format!("artr-meter-{slug}-{}", pct(live.meter)),
            live.meter,
            color,
            &num,
            skin,
        ),
    ];
    node(
        format!("seat-{slug}"),
        rect,
        dim,
        false,
        skin,
        rows,
        foot_line(true, None, &live.foot, skin),
        glow_for(state, geom, seat, skin),
        hit,
        cx,
    )
}

fn seat_glyph(seat: Option<u8>, skin: &Skin) -> AnyElement {
    match seat {
        None => logo(Logo::Claude, 13., skin.ink),
        Some(i) => match SEATS[i as usize].logo {
            Some(kind) => logo(kind, 13., skin.ink),
            None if SEATS[i as usize].human => mark([true; 9], skin.ink, 16.),
            None => mark(
                pixels(SEATS[i as usize].name),
                hue(SEATS[i as usize].color),
                16.,
            ),
        },
    }
}

pub(super) fn score_glyph(seat: u8, skin: &Skin) -> AnyElement {
    match SEATS[seat as usize].logo {
        Some(kind) => logo(kind, 12., skin.ink),
        None if SEATS[seat as usize].human => mark([true; 9], skin.ink, 12.),
        None => mark(
            pixels(SEATS[seat as usize].name),
            hue(SEATS[seat as usize].color),
            12.,
        ),
    }
}

pub(super) enum Hit {
    None,
    Req(u8),
    Agent(u8),
}

fn who(
    mark: AnyElement,
    title: &str,
    sub: Option<&str>,
    sub_logo: Option<Logo>,
    pill: Option<AnyElement>,
    title_color: Hsla,
    skin: &Skin,
) -> AnyElement {
    let mut sub_row = div().flex().items_center().gap(px(4.)).min_w_0();
    if let Some(kind) = sub_logo {
        sub_row = sub_row.child(logo(kind, 10., skin.ink));
    }
    if let Some(sub) = sub {
        sub_row = sub_row.child(
            div()
                .min_w_0()
                .truncate()
                .text_size(px(11.))
                .line_height(px(14.))
                .text_color(skin.muted)
                .child(sub.to_string()),
        );
    }
    let mut row = div()
        .flex()
        .items_center()
        .gap(px(8.))
        .min_w_0()
        .child(mark)
        .child(
            div()
                .flex_1()
                .min_w_0()
                .flex()
                .flex_col()
                .child(
                    div()
                        .truncate()
                        .text_size(px(skin.font))
                        .line_height(px(16.))
                        .font_weight(FontWeight::MEDIUM)
                        .text_color(title_color)
                        .child(title.to_string()),
                )
                .child(sub_row),
        );
    if let Some(pill) = pill {
        row = row.child(pill);
    }
    row.into_any_element()
}

fn avatar(inner: AnyElement, skin: &Skin) -> AnyElement {
    div()
        .size(px(22.))
        .flex_none()
        .rounded(px(6.))
        .bg(skin.card)
        .shadow(skin.shadow.clone())
        .flex()
        .items_center()
        .justify_center()
        .child(inner)
        .into_any_element()
}

fn phase_pill(status: Phase, id: &str, skin: &Skin) -> AnyElement {
    match status {
        Phase::New => chip(skin.pink_bg, skin.pink_fg, None, "New", false),
        Phase::Routing => chip(
            skin.brand_bg,
            skin.brand_fg,
            Some(spin_icon(format!("artr-spin-{id}"), skin.brand_fg)),
            "Routing",
            false,
        ),
        Phase::Escalated => chip(
            skin.warn_bg,
            skin.warn_fg,
            Some(glyph(Glyph::Clock, 12., skin.warn_fg)),
            "Needs you",
            false,
        ),
        Phase::Routed => chip(
            skin.ok_bg,
            skin.ok_fg,
            Some(glyph(Glyph::Check, 12., skin.ok_fg)),
            "Routed",
            false,
        ),
    }
}

fn live_pill(status: u8, router: bool, id: &str, icon_only: bool, skin: &Skin) -> AnyElement {
    match status {
        1 => chip(
            skin.brand_bg,
            skin.brand_fg,
            Some(spin_icon(format!("artr-spin-{id}"), skin.brand_fg)),
            if router { "Routing" } else { "Working" },
            icon_only,
        ),
        2 => chip(
            skin.warn_bg,
            skin.warn_fg,
            Some(glyph(Glyph::Clock, 12., skin.warn_fg)),
            "Needs you",
            icon_only,
        ),
        _ => chip(
            skin.fill,
            skin.text,
            Some(glyph(Glyph::Idle, 12., skin.text)),
            "Idle",
            icon_only,
        ),
    }
}

fn chip(bg: Hsla, fg: Hsla, icon: Option<AnyElement>, label: &str, icon_only: bool) -> AnyElement {
    let mut row = div()
        .h(px(18.))
        .rounded(px(4.))
        .bg(bg)
        .text_color(fg)
        .flex()
        .items_center()
        .justify_center()
        .flex_none()
        .gap(px(4.));
    row = if icon_only {
        row.w(px(18.))
    } else if icon.is_none() {
        row.px(px(6.))
    } else {
        row.pl(px(4.)).pr(px(6.))
    };
    if let Some(icon) = icon {
        row = row.child(icon);
    }
    if !icon_only {
        row = row.child(
            div()
                .text_size(px(11.))
                .line_height(px(16.))
                .font_weight(FontWeight::MEDIUM)
                .child(label.to_string()),
        );
    }
    row.into_any_element()
}

fn shine(text: String, color: Hsla, width: f32, id: String) -> AnyElement {
    div()
        .relative()
        .h(px(16.))
        .w(px(width))
        .overflow_hidden()
        .child(
            div()
                .w(px(width))
                .truncate()
                .text_size(px(12.))
                .line_height(px(16.))
                .text_color(color)
                .child(text),
        )
        .child(
            div()
                .absolute()
                .top(px(0.))
                .h(px(16.))
                .w(px(36.))
                .bg(linear_gradient(
                    90.,
                    LinearColorStop {
                        color: hue(0xffffff00),
                        percentage: 0.,
                    },
                    LinearColorStop {
                        color: hue(0xffffffcc),
                        percentage: 1.,
                    },
                ))
                .with_animation(
                    id,
                    Animation::new(Duration::from_millis(2000)).repeat(),
                    move |el, t| el.left(px(-40. + t * (width + 80.))),
                ),
        )
        .into_any_element()
}

fn meter_row(id: &str, portion: f32, color: Hsla, num: &str, skin: &Skin) -> AnyElement {
    let ease = skin.ease;
    let portion = portion.clamp(0., 1.);
    let id = id.to_string();
    div()
        .h(px(14.))
        .flex()
        .items_center()
        .gap(px(8.))
        .child(
            div()
                .flex_1()
                .h(px(3.))
                .rounded(px(2.))
                .bg(skin.fill)
                .overflow_hidden()
                .child(div().h(px(3.)).rounded(px(2.)).bg(color).with_animation(
                    id,
                    Animation::new(Duration::from_millis(700)).with_easing(ease),
                    move |el, t| el.w(relative((portion * t).max(0.001))),
                )),
        )
        .child(
            div()
                .flex_none()
                .text_size(px(11.))
                .line_height(px(14.))
                .text_color(skin.muted)
                .child(num.to_string()),
        )
        .into_any_element()
}

fn foot_line(arrow: bool, primary: Option<&str>, rest: &str, skin: &Skin) -> AnyElement {
    let mut row = div()
        .flex()
        .flex_1()
        .items_center()
        .gap(px(4.))
        .min_w_0()
        .text_size(px(11.))
        .line_height(px(14.))
        .text_color(skin.muted);
    if arrow {
        row = row.child(glyph(Glyph::Arrow, 11., skin.muted));
    }
    if let Some(name) = primary.filter(|name| !name.is_empty()) {
        row = row.child(
            div()
                .flex_none()
                .max_w(relative(0.6))
                .truncate()
                .font_weight(FontWeight::MEDIUM)
                .text_color(skin.text)
                .child(name.to_string()),
        );
    }
    if !rest.is_empty() {
        row = row.child(div().min_w_0().truncate().child(rest.to_string()));
    }
    row.into_any_element()
}

fn wash(id: String, color: Hsla) -> AnyElement {
    div()
        .absolute()
        .top(px(0.))
        .left(px(0.))
        .right(px(0.))
        .bottom(px(0.))
        .overflow_hidden()
        .with_animation(
            id,
            Animation::new(Duration::from_millis(950)),
            move |el, t| {
                let fade = if t < 0.3 {
                    1.
                } else {
                    1. - ease_default((t - 0.3) / 0.7)
                };
                let h = 28. + ease_io(t) * 96.;
                el.child(
                    div()
                        .absolute()
                        .top(px(0.))
                        .left(px(0.))
                        .right(px(0.))
                        .h(px(h))
                        .bg(linear_gradient(
                            180.,
                            LinearColorStop {
                                color: color.opacity(0.45 * fade),
                                percentage: 0.,
                            },
                            LinearColorStop {
                                color: color.opacity(0.),
                                percentage: 1.,
                            },
                        )),
                )
            },
        )
        .into_any_element()
}

fn glow_for(
    state: &AgentRouterState,
    geom: &Geom,
    seat: Option<u8>,
    skin: &Skin,
) -> Option<AnyElement> {
    let (idx, stage) = state.place;
    if let Some(i) = seat {
        if stage == 2 && idx >= 0 && !state.forced[idx as usize] {
            let dest = state.moved[idx as usize].unwrap_or(REQS[idx as usize].to);
            if dest == i {
                let dur = hop_ms(curve_len(&out_curve(geom, dest)));
                if arriving(state.motion - state.stage_at, dur) {
                    return Some(wash(
                        format!("artr-got-{i}-{}-{idx}", state.loop_n),
                        hue(SEATS[i as usize].color),
                    ));
                }
            }
        }
        if let Some(hop) = state.manual {
            if hop.dest == i && i < 4 {
                let dur = hop_ms(curve_len(&out_curve(geom, i)));
                if arriving(state.motion - hop.at, dur) {
                    return Some(wash(
                        format!("artr-got-m-{}-{}-{}", hop.key, i, hop.at as u32),
                        hue(SEATS[i as usize].color),
                    ));
                }
            }
        }
        return None;
    }
    if stage == 1 && idx >= 0 && !state.forced[idx as usize] {
        let dur = hop_ms(curve_len(&in_curve(geom)));
        if arriving(state.motion - state.stage_at, dur) {
            return Some(wash(
                format!("artr-got-hub-{}-{idx}", state.loop_n),
                skin.blue,
            ));
        }
    }
    None
}
