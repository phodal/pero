use std::time::Duration;

use gpui_kit::prelude::*;
use gpui_kit::*;

use super::super::gallery::Gallery;
use super::draw::{channel_icon, glyph, hue, Glyph};
use super::stage::{score_glyph, Hit};
use super::{
    flying, items, pct, score_of, AgentRouterState, Geom, Item, Phase, Skin, Tag, R, SEATS, W,
};

pub(super) fn node(
    id: String,
    rect: R,
    dim: bool,
    open: bool,
    skin: &Skin,
    rows: Vec<AnyElement>,
    foot: AnyElement,
    wash: Option<AnyElement>,
    hit: Hit,
    cx: &mut Context<Gallery>,
) -> AnyElement {
    let ease = skin.ease;
    let y = rect.y;
    let mut face = div()
        .relative()
        .overflow_hidden()
        .flex()
        .flex_col()
        .gap(px(6.))
        .w_full();
    if let Some(wash) = wash {
        face = face.child(wash);
    }
    for row in rows {
        face = face.child(row);
    }
    let body = if skin.clean {
        let lift = skin.lift.clone();
        let shadow = if open {
            lift.clone()
        } else {
            skin.shadow.clone()
        };
        hook(
            face.rounded(px(8.))
                .bg(skin.card)
                .pt(px(10.))
                .px(px(10.))
                .pb(px(9.))
                .h_full()
                .shadow(shadow)
                .hover(move |style| style.shadow(lift))
                .child(foot),
            id.clone(),
            hit,
            cx,
        )
    } else {
        let lift = skin.lift.clone();
        let shadow = if open {
            lift.clone()
        } else {
            skin.shadow.clone()
        };
        let group = format!("artr-g-{id}");
        let inner = face
            .rounded(px(12.))
            .bg(skin.card)
            .pt(px(9.))
            .px(px(10.))
            .pb(px(10.))
            .shadow(shadow)
            .group_hover(group.clone(), move |style| style.shadow(lift));
        let tray = div()
            .rounded(px(16.))
            .bg(skin.tray)
            .p(px(4.))
            .h_full()
            .flex()
            .flex_col()
            .group(group)
            .child(inner)
            .child(
                div()
                    .h(px(28.))
                    .pt(px(2.))
                    .px(px(6.))
                    .flex()
                    .items_center()
                    .child(foot),
            );
        hook(tray, id.clone(), hit, cx)
    };
    div()
        .absolute()
        .left(px(rect.x))
        .w(px(rect.w))
        .h(px(rect.h))
        .child(body)
        .with_animation(
            format!("artr-in-{id}"),
            Animation::new(Duration::from_millis(380)).with_easing(ease),
            move |el, t| {
                el.top(px(y + 6. * (1. - t)))
                    .opacity(t * if dim { 0.4 } else { 1. })
            },
        )
        .into_any_element()
}

fn hook(el: Div, id: String, hit: Hit, cx: &mut Context<Gallery>) -> AnyElement {
    let el = el.id(id);
    match hit {
        Hit::None => el.into_any_element(),
        Hit::Req(key) => el
            .cursor_pointer()
            .on_click(cx.listener(move |g, _, _, cx| {
                g.agent_router.auto = false;
                if g.agent_router.open == Some(key) {
                    g.agent_router.open = None;
                } else {
                    g.agent_router.open = Some(key);
                    g.agent_router.open_n = g.agent_router.open_n.wrapping_add(1);
                }
                cx.notify();
            }))
            .into_any_element(),
        Hit::Agent(i) => el
            .cursor_pointer()
            .on_click(cx.listener(move |g, _, _, cx| {
                g.agent_router.auto = false;
                g.agent_router.picked = if g.agent_router.picked == Some(i) {
                    None
                } else {
                    Some(i)
                };
                cx.notify();
            }))
            .into_any_element(),
    }
}

