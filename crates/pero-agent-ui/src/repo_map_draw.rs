//! Clean and Default painting for the Repo Map preview.

use std::sync::Arc;

use gpui_kit::prelude::*;
use gpui_kit::*;

use super::gallery::Gallery;
use crate::look::Look;
use super::repo_map::*;

const STRONG: u32 = 0x000000ff;
const INK: u32 = 0x000000e0;
const TEXT: u32 = 0x0000009c;
const MUTED: u32 = 0x00000073;
const HOVER: u32 = 0x0000000b;
const FILE_BG: u32 = 0x00000009;
const FILE_EDGE: u32 = 0x0000000f;
const FILE_INK: u32 = 0x0000009c;
const FOLDER_BG: u32 = 0x00000006;
const ADD: u32 = 0x0b7d3eff;
const DEL: u32 = 0xc4320aff;
const WARN: u32 = 0xf28a2eff;
const WARN_INK: u32 = 0xb25e00ff;
const WARN_BG: u32 = 0xff9c0029;
const BLUE: u32 = 0x0060e2c7;
const WHITE: u32 = 0xffffffff;
const TRAY: u32 = 0xf0f0f0ff;
const SHEEN: u32 = 0xffffff61;
const SHEEN_EDGE: u32 = 0xffffff24;
const GAP: f32 = 3.;
const DELAYS: [f32; 9] = [0., 120., 240., 120., 240., 360., 240., 360., 480.];

const FOLDER_SVG: &str = r##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none"><path d="M8 7H16.75C18.8567 7 19.91 7 20.6667 7.50559C20.9943 7.72447 21.2755 8.00572 21.4944 8.33329C22 9.08996 22 10.1433 22 12.25C22 15.7612 22 17.5167 21.1573 18.7779C20.7926 19.3238 20.3238 19.7926 19.7779 20.1573C18.5167 21 16.7612 21 13.25 21H12C7.28595 21 4.92893 21 3.46447 19.5355C2 18.0711 2 15.714 2 11V7.94427C2 6.12802 2 5.2199 2.38032 4.53848C2.65142 4.05275 3.05275 3.65142 3.53848 3.38032C4.2199 3 5.12802 3 6.94427 3C8.10789 3 8.6897 3 9.19897 3.19054C10.3617 3.62509 10.8417 4.68134 11.3664 5.73074L12 7" stroke="#000" stroke-width="1.8" stroke-linecap="round"/></svg>"##;
const BRANCH_SVG: &str = r##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none" stroke="#000" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round"><path d="M7 19H13C15.8284 19 17.2426 19 18.1213 18.1213C19 17.2426 19 15.8284 19 13V10M19 10C19.7002 10 21.0085 11.9943 21.5 12.5M19 10C18.2998 10 16.9915 11.9943 16.5 12.5"/><path d="M5 7L5 17"/><path d="M7 5a2 2 0 1 1-4 0a2 2 0 1 1 4 0"/><path d="M21 5a2 2 0 1 1-4 0a2 2 0 1 1 4 0"/><path d="M7 19a2 2 0 1 1-4 0a2 2 0 1 1 4 0"/></svg>"##;

#[rustfmt::skip]
struct Skin {
    clean: bool, title: FontWeight, root_font: f32,
    branch_h: f32, branch_font: f32, branch_r: f32, branch_pl: f32, branch_pr: f32,
    branch_bg: u32, branch_shadow: bool,
    sum_font: f32, sum_lh: f32, sum_w: FontWeight,
    warn_h: f32, warn_font: f32, warn_r: f32, warn_px: f32,
    agent_h: f32, agent_font: f32, agent_r: f32, agent_pl: f32, agent_pr: f32, agent_w: FontWeight,
    badge_h: f32, badge_font: f32, badge_r: f32, badge_px: f32,
    area_r: f32, folder_r: f32, folder_font: f32, folder_w: FontWeight, folder_top: f32, tile_cap: f32,
    name_font: f32, name_lh: f32, name_w: FontWeight, lines_font: f32, lines_lh: f32,
    pin: f32, pin_r: f32,
    tip_r: f32, tip_px: f32, tip_pt: f32, tip_pb: f32,
    path_font: f32, path_lh: f32, path_w: FontWeight,
    meta_font: f32, meta_lh: f32, row_font: f32, row_lh: f32, who_w: FontWeight,
}

