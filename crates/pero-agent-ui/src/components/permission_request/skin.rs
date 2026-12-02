use std::sync::Arc;

use gpui_kit::*;
use pero_agent_ui::{
    PERMISSION_ACTION_HEIGHT, PERMISSION_ACTION_RADIUS, PERMISSION_CARD_RADIUS,
    PERMISSION_CARD_WIDTH, PermissionSurface,
};

use crate::look::Look;

pub(super) fn hue(color: u32) -> Hsla {
    rgba(color).into()
}

pub(super) fn nums() -> FontFeatures {
    FontFeatures(Arc::new(vec![("tnum".into(), 1)]))
}

pub(super) fn soft_shadow(clean: bool) -> Vec<BoxShadow> {
    if clean {
        clean_surface(hue(0xffffffff)).shadows()
    } else {
        vec![
            BoxShadow::new(px(0.), px(0.), hue(0xecececff)).spread_radius(px(1.)),
            BoxShadow::new(px(0.), px(1.), hue(0x0000000a)).blur_radius(px(2.)),
        ]
    }
}

pub(super) fn clean_surface(background: Hsla) -> PermissionSurface {
    PermissionSurface {
        background,
        outline: hue(0x0000000f),
        shadow: hue(0x0000001a),
    }
}

pub(super) fn avatar_shadow(clean: bool) -> Vec<BoxShadow> {
    if clean {
        soft_shadow(true)
    } else {
        vec![
            BoxShadow::new(px(0.), px(0.), hue(0xecececff)).spread_radius(px(1.)),
            BoxShadow::new(px(0.), px(1.), hue(0x0000000d)).blur_radius(px(2.)),
        ]
    }
}

pub(super) fn scope_shadow() -> Vec<BoxShadow> {
    vec![
        BoxShadow::new(px(0.), px(1.), hue(0x00000014)).blur_radius(px(2.)),
        BoxShadow::new(px(0.), px(0.), hue(0x0000000a)).spread_radius(px(1.)),
    ]
}

pub(super) struct Skin {
    pub(super) clean: bool,
    pub(super) width: f32,
    pub(super) tray: Hsla,
    pub(super) card: Hsla,
    pub(super) strong: Hsla,
    pub(super) ink: Hsla,
    pub(super) text: Hsla,
    pub(super) muted: Hsla,
    pub(super) icon: Hsla,
    pub(super) line: Hsla,
    pub(super) chip: Hsla,
    pub(super) track: Hsla,
    pub(super) ok: Hsla,
    pub(super) warn_bg: Hsla,
    pub(super) warn_fg: Hsla,
    pub(super) danger_bg: Hsla,
    pub(super) danger_fg: Hsla,
    pub(super) fill: Hsla,
    pub(super) wash: Hsla,
    pub(super) font: f32,
    pub(super) bold: FontWeight,
    pub(super) sub: f32,
    pub(super) sub_lh: f32,
    pub(super) why: f32,
    pub(super) why_lh: f32,
    pub(super) why_left: f32,
    pub(super) item: f32,
    pub(super) item_h: f32,
    pub(super) item_r: f32,
    pub(super) meta: f32,
    pub(super) label: f32,
    pub(super) label_lh: f32,
    pub(super) count: f32,
    pub(super) count_h: f32,
    pub(super) count_r: f32,
    pub(super) scope_h: f32,
    pub(super) scope_font: f32,
    pub(super) scope_r: f32,
    pub(super) scope_track_r: f32,
    pub(super) ghost_h: f32,
    pub(super) ghost_font: f32,
    pub(super) ghost_r: f32,
    pub(super) risk_h: f32,
    pub(super) risk_font: f32,
    pub(super) risk_r: f32,
    pub(super) note: f32,
    pub(super) note_lh: f32,
    pub(super) icon_slot: f32,
    pub(super) avatar: f32,
    pub(super) avatar_r: f32,
    pub(super) logo: f32,
    pub(super) head_top: f32,
    pub(super) head_left: f32,
    pub(super) head_right: f32,
    pub(super) head_gap: f32,
    pub(super) card_r: f32,
    pub(super) outer_r: f32,
    pub(super) btn_h: f32,
    pub(super) btn_font: f32,
    pub(super) btn_r: f32,
    pub(super) kbd_h: f32,
    pub(super) kbd_font: f32,
    pub(super) kbd_r: f32,
    pub(super) primary: Hsla,
    pub(super) on_primary: Hsla,
    pub(super) deny_hover: Hsla,
}