pub(super) fn inbox(
    state: &AgentRouterState,
    list: &[Item],
    lane: u8,
    geom: &Geom,
    skin: &Skin,
    cx: &mut Context<Gallery>,
) -> AnyElement {
    let shown: Vec<&Item> = list
        .iter()
        .filter(|item| {
            item.to == Some(lane)
                && item.status == Phase::Routed
                && !flying(state, geom, item.key, lane)
        })
        .collect();
    let rect = geom.inbox[lane as usize];
    let dim = state.picked.is_some() && state.picked != Some(lane);
    let mut boxen = div()
        .absolute()
        .left(px(rect.x))
        .top(px(rect.y))
        .w(px(rect.w))
        .h(px(rect.h))
        .relative()
        .rounded(px(14.))
        .bg(skin.lane)
        .overflow_hidden()
        .p(px(4.));
    if dim {
        boxen = boxen.opacity(0.4);
    }
    boxen = boxen.child(
        div()
            .h(px(28.))
            .pl(px(8.))
            .pr(px(5.))
            .flex()
            .items_center()
            .justify_between()
            .child(
                div()
                    .text_size(px(11.5))
                    .font_weight(FontWeight::MEDIUM)
                    .text_color(skin.muted)
                    .child("Task queue"),
            )
            .child(
                div()
                    .min_w(px(18.))
                    .h(px(18.))
                    .px(px(5.))
                    .rounded(px(6.))
                    .bg(skin.fill)
                    .flex()
                    .items_center()
                    .justify_center()
                    .text_size(px(11.))
                    .font_weight(FontWeight::MEDIUM)
                    .text_color(skin.text)
                    .child(shown.len().to_string()),
            ),
    );
    if shown.is_empty() {
        boxen = boxen.child(
            div()
                .pt(px(18.))
                .pb(px(20.))
                .w_full()
                .flex()
                .justify_center()
                .text_size(px(12.))
                .text_color(skin.muted)
                .child("No tasks yet"),
        );
    } else {
        let mut stack = div().flex().flex_col().gap(px(4.));
        for item in shown {
            stack = stack.child(mail(state, item, lane, skin, cx));
        }
        boxen = boxen.child(stack);
    }
    boxen
        .child(
            div()
                .absolute()
                .left(px(0.))
                .right(px(0.))
                .bottom(px(0.))
                .h(px(56.))
                .bg(linear_gradient(
                    180.,
                    LinearColorStop {
                        color: skin.page.opacity(0.),
                        percentage: 0.,
                    },
                    LinearColorStop {
                        color: skin.page,
                        percentage: 1.,
                    },
                )),
        )
        .into_any_element()
}

fn mail(
    state: &AgentRouterState,
    item: &Item,
    lane: u8,
    skin: &Skin,
    cx: &mut Context<Gallery>,
) -> AnyElement {
    let open = state.open == Some(item.key);
    let dim = state.picked.is_some() && item.to != state.picked;
    let ease = skin.ease;
    let key = item.key;
    let dest = item.to.unwrap_or(lane);
    let hot = skin.mail_hot.clone();
    let shadow = if open { hot.clone() } else { skin.mail.clone() };
    let mut card = div()
        .rounded(px(10.))
        .bg(skin.card)
        .pt(px(8.))
        .pb(px(8.))
        .px(px(10.))
        .flex()
        .flex_col()
        .gap(px(3.))
        .shadow(shadow)
        .hover(move |style| style.shadow(hot))
        .child(
            div()
                .truncate()
                .text_size(px(12.))
                .line_height(px(16.))
                .font_weight(FontWeight(450.))
                .text_color(skin.ink)
                .child(item.spec.title),
        )
        .child(mail_meta(item, skin));
    if !item.spec.tags.is_empty() {
        card = card.child(tag_row(item.spec.tags, skin));
    }
    card.id(format!("artr-mail-{key}-{dest}"))
        .cursor_pointer()
        .on_click(cx.listener(move |g, _, _, cx| {
            g.agent_router.auto = false;
            if g.agent_router.open == Some(key) {
                g.agent_router.open = None;
            } else {
                g.agent_router.open = Some(key);
                g.agent_router.open_n = g.agent_router.open_n.wrapping_add(1);
            }
            cx.notify();
        }))
        .with_animation(
            format!("artr-drop-{key}-{dest}"),
            Animation::new(Duration::from_millis(420)).with_easing(ease),
            move |el, t| {
                el.mt(px(-6. * (1. - t)))
                    .opacity(t * if dim { 0.4 } else { 1. })
            },
        )
        .into_any_element()
}