#[rustfmt::skip]
fn skin(clean: bool) -> Skin {
    let n = |a: f32, b: f32| if clean { a } else { b };
    let wt = if clean { FontWeight::MEDIUM } else { FontWeight::SEMIBOLD };
    Skin {
        clean, title: wt, root_font: n(13., 14.),
        branch_h: n(20., 22.), branch_font: n(11.5, 12.5), branch_r: n(6., 999.),
        branch_pl: n(5., 7.), branch_pr: n(7., 9.),
        branch_bg: if clean { HOVER } else { WHITE }, branch_shadow: !clean,
        sum_font: n(12., 13.), sum_lh: n(16., 18.), sum_w: wt,
        warn_h: n(20., 22.), warn_font: n(11.5, 12.5), warn_r: n(6., 999.), warn_px: n(7., 9.),
        agent_h: n(26., 30.), agent_font: n(12., 13.), agent_r: n(8., 999.),
        agent_pl: n(6., 9.), agent_pr: n(5., 6.), agent_w: wt,
        badge_h: n(18., 20.), badge_font: n(11., 12.), badge_r: n(4., 999.), badge_px: n(5., 6.),
        area_r: n(10., 16.), folder_r: n(8., 10.), folder_font: n(11., 12.), folder_w: wt,
        folder_top: n(3., 4.), tile_cap: n(6., 8.),
        name_font: n(11.5, 12.5), name_lh: n(15., 16.), name_w: wt,
        lines_font: n(11., 12.), lines_lh: n(15., 16.),
        pin: n(22., 24.), pin_r: n(6., 999.),
        tip_r: n(10., 14.), tip_px: n(12., 14.), tip_pt: n(9., 10.), tip_pb: n(10., 11.),
        path_font: n(12.5, 13.5), path_lh: n(17., 19.), path_w: wt,
        meta_font: n(11.5, 12.5), meta_lh: n(15., 17.),
        row_font: n(12., 13.), row_lh: n(16., 18.), who_w: wt,
    }
}

fn hue(color: u32) -> Hsla {
    rgba(color).into()
}

fn wash(color: u32, portion: f32) -> Hsla {
    rgba(color).opacity(portion).into()
}

fn on_white(color: u32, portion: f32) -> Hsla {
    let src = rgba(color);
    let p = portion.clamp(0., 1.);
    let (q, a) = (1. - p, p * src.a + (1. - p));
    let m = |c: f32| (p * src.a * c + q) / a.max(1e-6);
    Rgba { r: m(src.r), g: m(src.g), b: m(src.b), a }.into()
}

fn bez(t: f32, x1: f32, y1: f32, x2: f32, y2: f32) -> f32 {
    let t = t.clamp(0., 1.);
    let mut u = t;
    for _ in 0..6 {
        let a = 1. - u;
        let x = 3. * a * a * u * x1 + 3. * a * u * u * x2 + u * u * u;
        let dx = 3. * a * a * x1 + 6. * a * u * (x2 - x1) + 3. * u * u * (1. - x2);
        if dx.abs() < 1e-4 {
            break;
        }
        u = (u - (x - t) / dx).clamp(0., 1.);
    }
    let a = 1. - u;
    3. * a * a * u * y1 + 3. * a * u * u * y2 + u * u * u
}

fn hop(t: f32) -> f32 {
    bez(t, 0.32, 0.72, 0.24, 1.)
}

fn css_ease(t: f32) -> f32 {
    bez(t, 0.25, 0.1, 0.25, 1.)
}

fn in_out(t: f32) -> f32 {
    bez(t, 0.42, 0., 0.58, 1.)
}

fn shade(x: f32, y: f32, blur: f32, spread: f32, color: Hsla) -> BoxShadow {
    BoxShadow::new(px(x), px(y), color).blur_radius(px(blur)).spread_radius(px(spread))
}

#[rustfmt::skip]
fn card_shadow() -> Vec<BoxShadow> {
    vec![shade(0., 0., 0., 0.5, hue(0x0000000f)), shade(0., 1., 1., -1., hue(0x0000001a)), shade(0., 1., 2., 0., hue(0x0000000d))]
}
#[rustfmt::skip]
fn chip_shadow() -> Vec<BoxShadow> {
    vec![shade(0., 1., 2., 0., hue(0x0000000f)), shade(0., 2., 6., -2., hue(0x00000014))]
}
#[rustfmt::skip]
fn hover_shadow() -> Vec<BoxShadow> {
    vec![shade(0., 0., 0., 0.5, hue(0x0000001f)), shade(0., 1., 3., 0., hue(0x00000014))]
}
fn pressed_shadow(color: u32) -> Vec<BoxShadow> {
    vec![shade(0., 0., 0., 1., wash(color, 0.6)), shade(0., 1., 3., 0., hue(0x00000014))]
}
fn pin_shadow(color: u32) -> Vec<BoxShadow> {
    let mut layers = vec![shade(0., 0., 0., 0.5, wash(color, 0.28))];
    layers.extend(chip_shadow());
    layers
}
#[rustfmt::skip]
fn pop_shadow() -> Vec<BoxShadow> {
    vec![shade(0., 0., 0., 0.5, hue(0x0000001a)), shade(0., 20., 44., -12., hue(0x00000047)), shade(0., 6., 14., -4., hue(0x0000001a)), shade(0., 1., 2., 0., hue(0x0000000f))]
}

fn inset_ring(spread: f32, color: Hsla) -> Vec<BoxShadow> {
    vec![BoxShadow::new(px(0.), px(0.), color).spread_radius(px(spread)).inset()]
}

fn nums() -> FontFeatures {
    FontFeatures(Arc::new(vec![("tnum".into(), 1)]))
}

fn compact(n: u32) -> String {
    if n >= 999_500 {
        trim_tenth(n as f32 / 1_000_000., "M")
    } else if n >= 10_000 {
        format!("{}k", (n as f32 / 1_000.).round() as u32)
    } else if n >= 1_000 {
        trim_tenth(n as f32 / 1_000., "k")
    } else {
        n.to_string()
    }
}

