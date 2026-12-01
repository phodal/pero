//! Chart paint, file glyphs, and the diff-timeline model the view drives.
//!
//! Path paint adds `bounds.origin`. Curves go through `cubic_bezier_to`.
//! The area under each line fades from the series color to clear.

use std::sync::Arc;

use gpui_kit::prelude::*;
use gpui_kit::*;

use crate::look::Look;

pub(super) const CHART_H: f32 = 156.;
pub(super) const DURATION: f32 = 240.;
const WINDOW: f32 = DURATION * 0.03;
pub(super) const Y_MAX: f32 = 400.;

#[derive(Clone, Copy)]
pub(super) struct Ink {
    pub line: Hsla,
    pub hair: Hsla,
    pub faint: Hsla,
    pub add: Hsla,
    pub del: Hsla,
    pub add_fill: Hsla,
    pub del_fill: Hsla,
}

pub(super) fn y_at(value: f32, height: f32) -> f32 {
    height * (1. - (value / Y_MAX).clamp(0., 1.))
}

pub(super) fn x_at(time: f32, width: f32) -> f32 {
    (time / DURATION).clamp(0., 1.) * width
}

pub(super) fn paint_series(
    bounds: Bounds<Pixels>,
    add: &[(f32, f32)],
    del: &[(f32, f32)],
    net: &[(f32, f32)],
    now: Option<f32>,
    ink: Ink,
    window: &mut Window,
) {
    let ox = bounds.origin.x.as_f32();
    let oy = bounds.origin.y.as_f32();
    let w = bounds.size.width.as_f32();
    let h = bounds.size.height.as_f32();
    for value in [100., 200., 300., 400.] {
        let y = oy + y_at(value, h).round() + 0.5;
        paint(hline(ox, y, w, 1., Some((2., 4.)), false), ink.line, window);
    }
    paint(hline(ox, oy + h - 0.5, w, 1., None, false), ink.hair, window);
    fill_under(add, ox, oy, h, ink.add_fill, window);
    fill_under(del, ox, oy, h, ink.del_fill, window);
    if net.len() >= 2 {
        paint(stroke_pts(net, ox, oy, 1., Some((3., 3.)), true), ink.faint, window);
    }
    if del.len() >= 2 {
        paint(stroke_pts(del, ox, oy, 1.5, None, true), ink.del, window);
    }
    if add.len() >= 2 {
        paint(stroke_pts(add, ox, oy, 1.5, None, true), ink.add, window);
    }
    if let Some(x) = now {
        let mut path = stroke(1., false).dash_array(&[px(2.), px(3.)]);
        path.move_to(point(px(ox + x), px(oy)));
        path.line_to(point(px(ox + x), px(oy + h)));
        paint(path, ink.hair, window);
    }
}

/// `kind`: 0 code, 1 image, 2 sheet, 3 folder, 4 document.
pub(super) fn file_icon(kind: u8, color: Hsla) -> AnyElement {
    canvas(
        |_, _, _| {},
        move |bounds, _, window, _| paint_icon(kind, color, bounds, window),
    )
    .size(px(14.))
    .into_any_element()
}

fn paint_icon(kind: u8, color: Hsla, bounds: Bounds<Pixels>, window: &mut Window) {
    let s = bounds.size.width.as_f32() / 12.;
    let ox = bounds.origin.x.as_f32();
    let oy = bounds.origin.y.as_f32();
    let at = |x: f32, y: f32| point(px(ox + x * s), px(oy + y * s));
    if kind == 3 {
        paint(folder_back(&at), color, window);
        paint(folder_front(&at, s), color.opacity(0.45), window);
        return;
    }
    paint(doc_body(&at), color.opacity(0.45), window);
    paint(doc_fold(&at), color, window);
    if kind == 2 {
        paint(sheet_cells(&at, s), color, window);
    } else {
        let mut pen = stroke(1.1 * s, true);
        pen.move_to(at(4., 6.6));
        pen.line_to(at(8., 6.6));
        pen.move_to(at(4., 8.6));
        pen.line_to(at(6.6, 8.6));
        paint(pen, color, window);
    }
}

