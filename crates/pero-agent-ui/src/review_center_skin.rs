//! Colors, type scale and shadows for Review Center.

use std::sync::Arc;

use gpui_kit::*;

pub(crate) struct Skin {
    pub clean: bool,
    pub tray: Hsla,
    pub card: Hsla,
    pub strong: Hsla,
    pub ink: Hsla,
    pub text: Hsla,
    pub muted: Hsla,
    pub faint: Hsla,
    pub line: Hsla,
    pub line_strong: Hsla,
    pub queue: Hsla,
    pub hover: Hsla,
    pub wash: Hsla,
    pub chip: Hsla,
    pub accent: Hsla,
    pub fresh: Hsla,
    pub primary: Hsla,
    pub on_primary: Hsla,
    pub primary_hover: Hsla,
    pub bar_bg: Hsla,
    pub bar_edge: Hsla,
    pub bar_mark: Hsla,
    pub track: Hsla,
    pub high_bg: Hsla,
    pub high_edge: Hsla,
    pub high_fg: Hsla,
    pub mid_bg: Hsla,
    pub mid_fg: Hsla,
    pub low_bg: Hsla,
    pub low_edge: Hsla,
    pub low_fg: Hsla,
    pub flag_bg: Hsla,
    pub flag_edge: Hsla,
    pub flag_hot: Hsla,
    pub flag_ink: Hsla,
    pub ins_bg: Hsla,
    pub ins_ink: Hsla,
    pub add_bg: Hsla,
    pub del_bg: Hsla,
    pub add_fg: Hsla,
    pub del_fg: Hsla,
    pub kw: Hsla,
    pub str_c: Hsla,
    pub ty: Hsla,
    pub fn_c: Hsla,
    pub code: Hsla,
    pub code_num: Hsla,
    pub icon: Hsla,
    pub kbd_on: Hsla,
    pub kbd_on_fg: Hsla,
    pub editor: Hsla,
    pub font: f32,
    pub head: f32,
    pub card_h: f32,
    pub queue_w: f32,
    pub row: f32,
    pub slot: f32,
    pub avatar: f32,
    pub avatar_r: f32,
    pub avatar_icon: f32,
    pub who: f32,
    pub who_r: f32,
    pub who_icon: f32,
    pub btn: f32,
    pub btn_r: f32,
    pub risk_r: f32,
    pub done: f32,
    pub done_r: f32,
    pub track_w: f32,
    pub track_h: f32,
    pub track_inset: bool,
    pub title: f32,
    pub kbd: f32,
    pub kbd_r: f32,
    pub undo: f32,
    pub undo_r: f32,
    pub undo_btn: f32,
    pub undo_btn_r: f32,
    pub rule: f32,
    pub arrive: f32,
    pub empty: f32,
    pub empty_r: f32,
    pub code_r: f32,
    pub tip_r: f32,
    pub flag_r: f32,
    pub flag_ul: f32,
    pub progress: f32,
    pub oldest: f32,
    pub wait: f32,
    pub meta: f32,
    pub agent: f32,
    pub weight: FontWeight,
    pub agent_w: FontWeight,
}