fn trim_tenth(value: f32, suffix: &str) -> String {
    let text = format!("{value:.1}");
    let text = text.strip_suffix(".0").unwrap_or(&text);
    format!("{text}{suffix}")
}

fn measure(text: &str, size: f32) -> f32 {
    text.chars().count() as f32 * size * 0.56
}

fn dim_of(now: bool, was: bool, born: f32, at: f32, dim: f32) -> f32 {
    let t = css_ease(((born - at) / 300.).clamp(0., 1.));
    let from = if was { dim } else { 1. };
    let to = if now { dim } else { 1. };
    from + (to - from) * t
}

fn agent_dim(focus: Option<u8>, agent: u8) -> bool {
    focus.is_some() && focus != Some(agent)
}

fn file_dim(step: usize, file: u8, focus: Option<u8>) -> bool {
    focus.is_some_and(|agent| !touched(step, file, agent))
}

fn folder_dim(step: usize, folder: usize, focus: Option<u8>) -> bool {
    focus.is_some_and(|agent| FOLDER_FILES[folder].iter().all(|file| !touched(step, *file, agent)))
}

pub(crate) fn frame(state: &RepoMapState, look: Look, cx: &mut Context<Gallery>) -> AnyElement {
    let sk = skin(look == Look::Clean);
    let mut root = div()
        .id("repo-map")
        .w(px(PREVIEW_W))
        .flex()
        .flex_col()
        .font_family("Inter")
        .text_size(px(sk.root_font))
        .line_height(px(20.))
        .text_color(hue(TEXT))
        .on_mouse_down(MouseButton::Left, cx.listener(|g, _, _, cx| {
            g.repo_map.auto = false;
            cx.notify();
        }));
    if !sk.clean {
        root = root.p(px(4.)).rounded(px(20.)).bg(hue(TRAY));
    }
    root.child(header(state, &sk, cx)).child(area(state, &sk, cx)).into_any_element()
}

fn header(state: &RepoMapState, sk: &Skin, cx: &mut Context<Gallery>) -> AnyElement {
    let mut bar = div().flex().flex_col().gap(px(8.));
    bar = if sk.clean { bar.mb(px(14.)) } else { bar.pt(px(10.)).px(px(12.)).pb(px(12.)) };
    let mut branch = div()
        .h(px(sk.branch_h))
        .max_w(px(200.))
        .pl(px(sk.branch_pl))
        .pr(px(sk.branch_pr))
        .flex()
        .flex_row()
        .flex_none()
        .items_center()
        .gap(px(4.))
        .rounded(px(sk.branch_r))
        .bg(hue(sk.branch_bg));
    if sk.branch_shadow {
        branch = branch.shadow(card_shadow());
    }
    branch = branch
        .child(glyph(BRANCH_SVG, hue(MUTED), 12.))
        .child(
            div()
                .min_w_0()
                .overflow_hidden()
                .text_ellipsis()
                .whitespace_nowrap()
                .text_size(px(sk.branch_font))
                .line_height(px(sk.branch_h))
                .font_weight(FontWeight::MEDIUM)
                .text_color(hue(TEXT))
                .child("feat/token-refresh"),
        );
    let mut agents = div().w_full().flex().flex_row().flex_wrap().gap(px(6.));
    for agent in 0..AGENT_N as u8 {
        agents = agents.child(chip(state, sk, agent, cx));
    }
    bar.child(
        div()
            .flex()
            .flex_row()
            .items_center()
            .gap(px(8.))
            .min_w_0()
            .child(div().size(px(16.)).flex().flex_row().flex_none().items_center().justify_center().child(glyph(FOLDER_SVG, hue(BLUE), 15.)))
            .child(
                div()
                    .min_w_0()
                    .overflow_hidden()
                    .text_ellipsis()
                    .whitespace_nowrap()
                    .text_size(px(sk.root_font))
                    .line_height(px(20.))
                    .font_weight(sk.title)
                    .text_color(hue(STRONG))
                    .child("acme/web"),
            )
            .child(branch)
            .child(summary(state, sk)),
    )
    .child(agents)
    .into_any_element()
}

fn summary(state: &RepoMapState, sk: &Skin) -> AnyElement {
    let step = step_at(state.clock);
    let age = (state.born - state.step_born).max(0.);
    let (changed, conflicts) = totals(step);
    let previous = if state.intro { 0 } else { totals(before(step)).1 };
    let mut row = div()
        .ml_auto()
        .flex()
        .flex_row()
        .flex_none()
        .items_center()
        .gap(px(10.))
        .text_size(px(sk.sum_font))
        .line_height(px(sk.sum_lh))
        .text_color(hue(MUTED))
        .font_features(nums())
        .whitespace_nowrap();
    if conflicts > 0 {
        let opacity = if previous == 0 { css_ease((age / 240.).min(1.)) } else { 1. };
        let label = if conflicts == 1 { "1 conflict".to_string() } else { format!("{conflicts} conflicts") };
        row = row.child(
            div()
                .h(px(sk.warn_h))
                .px(px(sk.warn_px))
                .rounded(px(sk.warn_r))
                .bg(hue(WARN_BG))
                .flex()
                .flex_row()
                .items_center()
                .text_size(px(sk.warn_font))
                .line_height(px(sk.warn_h))
                .font_weight(FontWeight::MEDIUM)
                .text_color(hue(WARN_INK))
                .opacity(opacity)
                .child(label),
        );
    }
    let noun = if FILE_N == 1 { "file" } else { "files" };
    row.child(
        div()
            .flex()
            .flex_row()
            .items_center()
            .child(
                div()
                    .font_weight(sk.sum_w)
                    .text_color(hue(INK))
                    .line_height(px(sk.sum_lh))
                    .child(changed.to_string()),
            )
            .child(format!(" of {FILE_N} {noun} changed")),
    )
    .into_any_element()
}

