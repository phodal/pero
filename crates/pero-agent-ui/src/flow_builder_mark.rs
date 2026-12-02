//! Marks, palette, and motion for the Flow Builder preview.
//! Path paint adds `bounds.origin`. Curves go through `cubic_bezier_to`.

use std::f32::consts::{PI, TAU};
use std::sync::Arc;
use std::time::Duration;

use gpui_kit::prelude::*;
use gpui_kit::*;

pub(super) fn hue(color: u32) -> Hsla {
    rgba(color).into()
}

pub(super) fn ease_flb(t: f32) -> f32 {
    bez(t, 0.32, 0.72, 0.24, 1.0)
}

pub(super) fn ease_out(t: f32) -> f32 {
    bez(t, 0.22, 1.0, 0.36, 1.0)
}

pub(super) fn ease_run(t: f32) -> f32 {
    bez(t, 0.45, 0.0, 0.55, 1.0)
}

pub(super) fn ease_io(t: f32) -> f32 {
    bez(t, 0.42, 0.0, 0.58, 1.0)
}

fn ease_lin(t: f32) -> f32 {
    t
}

fn bez(t: f32, x1: f32, y1: f32, x2: f32, y2: f32) -> f32 {
    let t = t.clamp(0.0, 1.0);
    let mut u = t;
    for _ in 0..6 {
        let a = 1.0 - u;
        let x = 3.0 * a * a * u * x1 + 3.0 * a * u * u * x2 + u * u * u;
        let dx = 3.0 * a * a * x1 + 6.0 * a * u * (x2 - x1) + 3.0 * u * u * (1.0 - x2);
        if dx.abs() < 1e-4 {
            break;
        }
        u = (u - (x - t) / dx).clamp(0.0, 1.0);
    }
    let a = 1.0 - u;
    3.0 * a * a * u * y1 + 3.0 * a * u * u * y2 + u * u * u
}

pub(super) fn shade(x: f32, y: f32, blur: f32, spread: f32, color: Hsla, inset: bool) -> BoxShadow {
    let shadow = BoxShadow::new(px(x), px(y), color)
        .blur_radius(px(blur))
        .spread_radius(px(spread));
    if inset { shadow.inset() } else { shadow }
}

pub(super) fn nums() -> FontFeatures {
    FontFeatures(Arc::new(vec![("tnum".into(), 1)]))
}

#[allow(dead_code)]
pub(super) struct Skin {
    pub clean: bool,
    pub card: Hsla,
    pub pop: Hsla,
    pub tray: Hsla,
    pub strong: Hsla,
    pub ink: Hsla,
    pub text: Hsla,
    pub muted: Hsla,
    pub faint: Hsla,
    pub line: Hsla,
    pub hair: Hsla,
    pub fill: Hsla,
    pub solid: Hsla,
    pub on_solid: Hsla,
    pub light: Hsla,
    pub link: Hsla,
    pub hot: Hsla,
    pub brand_bg: Hsla,
    pub brand_fg: Hsla,
    pub ok: Hsla,
    pub ok_bg: Hsla,
    pub ok_fg: Hsla,
    pub danger: Hsla,
    pub danger_bg: Hsla,
    pub danger_fg: Hsla,
    pub mark: Hsla,
    pub veil: Hsla,
    pub wash: Hsla,
    pub wave: Hsla,
    pub w: f32,
    pub face: f32,
    pub pad: f32,
    pub radius: f32,
    pub face_r: f32,
    pub tile: f32,
    pub tile_r: f32,
    pub title: f32,
    pub title_lh: f32,
    pub detail: f32,
    pub detail_lh: f32,
    pub act: f32,
    pub act_lh: f32,
    pub name: f32,
    pub count: f32,
    pub font: f32,
    pub run_h: f32,
    pub run_r: f32,
    pub run_font: f32,
    pub undo_h: f32,
    pub undo_r: f32,
    pub plus: f32,
    pub tag_r: f32,
    pub menu_r: f32,
    pub start_h: f32,
    pub path: f32,
    pub menu_title: f32,
}

impl Skin {
    pub(super) fn card_h(&self) -> f32 {
        self.face + self.pad * 2.
    }

    pub(super) fn pill_h(&self) -> f32 {
        if self.clean { 18. } else { 20. }
    }
}