fn doc_body(at: &impl Fn(f32, f32) -> Point<Pixels>) -> PathBuilder {
    let mut path = PathBuilder::fill();
    path.move_to(at(3.3, 1.));
    path.line_to(at(7.2, 1.));
    path.line_to(at(10., 3.8));
    path.line_to(at(10., 10.2));
    path.cubic_bezier_to(at(8.7, 11.5), at(10., 10.92), at(9.42, 11.5));
    path.line_to(at(3.3, 11.5));
    path.cubic_bezier_to(at(2., 10.2), at(2.58, 11.5), at(2., 10.92));
    path.line_to(at(2., 2.3));
    path.cubic_bezier_to(at(3.3, 1.), at(2., 1.58), at(2.58, 1.));
    path.close();
    path
}

fn doc_fold(at: &impl Fn(f32, f32) -> Point<Pixels>) -> PathBuilder {
    let mut path = PathBuilder::fill();
    path.move_to(at(7.2, 1.));
    path.line_to(at(7.2, 2.8));
    path.cubic_bezier_to(at(8.2, 3.8), at(7.2, 3.35), at(7.65, 3.8));
    path.line_to(at(10., 3.8));
    path.close();
    path
}

fn sheet_cells(at: &impl Fn(f32, f32) -> Point<Pixels>, s: f32) -> PathBuilder {
    let mut path = PathBuilder::fill();
    let r = 0.4;
    let rad = point(px(r * s), px(r * s));
    for (x, y) in [(3.4, 5.6), (6.3, 5.6), (3.4, 7.8), (6.3, 7.8)] {
        path.move_to(at(x + r, y));
        path.line_to(at(x + 2.3 - r, y));
        path.arc_to(rad, px(0.), false, true, at(x + 2.3, y + r));
        path.line_to(at(x + 2.3, y + 1.6 - r));
        path.arc_to(rad, px(0.), false, true, at(x + 2.3 - r, y + 1.6));
        path.line_to(at(x + r, y + 1.6));
        path.arc_to(rad, px(0.), false, true, at(x, y + 1.6 - r));
        path.line_to(at(x, y + r));
        path.arc_to(rad, px(0.), false, true, at(x + r, y));
        path.close();
    }
    path
}

fn folder_back(at: &impl Fn(f32, f32) -> Point<Pixels>) -> PathBuilder {
    let mut path = PathBuilder::fill();
    path.move_to(at(1.4, 3.1));
    path.cubic_bezier_to(at(2.7, 1.8), at(1.4, 2.38), at(1.98, 1.8));
    path.line_to(at(4.42, 1.8));
    path.cubic_bezier_to(at(5.36, 2.3), at(4.8, 1.8), at(5.15, 1.99));
    path.line_to(at(5.96, 3.2));
    path.line_to(at(9.3, 3.2));
    path.cubic_bezier_to(at(10.6, 4.5), at(10.02, 3.2), at(10.6, 3.78));
    path.line_to(at(10.6, 6.));
    path.line_to(at(1.4, 6.));
    path.close();
    path
}

fn folder_front(at: &impl Fn(f32, f32) -> Point<Pixels>, s: f32) -> PathBuilder {
    let mut path = PathBuilder::fill();
    let radii = point(px(1.3 * s), px(1.3 * s));
    path.move_to(at(1., 6.95));
    path.cubic_bezier_to(at(2.02, 5.7), at(0.86, 6.3), at(1.36, 5.7));
    path.line_to(at(9.98, 5.7));
    path.cubic_bezier_to(at(11., 6.95), at(10.64, 5.7), at(11.14, 6.3));
    path.line_to(at(10.5, 9.35));
    path.arc_to(radii, px(0.), false, true, at(9.23, 10.4));
    path.line_to(at(2.77, 10.4));
    path.arc_to(radii, px(0.), false, true, at(1.5, 9.35));
    path.close();
    path
}