fn chip(state: &RepoMapState, sk: &Skin, agent: u8, cx: &mut Context<Gallery>) -> AnyElement {
    let step = step_at(state.clock);
    let spec = &AGENTS[agent as usize];
    let on = state.focus == Some(agent);
    let opacity = dim_of(agent_dim(state.focus, agent), agent_dim(state.focus_prev, agent), state.born, state.focus_at, 0.45);
    let mut el = div()
        .id(format!("repo-map-agent-{agent}"))
        .h(px(sk.agent_h))
        .max_w(px(220.))
        .pl(px(sk.agent_pl))
        .pr(px(sk.agent_pr))
        .flex()
        .flex_row()
        .items_center()
        .gap(px(6.))
        .rounded(px(sk.agent_r))
        .bg(hue(WHITE))
        .shadow(if on { pressed_shadow(spec.color) } else { card_shadow() })
        .cursor_pointer()
        .opacity(opacity)
        .on_click(cx.listener(move |g, _, _, cx| {
            g.repo_map.focus_prev = g.repo_map.focus;
            g.repo_map.focus = if g.repo_map.focus == Some(agent) { None } else { Some(agent) };
            g.repo_map.focus_at = g.repo_map.born;
            g.repo_map.auto = false;
            cx.stop_propagation();
            cx.notify();
        }));
    if !on {
        el = el.hover(|el| el.shadow(hover_shadow()));
    }
    el.child(pixel_mark(spec.id, hue(spec.color), spec.acts[step].edit, state.born, 16.))
        .child(
            div()
                .min_w_0()
                .overflow_hidden()
                .text_ellipsis()
                .whitespace_nowrap()
                .text_size(px(sk.agent_font))
                .line_height(px(sk.agent_h))
                .font_weight(sk.agent_w)
                .text_color(hue(INK))
                .child(spec.name),
        )
        .child(
            div()
                .h(px(sk.badge_h))
                .min_w(px(sk.badge_h))
                .px(px(sk.badge_px))
                .rounded(px(sk.badge_r))
                .bg(hue(HOVER))
                .flex()
                .flex_row()
                .flex_none()
                .items_center()
                .justify_center()
                .text_size(px(sk.badge_font))
                .line_height(px(sk.badge_h))
                .font_weight(FontWeight::MEDIUM)
                .text_color(hue(TEXT))
                .font_features(nums())
                .child(compact(badge(step, agent) as u32)),
        )
        .into_any_element()
}

fn area(state: &RepoMapState, sk: &Skin, cx: &mut Context<Gallery>) -> AnyElement {
    let width = content_w(sk.clean);
    let layout = map_layout(width, AREA_H);
    let step = step_at(state.clock);
    let age = (state.born - state.step_born).max(0.);
    let mut map = div()
        .id("repo-map-area")
        .relative()
        .w(px(width))
        .h(px(AREA_H))
        .rounded(px(sk.area_r))
        .bg(hue(WHITE))
        .shadow(card_shadow())
        .overflow_hidden()
        .on_hover(cx.listener(|g, on: &bool, _, cx| {
            if !*on && g.repo_map.hover.is_some() {
                g.repo_map.hover = None;
                cx.notify();
            }
        }));
    for folder in 0..FOLDER_N {
        let rect = layout.folders[folder];
        if rect.w < 1. || rect.h < 1. {
            continue;
        }
        let opacity = dim_of(
            folder_dim(step, folder, state.focus),
            folder_dim(step, folder, state.focus_prev),
            state.born,
            state.focus_at,
            0.4,
        );
        let mut cell = div()
            .absolute()
            .left(px(rect.x + 1.))
            .top(px(rect.y + 1.))
            .w(px((rect.w - 2.).max(0.)))
            .h(px((rect.h - 2.).max(0.)))
            .rounded(px(sk.folder_r))
            .bg(hue(FOLDER_BG))
            .opacity(opacity);
        if layout.named[folder] {
            cell = cell.child(
                div()
                    .absolute()
                    .top(px(sk.folder_top))
                    .left(px(8.))
                    .right(px(8.))
                    .h(px(16.))
                    .overflow_hidden()
                    .text_ellipsis()
                    .whitespace_nowrap()
                    .text_size(px(sk.folder_font))
                    .line_height(px(16.))
                    .font_weight(sk.folder_w)
                    .text_color(hue(MUTED))
                    .child(FOLDER_NAMES[folder]),
            );
        }
        map = map.child(cell);
    }
    for file in 0..FILE_N as u8 {
        map = map.child(tile(state, sk, &layout, step, age, file, cx));
    }
    for agent in 0..AGENT_N as u8 {
        map = map.child(pin(state, sk, &layout, step, age, width, agent));
    }
    if let Some(file) = state.hover {
        map = map.child(tip(state, sk, &layout, step, width, file));
    }
    map.into_any_element()
}

