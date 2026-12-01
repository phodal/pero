//! Colors, geometry, and the static frame of Autonomy Dial.
//!
//! Clean and Default follow the two affectUI stylesheets. The interactive
//! dial imports this look; the marks module paints the icons.

use std::sync::Arc;

use gpui_kit::prelude::*;
use gpui_kit::*;

use super::autonomy_dial_mark::{glyph, Glyph};
use crate::look::Look;

#[derive(Clone, Copy, PartialEq, Eq)]
enum Risk {
    Safe,
    Risky,
    Destructive,
}

#[derive(Clone, Copy)]
enum Brand {
    Notion,
    Mail,
    Hub,
    Drive,
    Pay,
}

pub(super) struct Action {
    pub(super) id: &'static str,
    label: &'static str,
    risk: Risk,
    brand: Brand,
}

pub(super) const ACTIONS: [Action; 6] = [
    Action {
        id: "read",
        label: "Read files and docs",
        risk: Risk::Safe,
        brand: Brand::Notion,
    },
    Action {
        id: "draft",
        label: "Draft emails",
        risk: Risk::Safe,
        brand: Brand::Mail,
    },
    Action {
        id: "crm",
        label: "Update CRM records",
        risk: Risk::Risky,
        brand: Brand::Hub,
    },
    Action {
        id: "send",
        label: "Send emails",
        risk: Risk::Risky,
        brand: Brand::Mail,
    },
    Action {
        id: "delete",
        label: "Delete files",
        risk: Risk::Destructive,
        brand: Brand::Drive,
    },
    Action {
        id: "spend",
        label: "Spend money",
        risk: Risk::Destructive,
        brand: Brand::Pay,
    },
];

fn asks(level: usize, locked: bool, risk: Risk) -> bool {
    locked || level == 0 || (level == 1 && risk != Risk::Safe)
}

pub(super) fn tally(level: usize, locked: &[bool; 6]) -> (usize, usize) {
    let mut ask = 0usize;
    for i in 0..6 {
        if asks(level, locked[i], ACTIONS[i].risk) {
            ask += 1;
        }
    }
    (6 - ask, ask)
}

pub(super) fn mask(level: usize, locked: &[bool; 6]) -> u8 {
    let mut bits = 0u8;
    for i in 0..6 {
        if asks(level, locked[i], ACTIONS[i].risk) {
            bits |= 1 << i;
        }
    }
    bits
}

#[derive(Clone, Copy)]
pub(super) struct Skin {
    pub(super) clean: bool,
    pub(super) width: f32,
    pub(super) card_w: f32,
    pub(super) pad: f32,
    pub(super) header: f32,
    pub(super) levels: f32,
    pub(super) rule: f32,
    pub(super) groups_top: f32,
    pub(super) groups_bottom: f32,
    pub(super) groups_x: f32,
    pub(super) group_gap: f32,
    pub(super) head: f32,
    pub(super) head_line: f32,
    pub(super) head_inset: f32,
    pub(super) head_font: f32,
    pub(super) row: f32,
    pub(super) row_gap: f32,
    pub(super) row_r: f32,
    pub(super) row_pl: f32,
    pub(super) row_pr: f32,
    pub(super) empty: f32,
    pub(super) empty_box: f32,
    pub(super) empty_inset: f32,
    pub(super) empty_font: f32,
    pub(super) empty_lh: f32,
    pub(super) font: f32,
    pub(super) sub: f32,
    pub(super) sub_lh: f32,
    pub(super) title_gap: f32,
    pub(super) level_font: f32,
    pub(super) level_h: f32,
    pub(super) level_r: f32,
    pub(super) level_px: f32,
    pub(super) level_gap: f32,
    pub(super) label_font: f32,
    pub(super) risk_font: f32,
    pub(super) risk_h: f32,
    pub(super) risk_r: f32,
    pub(super) risk_pl: f32,
    pub(super) risk_pr: f32,
    pub(super) count_font: f32,
    pub(super) count_h: f32,
    pub(super) count_r: f32,
    pub(super) count_px: f32,
    pub(super) pin: f32,
    pub(super) pin_r: f32,
    pub(super) card_r: f32,
    pub(super) tray_r: f32,
    pub(super) track_r: f32,
    pub(super) card: u32,
    pub(super) tray: u32,
    pub(super) strong: u32,
    pub(super) ink: u32,
    pub(super) text: u32,
    pub(super) muted: u32,
    pub(super) faint: u32,
    pub(super) line: u32,
    pub(super) wash: u32,
    pub(super) fill: u32,
    pub(super) chip: u32,
    pub(super) track: u32,
    pub(super) accent: u32,
    pub(super) hover: u32,
    pub(super) warn_bg: u32,
    pub(super) warn_fg: u32,
    pub(super) danger_bg: u32,
    pub(super) danger_fg: u32,
    pub(super) pin_on: u32,
}