pub(super) fn skin(clean: bool) -> Skin {
    let light = hue(0x0190_feff);
    let shared = |wash: u32| (light, wash);
    let (light, wash) = if clean {
        shared(0x0000_000b)
    } else {
        shared(0x1717_170d)
    };
    Skin {
        clean,
        card: hue(0xffff_ffff),
        pop: hue(0xffff_ffff),
        tray: if clean {
            hue(0xffff_ffff)
        } else {
            hue(0xf0f0_f0ff)
        },
        strong: if clean {
            hue(0x0000_00ff)
        } else {
            hue(0x1717_17ff)
        },
        ink: if clean {
            hue(0x0000_00e0)
        } else {
            hue(0x1717_17ff)
        },
        text: if clean {
            hue(0x0000_009c)
        } else {
            hue(0x6b6b_6bff)
        },
        muted: if clean {
            hue(0x0000_0073)
        } else {
            hue(0x8a8a_8aff)
        },
        faint: if clean {
            hue(0x0000_004d)
        } else {
            hue(0xb5b5_b5ff)
        },
        line: if clean {
            hue(0x0000_000f)
        } else {
            hue(0xecec_ecff)
        },
        hair: if clean {
            hue(0x0000_0021)
        } else {
            hue(0xd4d4_d8ff)
        },
        fill: if clean {
            hue(0x0000_000f)
        } else {
            hue(0xf5f5_f5ff)
        },
        solid: if clean {
            hue(0x0000_00e0)
        } else {
            hue(0x1717_17ff)
        },
        on_solid: hue(0xffff_ffff),
        light,
        link: hue(0x80c8_ffff),
        hot: hue(0x48af_feff),
        brand_bg: hue(0x008f_f519),
        brand_fg: hue(0x006d_cbf2),
        ok: hue(0x12a1_50ff),
        ok_bg: hue(0x00a4_3319),
        ok_fg: hue(0x007d_2ee0),
        danger: hue(0xf044_38ff),
        danger_bg: hue(0xf52b_0018),
        danger_fg: hue(0xd724_00da),
        mark: hue(0x0060_e2c7),
        veil: hue(0xffff_ff66),
        wash: hue(wash),
        wave: hue(0x0190_fe73),
        w: if clean { 256. } else { 264. },
        face: if clean { 92. } else { 96. },
        pad: if clean { 0. } else { 4. },
        radius: if clean { 8. } else { 16. },
        face_r: if clean { 8. } else { 12. },
        tile: if clean { 24. } else { 26. },
        tile_r: if clean { 7. } else { 8. },
        title: if clean { 13. } else { 14. },
        title_lh: if clean { 16. } else { 17. },
        detail: if clean { 11. } else { 12. },
        detail_lh: if clean { 14. } else { 15. },
        act: if clean { 12. } else { 12.5 },
        act_lh: if clean { 16. } else { 17. },
        name: if clean { 13. } else { 14. },
        count: if clean { 12. } else { 13. },
        font: if clean { 13. } else { 14. },
        run_h: if clean { 28. } else { 32. },
        run_r: if clean { 6. } else { 999. },
        run_font: if clean { 12.5 } else { 13. },
        undo_h: if clean { 26. } else { 28. },
        undo_r: if clean { 6. } else { 999. },
        plus: if clean { 20. } else { 22. },
        tag_r: if clean { 4. } else { 999. },
        menu_r: if clean { 10. } else { 14. },
        start_h: if clean { 64. } else { 72. },
        path: if clean { 11. } else { 12. },
        menu_title: if clean { 13. } else { 14. },
    }
}

pub(super) fn card_shadow(sk: &Skin) -> Vec<BoxShadow> {
    if sk.clean {
        vec![
            shade(0., 0., 0., 0.5, hue(0x0000_000f), false),
            shade(0., 1., 1., -1., hue(0x0000_001a), false),
            shade(0., 1., 2., 0., hue(0x0000_000d), false),
        ]
    } else {
        vec![
            shade(0., 0., 0., 1., sk.line, false),
            shade(0., 1., 2., 0., hue(0x0000_000a), false),
        ]
    }
}

pub(super) fn pop_shadow(sk: &Skin) -> Vec<BoxShadow> {
    if sk.clean {
        vec![
            shade(0., 0., 0., 0.5, hue(0x0000_0014), false),
            shade(0., 8., 24., -6., hue(0x0000_0024), false),
            shade(0., 2., 6., -2., hue(0x0000_000f), false),
        ]
    } else {
        vec![
            shade(0., 0., 0., 1., hue(0x0000_000f), false),
            shade(0., 18., 40., -12., hue(0x0000_002e), false),
            shade(0., 4., 12., -4., hue(0x0000_000f), false),
        ]
    }
}

pub(super) fn face_shadow(sk: &Skin, selected: bool, hot: bool) -> Vec<BoxShadow> {
    if selected {
        vec![
            shade(0., 0., 0., 1., sk.hair, false),
            shade(0., 8., 20., -8., hue(0x0000_0033), false),
        ]
    } else if hot {
        if sk.clean {
            vec![
                shade(0., 0., 0., 0.5, sk.hair, false),
                shade(0., 2., 6., -2., hue(0x0000_001f), false),
            ]
        } else {
            vec![
                shade(0., 0., 0., 1., sk.hair, false),
                shade(0., 4., 12., -4., hue(0x0000_001a), false),
            ]
        }
    } else {
        card_shadow(sk)
    }
}

pub(super) fn tile_shadow(sk: &Skin) -> Vec<BoxShadow> {
    if sk.clean {
        card_shadow(sk)
    } else {
        vec![
            shade(0., 0., 0., 1., sk.line, false),
            shade(0., 1., 2., 0., hue(0x0000_000f), false),
        ]
    }
}

pub(super) fn plus_shadow(sk: &Skin, hot: bool) -> Vec<BoxShadow> {
    if hot {
        vec![
            shade(0., 0., 0., 1., sk.link, false),
            shade(0., 2., 6., -2., hue(0x0060_e24d), false),
        ]
    } else {
        card_shadow(sk)
    }
}

pub(super) fn inset_line(color: Hsla) -> Vec<BoxShadow> {
    vec![shade(0., 0., 0., 1., color, true)]
}

#[rustfmt::skip]
#[derive(Clone, Copy, PartialEq, Eq)]
#[allow(dead_code)]
pub(super) enum Glyph {
    Webhook, Schedule, Form, Mail, Message, Slack, Database, Http, Wait, Branch,
    User, Task, Flash, Plus, Trash, Play, Check, Close, Undo, Square,
}