fn fill_under(pts: &[(f32, f32)], ox: f32, oy: f32, h: f32, color: Hsla, window: &mut Window) {
    if pts.len() < 2 {
        return;
    }
    let mut path = PathBuilder::fill();
    path.move_to(point(px(ox + pts[0].0), px(oy + pts[0].1)));
    for p in pts.iter().skip(1) {
        path.line_to(point(px(ox + p.0), px(oy + p.1)));
    }
    let last = pts[pts.len() - 1].0;
    path.line_to(point(px(ox + last), px(oy + h)));
    path.line_to(point(px(ox + pts[0].0), px(oy + h)));
    path.close();
    let fade = linear_gradient(
        180.,
        LinearColorStop { color, percentage: 0. },
        LinearColorStop { color: color.opacity(0.), percentage: 1. },
    );
    if let Ok(path) = path.build() {
        window.paint_path(path, fade);
    }
}

fn stroke_pts(pts: &[(f32, f32)], ox: f32, oy: f32, width: f32, dash: Option<(f32, f32)>, round: bool) -> PathBuilder {
    let mut path = if let Some((a, b)) = dash {
        stroke(width, round).dash_array(&[px(a), px(b)])
    } else {
        stroke(width, round)
    };
    path.move_to(point(px(ox + pts[0].0), px(oy + pts[0].1)));
    for p in pts.iter().skip(1) {
        path.line_to(point(px(ox + p.0), px(oy + p.1)));
    }
    path
}

fn hline(ox: f32, y: f32, w: f32, width: f32, dash: Option<(f32, f32)>, round: bool) -> PathBuilder {
    let mut path = if let Some((a, b)) = dash {
        stroke(width, round).dash_array(&[px(a), px(b)])
    } else {
        stroke(width, round)
    };
    path.move_to(point(px(ox), px(y)));
    path.line_to(point(px(ox + w), px(y)));
    path
}

fn stroke(width: f32, round: bool) -> PathBuilder {
    let mut path = PathBuilder::stroke(px(width.max(0.4)));
    if round {
        if let PathStyle::Stroke(ref mut opt) = path.style {
            opt.line_cap = LineCap::Round;
            opt.line_join = LineJoin::Round;
        }
    }
    path
}

fn paint(path: PathBuilder, color: impl Into<Background>, window: &mut Window) {
    if let Ok(path) = path.build() {
        window.paint_path(path, color);
    }
}

pub(super) const ADD: u32 = 0x5fc88aff;
pub(super) const ADD_INK: u32 = 0x1e8a4fff;
pub(super) const ADD_BG: u32 = 0x5fc88a24;
pub(super) const DEL: u32 = 0xf04438ff;
pub(super) const DEL_INK: u32 = 0xc4320aff;
pub(super) const DEL_BG: u32 = 0xf044381a;
const BLUE: u32 = 0x0190feff;
const PINK: u32 = 0xee3e9eff;
const AMBER: u32 = 0xe8b000ff;
const MARK: u32 = 0x0060e2c7;
pub(super) const PIECE_ADD: u32 = 0x5fc88abf;
pub(super) const PIECE_DEL: u32 = 0xf04438bf;
pub(super) const CARD: u32 = 0xffffffff;

pub(super) const FILES: [&str; 7] = [
    "app/page.tsx",
    "components/landing-page.tsx",
    "components/hero.tsx",
    "components/pricing.tsx",
    "lib/brand.ts",
    "public/hero.png",
    "components/hero.test.tsx",
];

pub(super) struct Line {
    pub kind: u8,
    pub text: &'static str,
}

pub(super) struct Edit {
    pub at: f32,
    pub file: u8,
    pub added: u16,
    pub removed: u16,
    pub diff: &'static [Line],
}