pub(crate) fn skin(clean: bool) -> Skin {
    Skin {
        clean,
        tray: hue(if clean { 0xffffffff } else { 0xf0f0f0ff }),
        card: hue(0xffffffff),
        strong: hue(if clean { 0x000000ff } else { 0x171717ff }),
        ink: hue(if clean { 0x000000e0 } else { 0x171717ff }),
        text: hue(if clean { 0x0000009c } else { 0x5f5f5fff }),
        muted: hue(if clean { 0x00000073 } else { 0x8a8a8aff }),
        faint: hue(if clean { 0x00000045 } else { 0xb8b8b8ff }),
        line: hue(if clean { 0x0000000f } else { 0xecececff }),
        line_strong: hue(if clean { 0x0000001f } else { 0xdededeff }),
        queue: hue(if clean { 0x00000004 } else { 0xfafafaff }),
        hover: hue(if clean { 0x00000006 } else { 0x00000008 }),
        wash: hue(if clean { 0x00000006 } else { 0xf7f7f7ff }),
        chip: hue(if clean { 0x0000000f } else { 0xf3f3f3ff }),
        accent: hue(if clean { 0x0060e2c3 } else { 0x4fb0feff }),
        fresh: hue(if clean { 0x0060e212 } else { 0x0190fe17 }),
        primary: hue(if clean { 0x000000e0 } else { 0x171717ff }),
        on_primary: hue(if clean { 0xfcfcfcff } else { 0xffffffff }),
        primary_hover: hue(if clean { 0x000000ff } else { 0x2a2a2aff }),
        bar_bg: hue(if clean { 0x0060e21a } else { 0xe9f5ffff }),
        bar_edge: hue(if clean { 0x0060e252 } else { 0xbcdffbff }),
        bar_mark: hue(if clean { 0x0060e2b3 } else { 0x4fb0feff }),
        track: hue(if clean { 0x0000000d } else { 0xffffffff }),
        high_bg: hue(if clean { 0xf52b0018 } else { 0xfde8e5ff }),
        high_edge: hue(if clean { 0xf0443857 } else { 0xff8a7aff }),
        high_fg: hue(if clean { 0xd72400da } else { 0xc4320aff }),
        mid_bg: hue(if clean { 0xff9c0024 } else { 0xfff1e0ff }),
        mid_fg: hue(0xb25e00ff),
        low_bg: hue(if clean { 0x00a43319 } else { 0xe6f6edff }),
        low_edge: hue(if clean { 0x5fc88a4d } else { 0xa9dcbeff }),
        low_fg: hue(if clean { 0x007d2ee0 } else { 0x1e8a4fff }),
        flag_bg: hue(if clean { 0xe8b00029 } else { 0xfaf2d9ff }),
        flag_edge: hue(if clean { 0xf28a2e8c } else { 0xe6c24dff }),
        flag_hot: hue(if clean { 0xe8b00047 } else { 0xf4e4b1ff }),
        flag_ink: hue(if clean { 0xb25e00ff } else { 0x6e3a00ff }),
        ins_bg: hue(if clean { 0x5fc88a21 } else { 0xdef3e7ff }),
        ins_ink: hue(if clean { 0x135832ff } else { 0x156338ff }),
        add_bg: hue(0x5fc88a0f),
        del_bg: hue(0xf044380d),
        add_fg: hue(0x1e8a4fff),
        del_fg: hue(0xc4320aff),
        kw: hue(0xe93d82ff),
        str_c: hue(0x46a758ff),
        ty: hue(0x0190ffff),
        fn_c: hue(0xa144afff),
        code: hue(0x000000e0),
        code_num: hue(0x00000073),
        icon: hue(if clean { 0x00000072 } else { 0x8a8a8aff }),
        kbd_on: hue(if clean { 0xffffff29 } else { 0xffffff24 }),
        kbd_on_fg: hue(if clean { 0xffffffb8 } else { 0xffffffbf }),
        editor: hue(if clean { 0x00000045 } else { 0x8a8a8a8c }),
        font: if clean { 13. } else { 14. },
        head: if clean { 48. } else { 44. },
        card_h: if clean { 552. } else { 560. },
        queue_w: if clean { 296. } else { 300. },
        row: if clean { 56. } else { 60. },
        slot: if clean { 2. } else { 4. },
        avatar: if clean { 24. } else { 28. },
        avatar_r: if clean { 6. } else { 8. },
        avatar_icon: if clean { 13. } else { 15. },
        who: if clean { 32. } else { 34. },
        who_r: if clean { 8. } else { 9. },
        who_icon: if clean { 16. } else { 17. },
        btn: if clean { 28. } else { 34. },
        btn_r: if clean { 6. } else { 10. },
        risk_r: if clean { 5. } else { 999. },
        done: if clean { 16. } else { 18. },
        done_r: if clean { 4. } else { 9. },
        track_w: if clean { 80. } else { 84. },
        track_h: if clean { 6. } else { 8. },
        track_inset: !clean,
        title: if clean { 15. } else { 18. },
        kbd: if clean { 16. } else { 18. },
        kbd_r: if clean { 4. } else { 5. },
        undo: if clean { 28. } else { 30. },
        undo_r: if clean { 6. } else { 999. },
        undo_btn: if clean { 24. } else { 26. },
        undo_btn_r: if clean { 5. } else { 999. },
        rule: if clean { 0.5 } else { 1. },
        arrive: if clean { 2600. } else { 2200. },
        empty: if clean { 40. } else { 44. },
        empty_r: if clean { 10. } else { 14. },
        code_r: if clean { 10. } else { 12. },
        tip_r: if clean { 10. } else { 12. },
        flag_r: if clean { 3. } else { 4. },
        flag_ul: if clean { 1. } else { 1.5 },
        progress: if clean { 12. } else { 13. },
        oldest: if clean { 12. } else { 13. },
        wait: if clean { 12. } else { 11.5 },
        meta: if clean { 12. } else { 11.5 },
        agent: if clean { 13. } else { 13.5 },
        weight: if clean { FontWeight::MEDIUM } else { FontWeight::SEMIBOLD },
        agent_w: if clean { FontWeight::MEDIUM } else { FontWeight::SEMIBOLD },
    }
}