fn tile(
    state: &RepoMapState,
    sk: &Skin,
    layout: &MapLayout,
    step: usize,
    age: f32,
    file: u8,
    cx: &mut Context<Gallery>,
) -> AnyElement {
    let rect = layout.files[file as usize];
    let x = rect.x + GAP / 2.;
    let y = rect.y + GAP / 2.;
    let w = (rect.w - GAP).max(0.);
    let h = (rect.h - GAP).max(0.);
    if w < 1. || h < 1. {
        return div().absolute().size(px(0.)).into_any_element();
    }
    let here = presence(step, file);
    let phase = here.phase();
    let read = here.reader_n > 0 && here.editor_n == 0;
    let (visitors_now, _) = visitors(step, file);
    let (name_now, lines_now) = labels(rect, visitors_now);
    let (name_was, lines_was) = if state.intro {
        (false, false)
    } else {
        labels(rect, visitors(before(step), file).0)
    };
    let opacity = dim_of(file_dim(step, file, state.focus), file_dim(step, file, state.focus_prev), state.born, state.focus_at, 0.4);
    let radius = sk.tile_cap.min(rect.w / 4.).min(rect.h / 4.).max(0.);
    let mut cell = div()
        .id(format!("repo-map-file-{file}"))
        .absolute()
        .left(px(x))
        .top(px(y))
        .w(px(w))
        .h(px(h))
        .rounded(px(radius))
        .overflow_hidden()
        .opacity(opacity)
        .on_hover(cx.listener(move |g, on: &bool, _, cx| {
            if *on {
                if g.repo_map.hover != Some(file) {
                    g.repo_map.hover = Some(file);
                    g.repo_map.hover_at = g.repo_map.born;
                    cx.notify();
                }
            } else if g.repo_map.hover == Some(file) {
                g.repo_map.hover = None;
                cx.notify();
            }
        }))
        .on_mouse_down(MouseButton::Left, cx.listener(|g, _, _, cx| {
            g.repo_map.auto = false;
            cx.notify();
        }));
    cell = if phase == Phase::Conflict {
        let p = age.rem_euclid(1_600.) / 1_600.;
        let crest = if p < 0.5 { in_out(p / 0.5) } else { 1. - in_out((p - 0.5) / 0.5) };
        cell.bg(mix_rgba(rgba(FILE_BG), rgba(WARN).opacity(0.18), crest))
    } else {
        cell.bg(hue(FILE_BG))
    };
    if let Some((spread, color)) = ring(sk, phase, here.tint(), read) {
        cell = cell.shadow(inset_ring(spread, color));
    }
    if phase != Phase::Idle {
        if let Some(agent) = here.tint() {
            let portion = if phase == Phase::Conflict {
                0.12
            } else if phase == Phase::Editing {
                0.15
            } else {
                0.10
            };
            let color = if phase == Phase::Conflict { wash(WARN, portion) } else { wash(AGENTS[agent as usize].color, portion) };
            let same = !state.intro && fill_key(before(step), file) == Some(agent);
            let grown = if same { 1. } else { hop((age / 900.).min(1.)) };
            cell = cell.child(
                div().absolute().left(px(0.)).right(px(0.)).bottom(px(0.)).h(px(h * grown)).bg(color),
            );
        }
    }
    if phase == Phase::Editing {
        cell = cell.child(sheen(w, h, age));
    }
    cell = cell.child(label(sk, file, here, phase, name_now, lines_now, name_was, lines_was, state.intro, age, w));
    if read {
        let who = here.tint().unwrap_or(here.readers[0]);
        cell = cell.child(dash(radius, wash(AGENTS[who as usize].color, 0.45)));
    }
    cell.into_any_element()
}

fn fill_key(step: usize, file: u8) -> Option<u8> {
    let here = presence(step, file);
    if here.phase() == Phase::Idle { None } else { here.tint() }
}

fn ring(sk: &Skin, phase: Phase, tint: Option<u8>, read: bool) -> Option<(f32, Hsla)> {
    if read && (sk.clean || phase == Phase::Idle) {
        return None;
    }
    let color = tint.map(|agent| AGENTS[agent as usize].color).unwrap_or(FILE_EDGE);
    Some(match phase {
        Phase::Conflict => (0.5, wash(WARN, 0.70)),
        Phase::Editing => (if sk.clean { 0.5 } else { 1.5 }, wash(color, if sk.clean { 0.50 } else { 0.75 })),
        Phase::Changed => (if sk.clean { 0.5 } else { 1. }, wash(color, if sk.clean { 0.26 } else { 0.45 })),
        Phase::Idle => (if sk.clean { 0.5 } else { 1. }, hue(FILE_EDGE)),
    })
}