pub(super) const EDITS: [Edit; 15] = [
    Edit { at: 6., file: 0, added: 22, removed: 0, diff: &[
        Line { kind: 1, text: "import { LandingPage } from \"@/components/landing-page\";" },
        Line { kind: 1, text: "export default function Page() {" },
    ] },
    Edit { at: 14., file: 1, added: 38, removed: 0, diff: &[
        Line { kind: 1, text: "export function LandingPage() {" },
        Line { kind: 1, text: "  return <main className=\"landing\">" },
    ] },
    Edit { at: 30., file: 2, added: 44, removed: 0, diff: &[
        Line { kind: 1, text: "export function Hero({ title }: HeroProps) {" },
        Line { kind: 1, text: "  return <section className=\"hero\">" },
    ] },
    Edit { at: 46., file: 3, added: 6, removed: 28, diff: &[
        Line { kind: 2, text: "const PLANS = [{ name: \"Starter\", price: 9 }," },
        Line { kind: 2, text: "  { name: \"Team\", price: 29 }];" },
        Line { kind: 1, text: "import { PLANS } from \"@/lib/plans\";" },
    ] },
    Edit { at: 58., file: 4, added: 16, removed: 4, diff: &[
        Line { kind: 2, text: "export const accent = \"#3b82f6\";" },
        Line { kind: 1, text: "export const accent = \"var(--brand-accent)\";" },
    ] },
    Edit { at: 70., file: 1, added: 12, removed: 8, diff: &[
        Line { kind: 2, text: "  <Hero />" },
        Line { kind: 1, text: "  <Hero title=\"Ship faster\" />" },
        Line { kind: 1, text: "  <Pricing />" },
    ] },
    Edit { at: 84., file: 5, added: 0, removed: 0, diff: &[] },
    Edit { at: 98., file: 0, added: 14, removed: 10, diff: &[
        Line { kind: 2, text: "export const revalidate = 0;" },
        Line { kind: 1, text: "export const revalidate = 3600;" },
    ] },
    Edit { at: 118., file: 2, added: 26, removed: 6, diff: &[
        Line { kind: 0, text: "  <section className=\"hero\">" },
        Line { kind: 1, text: "    <h1>{title}</h1>" },
        Line { kind: 1, text: "    <p className=\"hero__lead\">{lead}</p>" },
    ] },
    Edit { at: 132., file: 3, added: 20, removed: 12, diff: &[
        Line { kind: 2, text: "{PLANS.map((p) => <li>{p.name}</li>)}" },
        Line { kind: 1, text: "{PLANS.map((p) => <PlanCard key={p.id} plan={p} />)}" },
    ] },
    Edit { at: 152., file: 1, added: 24, removed: 6, diff: &[
        Line { kind: 1, text: "  <Testimonials />" },
        Line { kind: 1, text: "  <Faq items={faq} />" },
    ] },
    Edit { at: 162., file: 6, added: 58, removed: 0, diff: &[
        Line { kind: 1, text: "it(\"renders the title\", () => {" },
        Line { kind: 1, text: "  render(<Hero title=\"Ship faster\" />);" },
    ] },
    Edit { at: 188., file: 2, added: 6, removed: 9, diff: &[
        Line { kind: 2, text: "<Image src=\"/hero.png\" priority alt=\"\" />" },
        Line { kind: 1, text: "<Image" },
        Line { kind: 1, text: "  src=\"/hero.png\" priority alt=\"Product preview\"" },
    ] },
    Edit { at: 200., file: 4, added: 4, removed: 11, diff: &[
        Line { kind: 2, text: "export const legacyColors = {" },
        Line { kind: 1, text: "export const colors = tokens.color;" },
    ] },
    Edit { at: 212., file: 6, added: 28, removed: 0, diff: &[
        Line { kind: 1, text: "it(\"loads the hero image eagerly\", () => {" },
        Line { kind: 1, text: "  expect(img).toHaveAttribute(\"fetchpriority\", \"high\");" },
    ] },
];

pub(super) fn panel() -> Div {
    div().w_full().rounded(px(16.)).bg(hue(CARD)).shadow(panel_shadow())
}

pub(super) fn clean_shadow() -> Vec<BoxShadow> {
    vec![
        BoxShadow::new(px(0.), px(0.), hue(0x0000000f)).spread_radius(px(0.5)),
        BoxShadow::new(px(0.), px(1.), hue(0x0000001a)).blur_radius(px(1.)).spread_radius(px(-1.)),
        BoxShadow::new(px(0.), px(1.), hue(0x0000000d)).blur_radius(px(2.)),
    ]
}

fn panel_shadow() -> Vec<BoxShadow> {
    vec![
        BoxShadow::new(px(0.), px(0.), hue(0xecececff)).spread_radius(px(1.)),
        BoxShadow::new(px(0.), px(1.), hue(0x0000000a)).blur_radius(px(2.)),
    ]
}

