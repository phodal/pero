use std::sync::Arc;

use gpui_kit::*;

use super::{Look, ProgressTone};

pub(super) fn hue(color: u32) -> Hsla {
    rgba(color).into()
}
pub(super) fn mix(a: Hsla, b: Hsla, t: f32) -> Hsla {
    if t <= 0. {
        return a;
    }
    if t >= 1. {
        return b;
    }
    let a = Rgba::from(a);
    let b = Rgba::from(b);
    Hsla::from(Rgba {
        r: a.r + (b.r - a.r) * t,
        g: a.g + (b.g - a.g) * t,
        b: a.b + (b.b - a.b) * t,
        a: a.a + (b.a - a.a) * t,
    })
}
pub(super) fn nums() -> FontFeatures {
    FontFeatures(Arc::new(vec![("tnum".into(), 1)]))
}
fn shade(x: f32, y: f32, blur: f32, spread: f32, color: u32) -> BoxShadow {
    BoxShadow::new(px(x), px(y), hue(color))
        .blur_radius(px(blur))
        .spread_radius(px(spread))
}
pub(super) fn lift(clean: bool) -> Vec<BoxShadow> {
    if clean {
        vec![
            shade(0., 0., 0., 0.5, 0x0000000f),
            shade(0., 1., 1., -1., 0x0000001a),
            shade(0., 1., 2., 0., 0x0000000d),
        ]
    } else {
        vec![
            shade(0., 0., 0., 1., 0xecececff),
            shade(0., 1., 2., 0., 0x0000000a),
        ]
    }
}
pub(super) fn pop_shadow(clean: bool) -> Vec<BoxShadow> {
    if clean {
        vec![
            shade(0., 0., 0., 0.5, 0x00000014),
            shade(0., 12., 28., -10., 0x00000029),
            shade(0., 1., 2., 0., 0x0000000d),
        ]
    } else {
        vec![
            shade(0., 0., 0., 1., 0xecececff),
            shade(0., 1., 2., 0., 0x0000000a),
            shade(0., 14., 32., -12., 0x0000002e),
        ]
    }
}

#[derive(Clone, Copy)]
pub(super) struct Skin {
    pub(super) clean: bool,
    pub(super) tray: Hsla,
    pub(super) tray_hover: Hsla,
    pub(super) card: Hsla,
    pub(super) strong: Hsla,
    pub(super) ink: Hsla,
    pub(super) text: Hsla,
    pub(super) muted: Hsla,
    pub(super) faint: Hsla,
    pub(super) icon: Hsla,
    pub(super) line: Hsla,
    pub(super) hover: Hsla,
    pub(super) press: Hsla,
    pub(super) word: Hsla,
    pub(super) trigger_bg: Hsla,
    pub(super) trigger_hover: Hsla,
    pub(super) open_bg: Hsla,
    pub(super) open_hover: Hsla,
    pub(super) badge: Hsla,
    pub(super) badge_wash: Hsla,
    pub(super) teal: Hsla,
    pub(super) amber: Hsla,
    pub(super) orange: Hsla,
    pub(super) blue: Hsla,
    pub(super) panel_w: f32,
    pub(super) panel_r: f32,
    pub(super) bar_r: f32,
    pub(super) trigger_h: f32,
    pub(super) trigger_pl: f32,
    pub(super) trigger_pr: f32,
    pub(super) trigger_r: f32,
    pub(super) head_h: f32,
    pub(super) head_px: f32,
    pub(super) head_pb: f32,
    pub(super) row_r: f32,
    pub(super) badge_h: f32,
    pub(super) badge_px: f32,
    pub(super) badge_font: f32,
    pub(super) btn_r: f32,
    pub(super) open_px: f32,
    pub(super) foot_pl: f32,
    pub(super) foot_pr: f32,
    pub(super) foot_r: f32,
    pub(super) label_size: f32,
    pub(super) label_lh: f32,
    pub(super) count_size: f32,
    pub(super) pop_ms: u64,
}
pub(super) fn skin(look: Look) -> Skin {
    let clean = look == Look::Clean;
    let pick = |light: u32, solid: u32| hue(if clean { light } else { solid });
    let n = |a: f32, b: f32| if clean { a } else { b };
    Skin {
        clean,
        tray: pick(0xffffffff, 0xf0f0f0ff),
        tray_hover: pick(0xfafafaff, 0xe8e8e8ff),
        card: hue(0xffffffff),
        strong: pick(0x000000ff, 0x171717ff),
        ink: pick(0x000000e0, 0x171717ff),
        text: pick(0x0000009c, 0x6b6b6bff),
        muted: pick(0x00000073, 0x8a8a8aff),
        faint: pick(0x00000045, 0xb8b8b8ff),
        icon: pick(0x00000072, 0x8a8a8aff),
        line: pick(0x0000000f, 0xecececff),
        hover: pick(0x0000000a, 0xf5f5f5ff),
        press: pick(0x00000012, 0xedededff),
        word: pick(0x0000009c, 0x8a8a8aff),
        trigger_bg: pick(0xffffffff, 0xf0f0f0ff),
        trigger_hover: pick(0xfafafaff, 0xe8e8e8ff),
        open_bg: pick(0xffffffff, 0xf2f2f2ff),
        open_hover: pick(0xf7f7f7ff, 0xedededff),
        badge: hue(0x8f6c00ff),
        badge_wash: pick(0xe8b00024, 0xf9f1d6ff),
        teal: hue(0x13b3a0ff),
        amber: hue(0xe8b000ff),
        orange: hue(0xf28a2eff),
        blue: hue(0x0190feff),
        panel_w: n(340., 348.),
        panel_r: n(10., 16.),
        bar_r: n(10., 12.),
        trigger_h: n(28., 30.),
        trigger_pl: n(10., 11.),
        trigger_pr: n(8., 9.),
        trigger_r: n(6., 8.),
        head_h: n(28., 32.),
        head_px: n(8., 10.),
        head_pb: n(0., 2.),
        row_r: n(6., 8.),
        badge_h: n(18., 20.),
        badge_px: n(6., 7.),
        badge_font: n(11., 11.5),
        btn_r: n(6., 7.),
        open_px: n(8., 9.),
        foot_pl: n(9., 13.),
        foot_pr: n(8., 9.),
        foot_r: n(6., 10.),
        label_size: n(10., 13.),
        label_lh: n(28., 30.),
        count_size: n(10., 12.),
        pop_ms: if clean { 180 } else { 200 },
    }
}
pub(super) fn tone_color(tone: ProgressTone, sk: &Skin) -> Hsla {
    match tone {
        ProgressTone::Orange => sk.orange,
        ProgressTone::Amber => sk.amber,
        ProgressTone::Teal => sk.teal,
        ProgressTone::Blue => sk.blue,
        ProgressTone::Muted => sk.muted,
    }
}
