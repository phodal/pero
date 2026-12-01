//! Painted surface for the Response Stream preview.

use std::sync::Arc;

use gpui_kit::prelude::*;
use gpui_kit::*;

use super::gallery::Gallery;
use super::lanes::Look;
use super::response_stream::{
    caret_opacity, head_end, hue, mark_bits, meta_line, pixel_opacity, rise, shine_opacity, word_fade,
    words, Phase, ResponseStreamState, ASK, BEND_LABEL, ERROR, PIXEL_DELAY, QUEUE_TEXT, STEER_TEXT,
    WORD_FADE,
};

#[derive(Clone, Copy, PartialEq, Eq)]
enum Glyph {
    Stop,
    Play,
    Retry,
    Close,
    Copy,
    Check,
    Steer,
    Clock,
    Alert,
}

fn nums() -> FontFeatures {
    FontFeatures(Arc::new(vec![("tnum".into(), 1)]))
}

#[derive(Clone, Copy)]
struct Skin {
    clean: bool,
    card: Hsla,
    strong: Hsla,
    ink: Hsla,
    text: Hsla,
    muted: Hsla,
    faint: Hsla,
    icon: Hsla,
    line: Hsla,
    fill: Hsla,
    wash: Hsla,
    mark: Hsla,
    blue: Hsla,
    blue_bg: Hsla,
    red: Hsla,
    red_bg: Hsla,
    ok: Hsla,
    font: f32,
    leading: f32,
    head: f32,
    body_gap: f32,
    chip_h: f32,
    chip_r: f32,
    chip_pl: f32,
    chip_pr: f32,
    x: f32,
    x_r: f32,
    badge_h: f32,
    badge_r: f32,
    badge_px: f32,
    btn_h: f32,
    btn_r: f32,
    btn_pl: f32,
    btn_pr: f32,
    foot_h: f32,
    foot_mt: f32,
    kbd_r: f32,
    kbd_px: f32,
    icon_btn: f32,
    icon_r: f32,
    caret_h: f32,
    ask_r: f32,
    ask_br: f32,
}

fn skin(clean: bool) -> Skin {
    Skin {
        clean,
        card: hue(0xffffffff),
        strong: hue(if clean { 0x000000ff } else { 0x171717ff }),
        ink: hue(if clean { 0x000000e0 } else { 0x171717ff }),
        text: hue(if clean { 0x0000009c } else { 0x6b6b6bff }),
        muted: hue(if clean { 0x00000073 } else { 0x8f8f8fff }),
        faint: hue(if clean { 0x00000045 } else { 0xb5b5b5ff }),
        icon: hue(if clean { 0x00000072 } else { 0x8f8f8fff }),
        line: hue(if clean { 0x0000000f } else { 0xe6e6e8ff }),
        fill: hue(if clean { 0x0000000f } else { 0xf0f0f0ff }),
        wash: hue(if clean { 0x00000008 } else { 0xf4f4f5ff }),
        mark: hue(0x0060e2c7),
        blue: hue(0x0060e2d9),
        blue_bg: hue(0x0060e212),
        red: hue(0xc4320aff),
        red_bg: hue(0xf0443817),
        ok: hue(0x1e8a4fff),
        font: if clean { 13. } else { 14. },
        leading: if clean { 20. } else { 22. },
        head: if clean { 20. } else { 22. },
        body_gap: if clean { 10. } else { 12. },
        chip_h: if clean { 28. } else { 32. },
        chip_r: if clean { 7. } else { 999. },
        chip_pl: if clean { 8. } else { 10. },
        chip_pr: if clean { 4. } else { 5. },
        x: if clean { 22. } else { 24. },
        x_r: if clean { 5. } else { 999. },
        badge_h: if clean { 20. } else { 22. },
        badge_r: if clean { 5. } else { 999. },
        badge_px: if clean { 6. } else { 8. },
        btn_h: if clean { 28. } else { 30. },
        btn_r: if clean { 6. } else { 999. },
        btn_pl: if clean { 8. } else { 10. },
        btn_pr: if clean { 10. } else { 12. },
        foot_h: if clean { 28. } else { 30. },
        foot_mt: if clean { 10. } else { 12. },
        kbd_r: if clean { 4. } else { 999. },
        kbd_px: if clean { 5. } else { 6. },
        icon_btn: if clean { 28. } else { 30. },
        icon_r: if clean { 6. } else { 999. },
        caret_h: if clean { 15. } else { 16. },
        ask_r: if clean { 12. } else { 16. },
        ask_br: if clean { 4. } else { 6. },
    }
}