pub(super) fn skin(look: Look) -> Skin {
    if look == Look::Clean {
        clean_skin()
    } else {
        default_skin()
    }
}

fn clean_skin() -> Skin {
    Skin {
        clean: true,
        width: 400.,
        card_w: 400.,
        pad: 0.,
        header: 52.,
        levels: 58.,
        rule: 0.5,
        groups_top: 14.,
        groups_bottom: 12.,
        groups_x: 10.,
        group_gap: 14.,
        head: 20.,
        head_line: 16.,
        head_inset: 6.,
        head_font: 12.,
        row: 30.,
        row_gap: 0.,
        row_r: 6.,
        row_pl: 6.,
        row_pr: 4.,
        empty: 34.,
        empty_box: 30.,
        empty_inset: 2.,
        empty_font: 12.,
        empty_lh: 16.,
        font: 13.,
        sub: 12.,
        sub_lh: 16.,
        title_gap: 10.,
        level_font: 12.,
        level_h: 24.,
        level_r: 6.,
        level_px: 8.,
        level_gap: 8.,
        label_font: 13.,
        risk_font: 11.,
        risk_h: 18.,
        risk_r: 4.,
        risk_pl: 4.,
        risk_pr: 6.,
        count_font: 10.,
        count_h: 16.,
        count_r: 4.,
        count_px: 4.,
        pin: 28.,
        pin_r: 6.,
        card_r: 10.,
        tray_r: 10.,
        track_r: 6.,
        card: 0xffffffff,
        tray: 0xffffffff,
        strong: 0x000000ff,
        ink: 0x000000e0,
        text: 0x0000009c,
        muted: 0x00000073,
        faint: 0x00000045,
        line: 0x0000000f,
        wash: 0x00000008,
        fill: 0x0000000f,
        chip: 0x0000000f,
        track: 0x0000000f,
        accent: 0x0060e2c3,
        hover: 0x00000014,
        warn_bg: 0xff9c0029,
        warn_fg: 0xb25e00ff,
        danger_bg: 0xf52b0018,
        danger_fg: 0xd72400da,
        pin_on: 0x00000072,
    }
}

fn default_skin() -> Skin {
    Skin {
        clean: false,
        width: 420.,
        card_w: 412.,
        pad: 4.,
        header: 54.,
        levels: 66.,
        rule: 0.,
        groups_top: 14.,
        groups_bottom: 4.,
        groups_x: 4.,
        group_gap: 14.,
        head: 26.,
        head_line: 18.,
        head_inset: 8.,
        head_font: 12.5,
        row: 42.,
        row_gap: 4.,
        row_r: 12.,
        row_pl: 14.,
        row_pr: 6.,
        empty: 42.,
        empty_box: 42.,
        empty_inset: 0.,
        empty_font: 12.5,
        empty_lh: 18.,
        font: 14.,
        sub: 12.5,
        sub_lh: 18.,
        title_gap: 12.,
        level_font: 13.,
        level_h: 30.,
        level_r: 9.,
        level_px: 10.,
        level_gap: 0.,
        label_font: 13.5,
        risk_font: 11.5,
        risk_h: 20.,
        risk_r: 999.,
        risk_pl: 6.,
        risk_pr: 8.,
        count_font: 11.,
        count_h: 18.,
        count_r: 6.,
        count_px: 5.,
        pin: 30.,
        pin_r: 9.,
        card_r: 16.,
        tray_r: 20.,
        track_r: 12.,
        card: 0xffffffff,
        tray: 0xf0f0f0ff,
        strong: 0x171717ff,
        ink: 0x171717ff,
        text: 0x6b6b6bff,
        muted: 0x8a8a8aff,
        faint: 0xb8b8b8ff,
        line: 0xecececff,
        wash: 0x00000009,
        fill: 0xf5f5f5ff,
        chip: 0xf5f5f5ff,
        track: 0xf0f0f0ff,
        accent: 0x4fb0feff,
        hover: 0x171717ff,
        warn_bg: 0xfff1e0ff,
        warn_fg: 0xb25e00ff,
        danger_bg: 0xfdeceaff,
        danger_fg: 0xc4320aff,
        pin_on: 0x6b6b6bff,
    }
}

pub(super) struct Place {
    pub(super) y: [f32; 6],
    pub(super) own: [usize; 6],
    pub(super) ask: [usize; 6],
    pub(super) own_n: usize,
    pub(super) ask_n: usize,
    pub(super) groups: f32,
    pub(super) own_head: f32,
    pub(super) ask_head: f32,
    pub(super) own_list: f32,
    pub(super) ask_list: f32,
}

