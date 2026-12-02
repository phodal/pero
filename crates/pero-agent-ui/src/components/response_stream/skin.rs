use std::sync::Arc;

use gpui_kit::*;

pub(super) fn hue(color: u32) -> Hsla {
    rgba(color).into()
}
pub(super) fn nums() -> FontFeatures {
    FontFeatures(Arc::new(vec![("tnum".into(), 1)]))
}

#[derive(Clone, Copy)]
pub(super) struct Skin {
    pub(super) clean: bool,
    pub(super) card: Hsla,
    pub(super) strong: Hsla,
    pub(super) ink: Hsla,
    pub(super) text: Hsla,
    pub(super) muted: Hsla,
    pub(super) faint: Hsla,
    pub(super) icon: Hsla,
    pub(super) line: Hsla,
    pub(super) fill: Hsla,
    pub(super) wash: Hsla,
    pub(super) mark: Hsla,
    pub(super) blue: Hsla,
    pub(super) blue_bg: Hsla,
    pub(super) red: Hsla,
    pub(super) red_bg: Hsla,
    pub(super) ok: Hsla,
    pub(super) font: f32,
    pub(super) leading: f32,
    pub(super) head: f32,
    pub(super) body_gap: f32,
    pub(super) chip_h: f32,
    pub(super) chip_r: f32,
    pub(super) chip_pl: f32,
    pub(super) chip_pr: f32,
    pub(super) x: f32,
    pub(super) x_r: f32,
    pub(super) badge_h: f32,
    pub(super) badge_r: f32,
    pub(super) badge_px: f32,
    pub(super) btn_h: f32,
    pub(super) btn_r: f32,
    pub(super) btn_pl: f32,
    pub(super) btn_pr: f32,
    pub(super) foot_h: f32,
    pub(super) foot_mt: f32,
    pub(super) kbd_r: f32,
    pub(super) kbd_px: f32,
    pub(super) icon_btn: f32,
    pub(super) icon_r: f32,
    pub(super) caret_h: f32,
    pub(super) ask_r: f32,
    pub(super) ask_br: f32,
}

pub(super) fn skin(clean: bool) -> Skin {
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

pub(super) fn shade(x: f32, y: f32, blur: f32, spread: f32, color: u32) -> BoxShadow {
    BoxShadow::new(px(x), px(y), hue(color))
        .blur_radius(px(blur))
        .spread_radius(px(spread))
}

pub(super) fn ask_shadow() -> Vec<BoxShadow> {
    vec![
        shade(0., 0., 0., 0.5, 0x0000000f),
        shade(0., 1., 1., -1., 0x0000001a),
        shade(0., 1., 2., 0., 0x0000000d),
    ]
}

pub(super) fn face_shadow(clean: bool) -> Vec<BoxShadow> {
    if clean {
        ask_shadow()
    } else {
        vec![
            shade(0., 0., 0., 1., 0xecececff),
            shade(0., 1., 2., 0., 0x0000000a),
        ]
    }
}

pub(super) fn face_hover(clean: bool) -> Vec<BoxShadow> {
    if clean {
        vec![
            shade(0., 0., 0., 0.5, 0x00000024),
            shade(0., 1., 2., 0., 0x00000014),
        ]
    } else {
        vec![
            shade(0., 0., 0., 1., 0xdcdcdcff),
            shade(0., 1., 2., 0., 0x00000014),
        ]
    }
}

pub(super) fn inset_ring(spread: f32, color: Hsla) -> BoxShadow {
    BoxShadow::new(px(0.), px(0.), color)
        .spread_radius(px(spread))
        .inset()
}