pub(super) fn glyph(kind: Glyph, size: f32, color: Hsla) -> AnyElement {
    if kind == Glyph::Square {
        let side = size * 14. / 24.;
        return div()
            .size(px(size))
            .flex()
            .items_center()
            .justify_center()
            .child(div().size(px(side)).rounded(px(size * 3. / 24.)).bg(color))
            .into_any_element();
    }
    canvas(
        |_, _, _| {},
        move |bounds, _, window, _| {
            let ox = bounds.origin.x.as_f32();
            let oy = bounds.origin.y.as_f32();
            let s = bounds.size.width.as_f32() / 24.;
            let map = |x: f32, y: f32| point(px(ox + x * s), px(oy + y * s));
            let mut path = pen(1.5 * s);
            trace(paths(kind), &mut path, &map);
            for &(cx, cy, rx, ry) in rings(kind) {
                ellipse(&mut path, &map, cx, cy, rx, ry);
            }
            paint(path, color, window);
        },
    )
    .size(px(size))
    .into_any_element()
}

fn rings(kind: Glyph) -> &'static [(f32, f32, f32, f32)] {
    match kind {
        Glyph::Database => &[(12., 5., 8., 3.)],
        Glyph::Http | Glyph::Wait => &[(12., 12., 10., 10.)],
        Glyph::Branch => &[(5., 5., 2., 2.), (19., 5., 2., 2.), (5., 19., 2., 2.)],
        Glyph::User => &[(12., 6.99988, 4., 4.)],
        _ => &[],
    }
}

const DELAYS: [u64; 9] = [0, 120, 240, 120, 240, 360, 240, 360, 480];

pub(super) fn pixels(id: &str, busy: bool, color: Hsla) -> AnyElement {
    let bits = mark_on(id);
    let mut grid = div().w(px(12.)).flex().flex_wrap().gap(px(1.5));
    for i in 0..9 {
        let on = bits[i];
        let cell = if busy && on {
            let delay = DELAYS[i];
            div()
                .size(px(3.))
                .rounded(px(0.75))
                .bg(color)
                .with_animations(
                    format!("flb-px-{id}-{i}"),
                    chain_repeat(delay, 1200, ease_lin),
                    move |el, ix, t| {
                        let o = if delay > 0 && ix == 0 { 1. } else { pulse(t) };
                        el.opacity(o)
                    },
                )
                .into_any_element()
        } else {
            let mut cell = div().size(px(3.)).rounded(px(0.75)).bg(color);
            if busy {
                cell = cell.opacity(0.16);
            } else if !on {
                cell = cell.opacity(0.);
            }
            cell.into_any_element()
        };
        grid = grid.child(cell);
    }
    div()
        .size(px(16.))
        .flex()
        .items_center()
        .justify_center()
        .child(grid)
        .into_any_element()
}

fn pulse(t: f32) -> f32 {
    let (u, down) = if t < 0.5 {
        (t / 0.5, true)
    } else {
        ((t - 0.5) / 0.5, false)
    };
    let u = ease_io(u);
    if down { 1. - 0.8 * u } else { 0.2 + 0.8 * u }
}

pub(super) fn mark_on(id: &str) -> [bool; 9] {
    let mut t: u32 = 0;
    for ch in id.chars() {
        t = t.wrapping_mul(31).wrapping_add(ch as u32);
    }
    for e in 0..64u32 {
        let n = (t >> (e % 26)) & 63;
        let mut bits = [false; 9];
        let mut on = 0u32;
        for row in 0..3u32 {
            let a = ((n >> (row * 2)) & 1) == 1;
            let b = ((n >> (row * 2 + 1)) & 1) == 1;
            let i = (row * 3) as usize;
            bits[i] = a;
            bits[i + 1] = b;
            bits[i + 2] = a;
            on += u32::from(a) * 2 + u32::from(b);
        }
        if on >= 5 {
            return bits;
        }
        t = t.wrapping_mul(1_103_515_245).wrapping_add(12_345);
    }
    [true, false, true, false, true, false, true, false, true]
}

pub(super) fn spin(id: impl Into<ElementId>, color: Hsla) -> AnyElement {
    div()
        .size(px(10.))
        .with_animation(
            id,
            Animation::new(Duration::from_millis(700)).repeat(),
            move |el, t| el.child(spin_disc(t, color)),
        )
        .into_any_element()
}

fn spin_disc(t: f32, color: Hsla) -> AnyElement {
    canvas(
        |_, _, _| {},
        move |bounds, _, window, _| {
            let ox = bounds.origin.x.as_f32();
            let oy = bounds.origin.y.as_f32();
            let s = bounds.size.width.as_f32() / 10.;
            let map = |x: f32, y: f32| point(px(ox + x * s), px(oy + y * s));
            let mut track = pen(1.5 * s);
            ellipse(&mut track, &map, 5., 5., 4.25, 4.25);
            let mut faded = color;
            faded.a *= 0.25;
            paint(track, faded, window);
            let mut arc = pen(1.5 * s);
            quarter(&mut arc, &map, 5., 5., 4.25, t * TAU);
            paint(arc, color, window);
        },
    )
    .size(px(10.))
    .into_any_element()
}

pub(super) fn floor(id: impl Into<ElementId>, wave: Hsla, veil: Hsla) -> AnyElement {
    div()
        .absolute()
        .inset_0()
        .overflow_hidden()
        .with_animation(
            id,
            Animation::new(Duration::from_millis(950)),
            move |el, t| {
                let fade = if t <= 0.3 {
                    1.
                } else {
                    1. - ease_out((t - 0.3) / 0.7)
                };
                el.opacity(fade.max(0.)).child(wave_fill(t, wave, veil))
            },
        )
        .into_any_element()
}