fn shade(x: f32, y: f32, blur: f32, spread: f32, color: u32) -> BoxShadow {
    BoxShadow::new(px(x), px(y), hue(color))
        .blur_radius(px(blur))
        .spread_radius(px(spread))
}

fn ask_shadow() -> Vec<BoxShadow> {
    vec![
        shade(0., 0., 0., 0.5, 0x0000000f),
        shade(0., 1., 1., -1., 0x0000001a),
        shade(0., 1., 2., 0., 0x0000000d),
    ]
}

fn face_shadow(clean: bool) -> Vec<BoxShadow> {
    if clean {
        ask_shadow()
    } else {
        vec![shade(0., 0., 0., 1., 0xecececff), shade(0., 1., 2., 0., 0x0000000a)]
    }
}

fn face_hover(clean: bool) -> Vec<BoxShadow> {
    if clean {
        vec![shade(0., 0., 0., 0.5, 0x00000024), shade(0., 1., 2., 0., 0x00000014)]
    } else {
        vec![shade(0., 0., 0., 1., 0xdcdcdcff), shade(0., 1., 2., 0., 0x00000014)]
    }
}

fn inset_ring(spread: f32, color: Hsla) -> BoxShadow {
    BoxShadow::new(px(0.), px(0.), color)
        .spread_radius(px(spread))
        .inset()
}

pub(crate) fn view(
    state: &ResponseStreamState,
    look: Look,
    cx: &mut Context<Gallery>,
) -> AnyElement {
    let sk = skin(look == Look::Clean);
    let body = if state.hidden {
        gone_line()
    } else {
        stream(state, &sk, cx)
    };
    div()
        .id("response-stream")
        .w(px(520.))
        .min_h(px(330.))
        .flex()
        .flex_col()
        .gap(px(16.))
        .font_family("Inter")
        .cursor_pointer()
        .on_click(cx.listener(|g, _, _, cx| {
            g.response_stream.pause();
            cx.notify();
        }))
        .child(ask_bubble(&sk))
        .child(body)
        .into_any_element()
}

fn ask_bubble(sk: &Skin) -> AnyElement {
    div()
        .self_end()
        .max_w(px(416.))
        .px(px(12.))
        .py(px(8.))
        .rounded_tl(px(sk.ask_r))
        .rounded_tr(px(sk.ask_r))
        .rounded_br(px(sk.ask_br))
        .rounded_bl(px(sk.ask_r))
        .bg(sk.card)
        .shadow(ask_shadow())
        .text_size(px(13.))
        .line_height(px(20.))
        .text_color(hue(0x000000e0))
        .whitespace_normal()
        .child(ASK)
        .into_any_element()
}

fn gone_line() -> AnyElement {
    div()
        .pl(px(24.))
        .text_size(px(12.))
        .line_height(px(16.))
        .text_color(hue(0x00000073))
        .child("Answer dismissed")
        .into_any_element()
}

fn stream(state: &ResponseStreamState, sk: &Skin, cx: &mut Context<Gallery>) -> AnyElement {
    let mut column = div().w_full().flex().flex_col();
    if state.steer || state.queue {
        column = column.child(div().w_full().mb(px(12.)).child(chips(state, sk, cx)));
    }
    column
        .child(head(state, sk))
        .child(body(state, sk))
        .child(footer(state, sk, cx))
        .into_any_element()
}