pub(super) fn place(level: usize, locked: &[bool; 6], sk: &Skin) -> Place {
    let mut own = [0usize; 6];
    let mut ask = [0usize; 6];
    let mut own_n = 0usize;
    let mut ask_n = 0usize;
    for i in 0..6 {
        if asks(level, locked[i], ACTIONS[i].risk) {
            ask[ask_n] = i;
            ask_n += 1;
        } else {
            own[own_n] = i;
            own_n += 1;
        }
    }
    let list = |n: usize| {
        if n == 0 {
            sk.empty
        } else {
            sk.row * n as f32 + sk.row_gap * (n as f32 - 1.)
        }
    };
    let own_head = sk.groups_top;
    let own_list = own_head + sk.head;
    let ask_head = own_list + list(own_n) + sk.group_gap;
    let ask_list = ask_head + sk.head;
    let groups = ask_list + list(ask_n) + sk.groups_bottom;
    let mut y = [0f32; 6];
    let step = sk.row + sk.row_gap;
    for i in 0..own_n {
        y[own[i]] = own_list + i as f32 * step;
    }
    for i in 0..ask_n {
        y[ask[i]] = ask_list + i as f32 * step;
    }
    Place {
        y,
        own,
        ask,
        own_n,
        ask_n,
        groups,
        own_head,
        ask_head,
        own_list,
        ask_list,
    }
}

pub(super) fn outer_h(groups: f32, sk: &Skin) -> f32 {
    sk.header + sk.levels + sk.rule + groups + sk.pad * 2.
}

pub(super) fn header(sk: &Skin) -> impl IntoElement {
    let mut title = div()
        .h(px(20.))
        .line_height(px(20.))
        .overflow_hidden()
        .text_ellipsis()
        .whitespace_nowrap()
        .text_color(hue(if sk.clean { sk.strong } else { sk.ink }))
        .child("Sales agent");
    title = title.font_weight(if sk.clean {
        FontWeight::MEDIUM
    } else {
        FontWeight::SEMIBOLD
    });
    div()
        .w(px(sk.card_w))
        .h(px(sk.header))
        .pt(px(16.))
        .px(px(16.))
        .flex()
        .flex_shrink_0()
        .items_center()
        .gap(px(sk.title_gap))
        .child(
            div()
                .size(px(16.))
                .flex_shrink_0()
                .flex()
                .items_center()
                .justify_center()
                .child(glyph(Glyph::Spark, sk.accent, 14.)),
        )
        .child(
            div()
                .flex_1()
                .min_w_0()
                .flex()
                .flex_col()
                .child(title)
                .child(
                    div()
                        .h(px(sk.sub_lh))
                        .text_size(px(sk.sub))
                        .line_height(px(sk.sub_lh))
                        .overflow_hidden()
                        .text_ellipsis()
                        .whitespace_nowrap()
                        .text_color(hue(sk.muted))
                        .child("What it may do without asking you"),
                ),
        )
}

pub(super) fn empty(text: &'static str, top: f32, sk: &Skin) -> AnyElement {
    div()
        .absolute()
        .left(px(sk.groups_x))
        .top(px(top + sk.empty_inset))
        .w(px(sk.card_w - sk.groups_x * 2.))
        .h(px(sk.empty_box))
        .rounded(px(sk.row_r))
        .flex()
        .items_center()
        .justify_center()
        .px(px(if sk.clean { 10. } else { 12. }))
        .bg(hue(sk.wash))
        .text_size(px(sk.empty_font))
        .line_height(px(sk.empty_lh))
        .text_color(hue(sk.muted))
        .child(text)
        .into_any_element()
}

pub(super) fn icon(id: usize, sk: &Skin) -> impl IntoElement {
    let (which, color) = match ACTIONS[id].brand {
        Brand::Notion => (Glyph::Notion, if sk.clean { sk.strong } else { sk.ink }),
        Brand::Mail => (Glyph::Mail, 0),
        Brand::Hub => (Glyph::Hub, 0),
        Brand::Drive => (Glyph::Drive, 0),
        Brand::Pay => (Glyph::Pay, 0),
    };
    div()
        .size(px(16.))
        .flex_shrink_0()
        .overflow_hidden()
        .flex()
        .items_center()
        .justify_center()
        .child(glyph(which, color, 16.))
}