fn label(
    sk: &Skin,
    file: u8,
    here: Presence,
    phase: Phase,
    name_now: bool,
    lines_now: bool,
    name_was: bool,
    lines_was: bool,
    intro: bool,
    age: f32,
    width: f32,
) -> AnyElement {
    let name_op = shown(name_now, name_was, intro, age, 1.);
    let lines_op = shown(lines_now, lines_was, intro, age, 0.85);
    let warn = phase == Phase::Conflict;
    let ink = if warn { hue(WARN_INK) } else { hue(INK) };
    let mut lines = div()
        .opacity(lines_op)
        .text_size(px(sk.lines_font))
        .line_height(px(sk.lines_lh))
        .text_color(if warn { hue(WARN_INK) } else { hue(FILE_INK) })
        .font_features(nums())
        .overflow_hidden()
        .whitespace_nowrap();
    lines = if warn {
        lines.child("Conflict")
    } else if here.author_n > 0 {
        lines.child(
            div()
                .flex()
                .flex_row()
                .items_center()
                .gap(px(3.))
                .child(div().text_color(hue(ADD)).child(format!("+{}", compact(here.added))))
                .child(div().text_color(hue(DEL)).child(format!("−{}", compact(here.removed)))),
        )
    } else {
        lines.child(format!("{} lines", FILES[file as usize].lines))
    };
    div()
        .absolute()
        .top(px(6.))
        .left(px(8.))
        .w(px((width - 8.).max(0.)))
        .child(
            div()
                .opacity(name_op)
                .overflow_hidden()
                .text_ellipsis()
                .whitespace_nowrap()
                .text_size(px(sk.name_font))
                .line_height(px(sk.name_lh))
                .font_weight(sk.name_w)
                .text_color(ink)
                .child(name_of(FILES[file as usize].path)),
        )
        .child(lines)
        .into_any_element()
}

fn shown(now: bool, was: bool, intro: bool, age: f32, target: f32) -> f32 {
    if intro {
        return if now { css_ease((age / 220.).min(1.)) * target } else { 0. };
    }
    let t = css_ease((age / 220.).min(1.));
    let from = if was { target } else { 0. };
    let to = if now { target } else { 0. };
    from + (to - from) * t
}

fn pin(state: &RepoMapState, sk: &Skin, layout: &MapLayout, step: usize, age: f32, area_w: f32, agent: u8) -> AnyElement {
    let (file, index, count) = pin_slot(step, agent);
    let rect = layout.files[file as usize];
    let to = pin_xy(rect, index, count, area_w, AREA_H);
    let from = if state.intro {
        to
    } else {
        let (prev_file, prev_index, prev_count) = pin_slot(before(step), agent);
        pin_xy(layout.files[prev_file as usize], prev_index, prev_count, area_w, AREA_H)
    };
    let glide = hop((age / 560.).min(1.));
    let x = from.0 + (to.0 - from.0) * glide;
    let y = from.1 + (to.1 - from.1) * glide;
    let pop = if state.intro { hop((state.born / 260.).min(1.)) } else { 1. };
    let scale = 0.6 + 0.4 * pop;
    let size = sk.pin * scale;
    let shift = (sk.pin - size) / 2.;
    let spec = &AGENTS[agent as usize];
    let opacity = pop
        * dim_of(agent_dim(state.focus, agent), agent_dim(state.focus_prev, agent), state.born, state.focus_at, 0.35);
    div()
        .absolute()
        .left(px(x + shift))
        .top(px(y + shift))
        .size(px(size))
        .rounded(px(sk.pin_r))
        .bg(on_white(spec.color, 0.12))
        .shadow(pin_shadow(spec.color))
        .flex()
        .flex_row()
        .items_center()
        .justify_center()
        .opacity(opacity.max(0.001))
        .child(pixel_mark(spec.id, hue(spec.color), spec.acts[step].edit, state.born, 16. * scale))
        .into_any_element()
}