fn wave_fill(t: f32, wave: Hsla, veil: Hsla) -> AnyElement {
    canvas(
        |_, _, _| {},
        move |bounds, _, window, _| {
            let ox = bounds.origin.x.as_f32();
            let oy = bounds.origin.y.as_f32();
            let w = bounds.size.width.as_f32();
            let h = bounds.size.height.as_f32();
            let phase = t * TAU * (950. / 1100.);
            let rise = 0.18 + 0.62 * t;
            let mut path = PathBuilder::fill();
            path.move_to(point(px(ox), px(oy + h)));
            for i in 0..=24 {
                let u = i as f32 / 24.;
                let crest = h * rise + h * 0.08 * (phase + u * TAU).sin();
                path.line_to(point(px(ox + u * w), px(oy + h - crest)));
            }
            path.line_to(point(px(ox + w), px(oy + h)));
            path.close();
            paint(path, wave, window);
            let mut veil_path = PathBuilder::fill();
            veil_path.move_to(point(px(ox), px(oy)));
            veil_path.line_to(point(px(ox + w), px(oy)));
            veil_path.line_to(point(px(ox + w), px(oy + h)));
            veil_path.line_to(point(px(ox), px(oy + h)));
            veil_path.close();
            paint(veil_path, veil, window);
        },
    )
    .size_full()
    .into_any_element()
}

#[derive(Clone, Copy)]
pub(super) enum Rail {
    First,
    Mid,
    Last,
    Only,
}

pub(super) fn rail(id: String, delay: u64, width: f32, which: Rail, color: Hsla) -> AnyElement {
    let body = canvas(
        |_, _, _| {},
        move |bounds, _, window, _| paint_rail(bounds, which, color, window),
    )
    .w(px(width))
    .h(px(18.));
    div()
        .absolute()
        .top_0()
        .left_0()
        .w(px(width))
        .overflow_hidden()
        .child(body)
        .with_animations(id, chain(delay, 300, ease_flb), move |el, ix, t| {
            el.h(px((18. * u_at(delay, ix, t)).max(0.001)))
        })
        .into_any_element()
}

fn paint_rail(bounds: Bounds<Pixels>, which: Rail, color: Hsla, window: &mut Window) {
    let ox = bounds.origin.x.as_f32();
    let oy = bounds.origin.y.as_f32();
    let w = bounds.size.width.as_f32();
    let cx = w / 2.;
    let r = 10f32;
    let k = 0.55228475;
    let p = |x: f32, y: f32| point(px(ox + x), px(oy + y));
    let mut path = pen(1.5);
    match which {
        Rail::Only => {
            path.move_to(p(cx, 0.));
            path.line_to(p(cx, 18.));
        }
        Rail::First => {
            path.move_to(p(w, 0.));
            path.line_to(p(cx + r, 0.));
            path.cubic_bezier_to(p(cx, r), p(cx + r, k * r), p(cx + k * r, r));
            path.line_to(p(cx, 18.));
        }
        Rail::Last => {
            path.move_to(p(0., 0.));
            path.line_to(p((cx - r).max(0.), 0.));
            path.cubic_bezier_to(p(cx, r), p(cx - r, k * r), p(cx - k * r, r));
            path.line_to(p(cx, 18.));
        }
        Rail::Mid => {
            path.move_to(p(0., 0.));
            path.line_to(p(w, 0.));
            path.move_to(p(cx, 0.));
            path.line_to(p(cx, 18.));
        }
    }
    paint(path, color, window);
}

pub(super) fn chain(delay: u64, dur: u64, ease: fn(f32) -> f32) -> Vec<Animation> {
    let main = Animation::new(Duration::from_millis(dur)).with_easing(ease);
    if delay == 0 {
        vec![main]
    } else {
        vec![Animation::new(Duration::from_millis(delay)), main]
    }
}

fn chain_repeat(delay: u64, dur: u64, ease: fn(f32) -> f32) -> Vec<Animation> {
    let main = Animation::new(Duration::from_millis(dur))
        .repeat()
        .with_easing(ease);
    if delay == 0 {
        vec![main]
    } else {
        vec![Animation::new(Duration::from_millis(delay)), main]
    }
}

pub(super) fn u_at(delay: u64, ix: usize, t: f32) -> f32 {
    if delay > 0 && ix == 0 { 0. } else { t }
}

pub(super) fn rise(id: String, delay: u64, child: AnyElement) -> AnyElement {
    div()
        .relative()
        .child(child)
        .with_animations(id, chain(delay, 420, ease_flb), move |el, ix, t| {
            let u = u_at(delay, ix, t);
            el.opacity(u.max(0.001)).top(px((1. - u) * 8.))
        })
        .into_any_element()
}

pub(super) fn fade_in(id: impl Into<ElementId>, ms: u64, child: AnyElement) -> AnyElement {
    div()
        .child(child)
        .with_animation(
            id,
            Animation::new(Duration::from_millis(ms)).with_easing(ease_flb),
            |el, t| el.opacity(t.max(0.001)),
        )
        .into_any_element()
}

pub(super) fn rule(id: String, delay: u64, len: f32, color: Hsla, dashed: bool) -> AnyElement {
    let body = if dashed {
        dashes(len, color)
    } else {
        div()
            .w(px(1.5))
            .h(px(len))
            .rounded(px(1.))
            .bg(color)
            .into_any_element()
    };
    div()
        .absolute()
        .top_0()
        .left(px(11.25))
        .w(px(1.5))
        .overflow_hidden()
        .child(body)
        .with_animations(id, chain(delay, 420, ease_flb), move |el, ix, t| {
            el.h(px((len * u_at(delay, ix, t)).max(0.001)))
        })
        .into_any_element()
}

