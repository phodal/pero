//! Marks for Commit Trail. Strokes are viewBox units; paint adds the canvas
//! origin, and curves go through `cubic_bezier_to`.

use std::f32::consts::PI;
use std::time::Duration;

use gpui_kit::prelude::*;
use gpui_kit::*;

use crate::look::Look;

pub(super) fn hue(color: u32) -> Hsla {
    rgba(color).into()
}

pub(super) fn ease(clean: bool, t: f32) -> f32 {
    if clean {
        bez(t, 0.22, 1.0, 0.36, 1.0)
    } else {
        bez(t, 0.32, 0.72, 0.24, 1.0)
    }
}

pub(super) fn ease_std(t: f32) -> f32 {
    bez(t, 0.25, 0.1, 0.25, 1.0)
}

fn ease_out(t: f32) -> f32 {
    bez(t, 0.0, 0.0, 0.58, 1.0)
}

fn ease_run(t: f32) -> f32 {
    if t >= 0.62 {
        1.0
    } else {
        bez(t / 0.62, 0.45, 0.0, 0.3, 1.0)
    }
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

pub(super) fn pop_frame(t: f32) -> (f32, f32) {
    let t = t.clamp(0., 1.);
    if t < 0.6 {
        let u = t / 0.6;
        (0.4 + 0.72 * u, u)
    } else {
        let u = (t - 0.6) / 0.4;
        (1.12 - 0.12 * u, 1.)
    }
}

pub(super) struct Skin {
    pub clean: bool,
    pub card: Hsla,
    pub tray: Hsla,
    pub strong: Hsla,
    pub ink: Hsla,
    pub text: Hsla,
    pub muted: Hsla,
    pub faint: Hsla,
    pub line: Hsla,
    pub divider: Hsla,
    pub hover: Hsla,
    pub accent: Hsla,
    pub wash: Hsla,
    pub green: Hsla,
    pub red: Hsla,
    pub mark: Hsla,
    pub tip: Hsla,
    pub tip_ink: Hsla,
    pub tip_icon: Hsla,
    pub tip_detail: Hsla,
    pub chip_hot: Hsla,
    pub width: f32,
    pub font: f32,
    pub sub_font: f32,
    pub info_font: f32,
    pub count_font: f32,
    pub hash_font: f32,
    pub radius: f32,
    pub shadow: Vec<BoxShadow>,
    pub menu_shadow: Vec<BoxShadow>,
    pub tip_shadow: Vec<BoxShadow>,
    pub chip_shadow: Vec<BoxShadow>,
    pub chip_hot_shadow: Vec<BoxShadow>,
}

pub(super) fn skin(look: Look) -> Skin {
    let clean = look == Look::Clean;
    let divider = hue(if clean { 0x0000000f } else { 0xecececff });
    let line = hue(if clean { 0x0000001a } else { 0xe4e4e4ff });
    let shadow = if clean {
        vec![
            BoxShadow::new(px(0.), px(0.), hue(0x0000000f)).spread_radius(px(0.5)),
            BoxShadow::new(px(0.), px(1.), hue(0x0000001a))
                .blur_radius(px(1.))
                .spread_radius(px(-1.)),
            BoxShadow::new(px(0.), px(1.), hue(0x0000000d)).blur_radius(px(2.)),
        ]
    } else {
        vec![
            BoxShadow::new(px(0.), px(0.), divider).spread_radius(px(1.)),
            BoxShadow::new(px(0.), px(1.), hue(0x0000000a)).blur_radius(px(2.)),
        ]
    };
    let menu_shadow = vec![
        BoxShadow::new(px(0.), px(0.), hue(0x00000014)).spread_radius(px(0.5)),
        BoxShadow::new(px(0.), px(4.), hue(0x0000001a))
            .blur_radius(px(12.))
            .spread_radius(px(-2.)),
        BoxShadow::new(px(0.), px(12.), hue(0x0000001f))
            .blur_radius(px(32.))
            .spread_radius(px(-8.)),
    ];
    Skin {
        clean,
        card: hue(0xffffffff),
        tray: hue(if clean { 0xffffffff } else { 0xf0f0f0ff }),
        strong: hue(if clean { 0x000000ff } else { 0x171717ff }),
        ink: hue(if clean { 0x000000e0 } else { 0x171717ff }),
        text: hue(if clean { 0x0000009c } else { 0x6b6b6bff }),
        muted: hue(if clean { 0x00000073 } else { 0x8a8a8aff }),
        faint: hue(if clean { 0x00000045 } else { 0xb8b8b8ff }),
        line,
        divider,
        hover: hue(if clean { 0x00000009 } else { 0x00000008 }),
        accent: hue(0x0190feff),
        wash: hue(if clean { 0x0190fe1f } else { 0xe3f3ffff }),
        green: hue(0x12a150ff),
        red: hue(0xf04438ff),
        mark: hue(0x0060e2c7),
        tip: hue(0x18181bf0),
        tip_ink: hue(0xffffffff),
        tip_icon: hue(0xffffff99),
        tip_detail: hue(0xffffff9e),
        chip_hot: hue(if clean { 0x0000000f } else { 0x1717170f }),
        width: if clean { 440. } else { 452. },
        font: if clean { 13. } else { 14. },
        sub_font: if clean { 12. } else { 13. },
        info_font: if clean { 12. } else { 13. },
        count_font: if clean { 12. } else { 13. },
        hash_font: if clean { 12. } else { 13. },
        radius: if clean { 12. } else { 16. },
        shadow,
        menu_shadow,
        tip_shadow: vec![BoxShadow::new(px(0.), px(2.), hue(0x00000029)).blur_radius(px(8.))],
        chip_shadow: vec![BoxShadow::new(px(0.), px(0.), divider)
            .spread_radius(px(0.5))
            .inset()],
        chip_hot_shadow: vec![BoxShadow::new(px(0.), px(0.), line)
            .spread_radius(px(0.5))
            .inset()],
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) enum Glyph {
    Copy,
    Check,
    Branch,
    File,
}

pub(super) fn icon(kind: Glyph, size: f32, color: Hsla) -> AnyElement {
    canvas(
        move |_, _, _| {},
        move |bounds, _, window, _| {
            let (ox, oy) = origin(bounds);
            let s = bounds.size.width.as_f32() / 24.;
            paint_glyph(kind, ox, oy, s, color, window);
        },
    )
    .size(px(size))
    .flex_shrink_0()
    .into_any_element()
}

pub(super) fn chevron(angle: f32, size: f32, color: Hsla) -> AnyElement {
    canvas(
        move |_, _, _| {},
        move |bounds, _, window, _| {
            let (ox, oy) = origin(bounds);
            let s = bounds.size.width.as_f32() / 24.;
            let map = |x: f32, y: f32| {
                let (dx, dy) = (x - 12., y - 12.);
                let (c, sn) = (angle.cos(), angle.sin());
                at(
                    ox,
                    oy,
                    (12. + dx * c - dy * sn) * s,
                    (12. + dx * sn + dy * c) * s,
                )
            };
            paint_d(CHEV, &map, 1.5 * s, color, window);
        },
    )
    .size(px(size))
    .flex_shrink_0()
    .into_any_element()
}

pub(super) fn scaled_check(t: f32, clean: bool, color: Hsla) -> AnyElement {
    let (scale, opacity) = pop_frame(ease(clean, t));
    let ink = color.opacity(opacity);
    canvas(
        move |_, _, _| {},
        move |bounds, _, window, _| {
            let (ox, oy) = origin(bounds);
            let unit = bounds.size.width.as_f32() / 24.;
            let map = move |x: f32, y: f32| {
                let x = 12. + (x - 12.) * scale;
                let y = 12. + (y - 12.) * scale;
                at(ox, oy, x * unit, y * unit)
            };
            paint_d(CHECK, &map, 1.5 * unit, ink, window);
        },
    )
    .size(px(13.))
    .flex_shrink_0()
    .into_any_element()
}

pub(super) fn marker_done(key: &str, clean: bool, wash: Hsla, accent: Hsla) -> AnyElement {
    let pop_id = format!("cmt-pop-{key}");
    let draw_id = format!("cmt-draw-{key}");
    div()
        .relative()
        .size(px(16.))
        .child(div().absolute().inset_0().with_animation(
            pop_id,
            Animation::new(Duration::from_millis(380)),
            move |el, t| {
                let (scale, opacity) = pop_frame(ease(clean, t));
                el.child(
                    canvas(
                        move |_, _, _| {},
                        move |bounds, _, window, _| {
                            paint_disc(scale, opacity, wash, bounds, window)
                        },
                    )
                    .size_full(),
                )
            },
        ))
        .child(div().absolute().inset_0().with_animations(
            draw_id,
            vec![
                Animation::new(Duration::from_millis(120)),
                Animation::new(Duration::from_millis(360)).with_easing(move |t| ease(clean, t)),
            ],
            move |el, ix, t| {
                let reveal = if ix == 0 { 0. } else { t };
                el.child(
                    canvas(
                        move |_, _, _| {},
                        move |bounds, _, window, _| paint_check(reveal, accent, bounds, window),
                    )
                    .size_full(),
                )
            },
        ))
        .into_any_element()
}

pub(super) fn marker_run(
    key: &str,
    ring: bool,
    card: Hsla,
    wash: Hsla,
    accent: Hsla,
) -> AnyElement {
    let spin_id = format!("cmt-spin-{key}");
    let mut slot = div()
        .relative()
        .size(px(16.))
        .child(div().absolute().inset_0().with_animation(
            spin_id,
            Animation::new(Duration::from_millis(900)).repeat(),
            move |el, t| {
                el.child(
                    canvas(
                        move |_, _, _| {},
                        move |bounds, _, window, _| {
                            paint_spin(t, card, wash, accent, bounds, window)
                        },
                    )
                    .size_full(),
                )
            },
        ));
    if ring {
        let ring_id = format!("cmt-ring-{key}");
        slot = slot.child(
            div()
                .absolute()
                .left(px(-8.))
                .top(px(-8.))
                .size(px(32.))
                .with_animation(
                    ring_id,
                    Animation::new(Duration::from_millis(2400)).repeat(),
                    move |el, t| {
                        let (opacity, scale) = ring_frame(t);
                        el.child(
                            canvas(
                                move |_, _, _| {},
                                move |bounds, _, window, _| {
                                    if opacity < 0.02 {
                                        return;
                                    }
                                    paint_ring(accent, opacity, scale, bounds, window);
                                },
                            )
                            .size_full(),
                        )
                    },
                ),
        );
    }
    slot.into_any_element()
}

pub(super) fn spark(len: f32, color: Hsla, key: String) -> AnyElement {
    let h = len.max(1.);
    div()
        .w(px(28.))
        .h(px(h))
        .with_animation(
            key,
            Animation::new(Duration::from_millis(2400)).repeat(),
            move |el, t| {
                let eased = ease_run(t);
                el.child(
                    canvas(
                        move |_, _, _| {},
                        move |bounds, _, window, _| paint_spark(h, eased, color, bounds, window),
                    )
                    .size_full(),
                )
            },
        )
        .into_any_element()
}

pub(super) fn wire(h: f32, color: Hsla) -> AnyElement {
    let h = h.max(14.);
    div()
        .w(px(28.))
        .h(px(h))
        .child(
            canvas(
                move |_, _, _| {},
                move |bounds, _, window, _| paint_wire(h, color, bounds, window),
            )
            .size_full(),
        )
        .into_any_element()
}

pub(super) fn shine(text: String, color: Hsla, key: String) -> AnyElement {
    div()
        .relative()
        .h(px(16.))
        .overflow_hidden()
        .child(
            div()
                .h(px(16.))
                .text_size(px(12.))
                .line_height(px(16.))
                .font_weight(FontWeight::MEDIUM)
                .text_color(color)
                .whitespace_nowrap()
                .child(text),
        )
        .child(
            div()
                .absolute()
                .top(px(0.))
                .h(px(16.))
                .w(px(28.))
                .bg(linear_gradient(
                    90.,
                    LinearColorStop {
                        color: hue(0xffffff00),
                        percentage: 0.,
                    },
                    LinearColorStop {
                        color: hue(0xffffff99),
                        percentage: 1.,
                    },
                ))
                .with_animation(
                    key,
                    Animation::new(Duration::from_millis(1300)).repeat(),
                    |el, t| el.left(px(72. - t * 110.)),
                ),
        )
        .into_any_element()
}

fn ring_frame(t: f32) -> (f32, f32) {
    if t < 0.56 {
        return (0., 0.5);
    }
    if t < 0.62 {
        let u = ease_out((t - 0.56) / 0.06);
        return (0.6 * u, 0.5 + 0.16 * u);
    }
    if t < 0.90 {
        let u = ease_out((t - 0.62) / 0.28);
        return (0.6 * (1. - u), 0.66 + 0.74 * u);
    }
    (0., 1.4)
}

fn paint_spin(
    t: f32,
    card: Hsla,
    wash: Hsla,
    accent: Hsla,
    bounds: Bounds<Pixels>,
    window: &mut Window,
) {
    let (ox, oy) = origin(bounds);
    disc(ox, oy, 8., 8., 8., card, window);
    let mut track = pen(1.5, true);
    oval(&mut track, ox, oy, 8., 8., 6.25);
    track.close();
    paint(track, wash, window);
    let a0 = t * PI * 2.;
    let mut arc = pen(1.5, true);
    arc_path(&mut arc, ox, oy, 8., 8., 6.25, a0, a0 + 0.3 * PI * 2.);
    paint(arc, accent, window);
}

fn paint_ring(color: Hsla, opacity: f32, scale: f32, bounds: Bounds<Pixels>, window: &mut Window) {
    let (ox, oy) = origin(bounds);
    let mut path = pen(1.5 * scale, true);
    oval(&mut path, ox, oy, 16., 16., (8. + 0.75) * scale);
    path.close();
    paint(path, color.opacity(opacity), window);
}

fn paint_disc(scale: f32, opacity: f32, color: Hsla, bounds: Bounds<Pixels>, window: &mut Window) {
    let (ox, oy) = origin(bounds);
    disc(ox, oy, 8., 8., 8. * scale, color.opacity(opacity), window);
}

fn paint_check(reveal: f32, color: Hsla, bounds: Bounds<Pixels>, window: &mut Window) {
    let pts = [(5.0, 8.3), (7.0, 10.2), (11.0, 6.0)];
    let (ox, oy) = origin(bounds);
    let mut acc = [0.0; 3];
    for i in 1..3 {
        let (dx, dy) = (pts[i].0 - pts[i - 1].0, pts[i].1 - pts[i - 1].1);
        acc[i] = acc[i - 1] + f32::sqrt(dx * dx + dy * dy);
    }
    let want = acc[2] * reveal;
    if want < 0.15 {
        return;
    }
    let mut path = pen(1.7, true);
    path.move_to(at(ox, oy, pts[0].0, pts[0].1));
    for i in 1..3 {
        if acc[i] <= want {
            path.line_to(at(ox, oy, pts[i].0, pts[i].1));
        } else {
            let f = ((want - acc[i - 1]) / (acc[i] - acc[i - 1])).clamp(0., 1.);
            path.line_to(at(
                ox,
                oy,
                pts[i - 1].0 + (pts[i].0 - pts[i - 1].0) * f,
                pts[i - 1].1 + (pts[i].1 - pts[i - 1].1) * f,
            ));
            break;
        }
    }
    paint(path, color, window);
}

fn paint_spark(len: f32, eased: f32, color: Hsla, bounds: Bounds<Pixels>, window: &mut Window) {
    let (ox, oy) = origin(bounds);
    for i in 0..14 {
        let k = (14 - i) as f32 * 2.;
        let start = -k + (len + 28.) * eased;
        let end = start + 2.;
        if end <= 0. || start >= len {
            continue;
        }
        let y0 = len - start.max(0.);
        let y1 = len - end.min(len);
        let mut path = pen(1.5, false);
        path.move_to(at(ox, oy, 9., y0));
        path.line_to(at(ox, oy, 9., y1));
        paint(path, color.opacity((i as f32 + 1.) / 14.), window);
    }
}

fn paint_wire(h: f32, color: Hsla, bounds: Bounds<Pixels>, window: &mut Window) {
    let (ox, oy) = origin(bounds);
    let mut path = pen(1.5, false);
    path.move_to(at(ox, oy, 9., 0.));
    path.cubic_bezier_to(
        at(ox, oy, 21., 14.),
        at(ox, oy, 9., 8.),
        at(ox, oy, 21., 6.),
    );
    let spine = (h - 14.).max(14.);
    if spine > 14.5 {
        path.line_to(at(ox, oy, 21., spine));
    }
    paint(path, color, window);
    let y0 = h - 14.;
    let mut bend = pen(1.5, false);
    bend.move_to(at(ox, oy, 21., y0));
    bend.cubic_bezier_to(
        at(ox, oy, 9., y0 + 14.),
        at(ox, oy, 21., y0 + 8.),
        at(ox, oy, 9., y0 + 6.),
    );
    paint(bend, color, window);
}

fn paint_glyph(kind: Glyph, ox: f32, oy: f32, s: f32, color: Hsla, window: &mut Window) {
    let map = |x: f32, y: f32| at(ox, oy, x * s, y * s);
    let w = 1.5 * s;
    match kind {
        Glyph::Copy => {
            paint_d(COPY_A, &map, w, color, window);
            paint_d(COPY_B, &map, w, color, window);
        }
        Glyph::Check => paint_d(CHECK, &map, w, color, window),
        Glyph::File => paint_d(FILE, &map, w, color, window),
        Glyph::Branch => {
            paint_d(BRANCH, &map, w, color, window);
            for (cx, cy) in [(5., 5.), (19., 5.), (5., 19.)] {
                let mut path = pen(w, true);
                oval(&mut path, ox, oy, cx * s, cy * s, 2. * s);
                path.close();
                paint(path, color, window);
            }
        }
    }
}

const CHEV: &str = "M18 9.00005C18 9.00005 13.5811 15 12 15C10.4188 15 6 9 6 9";
const CHECK: &str = "M5 14L8.5 17.5L19 6.5";
const COPY_A: &str = "M7.5 14.5C7.5 11.2002 7.5 9.55025 8.52513 8.52513C9.55025 7.5 11.2002 7.5 14.5 7.5C17.7998 7.5 19.4497 7.5 20.4749 8.52513C21.5 9.55025 21.5 11.2002 21.5 14.5C21.5 17.7998 21.5 19.4497 20.4749 20.4749C19.4497 21.5 17.7998 21.5 14.5 21.5C11.2002 21.5 9.55025 21.5 8.52513 20.4749C7.5 19.4497 7.5 17.7998 7.5 14.5Z";
const COPY_B: &str = "M7.5 16.5C6.10355 16.5 5.40533 16.5 4.84402 16.3036C3.83866 15.9518 3.0482 15.1613 2.69641 14.156C2.5 13.5947 2.5 12.8964 2.5 11.5V9.5C2.5 6.20017 2.5 4.55025 3.52513 3.52513C4.55025 2.5 6.20017 2.5 9.5 2.5H11.5C12.8964 2.5 13.5947 2.5 14.156 2.69641C15.1613 3.0482 15.9518 3.83866 16.3036 4.84402C16.5 5.40533 16.5 6.10355 16.5 7.5";
const BRANCH: &str = "M7 19H13C15.8284 19 17.2426 19 18.1213 18.1213C19 17.2426 19 15.8284 19 13V10M19 10C19.7002 10 21.0085 11.9943 21.5 12.5M19 10C18.2998 10 16.9915 11.9943 16.5 12.5M5 7L5 17";
const FILE: &str = "M8 7L16 7M8 11L12 11M13 21.5V21C13 18.1716 13 16.7574 13.8787 15.8787C14.7574 15 16.1716 15 19 15H19.5M20 13.3431V10C20 6.22876 20 4.34315 18.8284 3.17157C17.6569 2 15.7712 2 12 2C8.22877 2 6.34315 2 5.17157 3.17157C4 4.34314 4 6.22876 4 10L4 14.5442C4 17.7892 4 19.4117 4.88607 20.5107C5.06508 20.7327 5.26731 20.9349 5.48933 21.1139C6.58831 22 8.21082 22 11.4558 22C12.1614 22 12.5141 22 12.8372 21.886C12.9044 21.8623 12.9702 21.835 13.0345 21.8043C13.3436 21.6564 13.593 21.407 14.0919 20.9081L18.8284 16.1716C19.4065 15.5935 19.6955 15.3045 19.8478 14.9369C20 14.5694 20 14.1606 20 13.3431Z";

struct Scan<'a> {
    b: &'a [u8],
    i: usize,
}

impl Scan<'_> {
    fn skip(&mut self) {
        while self.i < self.b.len() && (self.b[self.i] == b' ' || self.b[self.i] == b',') {
            self.i += 1;
        }
    }

    fn num(&mut self) -> f32 {
        self.skip();
        let start = self.i;
        if self.i < self.b.len() && (self.b[self.i] == b'+' || self.b[self.i] == b'-') {
            self.i += 1;
        }
        while self.i < self.b.len() && (self.b[self.i].is_ascii_digit() || self.b[self.i] == b'.') {
            self.i += 1;
        }
        std::str::from_utf8(&self.b[start..self.i])
            .ok()
            .and_then(|text| text.parse().ok())
            .unwrap_or(0.)
    }
}