fn mail_meta(item: &Item, skin: &Skin) -> AnyElement {
    let mut row = div()
        .flex()
        .items_center()
        .gap(px(5.))
        .min_w_0()
        .text_size(px(11.))
        .line_height(px(15.))
        .text_color(skin.muted)
        .child(channel_icon(item.spec.channel, 12., skin.muted))
        .child(div().flex_1().min_w_0().truncate().child(item.spec.from));
    if item.status == Phase::Escalated {
        row = row.child(
            div()
                .flex_none()
                .font_weight(FontWeight::MEDIUM)
                .text_color(skin.warn_fg)
                .child("Needs you"),
        );
    } else if let Some(conf) = item.confidence {
        row = row.child(
            div()
                .flex_none()
                .font_weight(FontWeight::MEDIUM)
                .text_color(skin.text)
                .child(format!("{}%", pct(conf))),
        );
    }
    row.into_any_element()
}

fn tag_row(tags: &[Tag], skin: &Skin) -> AnyElement {
    let mut row = div().flex().gap(px(4.)).mt(px(3.));
    for tag in tags.iter().take(3) {
        let (bg, fg) = match tag.tint {
            Some(tint) => (hue((tint << 8) | 0x1f), hue((tint << 8) | 0xff)),
            None => (skin.fill, skin.text),
        };
        row = row.child(
            div()
                .h(px(18.))
                .px(px(6.))
                .rounded(px(6.))
                .bg(bg)
                .text_color(fg)
                .text_size(px(10.5))
                .line_height(px(18.))
                .font_weight(FontWeight::MEDIUM)
                .child(tag.label),
        );
    }
    row.into_any_element()
}

pub(super) fn human_tag(
    state: &AgentRouterState,
    list: &[Item],
    geom: &Geom,
    skin: &Skin,
) -> AnyElement {
    let queued = list
        .iter()
        .filter(|item| item.status == Phase::Escalated)
        .count();
    let ease = skin.ease;
    let mut tag = div()
        .absolute()
        .left(px(geom.hub.right() + 44.))
        .top(px(geom.hub.cy() - 10.))
        .h(px(20.))
        .px(px(7.))
        .rounded(px(6.))
        .bg(skin.human_bg)
        .text_color(skin.brand_fg)
        .text_size(px(11.))
        .font_weight(FontWeight::MEDIUM)
        .flex()
        .items_center()
        .opacity(if state.picked.is_some() { 0.4 } else { 1. })
        .child("Human");
    if queued > 0 {
        let n = queued;
        let loop_n = state.loop_n;
        tag = tag.child(
            div()
                .overflow_hidden()
                .with_animation(
                    format!("artr-hn-{loop_n}-{n}"),
                    Animation::new(Duration::from_millis(320)).with_easing(ease),
                    move |el, t| el.w(px(4. + 16. * t)).opacity(t),
                )
                .child(
                    div()
                        .pl(px(5.))
                        .font_weight(FontWeight::SEMIBOLD)
                        .child(n.to_string()),
                ),
        );
    }
    tag.into_any_element()
}

struct Pop {
    x: f32,
    y: f32,
    dx: f32,
    dy: f32,
}