fn dashes(h: f32, color: Hsla) -> AnyElement {
    let mut col = div().w(px(1.5)).flex().flex_col();
    let mut y = 0.;
    while y < h {
        col = col.child(div().w(px(1.5)).h(px(3.)).bg(color));
        col = col.child(div().h(px(3.)));
        y += 6.;
    }
    col.h(px(h)).overflow_hidden().into_any_element()
}

pub(super) fn comet(id: String, travel: f32, color: Hsla) -> AnyElement {
    let clear = Hsla { a: 0., ..color };
    div()
        .absolute()
        .left(px(11.25))
        .w(px(1.5))
        .h(px(18.))
        .rounded(px(1.))
        .bg(linear_gradient(
            180.,
            LinearColorStop {
                color: clear,
                percentage: 0.,
            },
            LinearColorStop {
                color,
                percentage: 1.,
            },
        ))
        .shadow(vec![shade(0., 0., 3., 0., color, false)])
        .with_animation(
            id,
            Animation::new(Duration::from_millis(1000))
                .repeat()
                .with_easing(ease_run),
            move |el, t| {
                let o = if t < 0.2 {
                    t / 0.2
                } else if t > 0.8 {
                    (1. - t) / 0.2
                } else {
                    1.
                };
                el.top(px(-18. + t * (travel + 18.))).opacity(o.max(0.001))
            },
        )
        .into_any_element()
}

pub(super) fn dot(id: String, delay: u64, center: f32, fill: Hsla, ring: Hsla) -> AnyElement {
    div()
        .absolute()
        .with_animations(id, chain(delay, 300, ease_flb), move |el, ix, t| {
            let u = u_at(delay, ix, t);
            let s = 7. * (0.5 + 0.5 * u);
            el.opacity(u.max(0.001))
                .size(px(s))
                .left(px(center - s / 2.))
                .top(px(-s / 2.))
                .rounded_full()
                .bg(fill)
                .shadow(vec![shade(0., 0., 0., 1.5, ring, true)])
        })
        .into_any_element()
}

pub(super) fn grow(id: String, delay: u64, h: f32, child: AnyElement) -> AnyElement {
    div()
        .overflow_hidden()
        .child(child)
        .with_animations(id, chain(delay, 300, ease_flb), move |el, ix, t| {
            el.h(px((h * u_at(delay, ix, t)).max(0.001)))
        })
        .into_any_element()
}