fn paint_d(
    d: &str,
    map: &impl Fn(f32, f32) -> Point<Pixels>,
    width: f32,
    color: Hsla,
    window: &mut Window,
) {
    let mut scan = Scan {
        b: d.as_bytes(),
        i: 0,
    };
    let mut path = pen(width, true);
    let mut cmd = b' ';
    let mut cx = 0.;
    let mut cy = 0.;
    let mut sx = 0.;
    let mut sy = 0.;
    let mut moved = false;
    while scan.i < scan.b.len() {
        scan.skip();
        if scan.i >= scan.b.len() {
            break;
        }
        if scan.b[scan.i].is_ascii_alphabetic() {
            cmd = scan.b[scan.i];
            scan.i += 1;
        } else if cmd == b' ' || cmd == b'Z' || cmd == b'z' {
            break;
        }
        let mark = scan.i;
        match cmd {
            b'M' | b'm' => {
                let (mut x, mut y) = (scan.num(), scan.num());
                if cmd == b'm' && moved {
                    x += cx;
                    y += cy;
                }
                path.move_to(map(x, y));
                cx = x;
                cy = y;
                sx = x;
                sy = y;
                moved = true;
                cmd = if cmd == b'M' { b'L' } else { b'l' };
            }
            b'L' | b'l' => {
                let (mut x, mut y) = (scan.num(), scan.num());
                if cmd == b'l' {
                    x += cx;
                    y += cy;
                }
                path.line_to(map(x, y));
                cx = x;
                cy = y;
            }
            b'H' | b'h' => {
                let x = scan.num();
                cx = if cmd == b'h' { cx + x } else { x };
                path.line_to(map(cx, cy));
            }
            b'V' | b'v' => {
                let y = scan.num();
                cy = if cmd == b'v' { cy + y } else { y };
                path.line_to(map(cx, cy));
            }
            b'C' | b'c' => {
                let (mut x1, mut y1) = (scan.num(), scan.num());
                let (mut x2, mut y2) = (scan.num(), scan.num());
                let (mut x, mut y) = (scan.num(), scan.num());
                if cmd == b'c' {
                    x1 += cx;
                    y1 += cy;
                    x2 += cx;
                    y2 += cy;
                    x += cx;
                    y += cy;
                }
                path.cubic_bezier_to(map(x, y), map(x1, y1), map(x2, y2));
                cx = x;
                cy = y;
            }
            b'Z' | b'z' => {
                path.close();
                cx = sx;
                cy = sy;
            }
            _ => break,
        }
        if scan.i == mark && cmd != b'Z' && cmd != b'z' {
            break;
        }
    }
    paint(path, color, window);
}