pub(crate) fn hue(color: u32) -> Hsla {
    rgba(color).into()
}

pub(crate) fn nums() -> FontFeatures {
    FontFeatures(Arc::new(vec![("tnum".into(), 1)]))
}

pub(crate) fn ease_of(clean: bool) -> fn(f32) -> f32 {
    if clean { ease_clean } else { ease_default }
}

fn ease_default(t: f32) -> f32 {
    bez(t, 0.22, 1.0, 0.36, 1.0)
}

fn ease_clean(t: f32) -> f32 {
    bez(t, 0.32, 0.72, 0.24, 1.0)
}

pub(crate) fn ease_css(t: f32) -> f32 {
    bez(t, 0.25, 0.1, 0.25, 1.0)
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

fn shade(x: f32, y: f32, blur: f32, spread: f32, color: u32) -> BoxShadow {
    BoxShadow::new(px(x), px(y), hue(color)).blur_radius(px(blur)).spread_radius(px(spread))
}

pub(crate) fn inset(spread: f32, color: Hsla) -> BoxShadow {
    BoxShadow::new(px(0.), px(0.), color).spread_radius(px(spread)).inset()
}

pub(crate) fn card_shadow(sk: &Skin) -> Vec<BoxShadow> {
    if sk.clean {
        vec![shade(0., 0., 0., 0.5, 0x0000000f), shade(0., 1., 1., -1., 0x0000001a), shade(0., 1., 2., 0., 0x0000000d)]
    } else {
        vec![shade(0., 0., 0., 1., 0xecececff), shade(0., 1., 2., 0., 0x0000000a)]
    }
}

pub(crate) fn raised_shadow(sk: &Skin) -> Vec<BoxShadow> {
    if sk.clean {
        vec![shade(0., 0., 0., 0.5, 0x00000014), shade(0., 1., 1., -1., 0x0000001f), shade(0., 2., 4., 0., 0x0000000d)]
    } else {
        vec![shade(0., 0., 0., 1., 0xe8e8e8ff), shade(0., 1., 3., 0., 0x00000012)]
    }
}

pub(crate) fn pop_shadow(sk: &Skin) -> Vec<BoxShadow> {
    if sk.clean {
        vec![shade(0., 0., 0., 0.5, 0x00000014), shade(0., 12., 28., -10., 0x0000002e), shade(0., 1., 2., 0., 0x0000000d)]
    } else {
        vec![shade(0., 0., 0., 1., 0xecececff), shade(0., 16., 36., -12., 0x00000038)]
    }
}

pub(crate) fn primary_shadow(sk: &Skin) -> Vec<BoxShadow> {
    if sk.clean {
        vec![shade(0., 1., 2., 0., 0x00000029)]
    } else {
        vec![shade(0., 1., 2., 0., 0x0000002e), BoxShadow::new(px(0.), px(1.), hue(0xffffff14)).inset()]
    }
}

pub(crate) fn avatar_shadow(sk: &Skin) -> Vec<BoxShadow> {
    vec![BoxShadow::new(px(0.), px(0.), sk.line).spread_radius(px(1.)), shade(0., 1., 2., 0., 0x0000000f)]
}