fn chips(state: &ResponseStreamState, sk: &Skin, cx: &mut Context<Gallery>) -> AnyElement {
    let mut column = div().w_full().flex().flex_col().gap(px(4.));
    if state.steer {
        column = column.child(chip(
            sk,
            Glyph::Steer,
            "Steer",
            sk.blue,
            sk.blue_bg,
            STEER_TEXT,
            state.motion - state.steer_at,
            "rstr-x-steer",
            cx,
            ResponseStreamState::drop_steer,
        ));
    }
    if state.queue {
        column = column.child(chip(
            sk,
            Glyph::Clock,
            "Next",
            sk.text,
            sk.fill,
            QUEUE_TEXT,
            state.motion - state.queue_at,
            "rstr-x-queue",
            cx,
            ResponseStreamState::drop_queue,
        ));
    }
    column.into_any_element()
}

fn chip(
    sk: &Skin,
    icon: Glyph,
    badge: &'static str,
    fg: Hsla,
    bg: Hsla,
    text: &'static str,
    age: f32,
    xid: &'static str,
    cx: &mut Context<Gallery>,
    f: fn(&mut ResponseStreamState),
) -> AnyElement {
    let u = rise(age);
    let wash = sk.wash;
    div()
        .w_full()
        .h(px(sk.chip_h))
        .pl(px(sk.chip_pl))
        .pr(px(sk.chip_pr))
        .rounded(px(sk.chip_r))
        .flex()
        .items_center()
        .gap(px(8.))
        .bg(sk.card)
        .shadow(face_shadow(sk.clean))
        .opacity(u)
        .top(px((1. - u) * 4.))
        .child(glyph(icon, sk.icon, 14.))
        .child(pill(sk, badge, fg, bg, None))
        .child(
            div()
                .flex_1()
                .min_w(px(0.))
                .overflow_hidden()
                .text_ellipsis()
                .whitespace_nowrap()
                .text_size(px(sk.font))
                .line_height(px(sk.chip_h))
                .text_color(sk.text)
                .child(text),
        )
        .child(
            div()
                .id(xid)
                .size(px(sk.x))
                .rounded(px(sk.x_r))
                .flex()
                .flex_shrink_0()
                .items_center()
                .justify_center()
                .cursor_pointer()
                .hover(move |el| el.bg(wash))
                .on_click(cx.listener(move |g, _, _, cx| {
                    cx.stop_propagation();
                    f(&mut g.response_stream);
                    cx.notify();
                }))
                .child(glyph(Glyph::Close, sk.icon, 12.)),
        )
        .into_any_element()
}

fn pill(sk: &Skin, label: &'static str, fg: Hsla, bg: Hsla, mark: Option<Glyph>) -> AnyElement {
    let mut badge = div()
        .h(px(sk.badge_h))
        .px(px(sk.badge_px))
        .rounded(px(sk.badge_r))
        .flex()
        .flex_shrink_0()
        .items_center()
        .gap(px(4.))
        .bg(bg);
    if let Some(kind) = mark {
        badge = badge.child(glyph(kind, fg, 12.));
    }
    badge
        .child(
            div()
                .text_size(px(12.))
                .line_height(px(sk.badge_h))
                .font_weight(FontWeight::MEDIUM)
                .text_color(fg)
                .whitespace_nowrap()
                .child(label),
        )
        .into_any_element()
}

fn head(state: &ResponseStreamState, sk: &Skin) -> AnyElement {
    let busy = state.phase == Phase::Streaming;
    let mut row = div()
        .h(px(sk.head))
        .w_full()
        .flex()
        .items_center()
        .gap(px(8.))
        .child(pixels(busy, state.motion, sk.mark))
        .child(
            div()
                .min_w(px(0.))
                .overflow_hidden()
                .text_ellipsis()
                .whitespace_nowrap()
                .text_size(px(sk.font))
                .line_height(px(sk.head))
                .font_weight(FontWeight::MEDIUM)
                .text_color(sk.strong)
                .child("Atlas"),
        );
    if busy {
        row = row.child(
            div()
                .flex_shrink_0()
                .text_size(px(12.))
                .line_height(px(sk.head))
                .text_color(sk.muted)
                .child("Writing"),
        );
    }
    row.into_any_element()
}