fn anchor_of(state: &AgentRouterState, item: &Item, list: &[Item], geom: &Geom) -> R {
    if matches!(item.status, Phase::New | Phase::Routing) {
        return geom.slot;
    }
    let Some(dest) = item.to else {
        return geom.slot;
    };
    if dest >= 3 {
        return R {
            x: geom.hub.right() + 44.,
            y: geom.hub.cy() - 10.,
            w: 72.,
            h: 20.,
        };
    }
    if flying(state, geom, item.key, dest) {
        return geom.lane[dest as usize];
    }
    let mut y = geom.inbox[dest as usize].y + 32.;
    for other in list.iter().filter(|other| {
        other.to == Some(dest)
            && other.status == Phase::Routed
            && !flying(state, geom, other.key, dest)
    }) {
        let h = if other.spec.tags.is_empty() { 50. } else { 72. };
        if other.key == item.key {
            return R {
                x: geom.inbox[dest as usize].x + 4.,
                y,
                w: geom.inbox[dest as usize].w - 8.,
                h,
            };
        }
        y += h + 4.;
    }
    geom.lane[dest as usize]
}

fn panel_pos(anchor: R, map_top: f32, total_h: f32) -> Pop {
    let ph = 280.;
    let pw = 248.;
    let top = map_top + anchor.y;
    let y = (top + anchor.h / 2. - ph / 2.).clamp(8., (total_h - ph - 8.).max(8.));
    if anchor.right() + 8. + pw <= W - 8. {
        Pop {
            x: anchor.right() + 8.,
            y,
            dx: -4.,
            dy: 0.,
        }
    } else if anchor.x - 8. - pw >= 8. {
        Pop {
            x: anchor.x - 8. - pw,
            y,
            dx: 4.,
            dy: 0.,
        }
    } else if top + anchor.h + 6. + ph <= total_h - 8. {
        Pop {
            x: anchor.x.clamp(8., W - pw - 8.),
            y: top + anchor.h + 6.,
            dx: 0.,
            dy: -4.,
        }
    } else {
        Pop {
            x: anchor.x.clamp(8., W - pw - 8.),
            y: (top - 6. - ph).max(8.),
            dx: 0.,
            dy: 4.,
        }
    }
}

pub(super) fn panel(
    state: &AgentRouterState,
    item: &Item,
    list: &[Item],
    geom: &Geom,
    skin: &Skin,
    cx: &mut Context<Gallery>,
) -> AnyElement {
    let pop = panel_pos(anchor_of(state, item, list, geom), geom.map_top, geom.h);
    let ease = skin.ease;
    let open_n = state.open_n;
    let key = item.key;
    div()
        .absolute()
        .w(px(248.))
        .pt(px(10.))
        .px(px(10.))
        .pb(px(11.))
        .flex()
        .flex_col()
        .gap(px(8.))
        .rounded(px(8.))
        .bg(skin.card)
        .shadow(skin.pop.clone())
        .text_size(px(12.))
        .line_height(px(16.))
        .child(
            div()
                .flex()
                .items_center()
                .gap(px(8.))
                .child(
                    div()
                        .flex_1()
                        .min_w_0()
                        .truncate()
                        .font_weight(FontWeight::MEDIUM)
                        .text_color(skin.strong)
                        .child(item.spec.title),
                )
                .child(
                    div()
                        .id(format!("artr-close-{key}-{open_n}"))
                        .size(px(20.))
                        .mt(px(-2.))
                        .mr(px(-3.))
                        .mb(px(-2.))
                        .rounded(px(5.))
                        .flex()
                        .items_center()
                        .justify_center()
                        .cursor_pointer()
                        .hover({
                            let fill = skin.fill;
                            move |style| style.bg(fill)
                        })
                        .on_click(cx.listener(move |g, _, _, cx| {
                            g.agent_router.auto = false;
                            g.agent_router.open = None;
                            cx.notify();
                        }))
                        .child(glyph(Glyph::Close, 12., skin.muted)),
                ),
        )
        .child(
            div()
                .max_h(px(48.))
                .overflow_hidden()
                .text_color(skin.text)
                .child(item.spec.preview),
        )
        .child(score_list(state, item, skin, cx))
        .child(div().text_color(skin.muted).child(item.reason))
        .with_animation(
            format!("artr-pop-{open_n}"),
            Animation::new(Duration::from_millis(200)).with_easing(ease),
            move |el, t| {
                el.left(px(pop.x + pop.dx * (1. - t)))
                    .top(px(pop.y + pop.dy * (1. - t)))
                    .opacity(t)
            },
        )
        .into_any_element()
}