pub(super) fn pop_shadow(clean: bool) -> Vec<BoxShadow> {
    if clean {
        vec![
            BoxShadow::new(px(0.), px(0.), hue(0x00000014)).spread_radius(px(0.5)),
            BoxShadow::new(px(0.), px(8.), hue(0x00000024)).blur_radius(px(24.)).spread_radius(px(-6.)),
            BoxShadow::new(px(0.), px(2.), hue(0x0000000f)).blur_radius(px(6.)).spread_radius(px(-2.)),
        ]
    } else {
        vec![
            BoxShadow::new(px(0.), px(0.), hue(0x0000000f)).spread_radius(px(1.)),
            BoxShadow::new(px(0.), px(18.), hue(0x0000002e)).blur_radius(px(40.)).spread_radius(px(-12.)),
            BoxShadow::new(px(0.), px(4.), hue(0x0000000f)).blur_radius(px(12.)).spread_radius(px(-4.)),
        ]
    }
}

pub(super) struct Skin {
    pub clean: bool,
    pub chart: f32,
    pub font: f32,
    pub title: f32,
    pub title_lh: f32,
    pub status: f32,
    pub status_lh: f32,
    pub totals: f32,
    pub path: f32,
    pub count: f32,
    pub foot: f32,
    pub row: f32,
    pub row_r: f32,
    pub row_gap: f32,
    pub row_pad: f32,
    pub bar: f32,
    pub piece_r: f32,
    pub badge_h: f32,
    pub badge_px: f32,
    pub head_pt: f32,
    pub body_pb: f32,
    pub foot_pt: f32,
    pub foot_px: f32,
    pub foot_pb: f32,
    pub tip_r: f32,
    pub tip_pt: f32,
    pub tip_px: f32,
    pub tip_pb: f32,
    pub diff_r: f32,
    pub rule: f32,
    pub weight: FontWeight,
    pub ink: u32,
    pub muted: u32,
    pub faint: u32,
    pub line: u32,
    pub hair: u32,
    pub subtle: u32,
    pub tray: u32,
    pub mark: u32,
    pub add_fill: u32,
    pub del_fill: u32,
}

pub(super) fn skin(look: Look) -> Skin {
    let clean = look == Look::Clean;
    Skin {
        clean,
        chart: if clean { 504. } else { 496. },
        font: if clean { 13. } else { 14. },
        title: if clean { 13. } else { 14. },
        title_lh: if clean { 18. } else { 20. },
        status: if clean { 12. } else { 12.5 },
        status_lh: if clean { 16. } else { 18. },
        totals: if clean { 12. } else { 12.5 },
        path: if clean { 12.5 } else { 13. },
        count: if clean { 12. } else { 12.5 },
        foot: if clean { 12. } else { 12.5 },
        row: if clean { 30. } else { 32. },
        row_r: if clean { 7. } else { 10. },
        row_gap: if clean { 8. } else { 10. },
        row_pad: if clean { 8. } else { 10. },
        bar: if clean { 6. } else { 8. },
        piece_r: if clean { 2. } else { 3. },
        badge_h: if clean { 20. } else { 22. },
        badge_px: if clean { 6. } else { 8. },
        head_pt: if clean { 14. } else { 16. },
        body_pb: if clean { 6. } else { 4. },
        foot_pt: if clean { 6. } else { 10. },
        foot_px: if clean { 16. } else { 12. },
        foot_pb: if clean { 14. } else { 7. },
        tip_r: if clean { 10. } else { 16. },
        tip_pt: if clean { 8. } else { 10. },
        tip_px: if clean { 10. } else { 12. },
        tip_pb: if clean { 10. } else { 12. },
        diff_r: if clean { 5. } else { 7. },
        rule: if clean { 0.5 } else { 1. },
        weight: if clean { FontWeight::MEDIUM } else { FontWeight::SEMIBOLD },
        ink: if clean { 0x000000e0 } else { 0x171717ff },
        muted: if clean { 0x00000073 } else { 0x8f8f8fff },
        faint: if clean { 0x0000004d } else { 0xb5b5b5ff },
        line: if clean { 0x00000014 } else { 0xe6e6e8ff },
        hair: if clean { 0x00000021 } else { 0xd4d4d8ff },
        subtle: if clean { 0x00000008 } else { 0xf0f0f0ff },
        tray: 0xf0f0f0ff,
        mark: MARK,
        add_fill: if clean { 0x5fc88a33 } else { 0x5fc88a38 },
        del_fill: if clean { 0xf0443824 } else { 0xf0443829 },
    }
}