pub(super) fn name(id: usize, sk: &Skin) -> impl IntoElement {
    let mut label = div()
        .min_w_0()
        .overflow_hidden()
        .text_ellipsis()
        .whitespace_nowrap()
        .text_size(px(sk.label_font))
        .line_height(px(sk.row))
        .text_color(hue(sk.ink))
        .child(ACTIONS[id].label);
    if !sk.clean {
        label = label.font_weight(FontWeight::MEDIUM);
    }
    let mut line = div()
        .flex_1()
        .min_w_0()
        .flex()
        .items_center()
        .gap(px(8.))
        .child(label);
    if ACTIONS[id].risk != Risk::Safe {
        line = line.child(risk(ACTIONS[id].risk, sk));
    }
    line
}

fn risk(kind: Risk, sk: &Skin) -> impl IntoElement {
    let danger = kind == Risk::Destructive;
    let mut badge = div()
        .h(px(sk.risk_h))
        .pl(px(sk.risk_pl))
        .pr(px(sk.risk_pr))
        .flex()
        .flex_shrink_0()
        .items_center()
        .gap(px(3.))
        .bg(hue(if danger { sk.danger_bg } else { sk.warn_bg }))
        .text_size(px(sk.risk_font))
        .line_height(px(sk.risk_h))
        .font_weight(FontWeight::MEDIUM)
        .whitespace_nowrap()
        .text_color(hue(if danger { sk.danger_fg } else { sk.warn_fg }))
        .child(glyph(
            if danger { Glyph::Danger } else { Glyph::Risk },
            if danger { sk.danger_fg } else { sk.warn_fg },
            12.,
        ))
        .child(if danger { "Destructive" } else { "Risky" });
    if sk.risk_r > 40. {
        badge = badge.rounded_full();
    } else {
        badge = badge.rounded(px(sk.risk_r));
    }
    badge
}

pub(super) fn hue(color: u32) -> Hsla {
    rgba(color).into()
}

pub(super) fn mix(a: u32, b: u32, t: f32) -> Hsla {
    let t = t.clamp(0., 1.);
    let ch = |shift: u32| {
        let av = ((a >> shift) & 255) as f32;
        let bv = ((b >> shift) & 255) as f32;
        (av + (bv - av) * t).round() as u32
    };
    hue((ch(24) << 24) | (ch(16) << 16) | (ch(8) << 8) | ch(0))
}

pub(super) fn nums() -> FontFeatures {
    FontFeatures(Arc::new(vec![("tnum".into(), 1)]))
}

pub(super) fn lift(alpha: f32) -> Vec<BoxShadow> {
    let scale = |color: u32| {
        let a = ((color & 255) as f32 * alpha).round().clamp(0., 255.) as u32;
        (color & 0xffff_ff00) | a
    };
    vec![
        BoxShadow::new(px(0.), px(0.), hue(scale(0x0000000f))).spread_radius(px(0.5)),
        BoxShadow::new(px(0.), px(1.), hue(scale(0x0000001a)))
            .blur_radius(px(1.))
            .spread_radius(px(-1.)),
        BoxShadow::new(px(0.), px(1.), hue(scale(0x0000000d))).blur_radius(px(2.)),
    ]
}

pub(super) fn card_shadow(line: u32) -> Vec<BoxShadow> {
    vec![
        BoxShadow::new(px(0.), px(0.), hue(line)).spread_radius(px(1.)),
        BoxShadow::new(px(0.), px(1.), hue(0x0000000a)).blur_radius(px(2.)),
    ]
}

pub(super) fn pill_shadow() -> Vec<BoxShadow> {
    vec![
        BoxShadow::new(px(0.), px(1.), hue(0x00000014)).blur_radius(px(2.)),
        BoxShadow::new(px(0.), px(0.), hue(0x0000000a)).spread_radius(px(1.)),
    ]
}

fn bezier(x: f32, x1: f32, y1: f32, x2: f32, y2: f32) -> f32 {
    let x = x.clamp(0., 1.);
    let mut t = x;
    for _ in 0..6 {
        let u = 1. - t;
        let xt = 3. * u * u * t * x1 + 3. * u * t * t * x2 + t * t * t;
        let dx = 3. * u * u * x1 + 6. * u * t * (x2 - x1) + 3. * t * t * (1. - x2);
        if dx.abs() < 1e-4 {
            break;
        }
        t = (t - (xt - x) / dx).clamp(0., 1.);
    }
    let u = 1. - t;
    3. * u * u * t * y1 + 3. * u * t * t * y2 + t * t * t
}

pub(super) fn ease_glide(t: f32) -> f32 {
    bezier(t, 0.4, 0., 0.2, 1.)
}
pub(super) fn ease_clean(t: f32) -> f32 {
    bezier(t, 0.32, 0.72, 0.24, 1.)
}
pub(super) fn ease_soft(t: f32) -> f32 {
    bezier(t, 0.22, 1., 0.36, 1.)
}
pub(super) fn ease_css(t: f32) -> f32 {
    bezier(t, 0.25, 0.1, 0.25, 1.)
}
