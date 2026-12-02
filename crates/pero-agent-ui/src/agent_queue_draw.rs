//! Paint, color, and geometry for the Agent Queue preview.
//!
//! Clean and Default follow the two affectUI stylesheets. Paths are drawn in
//! the 24px icon box; chart curves use the demo's monotone cubic.

use std::time::Duration;

use gpui_kit::prelude::*;
use gpui_kit::*;

pub(super) fn hue(color: u32) -> Hsla {
    rgba(color).into()
}

pub(super) fn ease(clean: bool, t: f32) -> f32 {
    if clean {
        bez(t, 0.32, 0.72, 0.24, 1.)
    } else {
        bez(t, 0.22, 1., 0.36, 1.)
    }
}

pub(super) fn ease_out(t: f32) -> f32 {
    bez(t, 0., 0., 0.58, 1.)
}

fn bez(t: f32, x1: f32, y1: f32, x2: f32, y2: f32) -> f32 {
    let t = t.clamp(0., 1.);
    let mut u = t;
    for _ in 0..8 {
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

pub(super) fn shake(t: f32) -> f32 {
    if t < 0.2 {
        -3. * (t / 0.2)
    } else if t < 0.4 {
        -3. + 6. * ((t - 0.2) / 0.2)
    } else if t < 0.6 {
        3. - 5. * ((t - 0.4) / 0.2)
    } else if t < 0.8 {
        -2. + 3. * ((t - 0.6) / 0.2)
    } else {
        1. - (t - 0.8) / 0.2
    }
}

pub(super) fn dur(ms: f32) -> String {
    let t = ms.max(0.);
    if t < 10_000. {
        return format!("{:.1}s", t / 1000.);
    }
    let n = (t / 1000.).round() as i32;
    if n < 60 {
        return format!("{n}s");
    }
    let m = n / 60;
    if m < 60 {
        return format!("{m}m {:02}s", n % 60);
    }
    let h = m / 60;
    if h < 24 {
        format!("{h}h {:02}m", m % 60)
    } else {
        format!("{}d {}h", h / 24, h % 24)
    }
}

pub(super) fn commas(n: i64) -> String {
    let neg = n < 0;
    let digits = n.unsigned_abs().to_string();
    let mut out = String::new();
    for (i, ch) in digits.chars().rev().enumerate() {
        if i > 0 && i % 3 == 0 {
            out.push(',');
        }
        out.push(ch);
    }
    let mut text: String = out.chars().rev().collect();
    if neg {
        text.insert(0, '-');
    }
    text
}

pub(super) fn compact(n: f32) -> String {
    let n = n.round();
    let sign = if n < 0. { "-" } else { "" };
    let n = n.abs();
    if n < 100_000. {
        format!("{sign}{}", commas(n as i64))
    } else if n < 1_000_000. {
        format!("{sign}{:.1}K", n / 1_000.)
    } else {
        format!("{sign}{:.1}M", n / 1_000_000.)
    }
}

pub(super) fn ago(ms: f32) -> String {
    let k = ms / 60_000.;
    if k >= 2_880. {
        format!("{:.1} days", k / 1_440.)
    } else if k >= 120. {
        format!("{:.1} h", k / 60.)
    } else if k >= 2. {
        format!("{:.1} min", k)
    } else {
        format!("{}s", (ms / 1_000.).round() as i32)
    }
}

pub(super) fn shade(x: f32, y: f32, blur: f32, spread: f32, color: u32, inset: bool) -> BoxShadow {
    let shadow = BoxShadow::new(px(x), px(y), hue(color))
        .blur_radius(px(blur))
        .spread_radius(px(spread));
    if inset {
        shadow.inset()
    } else {
        shadow
    }
}

pub(super) fn inset_line(color: Hsla, spread: f32) -> BoxShadow {
    BoxShadow::new(px(0.), px(0.), color)
        .spread_radius(px(spread))
        .inset()
}

pub(super) struct Skin {
    pub clean: bool,
    pub tray: Hsla,
    pub card: Hsla,
    pub strong: Hsla,
    pub ink: Hsla,
    pub text: Hsla,
    pub muted: Hsla,
    pub faint: Hsla,
    pub line: Hsla,
    pub grid: Hsla,
    pub fill: Hsla,
    pub wash: Hsla,
    pub well: Hsla,
    pub chip: Hsla,
    pub accent: Hsla,
    pub depth: Hsla,
    pub depth_fill: Hsla,
    pub band: Hsla,
    pub dash: Hsla,
    pub zero: Hsla,
    pub error_bg: Hsla,
    pub error_edge: Hsla,
    pub error_ink: Hsla,
    pub ok_bg: Hsla,
    pub ok_edge: Hsla,
    pub ok_fg: Hsla,
    pub warn: Hsla,
    pub warn_bg: Hsla,
    pub warn_edge: Hsla,
    pub warn_fg: Hsla,
    pub brand_bg: Hsla,
    pub brand_fg: Hsla,
    pub icon_muted: Hsla,
    pub hatch: Hsla,
    pub shadow: Vec<BoxShadow>,
    pub lift: Vec<BoxShadow>,
    pub pop: Vec<BoxShadow>,
}

pub(super) fn skin(clean: bool) -> Skin {
    if clean {
        skin_clean()
    } else {
        skin_default()
    }
}

fn skin_clean() -> Skin {
    Skin {
        clean: true,
        tray: hue(0xffffffff),
        card: hue(0xffffffff),
        strong: hue(0x000000ff),
        ink: hue(0x000000e0),
        text: hue(0x0000009c),
        muted: hue(0x00000073),
        faint: hue(0x00000045),
        line: hue(0x0000000f),
        grid: hue(0x0000000b),
        fill: hue(0x0000000f),
        wash: hue(0x00000005),
        well: hue(0x00000005),
        chip: hue(0x0000000f),
        accent: hue(0x0060e2c3),
        depth: hue(0xa651f0e6),
        depth_fill: hue(0xa651f024),
        band: hue(0xe6c24d12),
        dash: hue(0x00000045),
        zero: hue(0x0000001a),
        error_bg: hue(0xf52b0018),
        error_edge: hue(0xf0443857),
        error_ink: hue(0xd72400da),
        ok_bg: hue(0x00a43319),
        ok_edge: hue(0x5fc88a4d),
        ok_fg: hue(0x007d2ee0),
        warn: hue(0xe6c24dff),
        warn_bg: hue(0xff9c0029),
        warn_edge: hue(0xf28a2e5c),
        warn_fg: hue(0xb25e00ff),
        brand_bg: hue(0x008ff519),
        brand_fg: hue(0x006dcbf2),
        icon_muted: hue(0x00000072),
        hatch: hue(0x00000006),
        shadow: vec![
            shade(0., 0., 0., 0.5, 0x0000000f, false),
            shade(0., 1., 1., -1., 0x0000001a, false),
            shade(0., 1., 2., 0., 0x0000000d, false),
        ],
        lift: vec![
            shade(0., 0., 0., 0.5, 0x00000014, false),
            shade(0., 1., 2., 0., 0x0000000f, false),
            shade(0., 2., 6., -3., 0x00000014, false),
        ],
        pop: vec![
            shade(0., 0., 0., 0.5, 0x00000014, false),
            shade(0., 12., 28., -10., 0x0000002e, false),
            shade(0., 1., 2., 0., 0x0000000d, false),
        ],
    }
}

fn skin_default() -> Skin {
    Skin {
        clean: false,
        tray: hue(0xf0f0f0ff),
        card: hue(0xffffffff),
        strong: hue(0x171717ff),
        ink: hue(0x171717ff),
        text: hue(0x6b6b6bff),
        muted: hue(0x8a8a8aff),
        faint: hue(0xb8b8b8ff),
        line: hue(0xecececff),
        grid: hue(0xf1f1f1ff),
        fill: hue(0xf5f5f5ff),
        wash: hue(0xf7f7f7ff),
        well: hue(0xfafafaff),
        chip: hue(0xf5f5f5ff),
        accent: hue(0x4fb0feff),
        depth: hue(0x8a35d6ff),
        depth_fill: hue(0xa651f029),
        band: hue(0xe8b00012),
        dash: hue(0xb8b8b8cc),
        zero: hue(0xecececff),
        error_bg: hue(0xfde8e5ff),
        error_edge: hue(0xff8a7aff),
        error_ink: hue(0xc4320aff),
        ok_bg: hue(0xe6f6edff),
        ok_edge: hue(0xa6dcbcff),
        ok_fg: hue(0x1e8a4fff),
        warn: hue(0xe8b000ff),
        warn_bg: hue(0xfff1e0ff),
        warn_edge: hue(0xf5c894ff),
        warn_fg: hue(0xb25e00ff),
        brand_bg: hue(0xeaf6ffff),
        brand_fg: hue(0x2456d6ff),
        icon_muted: hue(0x6b6b6bff),
        hatch: hue(0x00000005),
        shadow: vec![
            shade(0., 0., 0., 1., 0xecececff, false),
            shade(0., 1., 2., 0., 0x0000000a, false),
        ],
        lift: vec![
            shade(0., 0., 0., 1., 0xe8e8e8ff, false),
            shade(0., 1., 2., 0., 0x0000000d, false),
            shade(0., 2., 6., -2., 0x0000000f, false),
        ],
        pop: vec![
            shade(0., 0., 0., 1., 0xecececff, false),
            shade(0., 16., 36., -12., 0x00000038, false),
        ],
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) enum Kind {
    Llm,
    Tool,
    Agent,
    #[allow(dead_code)]
    Human,
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) enum Mark {
    Queue,
    Pause,
    Play,
    Plus,
    Minus,
    Check,
    Close,
    Warn,
    Retry,
    Up,
    Spark,
    Wrench,
    Nodes,
    Person,
    Claude,
    OpenAi,
    Gemini,
    Globe,
    Db,
    Hub,
    Slack,
    Git,
    Notion,
    Search,
    Card,
}

#[derive(Clone, Copy)]
pub(super) struct Tone {
    pub bg: Hsla,
    pub edge: Hsla,
    pub ink: Hsla,
    pub sq: Hsla,
}

pub(super) fn branded(mark: Mark) -> bool {
    matches!(
        mark,
        Mark::Claude
            | Mark::OpenAi
            | Mark::Gemini
            | Mark::Globe
            | Mark::Db
            | Mark::Hub
            | Mark::Slack
            | Mark::Git
            | Mark::Notion
            | Mark::Search
            | Mark::Card
    )
}

pub(super) fn kind_mark(kind: Kind) -> Mark {
    match kind {
        Kind::Llm => Mark::Spark,
        Kind::Tool => Mark::Wrench,
        Kind::Agent => Mark::Nodes,
        Kind::Human => Mark::Person,
    }
}

pub(super) fn kind_label(kind: Kind) -> &'static str {
    match kind {
        Kind::Llm => "LLM call",
        Kind::Tool => "Tool call",
        Kind::Agent => "Sub-agent",
        Kind::Human => "Human review",
    }
}

pub(super) fn tone(skin: &Skin, kind: Kind, failed: bool, done: bool, flash: bool) -> Tone {
    if failed || flash {
        Tone {
            bg: skin.error_bg,
            edge: skin.error_edge,
            ink: skin.error_ink,
            sq: skin.error_edge,
        }
    } else if done {
        Tone {
            bg: skin.ok_bg,
            edge: skin.ok_edge,
            ink: skin.ok_fg,
            sq: skin.ok_edge,
        }
    } else {
        kind_tone(skin.clean, kind)
    }
}

fn kind_tone(clean: bool, kind: Kind) -> Tone {
    let (bg, edge, ink, sq) = if clean {
        match kind {
            Kind::Llm => (0xa651f01a, 0xa651f04d, 0x8a35d6ff, 0xa651f038),
            Kind::Tool => (0x14b3f016, 0x14b3f047, 0x08658cff, 0x14b3f033),
            Kind::Human => (0x0060e214, 0x0060e242, 0x0070d6ff, 0x0060e22e),
            Kind::Agent => (0x0000000b, 0x0000001a, 0x0000009c, 0x0000001a),
        }
    } else {
        match kind {
            Kind::Llm => (0xf5eefdff, 0xddc5f8ff, 0x8a35d6ff, 0xe2cef9ff),
            Kind::Tool => (0xe4f5f3ff, 0xa9ddd6ff, 0x0b8576ff, 0xbfe6e1ff),
            Kind::Human => (0xeaf6ffff, 0xbcdffbff, 0x0190feff, 0xcde8fdff),
            Kind::Agent => (0xeef0f3ff, 0xd3d8e0ff, 0x4b5363ff, 0xd9dde4ff),
        }
    };
    Tone {
        bg: hue(bg),
        edge: hue(edge),
        ink: hue(ink),
        sq: hue(sq),
    }
}

pub(super) fn hover_shadow(edge: Hsla, clean: bool) -> Vec<BoxShadow> {
    vec![
        BoxShadow::new(px(0.), px(0.), edge).spread_radius(px(1.)),
        shade(
            0.,
            2.,
            8.,
            -2.,
            if clean { 0x0000001a } else { 0x0000001f },
            false,
        ),
    ]
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) enum Spot {
    Chip(u8),
    Square(u16),
    Bar(u8),
    Gone(u8),
}

#[derive(Clone, Copy)]
pub(super) struct Rect {
    pub x: f32,
    pub y: f32,
    pub w: f32,
    pub h: f32,
}

impl Rect {
    pub(super) fn mix(self, other: Self, t: f32) -> Self {
        Self {
            x: self.x + (other.x - self.x) * t,
            y: self.y + (other.y - self.y) * t,
            w: self.w + (other.w - self.w) * t,
            h: self.h + (other.h - self.h) * t,
        }
    }
}

#[derive(Clone, Copy)]
pub(super) struct Geom {
    pub width: f32,
    pub height: f32,
    pub queue: Rect,
    pub workers: Rect,
    pub chips: [Rect; 3],
    pub well: Rect,
    pub grid_x: f32,
    pub grid_y: f32,
    pub cols: usize,
    pub rows: usize,
    pub step: f32,
    pub slots: [Rect; 6],
    pub rail: Rect,
    pub done: Rect,
    pub failed: Rect,
}

pub(super) fn geom(width: f32, workers: usize) -> Geom {
    let n = workers.max(1);
    let col = (width * 0.26).round().clamp(188., 236.);
    let stack = n as f32 * 40. + (n - 1) as f32 * 6.;
    let a = stack.max(178.);
    let work_x = 16. + col + 24.;
    let work_w = (width - 32. - col - 92. - 48.).max(80.);
    let rows = ((a - 114.) / 16.).floor().max(1.) as usize;
    let cols = ((col - 16.) / 16.).floor().max(2.) as usize;
    let well_h = 40. + a - 138.;
    let grid_h = rows as f32 * 16. - 4.;
    let rail_x = (work_w * 0.4).round().clamp(112., 164.);
    let ph = (a - 8.) / 2.;
    let mut slots = [Rect {
        x: 0.,
        y: 0.,
        w: 0.,
        h: 0.,
    }; 6];
    for i in 0..6 {
        slots[i] = Rect {
            x: work_x,
            y: 40. + i as f32 * 46.,
            w: work_w,
            h: 40.,
        };
    }
    Geom {
        width,
        height: 40. + a + 18.,
        queue: Rect {
            x: 16.,
            y: 14.,
            w: col,
            h: 16.,
        },
        workers: Rect {
            x: work_x,
            y: 14.,
            w: work_w,
            h: 16.,
        },
        chips: [0, 1, 2].map(|i| Rect {
            x: 16.,
            y: 40. + i as f32 * 32.,
            w: col,
            h: 28.,
        }),
        well: Rect {
            x: 16.,
            y: 138.,
            w: col,
            h: well_h,
        },
        grid_x: 26.,
        grid_y: 138. + (well_h - grid_h) / 2.,
        cols,
        rows,
        step: (col - 32.) / (cols as f32 - 1.).max(1.),
        slots,
        rail: Rect {
            x: rail_x,
            y: 6.,
            w: (work_w - rail_x - 6.).max(20.),
            h: 28.,
        },
        done: Rect {
            x: width - 108.,
            y: 40.,
            w: 92.,
            h: ph,
        },
        failed: Rect {
            x: width - 108.,
            y: 48. + ph,
            w: 92.,
            h: ph,
        },
    }
}

pub(super) fn spot_rect(geom: &Geom, spot: Spot) -> Rect {
    match spot {
        Spot::Chip(i) => geom.chips[(i as usize).min(2)],
        Spot::Square(i) => {
            let i = i as usize;
            let col = i % geom.cols.max(1);
            let row = i / geom.cols.max(1);
            Rect {
                x: geom.grid_x + col as f32 * geom.step,
                y: geom.grid_y + row as f32 * 16.,
                w: 12.,
                h: 12.,
            }
        }
        Spot::Bar(w) => {
            let slot = geom.slots[(w as usize).min(5)];
            Rect {
                x: slot.x + geom.rail.x,
                y: slot.y + geom.rail.y,
                w: geom.rail.w,
                h: geom.rail.h,
            }
        }
        Spot::Gone(kind) => {
            let bin = if kind == 0 { geom.done } else { geom.failed };
            Rect {
                x: bin.x + 17.,
                y: bin.y + 17.,
                w: 10.,
                h: 10.,
            }
        }
    }
}

pub(super) fn spot_radius(spot: Spot, clean: bool) -> f32 {
    match spot {
        Spot::Square(_) | Spot::Gone(_) => 3.,
        _ => {
            if clean {
                6.
            } else {
                8.
            }
        }
    }
}

pub(super) fn icon(mark: Mark, color: Hsla, size: f32) -> AnyElement {
    canvas(
        move |_, _, _| {},
        move |bounds, _, window, _| paint_mark(mark, color, bounds, window),
    )
    .size(px(size))
    .flex_shrink_0()
    .into_any_element()
}

pub(super) fn hatch(color: Hsla, clean: bool) -> AnyElement {
    let step = if clean { 6.5 } else { 7. };
    canvas(
        move |_, _, _| {},
        move |bounds, _, window, _| paint_hatch(bounds, color, step, window),
    )
    .absolute()
    .inset_0()
    .into_any_element()
}

pub(super) fn paint_chart(
    bounds: Bounds<Pixels>,
    pts: &[(f32, f32)],
    ymax: f32,
    bands: &[(f32, f32)],
    back: f32,
    depth: Hsla,
    fill: Hsla,
    band: Hsla,
    dash_color: Hsla,
    stroke_w: f32,
    dash_on: f32,
    dash_off: f32,
    window: &mut Window,
) {
    let ox = bounds.origin.x.as_f32();
    let oy = bounds.origin.y.as_f32();
    let h = bounds.size.height.as_f32().max(1.);
    let ymax = ymax.max(1.);
    let map = |x: f32, y: f32| point(px(ox + x), px(oy + h - y / ymax * h));
    for (x0, x1) in bands {
        let mut path = PathBuilder::fill();
        path.move_to(point(px(ox + *x0), px(oy)));
        path.line_to(point(px(ox + *x1), px(oy)));
        path.line_to(point(px(ox + *x1), px(oy + h)));
        path.line_to(point(px(ox + *x0), px(oy + h)));
        path.close();
        paint(path, band, window);
    }
    if pts.len() < 2 {
        return;
    }
    let m = tangents(pts);
    let mut area = PathBuilder::fill();
    let mut line = stroke(stroke_w);
    area.move_to(map(pts[0].0, pts[0].1));
    line.move_to(map(pts[0].0, pts[0].1));
    for i in 0..pts.len() - 1 {
        let dx = (pts[i + 1].0 - pts[i].0) / 3.;
        let c1 = map(pts[i].0 + dx, pts[i].1 + m[i] * dx);
        let c2 = map(pts[i + 1].0 - dx, pts[i + 1].1 - m[i + 1] * dx);
        let end = map(pts[i + 1].0, pts[i + 1].1);
        area.cubic_bezier_to(end, c1, c2);
        line.cubic_bezier_to(end, c1, c2);
    }
    let last = pts[pts.len() - 1].0;
    area.line_to(map(last, 0.));
    area.line_to(map(pts[0].0, 0.));
    area.close();
    paint(area, fill, window);
    paint(line, depth, window);
    let mut dash = stroke(1.);
    dash.move_to(map(0., back));
    dash.line_to(map(bounds.size.width.as_f32(), back));
    paint(
        dash.dash_array(&[px(dash_on), px(dash_off)]),
        dash_color,
        window,
    );
}

fn tangents(pts: &[(f32, f32)]) -> Vec<f32> {
    let n = pts.len();
    let mut dx = vec![0.; n - 1];
    let mut slope = vec![0.; n - 1];
    for i in 0..n - 1 {
        dx[i] = pts[i + 1].0 - pts[i].0;
        if dx[i] == 0. {
            dx[i] = 1e-4;
        }
        slope[i] = (pts[i + 1].1 - pts[i].1) / dx[i];
    }
    let mut m = vec![slope[0]; n];
    for i in 1..n - 1 {
        m[i] = if slope[i - 1] * slope[i] <= 0. {
            0.
        } else {
            3. * (dx[i - 1] + dx[i])
                / ((2. * dx[i] + dx[i - 1]) / slope[i - 1] + (dx[i] + 2. * dx[i - 1]) / slope[i])
        };
    }
    m[n - 1] = slope[n - 2];
    m
}

fn paint_hatch(bounds: Bounds<Pixels>, color: Hsla, step: f32, window: &mut Window) {
    let w = bounds.size.width.as_f32();
    let h = bounds.size.height.as_f32();
    let ox = bounds.origin.x.as_f32();
    let oy = bounds.origin.y.as_f32();
    let mut path = stroke(1.);
    let mut x = -h;
    while x < w + h {
        path.move_to(point(px(ox + x), px(oy + h)));
        path.line_to(point(px(ox + x + h), px(oy)));
        x += step;
    }
    paint(path, color, window);
}

fn paint_mark(mark: Mark, color: Hsla, bounds: Bounds<Pixels>, window: &mut Window) {
    let ox = bounds.origin.x.as_f32();
    let oy = bounds.origin.y.as_f32();
    let s = bounds.size.width.as_f32() / 24.;
    let at = |x: f32, y: f32| point(px(ox + x * s), px(oy + y * s));
    match mark {
        Mark::Queue => {
            let mut lines = stroke(1.8 * s);
            lines.move_to(at(4., 6.));
            lines.line_to(at(20., 6.));
            lines.move_to(at(4., 10.));
            lines.line_to(at(20., 10.));
            paint(lines, color, window);
            let mut bar = PathBuilder::fill();
            rrect(&mut bar, &at, 6., 14., 12., 4., 2.);
            paint(bar, color, window);
        }
        Mark::Pause => {
            let mut path = PathBuilder::fill();
            rrect(&mut path, &at, 5., 4., 5., 16., 1.5);
            rrect(&mut path, &at, 14., 4., 5., 16., 1.5);
            paint(path, color, window);
        }
        Mark::Play => {
            let mut path = PathBuilder::fill();
            path.move_to(at(7., 4.5));
            path.line_to(at(19., 12.));
            path.line_to(at(7., 19.5));
            path.close();
            paint(path, color, window);
        }
        Mark::Plus => {
            let mut path = stroke(1.8 * s);
            path.move_to(at(12., 5.));
            path.line_to(at(12., 19.));
            path.move_to(at(5., 12.));
            path.line_to(at(19., 12.));
            paint(path, color, window);
        }
        Mark::Minus => {
            let mut path = stroke(1.8 * s);
            path.move_to(at(5., 12.));
            path.line_to(at(19., 12.));
            paint(path, color, window);
        }
        Mark::Check => {
            let mut path = stroke(2. * s);
            path.move_to(at(5., 12.5));
            path.line_to(at(10., 17.5));
            path.line_to(at(19., 7.));
            paint(path, color, window);
        }
        Mark::Close => {
            let mut path = stroke(1.8 * s);
            path.move_to(at(7., 7.));
            path.line_to(at(17., 17.));
            path.move_to(at(17., 7.));
            path.line_to(at(7., 17.));
            paint(path, color, window);
        }
        Mark::Warn => {
            let mut path = stroke(1.7 * s);
            path.move_to(at(12., 4.));
            path.line_to(at(20.5, 19.));
            path.line_to(at(3.5, 19.));
            path.close();
            path.move_to(at(12., 10.));
            path.line_to(at(12., 14.));
            paint(path, color, window);
            disc(window, &at, 12., 16.6, 1.1, color);
        }
        Mark::Retry => {
            let mut path = stroke(1.8 * s);
            path.move_to(at(18., 8.));
            arc(&mut path, &at, 12., 12., 6.5, -0.6, 3.6);
            paint(path, color, window);
            let mut head = PathBuilder::fill();
            head.move_to(at(18., 4.5));
            head.line_to(at(18., 9.));
            head.line_to(at(13.5, 8.));
            head.close();
            paint(head, color, window);
        }
        Mark::Up => {
            let mut path = stroke(1.8 * s);
            path.move_to(at(6., 14.));
            path.line_to(at(12., 8.));
            path.line_to(at(18., 14.));
            paint(path, color, window);
        }
        Mark::Spark => {
            star(window, &at, 12., 11., 7., 3., color);
            star(window, &at, 18., 6., 3.2, 1.3, color);
        }
        Mark::Wrench => {
            disc(window, &at, 8., 15.5, 3.2, color);
            let mut path = stroke(2. * s);
            path.move_to(at(10.4, 13.2));
            path.line_to(at(18.5, 5.));
            paint(path, color, window);
            disc(window, &at, 18.5, 5., 1.3, color);
        }
        Mark::Nodes => {
            let mut path = stroke(1.6 * s);
            path.move_to(at(8., 8.));
            path.line_to(at(16., 8.));
            path.move_to(at(12., 8.));
            path.line_to(at(12., 16.));
            paint(path, color, window);
            disc(window, &at, 8., 8., 2.1, color);
            disc(window, &at, 16., 8., 2.1, color);
            disc(window, &at, 12., 16.5, 2.1, color);
        }
        Mark::Person => {
            disc(window, &at, 12., 8., 3., color);
            let mut path = stroke(1.8 * s);
            path.move_to(at(6., 19.));
            arc(&mut path, &at, 12., 19., 6., 3.14, 6.28);
            paint(path, color, window);
        }
        Mark::Claude => burst(window, &at, hue(0xd97757ff), s),
        Mark::OpenAi => bloom(window, &at, hue(0x111111ff)),
        Mark::Gemini => star(window, &at, 12., 12., 8., 3.2, hue(0x1c69ffff)),
        Mark::Globe => {
            let ink = hue(0x4fb0feff);
            let mut path = stroke(1.8 * s);
            ring(&mut path, &at, 12., 12., 8.);
            path.move_to(at(4., 12.));
            path.line_to(at(20., 12.));
            arc(&mut path, &at, 12., 12., 4.2, -1.4, 1.4);
            arc(&mut path, &at, 12., 12., 4.2, 1.7, 4.5);
            paint(path, ink, window);
        }
        Mark::Db => {
            let ink = hue(0x0070d6ff);
            let mut path = stroke(1.8 * s);
            ellipse(&mut path, &at, 12., 7., 7., 2.6);
            path.move_to(at(5., 7.));
            path.line_to(at(5., 16.));
            arc(&mut path, &at, 12., 16., 7., 3.14, 6.28);
            path.move_to(at(19., 16.));
            path.line_to(at(19., 7.));
            ellipse(&mut path, &at, 12., 12., 7., 2.4);
            paint(path, ink, window);
        }
        Mark::Hub => {
            disc(window, &at, 12., 12., 8., hue(0xff7a59ff));
            disc(window, &at, 12., 12., 3.2, hue(0xffffffff));
        }
        Mark::Slack => {
            for (x0, y0, x1, y1, paint_c) in [
                (5., 9., 12., 9., 0x36c5f0ff),
                (15., 4., 15., 11., 0x2eb67dff),
                (9., 13., 9., 20., 0xe01e5aff),
                (12., 15., 19., 15., 0xecb22eff),
            ] {
                let mut bar = stroke(3. * s);
                bar.move_to(at(x0, y0));
                bar.line_to(at(x1, y1));
                paint(bar, hue(paint_c), window);
            }
        }
        Mark::Git => {
            disc(window, &at, 12., 12., 8.5, hue(0x111111ff));
            disc(window, &at, 9.2, 11., 1.5, hue(0xffffffff));
            disc(window, &at, 14.8, 11., 1.5, hue(0xffffffff));
        }
        Mark::Notion => {
            let mut path = stroke(1.7 * s);
            path.move_to(at(7., 4.));
            path.line_to(at(7., 20.));
            path.move_to(at(7., 6.));
            path.line_to(at(17., 18.));
            path.move_to(at(17., 4.));
            path.line_to(at(17., 20.));
            paint(path, hue(0x111111ff), window);
        }
        Mark::Search => {
            let ink = hue(0x13b3a0ff);
            let mut path = stroke(2. * s);
            ring(&mut path, &at, 10.5, 10.5, 5.5);
            path.move_to(at(14.6, 14.6));
            path.line_to(at(19.5, 19.5));
            paint(path, ink, window);
        }
        Mark::Card => {
            let mut path = PathBuilder::fill();
            rrect(&mut path, &at, 3., 6., 18., 12., 2.);
            paint(path, hue(0x635bffff), window);
            let mut band = PathBuilder::fill();
            band.move_to(at(3., 10.));
            band.line_to(at(21., 10.));
            band.line_to(at(21., 13.));
            band.line_to(at(3., 13.));
            band.close();
            paint(band, hue(0xffffffff), window);
        }
    }
}

fn burst(window: &mut Window, at: &impl Fn(f32, f32) -> Point<Pixels>, color: Hsla, s: f32) {
    let mut path = stroke(1.7 * s);
    for i in 0..6 {
        let a = i as f32 * std::f32::consts::PI / 3.;
        path.move_to(at(12. + a.cos() * 3.2, 12. + a.sin() * 3.2));
        path.line_to(at(12. + a.cos() * 8.2, 12. + a.sin() * 8.2));
    }
    paint(path, color, window);
}

fn bloom(window: &mut Window, at: &impl Fn(f32, f32) -> Point<Pixels>, color: Hsla) {
    for i in 0..6 {
        let a = i as f32 * std::f32::consts::PI / 3.;
        disc(
            window,
            at,
            12. + a.cos() * 4.2,
            12. + a.sin() * 4.2,
            3.1,
            color,
        );
    }
    disc(window, at, 12., 12., 2.4, color);
}

fn star(
    window: &mut Window,
    at: &impl Fn(f32, f32) -> Point<Pixels>,
    cx: f32,
    cy: f32,
    r: f32,
    inner: f32,
    color: Hsla,
) {
    let mut path = PathBuilder::fill();
    for i in 0..8 {
        let a = -std::f32::consts::FRAC_PI_2 + i as f32 * std::f32::consts::PI / 4.;
        let rad = if i % 2 == 0 { r } else { inner };
        let p = at(cx + a.cos() * rad, cy + a.sin() * rad);
        if i == 0 {
            path.move_to(p);
        } else {
            path.line_to(p);
        }
    }
    path.close();
    paint(path, color, window);
}

fn disc(
    window: &mut Window,
    at: &impl Fn(f32, f32) -> Point<Pixels>,
    cx: f32,
    cy: f32,
    r: f32,
    color: Hsla,
) {
    let mut path = PathBuilder::fill();
    ring(&mut path, at, cx, cy, r);
    path.close();
    paint(path, color, window);
}

fn ring(path: &mut PathBuilder, at: &impl Fn(f32, f32) -> Point<Pixels>, cx: f32, cy: f32, r: f32) {
    let k = r * 0.552_284_8;
    path.move_to(at(cx + r, cy));
    path.cubic_bezier_to(at(cx, cy + r), at(cx + r, cy + k), at(cx + k, cy + r));
    path.cubic_bezier_to(at(cx - r, cy), at(cx - k, cy + r), at(cx - r, cy + k));
    path.cubic_bezier_to(at(cx, cy - r), at(cx - r, cy - k), at(cx - k, cy - r));
    path.cubic_bezier_to(at(cx + r, cy), at(cx + k, cy - r), at(cx + r, cy - k));
}

fn ellipse(
    path: &mut PathBuilder,
    at: &impl Fn(f32, f32) -> Point<Pixels>,
    cx: f32,
    cy: f32,
    rx: f32,
    ry: f32,
) {
    let kx = rx * 0.552_284_8;
    let ky = ry * 0.552_284_8;
    path.move_to(at(cx + rx, cy));
    path.cubic_bezier_to(at(cx, cy + ry), at(cx + rx, cy + ky), at(cx + kx, cy + ry));
    path.cubic_bezier_to(at(cx - rx, cy), at(cx - kx, cy + ry), at(cx - rx, cy + ky));
    path.cubic_bezier_to(at(cx, cy - ry), at(cx - rx, cy - ky), at(cx - kx, cy - ry));
    path.cubic_bezier_to(at(cx + rx, cy), at(cx + kx, cy - ry), at(cx + rx, cy - ky));
}

fn arc(
    path: &mut PathBuilder,
    at: &impl Fn(f32, f32) -> Point<Pixels>,
    cx: f32,
    cy: f32,
    r: f32,
    a0: f32,
    a1: f32,
) {
    let sweep = a1 - a0;
    let steps = ((sweep.abs() / (std::f32::consts::PI / 3.)).ceil() as i32).max(1);
    let da = sweep / steps as f32;
    path.move_to(at(cx + r * a0.cos(), cy + r * a0.sin()));
    let mut a = a0;
    for _ in 0..steps {
        let b = a + da;
        let k = r * 4. / 3. * (da.abs() / 4.).tan();
        let (x0, y0) = (cx + r * a.cos(), cy + r * a.sin());
        let (x1, y1) = (cx + r * b.cos(), cy + r * b.sin());
        path.cubic_bezier_to(
            at(x1, y1),
            at(x0 - k * a.sin(), y0 + k * a.cos()),
            at(x1 + k * b.sin(), y1 - k * b.cos()),
        );
        a = b;
    }
}

fn rrect(
    path: &mut PathBuilder,
    at: &impl Fn(f32, f32) -> Point<Pixels>,
    x: f32,
    y: f32,
    w: f32,
    h: f32,
    r: f32,
) {
    let r = r.min(w * 0.5).min(h * 0.5);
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

fn stroke(width: f32) -> PathBuilder {
    let mut path = PathBuilder::stroke(px(width.max(0.6)));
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

pub(super) fn slot_el(
    index: usize,
    name: &'static str,
    mark: Mark,
    busy: bool,
    halted: bool,
    geom: &Geom,
    skin: &Skin,
) -> AnyElement {
    let rect = geom.slots[index];
    let clean = skin.clean;
    let who_w = (geom.rail.x - 16.).max(24.);
    let mut rail = div()
        .absolute()
        .left(px(geom.rail.x))
        .top(px(geom.rail.y))
        .w(px(geom.rail.w))
        .h(px(geom.rail.h))
        .rounded(px(if clean { 6. } else { 8. }))
        .overflow_hidden()
        .shadow(vec![inset_line(skin.line, if clean { 0.5 } else { 1. })])
        .child(hatch(skin.hatch, clean));
    if !busy {
        rail = rail
            .flex()
            .items_center()
            .pl(px(10.))
            .text_size(px(12.))
            .text_color(skin.faint)
            .child(if halted { "Paused" } else { "Idle" });
    }
    let mut slot = div()
        .rounded(px(if clean { 8. } else { 12. }))
        .bg(skin.wash)
        .overflow_hidden();
    if clean {
        slot = slot.shadow(vec![inset_line(skin.line, 0.5)]);
    }
    slot = slot.child(
            div()
                .absolute()
                .left(px(8.))
                .top(px(0.))
                .bottom(px(0.))
                .w(px(who_w))
                .flex()
                .items_center()
                .gap(px(8.))
                .child(
                    div()
                        .size(px(24.))
                        .flex_shrink_0()
                        .rounded(px(if clean { 5. } else { 7. }))
                        .bg(skin.card)
                        .shadow(skin.shadow.clone())
                        .flex()
                        .items_center()
                        .justify_center()
                        .child(icon(mark, skin.ink, 14.)),
                )
                .child(
                    div()
                        .min_w(px(0.))
                        .overflow_hidden()
                        .text_ellipsis()
                        .whitespace_nowrap()
                        .text_size(px(13.))
                        .font_weight(FontWeight::MEDIUM)
                        .line_height(px(16.))
                        .text_color(if clean { skin.strong } else { skin.ink })
                        .child(name),
                ),
        )
        .child(rail);
    slot.with_animation(
        format!("agq-slot-{index}"),
        Animation::new(Duration::from_millis(420)).with_easing(move |t| ease(clean, t)),
        move |el, t| {
            el.absolute()
                .left(px(rect.x - 8. * (1. - t)))
                .top(px(rect.y))
                .w(px(rect.w))
                .h(px(rect.h))
                .opacity(t.max(0.001))
        },
    )
    .into_any_element()
}

pub(super) fn bin_el(done: bool, raw: u32, shown: f32, rect: Rect, skin: &Skin) -> AnyElement {
    let clean = skin.clean;
    let (bg, fg, edge) = if done {
        (skin.ok_bg, skin.ok_fg, skin.ok_edge)
    } else {
        (skin.error_bg, skin.error_ink, skin.error_edge)
    };
    let label = if done {
        if clean {
            "DONE"
        } else {
            "Done"
        }
    } else if clean {
        "FAILED"
    } else {
        "Failed"
    };
    let mut bin = div()
        .absolute()
        .left(px(rect.x))
        .top(px(rect.y))
        .w(px(rect.w))
        .h(px(rect.h))
        .rounded(px(if clean { 8. } else { 12. }))
        .bg(skin.wash);
    if clean {
        bin = bin.shadow(vec![inset_line(skin.line, 0.5)]);
    }
    let mut badge = div()
        .absolute()
        .left(px(12.))
        .top(px(12.))
        .size(px(20.))
        .rounded(px(if clean { 5. } else { 6. }))
        .bg(bg)
        .flex()
        .items_center()
        .justify_center();
    if !clean {
        badge = badge.shadow(vec![inset_line(edge, 1.)]);
    }
    let hit = fg;
    bin.child(badge.child(icon(if done { Mark::Check } else { Mark::Close }, fg, 12.)))
        .child(
            div()
                .absolute()
                .left(px(40.))
                .top(px(14.))
                .text_size(px(if clean { 10. } else { 12. }))
                .font_weight(if clean {
                    FontWeight::MEDIUM
                } else {
                    FontWeight::NORMAL
                })
                .line_height(px(16.))
                .text_color(skin.muted)
                .child(label),
        )
        .child(
            div()
                .absolute()
                .left(px(12.))
                .bottom(px(10.))
                .text_size(px(20.))
                .font_weight(if clean {
                    FontWeight::MEDIUM
                } else {
                    FontWeight::SEMIBOLD
                })
                .line_height(px(if clean { 28. } else { 26. }))
                .text_color(if done {
                    if clean {
                        skin.strong
                    } else {
                        skin.ink
                    }
                } else {
                    fg
                })
                .child(compact(shown)),
        )
        .child(
            div()
                .absolute()
                .rounded(px(if clean { 5. } else { 6. }))
                .shadow(vec![
                    BoxShadow::new(px(0.), px(0.), hit).spread_radius(px(1.))
                ])
                .with_animation(
                    format!("agq-hit-{}-{raw}", if done { "d" } else { "f" }),
                    Animation::new(Duration::from_millis(1080)),
                    move |el, t| {
                        let u = ((t * 1080. - 380.) / 700.).clamp(0., 1.);
                        let e = ease_out(u);
                        let d = 20. * (1. + 0.45 * e);
                        el.opacity(if t * 1080. < 380. {
                            0.
                        } else {
                            0.45 * (1. - e)
                        })
                        .size(px(d))
                        .left(px(12. - (d - 20.) / 2.))
                        .top(px(12. - (d - 20.) / 2.))
                    },
                ),
        )
        .into_any_element()
}

pub(super) fn depth_chart(
    skin: &Skin,
    width: f32,
    ymax: f32,
    shown: f32,
    pts: Vec<(f32, f32)>,
    bands: Vec<(f32, f32)>,
    queued: f32,
    ping: bool,
) -> AnyElement {
    let gutter = (10. + commas(ymax.round() as i64).len() as f32 * 7.).max(26.);
    let plot_w = (width - 32. - gutter).max(40.);
    let plot_h = 112_f32;
    let pts: Vec<(f32, f32)> = pts.into_iter().map(|(x, y)| (x * plot_w, y)).collect();
    let bands: Vec<(f32, f32)> = bands
        .into_iter()
        .map(|(a, b)| (a * plot_w, b * plot_w))
        .collect();
    let depth = skin.depth;
    let fill = skin.depth_fill;
    let band = skin.band;
    let dash = skin.dash;
    let stroke = if skin.clean { 1.25 } else { 1.5 };
    let (on, off) = if skin.clean { (3., 3.) } else { (4., 4.) };
    let y_of = |value: f32| plot_h - (value / shown) * plot_h;
    let mut plot = div()
        .ml(px(gutter))
        .relative()
        .w(px(plot_w))
        .h(px(plot_h))
        .child(
            canvas(
                move |_, _, _| {},
                move |bounds, _, window, _| {
                    paint_chart(
                        bounds, &pts, shown, &bands, 12., depth, fill, band, dash, stroke, on, off,
                        window,
                    )
                },
            )
            .absolute()
            .inset_0(),
        );
    for value in [0., ymax] {
        let y = y_of(value);
        let color = if value == 0. {
            skin.zero
        } else if skin.clean {
            skin.line
        } else {
            skin.grid
        };
        plot = plot.child(
            div()
                .absolute()
                .left(px(-6.))
                .top(px(y))
                .w(px(plot_w + 6.))
                .h(px(if skin.clean { 0.5 } else { 1. }))
                .bg(color),
        );
        if (value - 12.).abs() > ymax * 0.1 {
            plot = plot.child(
                div()
                    .absolute()
                    .right(px(plot_w + 14.))
                    .top(px(y - if skin.clean { 8. } else { 7. }))
                    .w(px(36.))
                    .flex()
                    .justify_end()
                    .text_size(px(if skin.clean { 12. } else { 11. }))
                    .text_color(skin.muted)
                    .child(commas(value.round() as i64)),
            );
        }
    }
    let by = y_of(12.);
    plot = plot.child(
        div()
            .absolute()
            .right(px(plot_w + 14.))
            .top(px(by - if skin.clean { 8. } else { 7. }))
            .w(px(36.))
            .flex()
            .justify_end()
            .text_size(px(if skin.clean { 12. } else { 11. }))
            .font_weight(FontWeight::MEDIUM)
            .text_color(skin.muted)
            .child("12"),
    );
    let dot = if skin.clean { 6. } else { 7. };
    let dy = y_of(queued);
    let mut dot_el = div()
        .absolute()
        .left(px(plot_w - dot / 2.))
        .top(px(dy - dot / 2.))
        .size(px(dot))
        .rounded_full()
        .bg(skin.depth)
        .shadow(vec![shade(0., 0., 0., 3., 0xffffffff, false)]);
    if ping {
        let depth_dot = skin.depth;
        dot_el = dot_el.child(
            div()
                .absolute()
                .rounded_full()
                .bg(depth_dot)
                .with_animation(
                    "agq-ping",
                    Animation::new(Duration::from_millis(1600))
                        .with_easing(ease_out)
                        .repeat(),
                    move |el, t| {
                        let d = dot * (1. + 1.8 * t);
                        el.size(px(d))
                            .left(px((dot - d) / 2.))
                            .top(px((dot - d) / 2.))
                            .opacity(0.5 * (1. - t))
                    },
                ),
        );
    }
    plot = plot.child(dot_el);
    div()
        .pt(px(if skin.clean { 12. } else { 14. }))
        .px(px(16.))
        .pb(px(12.))
        .child(
            div()
                .mb(px(10.))
                .text_size(px(if skin.clean { 10. } else { 12. }))
                .font_weight(FontWeight::MEDIUM)
                .text_color(if skin.clean { skin.muted } else { skin.ink })
                .child(if skin.clean {
                    "QUEUE DEPTH"
                } else {
                    "Queue depth"
                }),
        )
        .child(plot)
        .child(
            div()
                .mt(px(6.))
                .ml(px(gutter))
                .flex()
                .justify_between()
                .text_size(px(if skin.clean { 12. } else { 11. }))
                .text_color(skin.muted)
                .child(format!("{} ago", ago(96_000.)))
                .child("now"),
        )
        .into_any_element()
}