pub(super) fn skin(look: Look) -> Skin {
    let clean = look == Look::Clean;
    if clean {
        Skin {
            clean,
            width: PERMISSION_CARD_WIDTH,
            tray: hue(0xffffffff),
            card: hue(0xffffffff),
            strong: hue(0x000000ff),
            ink: hue(0x000000e0),
            text: hue(0x0000009c),
            muted: hue(0x00000073),
            icon: hue(0x00000072),
            line: hue(0x0000000f),
            chip: hue(0x0000000f),
            track: hue(0x0000000f),
            ok: hue(0x007d2ee0),
            warn_bg: hue(0xff9c0029),
            warn_fg: hue(0xb25e00ff),
            danger_bg: hue(0xf52b0018),
            danger_fg: hue(0xd72400da),
            fill: hue(0x0000000f),
            wash: hue(0x00000008),
            font: 13.,
            bold: FontWeight::MEDIUM,
            sub: 12.,
            sub_lh: 16.,
            why: 12.,
            why_lh: 18.,
            why_left: 54.,
            item: 13.,
            item_h: 30.,
            item_r: 6.,
            meta: 12.,
            label: 12.,
            label_lh: 16.,
            count: 10.,
            count_h: 16.,
            count_r: 4.,
            scope_h: 24.,
            scope_font: 12.,
            scope_r: 6.,
            scope_track_r: 0.,
            ghost_h: 28.,
            ghost_font: 12.,
            ghost_r: 6.,
            risk_h: 18.,
            risk_font: 11.,
            risk_r: 4.,
            note: 12.,
            note_lh: 16.,
            icon_slot: 16.,
            avatar: 28.,
            avatar_r: 7.,
            logo: 16.,
            head_top: 14.,
            head_left: 16.,
            head_right: 14.,
            head_gap: 10.,
            card_r: PERMISSION_CARD_RADIUS,
            outer_r: PERMISSION_CARD_RADIUS,
            btn_h: PERMISSION_ACTION_HEIGHT,
            btn_font: 13.,
            btn_r: PERMISSION_ACTION_RADIUS,
            kbd_h: 18.,
            kbd_font: 10.,
            kbd_r: 4.,
            primary: hue(0x171717ff),
            on_primary: hue(0xffffffff),
            deny_hover: hue(0x00000008),
        }
    } else {
        Skin {
            clean,
            width: 420.,
            tray: hue(0xf0f0f0ff),
            card: hue(0xffffffff),
            strong: hue(0x171717ff),
            ink: hue(0x171717ff),
            text: hue(0x6b6b6bff),
            muted: hue(0x8a8a8aff),
            icon: hue(0x8a8a8aff),
            line: hue(0xecececff),
            chip: hue(0xf5f5f5ff),
            track: hue(0xe6e6e6ff),
            ok: hue(0x1e8a4fff),
            warn_bg: hue(0xfff1e0ff),
            warn_fg: hue(0xb25e00ff),
            danger_bg: hue(0xfdeceaff),
            danger_fg: hue(0xc4320aff),
            fill: hue(0xecececff),
            wash: hue(0xf5f5f5ff),
            font: 14.,
            bold: FontWeight::SEMIBOLD,
            sub: 12.5,
            sub_lh: 18.,
            why: 13.,
            why_lh: 19.,
            why_left: 60.,
            item: 13.5,
            item_h: 32.,
            item_r: 8.,
            meta: 12.5,
            label: 12.5,
            label_lh: 18.,
            count: 11.,
            count_h: 18.,
            count_r: 6.,
            scope_h: 30.,
            scope_font: 13.,
            scope_r: 9.,
            scope_track_r: 12.,
            ghost_h: 32.,
            ghost_font: 13.,
            ghost_r: 999.,
            risk_h: 22.,
            risk_font: 12.,
            risk_r: 999.,
            note: 12.5,
            note_lh: 18.,
            icon_slot: 18.,
            avatar: 32.,
            avatar_r: 10.,
            logo: 18.,
            head_top: 16.,
            head_left: 16.,
            head_right: 16.,
            head_gap: 12.,
            card_r: 16.,
            outer_r: 20.,
            btn_h: 40.,
            btn_font: 14.,
            btn_r: 12.,
            kbd_h: 20.,
            kbd_font: 11.,
            kbd_r: 6.,
            primary: hue(0x171717ff),
            on_primary: hue(0xffffffff),
            deny_hover: hue(0xfafafaff),
        }
    }
}