fn pixels(busy: bool, motion: f32, color: Hsla) -> AnyElement {
    let bits = mark_bits("atlas");
    let mut mark = div().size(px(16.)).flex_shrink_0().relative();
    for i in 0..9 {
        let op = if busy {
            pixel_opacity(PIXEL_DELAY[i], motion)
        } else if bits[i] {
            1.
        } else {
            0.
        };
        let col = (i % 3) as f32;
        let row = (i / 3) as f32;
        mark = mark.child(
            div()
                .absolute()
                .left(px(2. + col * 4.5))
                .top(px(2. + row * 4.5))
                .size(px(3.))
                .rounded(px(0.75))
                .bg(color)
                .opacity(op),
        );
    }
    mark.into_any_element()
}

fn body(state: &ResponseStreamState, sk: &Skin) -> AnyElement {
    let mut column = div()
        .mt(px(8.))
        .pl(px(24.))
        .w_full()
        .min_w(px(0.))
        .flex()
        .flex_col()
        .gap(px(sk.body_gap));
    if state.pos == 0 {
        column = column.child(empty_line(state, sk));
    } else if let Some(split) = head_end(state.pos, state.bend) {
        column = column.child(paragraph(state, sk, 0, split, false));
        column = column.child(bend_row(sk));
        column = column.child(paragraph(state, sk, split, state.pos, true));
    } else {
        column = column.child(paragraph(state, sk, 0, state.pos, true));
    }
    if state.phase == Phase::Failed {
        column = column.child(
            div()
                .mt(px(-2.))
                .text_size(px(12.))
                .line_height(px(18.))
                .text_color(sk.text)
                .whitespace_normal()
                .child(ERROR),
        );
    }
    if state.phase == Phase::Stopped {
        let u = rise(state.motion - state.stop_at);
        column = column.child(
            div()
                .mt(px(-2.))
                .h(px(16.))
                .w_full()
                .flex()
                .items_center()
                .gap(px(8.))
                .opacity(u)
                .top(px((1. - u) * 4.))
                .child(
                    div()
                        .text_size(px(11.))
                        .line_height(px(16.))
                        .text_color(sk.muted)
                        .child("Stopped"),
                )
                .child(rule(false, sk.line)),
        );
    }
    column.into_any_element()
}

fn empty_line(state: &ResponseStreamState, sk: &Skin) -> AnyElement {
    let streaming = state.phase == Phase::Streaming;
    let mut line = div().w_full().flex().flex_wrap().items_center().child(
        div()
            .text_size(px(sk.font))
            .line_height(px(sk.leading))
            .text_color(sk.muted)
            .opacity(if streaming {
                shine_opacity(state.motion)
            } else {
                1.
            })
            .child(if streaming { "Thinking" } else { "No answer yet" }),
    );
    if streaming {
        line = line.child(caret_el(sk, state.motion));
    }
    line.into_any_element()
}

fn paragraph(
    state: &ResponseStreamState,
    sk: &Skin,
    from: usize,
    to: usize,
    caret: bool,
) -> AnyElement {
    let mut row = div().w_full().min_w(px(0.)).flex().flex_wrap().items_center();
    for i in from..to {
        let age = state.born.get(i).map(|at| state.motion - *at).unwrap_or(WORD_FADE);
        let label = words()[i].replace(' ', "\u{00a0}");
        row = row.child(
            div()
                .flex_grow_0()
                .flex_shrink_0()
                .text_size(px(sk.font))
                .line_height(px(sk.leading))
                .text_color(sk.ink)
                .opacity(word_fade(age))
                .child(label),
        );
    }
    if caret && state.phase == Phase::Streaming {
        row = row.child(caret_el(sk, state.motion));
    }
    row.into_any_element()
}