fn disc(ox: f32, oy: f32, cx: f32, cy: f32, r: f32, color: Hsla, window: &mut Window) {
    let mut path = PathBuilder::fill();
    oval(&mut path, ox, oy, cx, cy, r);
    path.close();
    paint(path, color, window);
}

fn oval(path: &mut PathBuilder, ox: f32, oy: f32, cx: f32, cy: f32, r: f32) {
    let k = r * 0.552_284_8;
    path.move_to(at(ox, oy, cx + r, cy));
    path.cubic_bezier_to(
        at(ox, oy, cx, cy + r),
        at(ox, oy, cx + r, cy + k),
        at(ox, oy, cx + k, cy + r),
    );
    path.cubic_bezier_to(
        at(ox, oy, cx - r, cy),
        at(ox, oy, cx - k, cy + r),
        at(ox, oy, cx - r, cy + k),
    );
    path.cubic_bezier_to(
        at(ox, oy, cx, cy - r),
        at(ox, oy, cx - r, cy - k),
        at(ox, oy, cx - k, cy - r),
    );
    path.cubic_bezier_to(
        at(ox, oy, cx + r, cy),
        at(ox, oy, cx + k, cy - r),
        at(ox, oy, cx + r, cy - k),
    );
}

fn arc_path(path: &mut PathBuilder, ox: f32, oy: f32, cx: f32, cy: f32, r: f32, a0: f32, a1: f32) {
    let sweep = a1 - a0;
    let steps = ((sweep.abs() / (PI / 3.0)).ceil() as i32).max(1);
    let da = sweep / steps as f32;
    let mut a = a0;
    path.move_to(at(ox, oy, cx + r * a.cos(), cy + r * a.sin()));
    for _ in 0..steps {
        let b = a + da;
        let k = r * 4.0 / 3.0 * (da.abs() / 4.0).tan();
        let (x0, y0) = (cx + r * a.cos(), cy + r * a.sin());
        let (x1, y1) = (cx + r * b.cos(), cy + r * b.sin());
        path.cubic_bezier_to(
            at(ox, oy, x1, y1),
            at(ox, oy, x0 - k * a.sin(), y0 + k * a.cos()),
            at(ox, oy, x1 + k * b.sin(), y1 - k * b.cos()),
        );
        a = b;
    }
}

fn origin(bounds: Bounds<Pixels>) -> (f32, f32) {
    (bounds.origin.x.as_f32(), bounds.origin.y.as_f32())
}

fn at(ox: f32, oy: f32, x: f32, y: f32) -> Point<Pixels> {
    point(px(ox + x), px(oy + y))
}

fn pen(width: f32, round: bool) -> PathBuilder {
    let mut path = PathBuilder::stroke(px(width.max(0.4)));
    if let PathStyle::Stroke(opt) = &mut path.style {
        opt.line_cap = if round { LineCap::Round } else { LineCap::Butt };
        opt.line_join = if round {
            LineJoin::Round
        } else {
            LineJoin::Miter
        };
    }
    path
}

fn paint(path: PathBuilder, color: Hsla, window: &mut Window) {
    if let Ok(path) = path.build() {
        window.paint_path(path, color);
    }
}