fn pen(width: f32) -> PathBuilder {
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

fn ellipse(
    path: &mut PathBuilder,
    map: &impl Fn(f32, f32) -> Point<Pixels>,
    cx: f32,
    cy: f32,
    rx: f32,
    ry: f32,
) {
    let k = 0.55228475;
    path.move_to(map(cx + rx, cy));
    path.cubic_bezier_to(
        map(cx, cy + ry),
        map(cx + rx, cy + k * ry),
        map(cx + k * rx, cy + ry),
    );
    path.cubic_bezier_to(
        map(cx - rx, cy),
        map(cx - k * rx, cy + ry),
        map(cx - rx, cy + k * ry),
    );
    path.cubic_bezier_to(
        map(cx, cy - ry),
        map(cx - rx, cy - k * ry),
        map(cx - k * rx, cy - ry),
    );
    path.cubic_bezier_to(
        map(cx + rx, cy),
        map(cx + k * rx, cy - ry),
        map(cx + rx, cy - k * ry),
    );
    path.close();
}

fn quarter(
    path: &mut PathBuilder,
    map: &impl Fn(f32, f32) -> Point<Pixels>,
    cx: f32,
    cy: f32,
    r: f32,
    angle: f32,
) {
    let a1 = angle + PI / 2.;
    let (x0, y0) = (cx + r * angle.cos(), cy + r * angle.sin());
    let (x1, y1) = (cx + r * a1.cos(), cy + r * a1.sin());
    let k = 0.55228475 * r;
    let c1 = (x0 - k * angle.sin(), y0 + k * angle.cos());
    let c2 = (x1 + k * a1.sin(), y1 - k * a1.cos());
    path.move_to(map(x0, y0));
    path.cubic_bezier_to(map(x1, y1), map(c1.0, c1.1), map(c2.0, c2.1));
}

fn trace(d: &str, path: &mut PathBuilder, map: &impl Fn(f32, f32) -> Point<Pixels>) {
    let b = d.as_bytes();
    let mut i = 0usize;
    let mut cmd = 0u8;
    let mut cx = 0f32;
    let mut cy = 0f32;
    let mut sx = 0f32;
    let mut sy = 0f32;
    while i < b.len() {
        skip(b, &mut i);
        if i >= b.len() {
            break;
        }
        if is_cmd(b[i]) {
            cmd = b[i];
            i += 1;
        } else if cmd == 0 || cmd == b'Z' {
            break;
        }
        match cmd {
            b'M' => {
                let Some((x, y)) = pair(b, &mut i) else { break };
                path.move_to(map(x, y));
                cx = x;
                cy = y;
                sx = x;
                sy = y;
                cmd = b'L';
            }
            b'L' => {
                let Some((x, y)) = pair(b, &mut i) else { break };
                path.line_to(map(x, y));
                cx = x;
                cy = y;
            }
            b'H' => {
                let Some(x) = read_num(b, &mut i) else { break };
                path.line_to(map(x, cy));
                cx = x;
            }
            b'V' => {
                let Some(y) = read_num(b, &mut i) else { break };
                path.line_to(map(cx, y));
                cy = y;
            }
            b'C' => {
                let Some((x1, y1)) = pair(b, &mut i) else {
                    break;
                };
                let Some((x2, y2)) = pair(b, &mut i) else {
                    break;
                };
                let Some((x, y)) = pair(b, &mut i) else { break };
                path.cubic_bezier_to(map(x, y), map(x1, y1), map(x2, y2));
                cx = x;
                cy = y;
            }
            b'Z' => {
                path.close();
                cx = sx;
                cy = sy;
                cmd = 0;
            }
            _ => break,
        }
    }
}

fn pair(b: &[u8], i: &mut usize) -> Option<(f32, f32)> {
    Some((read_num(b, i)?, read_num(b, i)?))
}

fn skip(b: &[u8], i: &mut usize) {
    while *i < b.len() && matches!(b[*i], b' ' | b',' | b'\n' | b'\t' | b'\r') {
        *i += 1;
    }
}

fn is_cmd(c: u8) -> bool {
    matches!(c, b'M' | b'L' | b'H' | b'V' | b'C' | b'Z')
}

fn read_num(b: &[u8], i: &mut usize) -> Option<f32> {
    skip(b, i);
    if *i >= b.len() {
        return None;
    }
    let start = *i;
    if b[*i] == b'+' || b[*i] == b'-' {
        *i += 1;
    }
    let digits = *i;
    while *i < b.len() && b[*i].is_ascii_digit() {
        *i += 1;
    }
    if *i < b.len() && b[*i] == b'.' {
        *i += 1;
        while *i < b.len() && b[*i].is_ascii_digit() {
            *i += 1;
        }
    }
    if *i == digits {
        *i = start;
        return None;
    }
    if *i < b.len() && (b[*i] == b'e' || b[*i] == b'E') {
        let mark = *i;
        *i += 1;
        if *i < b.len() && (b[*i] == b'+' || b[*i] == b'-') {
            *i += 1;
        }
        let exp = *i;
        while *i < b.len() && b[*i].is_ascii_digit() {
            *i += 1;
        }
        if *i == exp {
            *i = mark;
        }
    }
    std::str::from_utf8(&b[start..*i])
        .ok()
        .and_then(|text| text.parse().ok())
}

fn paths(kind: Glyph) -> &'static str {
    match kind {
        Glyph::Webhook => {
            "M5.062 13C3.83229 13.6824 3 14.994 3 16.5C3 18.7091 4.79086 20.5 7 20.5C9.20914 20.5 11 18.7091 11 16.5H17M12 7.5L15.0571 13.0027C15.6323 12.6825 16.2949 12.5 17 12.5C19.2091 12.5 21 14.2909 21 16.5C21 18.7091 19.2091 20.5 17 20.5C16.0541 20.5 15.1848 20.1716 14.5 19.6227M12 8.5C12.5523 8.5 13 8.05228 13 7.5C13 6.94772 12.5523 6.5 12 6.5M12 8.5C11.4477 8.5 11 8.05228 11 7.5C11 6.94772 11.4477 6.5 12 6.5M12 8.5V6.5M7 17.5C7.55228 17.5 8 17.0523 8 16.5C8 15.9477 7.55228 15.5 7 15.5M7 17.5C6.44772 17.5 6 17.0523 6 16.5C6 15.9477 6.44772 15.5 7 15.5M7 17.5V15.5M17 17.5C17.5523 17.5 18 17.0523 18 16.5C18 15.9477 17.5523 15.5 17 15.5M17 17.5C16.4477 17.5 16 17.0523 16 16.5C16 15.9477 16.4477 15.5 17 15.5M17 17.5V15.5M16 7.5C16 5.29086 14.2091 3.5 12 3.5C9.79086 3.5 8 5.29086 8 7.5C8 9.004 8.83007 10.3141 10.0571 10.9973L7 16.5"
        }
        Glyph::Schedule => {
            "M16 2V6M8 2V6M13 4H11C7.22876 4 5.34315 4 4.17157 5.17157C3 6.34315 3 8.22876 3 12V14C3 17.7712 3 19.6569 4.17157 20.8284C5.34315 22 7.22876 22 11 22H13C16.7712 22 18.6569 22 19.8284 20.8284C21 19.6569 21 17.7712 21 14V12C21 8.22876 21 6.34315 19.8284 5.17157C18.6569 4 16.7712 4 13 4ZM3 10H21M12.1258 14H12.0008M12.1258 18H12.0008M7.625 14H7.5M7.625 18H7.5M16.625 14H16.5M12.2508 14C12.2508 14.1381 12.1389 14.25 12.0008 14.25C11.8628 14.25 11.7508 14.1381 11.7508 14C11.7508 13.8619 11.8628 13.75 12.0008 13.75C12.1389 13.75 12.2508 13.8619 12.2508 14ZM12.2508 18C12.2508 18.1381 12.1389 18.25 12.0008 18.25C11.8628 18.25 11.7508 18.1381 11.7508 18C11.7508 17.8619 11.8628 17.75 12.0008 17.75C12.1389 17.75 12.2508 17.8619 12.2508 18ZM7.75 14C7.75 14.1381 7.63807 14.25 7.5 14.25C7.36193 14.25 7.25 14.1381 7.25 14C7.25 13.8619 7.36193 13.75 7.5 13.75C7.63807 13.75 7.75 13.8619 7.75 14ZM7.75 18C7.75 18.1381 7.63807 18.25 7.5 18.25C7.36193 18.25 7.25 18.1381 7.25 18C7.25 17.8619 7.36193 17.75 7.5 17.75C7.63807 17.75 7.75 17.8619 7.75 18ZM16.75 14C16.75 14.1381 16.6381 14.25 16.5 14.25C16.3619 14.25 16.25 14.1381 16.25 14C16.25 13.8619 16.3619 13.75 16.5 13.75C16.6381 13.75 16.75 13.8619 16.75 14Z"
        }
        Glyph::Form => {
            "M16.5 2V5M7.5 2V5M12 2V5M13 3.5H11C7.70017 3.5 6.05025 3.5 5.02513 4.52513C4 5.55025 4 7.20017 4 10.5V15C4 18.2998 4 19.9497 5.02513 20.9749C6.05025 22 7.70017 22 11 22H13C16.2998 22 17.9497 22 18.9749 20.9749C20 19.9497 20 18.2998 20 15V10.5C20 7.20017 20 5.55025 18.9749 4.52512C17.9497 3.5 16.2998 3.5 13 3.5ZM8 15H12M8 11H16"
        }
        Glyph::Mail => {
            "M2 6L8.91302 9.91697C11.4616 11.361 12.5384 11.361 15.087 9.91697L22 6M2.01577 13.4756C2.08114 16.5412 2.11383 18.0739 3.24496 19.2094C4.37608 20.3448 5.95033 20.3843 9.09883 20.4634C11.0393 20.5122 12.9607 20.5122 14.9012 20.4634C18.0497 20.3843 19.6239 20.3448 20.7551 19.2094C21.8862 18.0739 21.9189 16.5412 21.9842 13.4756C22.0053 12.4899 22.0053 11.5101 21.9842 10.5244C21.9189 7.45886 21.8862 5.92609 20.7551 4.79066C19.6239 3.65523 18.0497 3.61568 14.9012 3.53657C12.9607 3.48781 11.0393 3.48781 9.09882 3.53656C5.95033 3.61566 4.37608 3.65521 3.24495 4.79065C2.11382 5.92608 2.08114 7.45885 2.01576 10.5244C1.99474 11.5101 1.99475 12.4899 2.01577 13.4756Z"
        }
        Glyph::Message => {
            "M8.5 14.5H15.5M8.5 9.5H12M14.1706 20.8905C18.3536 20.6125 21.6856 17.2332 21.9598 12.9909C22.0134 12.1607 22.0134 11.3009 21.9598 10.4707C21.6856 6.22838 18.3536 2.84913 14.1706 2.57107C12.7435 2.47621 11.2536 2.47641 9.8294 2.57107C5.64639 2.84913 2.31441 6.22838 2.04024 10.4707C1.98659 11.3009 1.98659 12.1607 2.04024 12.9909C2.1401 14.536 2.82343 15.9666 3.62791 17.1746C4.09501 18.0203 3.78674 19.0758 3.30021 19.9978C2.94941 20.6626 2.77401 20.995 2.91484 21.2351C3.05568 21.4752 3.37026 21.4829 3.99943 21.4982C5.24367 21.5285 6.08268 21.1757 6.74868 20.6846C7.1264 20.4061 7.31527 20.2668 7.44544 20.2508C7.5756 20.2348 7.83177 20.3403 8.34401 20.5513C8.8044 20.7409 9.33896 20.8579 9.8294 20.8905C11.2536 20.9852 12.7435 20.9854 14.1706 20.8905Z"
        }
        Glyph::Slack => {
            "M13 9.25V3.75C13 2.7835 13.7835 2 14.75 2C15.7165 2 16.5 2.7835 16.5 3.75V9.25C16.5 10.2165 15.7165 11 14.75 11C13.7835 11 13 10.2165 13 9.25ZM7.5 20.25V14.75C7.5 13.7835 8.2835 13 9.25 13C10.2165 13 11 13.7835 11 14.75V20.25C11 21.2165 10.2165 22 9.25 22C8.2835 22 7.5 21.2165 7.5 20.25ZM14.75 13L20.25 13C21.2165 13 22 13.7835 22 14.75C22 15.7165 21.2165 16.5 20.25 16.5L14.75 16.5C13.7835 16.5 13 15.7165 13 14.75C13 13.7835 13.7835 13 14.75 13ZM3.75 7.5L9.25 7.5C10.2165 7.5 11 8.2835 11 9.25C11 10.2165 10.2165 11 9.25 11L3.75 11C2.7835 11 2 10.2165 2 9.25C2 8.2835 2.7835 7.5 3.75 7.5ZM7 3.75C7 4.7165 7.7835 5.5 8.75 5.5H10.5V3.75C10.5 2.7835 9.7165 2 8.75 2C7.7835 2 7 2.7835 7 3.75ZM17 20.25C17 19.2835 16.2165 18.5 15.25 18.5H13.5V20.25C13.5 21.2165 14.2835 22 15.25 22C16.2165 22 17 21.2165 17 20.25ZM20.25 7C19.2835 7 18.5 7.7835 18.5 8.75L18.5 10.5H20.25C21.2165 10.5 22 9.7165 22 8.75C22 7.7835 21.2165 7 20.25 7ZM3.75 17C4.7165 17 5.5 16.2165 5.5 15.25V13.5L3.75 13.5C2.7835 13.5 2 14.2835 2 15.25C2 16.2165 2.7835 17 3.75 17Z"
        }
        Glyph::Database => {
            "M7 10.842C7.60158 11.0229 8.27434 11.1718 9 11.282M20 12C20 13.6569 16.4183 15 12 15C7.58172 15 4 13.6569 4 12M7 17.842C7.60158 18.0229 8.27434 18.1718 9 18.282M20 5V19C20 20.6569 16.4183 22 12 22C7.58172 22 4 20.6569 4 19V5"
        }
        Glyph::Http => {
            "M8 12C8 18 12 22 12 22C12 22 16 18 16 12C16 6 12 2 12 2C12 2 8 6 8 12ZM21 15H3M21 9H3"
        }
        Glyph::Wait => "M12 8V12L14 14",
        Glyph::Branch => {
            "M7 19H13C15.8284 19 17.2426 19 18.1213 18.1213C19 17.2426 19 15.8284 19 13V10M19 10C19.7002 10 21.0085 11.9943 21.5 12.5M19 10C18.2998 10 16.9915 11.9943 16.5 12.5M5 7L5 17"
        }
        Glyph::User => {
            "M20 21.0001C19.713 17.269 16.7289 14.3151 12.995 14.0662L12 13.9999C11.6446 14.0096 11.3134 14.0225 11.0008 14.0378C7.3 14.2192 4.28417 17.3057 4 21.0001"
        }
        Glyph::Task => {
            "M13.498 2H8.49805C7.66962 2 6.99805 2.67157 6.99805 3.5C6.99805 4.32843 7.66962 5 8.49805 5H13.498C14.3265 5 14.998 4.32843 14.998 3.5C14.998 2.67157 14.3265 2 13.498 2ZM6.99805 15H10.4266M6.99805 11H14.998M18.9981 13.5V9.48263C18.9981 6.65424 18.9981 5.24004 18.1194 4.36137C17.4781 3.72007 16.5515 3.54681 14.9981 3.5M11.998 21.9995L8.99805 21.9995C6.16963 21.9995 4.75541 21.9995 3.87674 21.1208C2.99806 20.2421 2.99805 18.8279 2.99805 15.9995L2.99806 9.48269C2.99805 6.65425 2.99805 5.24004 3.87673 4.36136C4.51802 3.72007 5.44456 3.54681 6.99795 3.5M13.998 20C13.998 20 14.998 20 15.998 22C15.998 22 18.1745 17 20.998 16"
        }
        Glyph::Flash => {
            "M5.22576 11.3294L12.224 2.34651C12.7713 1.64397 13.7972 2.08124 13.7972 3.01707V9.96994C13.7972 10.5305 14.1995 10.985 14.6958 10.985H18.0996C18.8729 10.985 19.2851 12.0149 18.7742 12.6706L11.776 21.6535C11.2287 22.356 10.2028 21.9188 10.2028 20.9829V14.0301C10.2028 13.4695 9.80048 13.015 9.3042 13.015H5.90035C5.12711 13.015 4.71494 11.9851 5.22576 11.3294Z"
        }
        Glyph::Plus => "M12 4V20M20 12H4",
        Glyph::Trash => {
            "M19.5 5.5L18.8803 15.5251C18.7219 18.0864 18.6428 19.3671 18.0008 20.2879C17.6833 20.7431 17.2747 21.1273 16.8007 21.416C15.8421 22 14.559 22 11.9927 22C9.42312 22 8.1383 22 7.17905 21.4149C6.7048 21.1257 6.296 20.7408 5.97868 20.2848C5.33688 19.3626 5.25945 18.0801 5.10461 15.5152L4.5 5.5M3 5.5H21M16.0557 5.5L15.3731 4.09173C14.9196 3.15626 14.6928 2.68852 14.3017 2.39681C14.215 2.3321 14.1231 2.27454 14.027 2.2247C13.5939 2 13.0741 2 12.0345 2C10.9688 2 10.436 2 9.99568 2.23412C9.8981 2.28601 9.80498 2.3459 9.71729 2.41317C9.32164 2.7167 9.10063 3.20155 8.65861 4.17126L8.05292 5.5M9.5 16.5L9.5 10.5M14.5 16.5L14.5 10.5"
        }
        Glyph::Play => {
            "M18.8906 12.846C18.5371 14.189 16.8667 15.138 13.5257 17.0361C10.296 18.8709 8.6812 19.7884 7.37983 19.4196C6.8418 19.2671 6.35159 18.9776 5.95624 18.5787C5 17.6139 5 15.7426 5 12C5 8.2574 5 6.3861 5.95624 5.42132C6.35159 5.02245 6.8418 4.73288 7.37983 4.58042C8.6812 4.21165 10.296 5.12907 13.5257 6.96393C16.8667 8.86197 18.5371 9.811 18.8906 11.154C19.0365 11.7084 19.0365 12.2916 18.8906 12.846Z"
        }
        Glyph::Check => "M5 14L8.5 17.5L19 6.5",
        Glyph::Close => "M18 6L6.00081 17.9992M17.9992 18L6 6.00085",
        Glyph::Undo => {
            "M12 21C16.9706 21 21 16.9706 21 12C21 7.02944 16.9706 3 12 3C8.66873 3 5.76018 4.80989 4.20404 7.5M3 3V4.27816C3 6.47004 3 7.56599 3.70725 8.16512C4.4145 8.76425 5.49553 8.58408 7.6576 8.22373L9 8"
        }
        Glyph::Square => "",
    }
}