fn tip(state: &RepoMapState, sk: &Skin, layout: &MapLayout, step: usize, area_w: f32, file: u8) -> AnyElement {
    let spec = &FILES[file as usize];
    let here = presence(step, file);
    let (count, ids) = visitors(step, file);
    let mut rows: Vec<AnyElement> = Vec::new();
    let mut row_w = 0f32;
    let mut row_i = 0usize;
    for slot in 0..count {
        let agent = ids[slot];
        let editing = AGENTS[agent as usize].acts[step].edit;
        let word = if here.editor_n > 1 && editing {
            "Conflict"
        } else if editing {
            "Editing"
        } else {
            "Reading"
        };
        row_w = row_w.max(16. + 6. + measure(AGENTS[agent as usize].name, sk.row_font) + 10. + measure(word, sk.row_font));
        rows.push(tip_row(sk, agent, editing, AGENTS[agent as usize].name, div().child(word).into_any_element(), row_i == 0, state.born));
        row_i += 1;
    }
    for slot in 0..here.author_n as usize {
        let agent = here.authors[slot];
        let text = format!("+{} −{}", compact(here.author_add[slot]), compact(here.author_del[slot]));
        row_w = row_w.max(16. + 6. + measure(AGENTS[agent as usize].name, sk.row_font) + 10. + measure(&text, sk.row_font));
        rows.push(tip_row(
            sk,
            agent,
            false,
            AGENTS[agent as usize].name,
            div()
                .flex()
                .flex_row()
                .items_center()
                .gap(px(3.))
                .child(div().text_color(hue(ADD)).child(format!("+{}", compact(here.author_add[slot]))))
                .child(div().text_color(hue(DEL)).child(format!("−{}", compact(here.author_del[slot]))))
                .into_any_element(),
            row_i == 0,
            state.born,
        ));
        row_i += 1;
    }
    let path_w = measure(spec.path, sk.path_font);
    let meta = format!("{} lines", spec.lines);
    let inner = path_w.max(measure(&meta, sk.meta_font)).max(row_w);
    let width = (inner + sk.tip_px * 2.).clamp(180., 300.);
    let mut height = sk.tip_pt + sk.tip_pb + sk.path_lh + 3. + sk.meta_lh + 3.;
    if row_i > 0 {
        height += 3. + 4. + sk.row_lh;
        if row_i > 1 {
            height += (row_i - 1) as f32 * (3. + 2. + sk.row_lh);
        }
    }
    let warn = here.editor_n > 1;
    if warn {
        height += 3. + 4. + 15.;
    }
    let rect = layout.files[file as usize];
    let x = (rect.x + rect.w / 2. - width / 2.).clamp(4., (area_w - width - 4.).max(4.));
    let above = rect.y - height - 8.;
    let below = rect.y + rect.h + 8.;
    let y = if above >= -40. {
        above
    } else if below + height <= AREA_H + 40. {
        below
    } else {
        (rect.y + 8.).max(4.)
    };
    let t = hop(((state.born - state.hover_at) / 160.).clamp(0., 1.));
    let mut card = div()
        .absolute()
        .left(px(x))
        .top(px(y + 3. * (1. - t)))
        .w(px(width))
        .pt(px(sk.tip_pt))
        .pb(px(sk.tip_pb))
        .px(px(sk.tip_px))
        .rounded(px(sk.tip_r))
        .bg(hue(WHITE))
        .shadow(pop_shadow())
        .opacity(t.max(0.001))
        .flex()
        .flex_col()
        .gap(px(3.))
        .child(path_line(sk, spec.path))
        .child(
            div()
                .mb(px(3.))
                .text_size(px(sk.meta_font))
                .line_height(px(sk.meta_lh))
                .text_color(hue(MUTED))
                .font_features(nums())
                .child(meta),
        );
    for row in rows {
        card = card.child(row);
    }
    if warn {
        card = card.child(
            div()
                .mt(px(4.))
                .text_size(px(11.5))
                .line_height(px(15.))
                .text_color(hue(WARN_INK))
                .child("Two agents are editing this file at once"),
        );
    }
    card.into_any_element()
}

fn path_line(sk: &Skin, path: &str) -> AnyElement {
    let mut line = div().flex().flex_row().items_center().overflow_hidden().text_size(px(sk.path_font)).line_height(px(sk.path_lh));
    if let Some(dir) = dir_of(path) {
        line = line.child(div().text_color(hue(MUTED)).whitespace_nowrap().child(dir.to_string()));
    }
    line.child(
        div()
            .font_weight(sk.path_w)
            .text_color(hue(INK))
            .whitespace_nowrap()
            .overflow_hidden()
            .text_ellipsis()
            .child(name_of(path).to_string()),
    )
    .into_any_element()
}

fn tip_row(sk: &Skin, agent: u8, busy: bool, who: &str, what: AnyElement, first: bool, born: f32) -> AnyElement {
    let spec = &AGENTS[agent as usize];
    div()
        .flex()
        .flex_row()
        .items_center()
        .gap(px(6.))
        .min_w_0()
        .pt(px(if first { 4. } else { 2. }))
        .child(pixel_mark(spec.id, hue(spec.color), busy, born, 16.))
        .child(
            div()
                .min_w_0()
                .flex_1()
                .overflow_hidden()
                .text_ellipsis()
                .whitespace_nowrap()
                .text_size(px(sk.row_font))
                .line_height(px(sk.row_lh))
                .font_weight(sk.who_w)
                .text_color(hue(INK))
                .child(who.to_string()),
        )
        .child(
            div()
                .ml_auto()
                .pl(px(10.))
                .flex_none()
                .text_size(px(sk.row_font))
                .line_height(px(sk.row_lh))
                .text_color(hue(TEXT))
                .font_features(nums())
                .child(what),
        )
        .into_any_element()
}

fn sheen(w: f32, h: f32, age: f32) -> AnyElement {
    let travel = bez(age.rem_euclid(2_800.) / 2_800., 0.45, 0., 0.55, 1.);
    let band = (w * 0.62).max(12.);
    let edge = band * 0.28;
    let x = -band + travel * (w + band);
    div()
        .absolute()
        .left(px(x))
        .top(px(0.))
        .w(px(band))
        .h(px(h))
        .flex()
        .flex_row()
        .child(div().w(px(edge)).h(px(h)).bg(hue(SHEEN_EDGE)))
        .child(div().flex_1().h(px(h)).bg(hue(SHEEN)))
        .child(div().w(px(edge)).h(px(h)).bg(hue(SHEEN_EDGE)))
        .into_any_element()
}