fn bend_row(sk: &Skin) -> AnyElement {
    div()
        .h(px(16.))
        .w_full()
        .min_w(px(0.))
        .flex()
        .items_center()
        .gap(px(6.))
        .child(glyph(Glyph::Steer, sk.muted, 12.))
        .child(
            div()
                .min_w(px(0.))
                .overflow_hidden()
                .text_ellipsis()
                .whitespace_nowrap()
                .text_size(px(11.))
                .line_height(px(16.))
                .text_color(sk.muted)
                .child(BEND_LABEL),
        )
        .child(rule(true, sk.faint))
        .into_any_element()
}

fn caret_el(sk: &Skin, motion: f32) -> AnyElement {
    div()
        .flex_shrink_0()
        .ml(px(2.))
        .w(px(2.))
        .h(px(sk.caret_h))
        .rounded(px(1.))
        .bg(sk.mark)
        .opacity(caret_opacity(motion))
        .shadow(vec![shade(0., 0., 6., 1., 0x0060e25a)])
        .into_any_element()
}

fn rule(dashed: bool, color: Hsla) -> AnyElement {
    canvas(
        move |_, _, _| {},
        move |bounds, _, window, _| {
            let y = f32::from(bounds.origin.y) + f32::from(bounds.size.height) / 2.;
            let x0 = f32::from(bounds.origin.x);
            let x1 = x0 + f32::from(bounds.size.width);
            let mut path = stroke(0.5);
            if dashed {
                path = path.dash_array(&[px(2.5), px(2.5)]);
            }
            path.move_to(point(px(x0), px(y)));
            path.line_to(point(px(x1), px(y)));
            paint(path, color, window);
        },
    )
    .flex_1()
    .min_w(px(24.))
    .h(px(8.))
    .into_any_element()
}

fn footer(state: &ResponseStreamState, sk: &Skin, cx: &mut Context<Gallery>) -> AnyElement {
    let mut row = div()
        .mt(px(sk.foot_mt))
        .pl(px(24.))
        .min_h(px(sk.foot_h))
        .w_full()
        .flex()
        .items_center()
        .gap(px(6.));
    if state.phase == Phase::Streaming {
        row = row.child(control(
            "rstr-stop",
            sk,
            Glyph::Stop,
            Some("Stop"),
            Some("Esc"),
            sk.strong,
            cx,
            ResponseStreamState::stop_now,
        ));
    } else if state.phase == Phase::Stopped {
        row = row.child(control(
            "rstr-continue",
            sk,
            Glyph::Play,
            Some("Continue"),
            None,
            sk.strong,
            cx,
            ResponseStreamState::continue_now,
        ));
        row = row.child(control(
            "rstr-dismiss",
            sk,
            Glyph::Close,
            Some("Dismiss"),
            None,
            sk.strong,
            cx,
            ResponseStreamState::dismiss_now,
        ));
    } else if state.phase == Phase::Failed {
        row = row.child(pill(sk, "Failed", sk.red, sk.red_bg, Some(Glyph::Alert)));
        row = row.child(control(
            "rstr-retry",
            sk,
            Glyph::Retry,
            Some("Retry"),
            None,
            sk.strong,
            cx,
            ResponseStreamState::retry_now,
        ));
    } else {
        let copy_color = if state.copied { sk.ok } else { sk.icon };
        let copy_glyph = if state.copied { Glyph::Check } else { Glyph::Copy };
        row = row.child(control(
            "rstr-copy",
            sk,
            copy_glyph,
            None,
            None,
            copy_color,
            cx,
            ResponseStreamState::copy_now,
        ));
        row = row.child(control(
            "rstr-regen",
            sk,
            Glyph::Retry,
            None,
            None,
            sk.icon,
            cx,
            ResponseStreamState::regenerate,
        ));
        row = row.child(
            div()
                .ml(px(6.))
                .text_size(px(12.))
                .line_height(px(sk.foot_h))
                .text_color(sk.muted)
                .font_features(nums())
                .whitespace_nowrap()
                .child(meta_line()),
        );
    }
    row.into_any_element()
}