pub(super) fn hue(color: u32) -> Hsla {
    rgba(color).into()
}

pub(super) fn nums() -> FontFeatures {
    FontFeatures(Arc::new(vec![("tnum".into(), 1)]))
}

pub(super) fn visible(elapsed: f32) -> usize {
    EDITS.iter().position(|edit| edit.at > elapsed).unwrap_or(EDITS.len())
}

pub(super) fn totals(elapsed: f32) -> (u32, u32, usize, usize) {
    let n = visible(elapsed);
    let mut added = 0u32;
    let mut removed = 0u32;
    let mut files = [false; 7];
    for edit in EDITS.iter().take(n) {
        added += u32::from(edit.added);
        removed += u32::from(edit.removed);
        files[edit.file as usize] = true;
    }
    (added, removed, files.iter().filter(|on| **on).count(), n)
}

pub(super) fn file_sum(file: u8, elapsed: f32) -> (bool, u16, u16) {
    let mut seen = false;
    let mut added = 0u16;
    let mut removed = 0u16;
    for edit in &EDITS {
        if edit.file == file && edit.at <= elapsed {
            seen = true;
            added += edit.added;
            removed += edit.removed;
        }
    }
    (seen, added, removed)
}

pub(super) fn last_file(elapsed: f32) -> Option<f32> {
    let n = visible(elapsed);
    if n == 0 { None } else { Some(f32::from(EDITS[n - 1].file)) }
}

pub(super) fn cumul(time: f32, elapsed: f32) -> (f32, f32) {
    let mut added = 0.;
    let mut removed = 0.;
    for edit in &EDITS {
        if edit.at > elapsed || edit.at > time {
            break;
        }
        let k = smooth((time - edit.at) / WINDOW);
        added += f32::from(edit.added) * k;
        removed += f32::from(edit.removed) * k;
    }
    (added, removed)
}

pub(super) fn sample(elapsed: f32, width: f32) -> [Vec<(f32, f32)>; 3] {
    let end = x_at(elapsed, width);
    if end <= 0. || width < 1. {
        return [Vec::new(), Vec::new(), Vec::new()];
    }
    let mut xs = Vec::new();
    let mut x = 0.;
    while x < end - 0.01 {
        xs.push(x);
        x += 2.;
    }
    xs.push(end);
    let mut add = Vec::with_capacity(xs.len());
    let mut del = Vec::with_capacity(xs.len());
    let mut net = Vec::with_capacity(xs.len());
    for x in xs {
        let (a, r) = cumul(x / width * DURATION, elapsed);
        add.push((x, y_at(a, CHART_H)));
        del.push((x, y_at(r, CHART_H)));
        net.push((x, y_at(a - r, CHART_H)));
    }
    [add, del, net]
}

pub(super) fn sample_at(index: usize, elapsed: f32) -> f32 {
    (EDITS[index].at + WINDOW).min(elapsed.min(DURATION))
}

pub(super) fn tip_left(x: f32, width: f32) -> f32 {
    let left = if x > width * 0.5 { x - 14. - 236. } else { x + 14. };
    left.clamp(-36., (width - 236.).max(-36.))
}

fn smooth(t: f32) -> f32 {
    if t <= 0. { 0. } else if t >= 1. { 1. } else { t * t * (3. - 2. * t) }
}