fn dash(radius: f32, color: Hsla) -> AnyElement {
    canvas(move |_, _, _| {}, move |bounds, _, window, _| {
        let x = bounds.origin.x.as_f32() + 1.5;
        let y = bounds.origin.y.as_f32() + 1.5;
        let w = (bounds.size.width.as_f32() - 3.).max(1.);
        let h = (bounds.size.height.as_f32() - 3.).max(1.);
        let mut path = stroke(1.).dash_array(&[px(3.), px(2.)]);
        round_rect(&mut path, x, y, w, h, (radius - 1.5).max(0.));
        paint(path, color, window);
    })
    .absolute()
    .inset_0()
    .into_any_element()
}

fn pixel_mark(id: &str, color: Hsla, busy: bool, born: f32, size: f32) -> AnyElement {
    let bits = mark_bits(id);
    let cell = size * 3. / 16.;
    let gap = size * 1.5 / 16.;
    let origin = (size - (3. * cell + 2. * gap)) / 2.;
    let mut mark = div().relative().size(px(size.max(1.))).flex_none();
    for index in 0..9 {
        if bits[index] == 0 {
            continue;
        }
        let x = origin + (index % 3) as f32 * (cell + gap);
        let y = origin + (index / 3) as f32 * (cell + gap);
        let opacity = if busy { pixel_opacity(born, DELAYS[index]) } else { 1. };
        mark = mark.child(
            div()
                .absolute()
                .left(px(x))
                .top(px(y))
                .size(px(cell))
                .rounded(px(size * 0.75 / 16.))
                .bg(color)
                .opacity(opacity),
        );
    }
    mark.into_any_element()
}

fn pixel_opacity(born: f32, delay: f32) -> f32 {
    if born <= delay {
        return 1.;
    }
    let p = (born - delay).rem_euclid(1_200.) / 1_200.;
    let crest = if p < 0.5 { in_out(p / 0.5) } else { 1. - in_out((p - 0.5) / 0.5) };
    1. - 0.8 * crest
}

fn mark_bits(id: &str) -> [u8; 9] {
    let mut hash = id.bytes().fold(0u32, |hash, byte| hash.wrapping_mul(31).wrapping_add(byte as u32));
    for step in 0..64 {
        let n = (hash >> (step % 26)) & 63;
        let mut bits = [0u8; 9];
        let mut on = 0u32;
        for row in 0..3 {
            let lo = ((n >> (row * 2)) & 1) as u8;
            let hi = ((n >> (row * 2 + 1)) & 1) as u8;
            bits[row * 3] = lo;
            bits[row * 3 + 1] = hi;
            bits[row * 3 + 2] = lo;
            on += u32::from(lo) * 2 + u32::from(hi);
        }
        if on >= 5 {
            return bits;
        }
        hash = hash.wrapping_mul(1_103_515_245).wrapping_add(12_345);
    }
    [1, 0, 1, 0, 1, 0, 1, 0, 1]
}

fn mix_rgba(from: Rgba, to: Rgba, t: f32) -> Hsla {
    Rgba {
        r: from.r + (to.r - from.r) * t,
        g: from.g + (to.g - from.g) * t,
        b: from.b + (to.b - from.b) * t,
        a: from.a + (to.a - from.a) * t,
    }
    .into()
}

fn glyph(data: &'static str, color: Hsla, size: f32) -> Svg {
    svg().data(data.as_bytes()).size(px(size)).flex_none().text_color(color)
}

fn stroke(width: f32) -> PathBuilder {
    let mut path = PathBuilder::stroke(px(width.max(0.4)));
    if let PathStyle::Stroke(opt) = &mut path.style {
        opt.line_cap = LineCap::Butt;
        opt.line_join = LineJoin::Round;
    }
    path
}

fn paint(path: PathBuilder, color: Hsla, window: &mut Window) {
    if let Ok(path) = path.build() {
        window.paint_path(path, color);
    }
}

fn round_rect(path: &mut PathBuilder, x: f32, y: f32, w: f32, h: f32, r: f32) {
    let r = r.min(w * 0.5).min(h * 0.5);
    let k = r * 0.55228475;
    let p = |a: f32, b: f32| point(px(a), px(b));
    path.move_to(p(x + r, y));
    path.line_to(p(x + w - r, y));
    path.cubic_bezier_to(p(x + w, y + r), p(x + w - r + k, y), p(x + w, y + r - k));
    path.line_to(p(x + w, y + h - r));
    path.cubic_bezier_to(p(x + w - r, y + h), p(x + w, y + h - r + k), p(x + w - r + k, y + h));
    path.line_to(p(x + r, y + h));
    path.cubic_bezier_to(p(x, y + h - r), p(x + r - k, y + h), p(x, y + h - r + k));
    path.line_to(p(x, y + r));
    path.cubic_bezier_to(p(x + r, y), p(x, y + r - k), p(x + r - k, y));
    path.close();
}