fn control(
    id: &'static str,
    sk: &Skin,
    kind: Glyph,
    label: Option<&'static str>,
    key: Option<&'static str>,
    color: Hsla,
    cx: &mut Context<Gallery>,
    f: fn(&mut ResponseStreamState),
) -> AnyElement {
    let mut btn = div().id(id).flex().items_center().cursor_pointer();
    if label.is_none() {
        let wash = sk.wash;
        btn = btn
            .size(px(sk.icon_btn))
            .rounded(px(sk.icon_r))
            .justify_center()
            .hover(move |el| el.bg(wash))
            .child(glyph(kind, color, 16.));
    } else {
        let clean = sk.clean;
        let h = sk.btn_h;
        btn = btn
            .h(px(h))
            .pl(px(sk.btn_pl))
            .pr(px(sk.btn_pr))
            .gap(px(6.))
            .rounded(px(sk.btn_r))
            .bg(sk.card)
            .shadow(face_shadow(clean))
            .hover(move |el| el.shadow(face_hover(clean)))
            .child(glyph(kind, color, 14.))
            .child(
                div()
                    .text_size(px(13.))
                    .line_height(px(h))
                    .font_weight(FontWeight::MEDIUM)
                    .text_color(sk.strong)
                    .whitespace_nowrap()
                    .child(label.unwrap_or("")),
            );
        if let Some(key) = key {
            btn = btn.child(kbd_el(sk, key));
        }
    }
    btn.on_click(cx.listener(move |g, _, _, cx| {
        cx.stop_propagation();
        f(&mut g.response_stream);
        cx.notify();
    }))
    .into_any_element()
}

fn kbd_el(sk: &Skin, label: &'static str) -> AnyElement {
    let spread = if sk.clean { 0.5 } else { 1. };
    div()
        .h(px(18.))
        .px(px(sk.kbd_px))
        .rounded(px(sk.kbd_r))
        .flex()
        .items_center()
        .bg(sk.wash)
        .shadow(vec![inset_ring(spread, sk.line)])
        .text_size(px(11.))
        .line_height(px(18.))
        .text_color(sk.muted)
        .child(label)
        .into_any_element()
}

fn glyph(kind: Glyph, color: Hsla, size: f32) -> AnyElement {
    canvas(
        |_, _, _| {},
        move |bounds, _, window, _| paint_glyph(kind, color, bounds, window),
    )
    .w(px(size))
    .h(px(size))
    .flex_shrink_0()
    .into_any_element()
}