fn score_list(
    state: &AgentRouterState,
    item: &Item,
    skin: &Skin,
    cx: &mut Context<Gallery>,
) -> AnyElement {
    let mut order = [0u8, 1, 2, 3];
    order.sort_by(|a, b| {
        let left = score_of(item, *b).unwrap_or(0.);
        let right = score_of(item, *a).unwrap_or(0.);
        left.partial_cmp(&right)
            .unwrap_or(std::cmp::Ordering::Equal)
    });
    let mut list = div()
        .flex()
        .flex_col()
        .gap(px(2.))
        .py(px(6.))
        .border_t(px(0.5))
        .border_b(px(0.5))
        .border_color(skin.line);
    for seat in order {
        list = list.child(score_row(state, item, seat, skin, cx));
    }
    list.into_any_element()
}

fn score_row(
    state: &AgentRouterState,
    item: &Item,
    seat: u8,
    skin: &Skin,
    cx: &mut Context<Gallery>,
) -> AnyElement {
    let value = score_of(item, seat);
    let chosen = item.to == Some(seat);
    let color = hue(SEATS[seat as usize].color);
    let ease = skin.ease;
    let portion = value.unwrap_or(0.).clamp(0., 1.);
    let open_n = state.open_n;
    let key = item.key;
    let fill = skin.fill;
    let name_color = if chosen { skin.strong } else { skin.text };
    let weight = if chosen {
        FontWeight::MEDIUM
    } else {
        FontWeight::NORMAL
    };
    div()
        .id(format!("artr-score-{open_n}-{key}-{seat}"))
        .h(px(26.))
        .px(px(6.))
        .rounded(px(6.))
        .flex()
        .items_center()
        .gap(px(8.))
        .cursor_pointer()
        .hover(move |style| style.bg(fill))
        .child(score_glyph(seat, skin))
        .child(
            div()
                .flex_1()
                .min_w_0()
                .truncate()
                .text_size(px(12.))
                .font_weight(weight)
                .text_color(name_color)
                .child(SEATS[seat as usize].name),
        )
        .child(
            div()
                .w(px(56.))
                .h(px(3.))
                .rounded(px(2.))
                .bg(skin.fill)
                .overflow_hidden()
                .child(div().h(px(3.)).rounded(px(2.)).bg(color).with_animation(
                    format!("artr-bar-{open_n}-{seat}"),
                    Animation::new(Duration::from_millis(520)).with_easing(ease),
                    move |el, t| el.w(relative((portion * t).max(0.001))),
                )),
        )
        .child(
            div()
                .w(px(30.))
                .flex()
                .justify_end()
                .text_size(px(11.))
                .text_color(skin.muted)
                .child(
                    value
                        .map(|v| format!("{}%", pct(v)))
                        .unwrap_or_else(|| "—".to_string()),
                ),
        )
        .on_click(cx.listener(move |g, _, _, cx| {
            g.agent_router.auto = false;
            let list = items(&g.agent_router);
            if list
                .iter()
                .find(|entry| entry.key == key)
                .and_then(|entry| entry.to)
                != Some(seat)
            {
                g.agent_router.send(key, seat);
            }
            cx.notify();
        }))
        .into_any_element()
}