pub(super) fn file_kind(path: &str) -> u8 {
    let name = path.rsplit('/').next().unwrap_or(path);
    let Some(dot) = name.rfind('.') else { return 3 };
    match &name[dot + 1..] {
        "csv" | "xls" | "xlsx" | "ods" | "tsv" => 2,
        "png" | "jpg" | "jpeg" | "gif" | "webp" | "svg" | "avif" | "ico" => 1,
        "json" | "yaml" | "yml" | "js" | "ts" | "tsx" | "jsx" | "mjs" | "py" | "sh" | "toml" | "sql" | "css" | "scss" | "html" => 0,
        _ => 4,
    }
}

pub(super) fn kind_color(kind: u8) -> u32 {
    match kind {
        1 => PINK,
        2 => ADD,
        3 => AMBER,
        _ => BLUE,
    }
}

pub(super) fn pin_color(edit: &Edit, faint: Hsla) -> Hsla {
    if edit.added + edit.removed == 0 {
        faint
    } else {
        hue(if edit.added >= edit.removed { ADD } else { DEL })
    }
}


pub(super) fn split_path(path: &str) -> (&str, &str) {
    match path.rfind('/') {
        Some(i) => (&path[..=i], &path[i + 1..]),
        None => ("", path),
    }
}

pub(super) fn grouped(n: u32) -> String {
    let raw = n.to_string();
    let mut out = String::new();
    for (i, ch) in raw.chars().rev().enumerate() {
        if i > 0 && i % 3 == 0 {
            out.push(',');
        }
        out.push(ch);
    }
    out.chars().rev().collect()
}

pub(super) fn plus(n: u32) -> String {
    format!("+{}", grouped(n))
}

pub(super) fn minus(n: u32) -> String {
    format!("−{}", grouped(n))
}

pub(super) fn signed(n: i32) -> String {
    if n >= 0 { plus(n as u32) } else { minus((-n) as u32) }
}

pub(super) fn round_u(n: f32) -> u32 {
    n.round().max(0.) as u32
}

pub(super) fn clock_text(sec: f32) -> String {
    let t = sec.max(0.).round() as i32;
    format!("{}:{:02}", t.div_euclid(60), t.rem_euclid(60))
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

pub(super) fn ease_soft(t: f32) -> f32 {
    bezier(t, 0.22, 1., 0.36, 1.)
}
pub(super) fn ease_css(t: f32) -> f32 {
    bezier(t, 0.25, 0.1, 0.25, 1.)
}
pub(super) fn ease_out(t: f32) -> f32 {
    bezier(t, 0., 0., 0.58, 1.)
}
fn ease_in_out(t: f32) -> f32 {
    bezier(t, 0.42, 0., 0.58, 1.)
}

pub(super) fn pixel_ease(delay_ms: f32) -> impl Fn(f32) -> f32 + 'static {
    let phase = delay_ms / 1200.;
    move |t| {
        let u = (t - phase).rem_euclid(1.);
        let (from, to, local) = if u < 0.5 { (1., 0.2, u / 0.5) } else { (0.2, 1., (u - 0.5) / 0.5) };
        from + (to - from) * ease_in_out(local)
    }
}

pub(super) fn glow_ease(delay_s: f32) -> impl Fn(f32) -> f32 + 'static {
    let phase = delay_s / 1.6;
    move |t| ease_out((t - phase).rem_euclid(1.))
}

pub(super) fn mark_bits() -> [bool; 9] {
    let mut hash = 0u32;
    for ch in "frontend".chars() {
        hash = hash.wrapping_mul(31).wrapping_add(ch as u32);
    }
    for step in 0..64u32 {
        let n = (hash >> (step % 26)) & 63;
        let mut bits = [false; 9];
        let mut ones = 0u32;
        for k in 0..3u32 {
            let b0 = ((n >> (k * 2)) & 1) == 1;
            let b1 = ((n >> (k * 2 + 1)) & 1) == 1;
            let i = (k * 3) as usize;
            bits[i] = b0;
            bits[i + 1] = b1;
            bits[i + 2] = b0;
            ones += u32::from(b0) + u32::from(b1) + u32::from(b0);
        }
        if ones >= 5 {
            return bits;
        }
        hash = hash.wrapping_mul(1_103_515_245).wrapping_add(12_345);
    }
    [true, false, true, false, true, false, true, false, true]
}