fn paint_glyph(kind: Glyph, color: Hsla, bounds: Bounds<Pixels>, window: &mut Window) {
    let ox = f32::from(bounds.origin.x);
    let oy = f32::from(bounds.origin.y);
    let s = f32::from(bounds.size.width) / 24.;
    let at = |x: f32, y: f32| point(px(ox + x * s), px(oy + y * s));
    let mut pen = stroke(1.6 * s);
    match kind {
        Glyph::Stop => round_rect(&mut pen, 5.6, 5.6, 12.8, 12.8, 3.2, &at),
        Glyph::Play => {
            pen.move_to(at(8.2, 6.2));
            pen.line_to(at(17.6, 12.));
            pen.line_to(at(8.2, 17.8));
            pen.close();
        }
        Glyph::Retry => {
            let (cx, cy, r) = (12., 12., 7.4);
            let k = r * 0.552_284_8;
            pen.move_to(at(cx + r * 0.55, cy - r * 0.84));
            pen.cubic_bezier_to(at(cx + r, cy), at(cx + r * 0.9, cy - r), at(cx + r, cy - k));
            pen.cubic_bezier_to(at(cx, cy + r), at(cx + r, cy + k), at(cx + k, cy + r));
            pen.cubic_bezier_to(at(cx - r, cy), at(cx - k, cy + r), at(cx - r, cy + k));
            pen.cubic_bezier_to(at(cx, cy - r * 0.15), at(cx - r, cy - k), at(cx - k, cy - r));
            pen.move_to(at(20., 4.2));
            pen.line_to(at(20., 8.8));
            pen.line_to(at(15.4, 8.8));
        }
        Glyph::Close => {
            pen.move_to(at(6., 6.));
            pen.line_to(at(18., 18.));
            pen.move_to(at(18., 6.));
            pen.line_to(at(6., 18.));
        }
        Glyph::Copy => {
            round_rect(&mut pen, 9., 3.2, 10.2, 11.4, 1.8, &at);
            round_rect(&mut pen, 4.2, 8.4, 10.2, 11.4, 1.8, &at);
        }
        Glyph::Check => {
            pen.move_to(at(5., 12.8));
            pen.line_to(at(9.2, 17.));
            pen.line_to(at(19., 7.2));
        }
        Glyph::Steer => {
            let k = 6. * 0.552_284_8;
            pen.move_to(at(4., 20.));
            pen.line_to(at(4., 15.));
            pen.cubic_bezier_to(at(10., 9.), at(4., 15. - k), at(10. - k, 9.));
            pen.line_to(at(20., 9.));
            pen.move_to(at(16., 5.));
            pen.line_to(at(20., 9.));
            pen.line_to(at(16., 13.));
        }
        Glyph::Clock => {
            circle(&mut pen, 12., 12., 9., &at);
            pen.move_to(at(12., 8.));
            pen.line_to(at(12., 12.));
            pen.line_to(at(14.2, 14.2));
        }
        Glyph::Alert => {
            circle(&mut pen, 12., 12., 9., &at);
            pen.move_to(at(12., 8.));
            pen.line_to(at(12., 13.));
            pen.move_to(at(12., 16.5));
            pen.line_to(at(12.01, 16.5));
        }
    }
    paint(pen, color, window);
}

fn stroke(width: f32) -> PathBuilder {
    let mut path = PathBuilder::stroke(px(width.max(0.4)));
    if let PathStyle::Stroke(opt) = &mut path.style {
        opt.line_cap = LineCap::Round;
        opt.line_join = LineJoin::Round;
    }
    path
}

fn paint(path: PathBuilder, color: Hsla, window: &mut Window) {
    if let Ok(path) = path.build() {
        window.paint_path(path, color);
    }
}

fn circle(
    path: &mut PathBuilder,
    cx: f32,
    cy: f32,
    r: f32,
    at: &impl Fn(f32, f32) -> Point<Pixels>,
) {
    let k = r * 0.552_284_8;
    path.move_to(at(cx + r, cy));
    path.cubic_bezier_to(at(cx, cy + r), at(cx + r, cy + k), at(cx + k, cy + r));
    path.cubic_bezier_to(at(cx - r, cy), at(cx - k, cy + r), at(cx - r, cy + k));
    path.cubic_bezier_to(at(cx, cy - r), at(cx - r, cy - k), at(cx - k, cy - r));
    path.cubic_bezier_to(at(cx + r, cy), at(cx + k, cy - r), at(cx + r, cy - k));
    path.close();
}

fn round_rect(
    path: &mut PathBuilder,
    x: f32,
    y: f32,
    w: f32,
    h: f32,
    r: f32,
    at: &impl Fn(f32, f32) -> Point<Pixels>,
) {
    let k = r * 0.552_284_8;
    path.move_to(at(x + r, y));
    path.line_to(at(x + w - r, y));
    path.cubic_bezier_to(at(x + w, y + r), at(x + w - r + k, y), at(x + w, y + r - k));
    path.line_to(at(x + w, y + h - r));
    path.cubic_bezier_to(
        at(x + w - r, y + h),
        at(x + w, y + h - r + k),
        at(x + w - r + k, y + h),
    );
    path.line_to(at(x + r, y + h));
    path.cubic_bezier_to(at(x, y + h - r), at(x + r - k, y + h), at(x, y + h - r + k));
    path.line_to(at(x, y + r));
    path.cubic_bezier_to(at(x + r, y), at(x, y + r - k), at(x + r - k, y));
    path.close();
}

