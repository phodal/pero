//! Signal geometry for the Agent Timing preview.
//!
//! Times are seconds. The line steps up from each row's baseline and the
//! corners are the demo's quadratic joins, drawn as cubics.

use gpui_kit::*;

pub(super) const SPAN: f32 = 46.;
pub(super) const LOOP_AT: f32 = 55.6;
pub(super) const SPEED: f32 = 3.;
pub(super) const PITCH: f32 = 64.;
pub(super) const BASE_Y: f32 = 52.;
pub(super) const NAMES: [&str; 6] = ["You", "Lead", "Coder", "Tester", "Reviewer", "Docs"];
pub(super) const PERSON: [bool; 6] = [true, false, false, false, false, false];
pub(super) const MARKS: [[u8; 9]; 6] = [
    [1, 1, 1, 1, 1, 1, 1, 1, 1],
    [0, 0, 0, 1, 1, 1, 1, 0, 1],
    [1, 0, 1, 1, 0, 1, 0, 1, 0],
    [1, 1, 1, 1, 1, 1, 1, 1, 1],
    [1, 0, 1, 1, 1, 1, 0, 1, 0],
    [1, 1, 1, 0, 1, 0, 1, 1, 1],
];
pub(super) const PIXEL_MS: [f32; 9] = [0., 120., 240., 120., 240., 360., 240., 360., 480.];

pub(super) const BLUE: u32 = 0x0060e2c7;
pub(super) const AMBER: u32 = 0xe08a00ff;
pub(super) const INK: u32 = 0x000000e0;
pub(super) const TEXT: u32 = 0x0000009c;
pub(super) const MUTED: u32 = 0x00000073;
pub(super) const FAINT: u32 = 0x0000004d;
pub(super) const STRONG: u32 = 0x000000ff;
pub(super) const WHITE: u32 = 0xffffffff;
pub(super) const TRAY: u32 = 0xf0f0f2ff;
pub(super) const BRAND: u32 = 0x006dcbf2;
const GRID: u32 = 0x00000009;
const HAIRLINE: u32 = 0x0000001a;
const PALETTE: [u32; 6] = [
    0xa651f0d9, 0x14b3f0d9, 0x5fc88ae6, 0xee3e9ecc, 0x5e6ad2d9, 0x14a096d9,
];

const RISE: f32 = 0.9;
const HAND: f32 = 0.6;
const CORNER: f32 = 5.;

#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) enum Phase {
    Thinking,
    Tool,
    Waiting,
}

impl Phase {
    fn y(self) -> f32 {
        match self {
            Phase::Tool => 13.,
            Phase::Thinking | Phase::Waiting => 30.,
        }
    }

    pub(super) fn name(self) -> &'static str {
        match self {
            Phase::Thinking => "Thinking",
            Phase::Tool => "Tool call",
            Phase::Waiting => "Waiting on you",
        }
    }
}

struct Seg {
    who: usize,
    phase: Phase,
    start: f32,
    end: f32,
    label: &'static str,
}

struct Hand {
    from: usize,
    to: usize,
    at: f32,
    label: &'static str,
}

const SEGS: [Seg; 17] = [
    Seg {
        who: 1,
        phase: Phase::Thinking,
        start: 0.6,
        end: 4.,
        label: "Planning the fix",
    },
    Seg {
        who: 1,
        phase: Phase::Tool,
        start: 4.,
        end: 8.,
        label: "search_code",
    },
    Seg {
        who: 1,
        phase: Phase::Thinking,
        start: 9.,
        end: 10.5,
        label: "Splitting the work",
    },
    Seg {
        who: 2,
        phase: Phase::Thinking,
        start: 9.,
        end: 11.5,
        label: "Reading the cart code",
    },
    Seg {
        who: 2,
        phase: Phase::Tool,
        start: 11.5,
        end: 15.,
        label: "read_file",
    },
    Seg {
        who: 2,
        phase: Phase::Thinking,
        start: 15.,
        end: 17.,
        label: "Finding the rounding error",
    },
    Seg {
        who: 2,
        phase: Phase::Tool,
        start: 17.,
        end: 22.5,
        label: "edit_file",
    },
    Seg {
        who: 3,
        phase: Phase::Tool,
        start: 23.5,
        end: 29.,
        label: "run_tests",
    },
    Seg {
        who: 4,
        phase: Phase::Thinking,
        start: 25.,
        end: 26.5,
        label: "Reading the diff",
    },
    Seg {
        who: 4,
        phase: Phase::Tool,
        start: 26.5,
        end: 29.5,
        label: "review_diff",
    },
    Seg {
        who: 3,
        phase: Phase::Thinking,
        start: 29.,
        end: 30.,
        label: "Reading the results",
    },
    Seg {
        who: 4,
        phase: Phase::Thinking,
        start: 29.5,
        end: 31.2,
        label: "Writing notes",
    },
    Seg {
        who: 1,
        phase: Phase::Thinking,
        start: 30.5,
        end: 33.,
        label: "Checking the change",
    },
    Seg {
        who: 1,
        phase: Phase::Waiting,
        start: 33.5,
        end: 39.5,
        label: "Approve the fix?",
    },
    Seg {
        who: 1,
        phase: Phase::Tool,
        start: 40.,
        end: 44.,
        label: "open_pull_request",
    },
    Seg {
        who: 5,
        phase: Phase::Thinking,
        start: 40.6,
        end: 41.6,
        label: "Reading the change",
    },
    Seg {
        who: 5,
        phase: Phase::Tool,
        start: 41.6,
        end: 43.6,
        label: "update_changelog",
    },
];

const HANDS: [Hand; 11] = [
    Hand {
        from: 0,
        to: 1,
        at: 0.2,
        label: "Fix the cart total bug",
    },
    Hand {
        from: 1,
        to: 2,
        at: 8.6,
        label: "Fix rounding in cart.ts",
    },
    Hand {
        from: 2,
        to: 3,
        at: 23.,
        label: "Run the cart tests",
    },
    Hand {
        from: 2,
        to: 4,
        at: 24.6,
        label: "Review the rounding fix",
    },
    Hand {
        from: 3,
        to: 1,
        at: 30.2,
        label: "All 48 tests pass",
    },
    Hand {
        from: 4,
        to: 1,
        at: 31.5,
        label: "Looks good, one nit",
    },
    Hand {
        from: 1,
        to: 0,
        at: 33.2,
        label: "Approve the fix?",
    },
    Hand {
        from: 0,
        to: 1,
        at: 39.6,
        label: "Approved",
    },
    Hand {
        from: 1,
        to: 5,
        at: 40.2,
        label: "Add it to the changelog",
    },
    Hand {
        from: 5,
        to: 1,
        at: 43.9,
        label: "Changelog updated",
    },
    Hand {
        from: 1,
        to: 0,
        at: 44.4,
        label: "Pull request #482 is ready",
    },
];

#[derive(Clone, Copy)]
pub(super) struct Geom {
    pub x0: f32,
    pub x1: f32,
    pub y: f32,
    pub base: f32,
    from: f32,
    to_y: Option<f32>,
    r_in: f32,
    r_out: f32,
    pub open: bool,
    drop: f32,
}

impl Default for Geom {
    fn default() -> Self {
        Self {
            x0: 0.,
            x1: 0.,
            y: 0.,
            base: 0.,
            from: 0.,
            to_y: None,
            r_in: 0.,
            r_out: 0.,
            open: false,
            drop: 1.,
        }
    }
}

#[derive(Clone)]
pub(super) struct SegView {
    pub index: usize,
    pub who: usize,
    pub phase: Phase,
    pub label: &'static str,
    pub start: f32,
    pub end: Option<f32>,
    pub moment: f32,
    pub color: u32,
    pub fade: f32,
    pub geom: Geom,
}

#[derive(Clone)]
pub(super) struct HandView {
    pub index: usize,
    pub from: usize,
    pub to: usize,
    pub at: f32,
    pub label: &'static str,
    pub x: f32,
    pub y0: f32,
    pub y1: f32,
    pub reveal: f32,
    pub color: u32,
    pub fade: f32,
}

#[derive(Clone)]
pub(super) struct Diagram {
    pub now: Option<f32>,
    pub extent: f32,
    pub plot: f32,
    pub segs: Vec<SegView>,
    pub hands: Vec<HandView>,
    pub ticks: Vec<f32>,
}

impl Diagram {
    pub(super) fn x(&self, t: f32) -> f32 {
        t.clamp(0., SPAN) / SPAN * self.plot
    }
}

pub(super) fn plot_h() -> f32 {
    NAMES.len() as f32 * PITCH
}

pub(super) fn actor_color(index: usize) -> u32 {
    if PERSON[index] {
        return INK;
    }
    let prior = PERSON[..index].iter().filter(|person| !**person).count();
    if prior == 0 {
        BLUE
    } else {
        PALETTE[prior - 1]
    }
}

pub(super) fn busy_secs(who: usize) -> f32 {
    SEGS.iter()
        .filter(|seg| seg.who == who && seg.phase != Phase::Waiting)
        .map(|seg| seg.end - seg.start)
        .sum()
}

pub(super) fn hue(color: u32) -> Hsla {
    rgba(color).into()
}

pub(super) fn mix(first: u32, second: u32, weight: f32) -> Hsla {
    let ch = |color: u32, shift: u32| ((color >> shift) & 255) as f32 / 255.;
    let (ar, ag, ab, aa) = (ch(first, 24), ch(first, 16), ch(first, 8), ch(first, 0));
    let (br, bg, bb, ba) = (ch(second, 24), ch(second, 16), ch(second, 8), ch(second, 0));
    let alpha = weight * aa + (1. - weight) * ba;
    if alpha <= 0.001 {
        return hue(0);
    }
    let blend = |a: f32, b: f32| (weight * aa * a + (1. - weight) * ba * b) / alpha;
    hue(pack(blend(ar, br), blend(ag, bg), blend(ab, bb), alpha))
}

fn pack(r: f32, g: f32, b: f32, a: f32) -> u32 {
    let u = |v: f32| (v.clamp(0., 1.) * 255.).round() as u32;
    (u(r) << 24) | (u(g) << 16) | (u(b) << 8) | u(a)
}

pub(super) fn ease_draw(t: f32) -> f32 {
    bez(t, 0.32, 0.72, 0.24, 1.)
}

pub(super) fn ease_io(t: f32) -> f32 {
    bez(t, 0.42, 0., 0.58, 1.)
}

pub(super) fn ease_css(t: f32) -> f32 {
    bez(t, 0.25, 0.1, 0.25, 1.)
}

fn ease_out(t: f32) -> f32 {
    let t = t.clamp(0., 1.);
    1. - (1. - t).powi(3)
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

struct Live {
    index: usize,
    end: Option<f32>,
}

fn moment(end: Option<f32>, start: f32, now: Option<f32>) -> f32 {
    end.unwrap_or(now.unwrap_or(start)).min(SPAN)
}

fn tick_step(plot: f32) -> f32 {
    const STEPS: [f32; 15] = [
        1., 2., 5., 10., 15., 30., 60., 120., 300., 600., 900., 1800., 3600., 7200., 14400.,
    ];
    STEPS
        .into_iter()
        .find(|step| SPAN / step * 90. <= plot.max(1.))
        .unwrap_or(14400.)
}

pub(super) fn layout(now: Option<f32>, plot: f32) -> Diagram {
    let live: Vec<Live> = SEGS
        .iter()
        .enumerate()
        .filter(|(_, seg)| now.map(|t| seg.start <= t).unwrap_or(true))
        .map(|(index, seg)| {
            let open = now.is_some_and(|t| seg.end > t);
            Live {
                index,
                end: if open { None } else { Some(seg.end) },
            }
        })
        .collect();
    let join = SPAN * 0.002;
    let mut geoms = vec![Geom::default(); live.len()];
    let mut rows: Vec<Vec<usize>> = vec![Vec::new(); NAMES.len()];
    for (i, item) in live.iter().enumerate() {
        rows[SEGS[item.index].who].push(i);
    }
    let fx = |t: f32| t.clamp(0., SPAN) / SPAN * plot;
    for row in &rows {
        for (ord, &gi) in row.iter().enumerate() {
            let seg = &SEGS[live[gi].index];
            let next = row.get(ord + 1).map(|&n| &live[n]);
            let m = moment(live[gi].end, seg.start, now);
            let cap = next.map(|item| m.min(SEGS[item.index].start)).unwrap_or(m);
            let x0 = fx(seg.start);
            let base = seg.who as f32 * PITCH + BASE_Y;
            geoms[gi] = Geom {
                x0,
                x1: fx(cap).max(x0 + 1.),
                y: seg.who as f32 * PITCH + seg.phase.y(),
                base,
                from: base,
                to_y: None,
                r_in: 0.,
                r_out: 0.,
                open: live[gi].end.is_none() && next.is_none(),
                drop: 1.,
            };
        }
        if let Some(now) = now {
            for (ord, &gi) in row.iter().enumerate() {
                let seg = &SEGS[live[gi].index];
                let from = if ord > 0 {
                    let prev = row[ord - 1];
                    let prev_seg = &SEGS[live[prev].index];
                    let prev_m = moment(live[prev].end, prev_seg.start, Some(now));
                    if prev_m >= seg.start - join {
                        geoms[prev].y
                    } else {
                        geoms[gi].base
                    }
                } else {
                    geoms[gi].base
                };
                let target = geoms[gi].y;
                geoms[gi].y = from + (target - from) * ease_out((now - seg.start) / RISE);
            }
        }
        for (ord, &gi) in row.iter().enumerate() {
            let seg = &SEGS[live[gi].index];
            let prev = if ord > 0 {
                let prev = row[ord - 1];
                let prev_seg = &SEGS[live[prev].index];
                let prev_m = moment(live[prev].end, prev_seg.start, now);
                if prev_m >= seg.start - join {
                    Some(prev)
                } else {
                    None
                }
            } else {
                None
            };
            let next = if !geoms[gi].open && ord + 1 < row.len() {
                let next = row[ord + 1];
                let m = moment(live[gi].end, seg.start, now);
                if m >= SEGS[live[next].index].start - join {
                    Some(next)
                } else {
                    None
                }
            } else {
                None
            };
            let from = prev.map(|i| geoms[i].y).unwrap_or(geoms[gi].base);
            let to_y = next.map(|i| geoms[i].y);
            let span = (geoms[gi].x1 - geoms[gi].x0).max(0.);
            let prev_span = prev
                .map(|i| geoms[i].x1 - geoms[i].x0)
                .unwrap_or(CORNER * 2.);
            let y = geoms[gi].y;
            let r_in = CORNER
                .min(span / 2.)
                .min(prev_span / 2.)
                .min((y - from).abs() / 2.)
                .max(0.);
            let r_out = if let Some(ty) = to_y {
                let next_span = geoms[next.unwrap()].x1 - geoms[next.unwrap()].x0;
                CORNER
                    .min(next_span / 2.)
                    .min(span / 2.)
                    .min((ty - y).abs() / 2.)
                    .max(0.)
            } else {
                CORNER
                    .min(span / 2.)
                    .min((geoms[gi].base - y).abs() / 2.)
                    .max(0.)
            };
            let drop = if now.is_none() || live[gi].end.is_none() {
                1.
            } else {
                ease_out((now.unwrap() - live[gi].end.unwrap()) / RISE)
            };
            geoms[gi].from = from;
            geoms[gi].to_y = to_y;
            geoms[gi].r_in = r_in;
            geoms[gi].r_out = r_out;
            geoms[gi].drop = drop;
        }
    }
    let segs = live
        .iter()
        .enumerate()
        .map(|(i, item)| {
            let seg = &SEGS[item.index];
            SegView {
                index: item.index,
                who: seg.who,
                phase: seg.phase,
                label: seg.label,
                start: seg.start,
                end: item.end,
                moment: moment(item.end, seg.start, now),
                color: if seg.phase == Phase::Waiting {
                    AMBER
                } else {
                    actor_color(seg.who)
                },
                fade: 1.,
                geom: geoms[i],
            }
        })
        .collect();
    let hands = HANDS
        .iter()
        .enumerate()
        .filter(|(_, hand)| now.map(|t| hand.at <= t).unwrap_or(true))
        .map(|(index, hand)| HandView {
            index,
            from: hand.from,
            to: hand.to,
            at: hand.at,
            label: hand.label,
            x: fx(hand.at),
            y0: hand.from as f32 * PITCH + BASE_Y,
            y1: hand.to as f32 * PITCH + BASE_Y,
            reveal: now
                .map(|t| ((t - hand.at) / HAND).clamp(0., 1.))
                .unwrap_or(1.),
            color: actor_color(hand.from),
            fade: 1.,
        })
        .collect();
    let step = tick_step(plot);
    let mut ticks = Vec::new();
    let mut t = 0.;
    while t <= SPAN + 1e-4 && ticks.len() < 200 {
        ticks.push(t);
        t += step;
    }
    let mut extent = 1_f32;
    for seg in &SEGS {
        extent = extent.max(seg.end);
    }
    for hand in &HANDS {
        extent = extent.max(hand.at);
    }
    Diagram {
        now,
        extent,
        plot,
        segs,
        hands,
        ticks,
    }
}

pub(super) fn paint_plot(
    bounds: Bounds<Pixels>,
    scene: &Diagram,
    clean: bool,
    window: &mut Window,
) {
    let origin = bounds.origin;
    let height = plot_h();
    let base_w = if clean { 1. } else { 1.5 };
    let line_w = if clean { 1.5 } else { 2. };
    let wire_w = if clean { 1. } else { 1.5 };
    let dash = if clean { (3., 3.) } else { (4., 3.) };
    for tick in &scene.ticks {
        if *tick <= 0. {
            continue;
        }
        paint(
            vline(origin, scene.x(*tick), 0., height + 4.),
            hue(GRID),
            window,
        );
    }
    for row in 0..NAMES.len() {
        let y = row as f32 * PITCH + BASE_Y;
        paint(hline(origin, scene.plot, y, base_w), hue(HAIRLINE), window);
    }
    for seg in &scene.segs {
        let area = signal_area(origin, &seg.geom);
        let fade = seg.fade;
        let color = hue(seg.color);
        if clean {
            paint(
                area,
                linear_gradient(
                    180.,
                    LinearColorStop {
                        color: color.opacity(0.2 * fade),
                        percentage: 0.,
                    },
                    LinearColorStop {
                        color: color.opacity(0.03 * fade),
                        percentage: 1.,
                    },
                ),
                window,
            );
        } else {
            paint(area, color.opacity(0.16 * fade), window);
        }
        let mut line = signal_line(origin, &seg.geom, line_w);
        if seg.phase == Phase::Waiting {
            line = line.dash_array(&[px(3.), px(3.)]);
        }
        paint(line, color.opacity(fade), window);
    }
    for hand in &scene.hands {
        if hand.reveal <= 0.01 {
            continue;
        }
        let y = hand.y0 + (hand.y1 - hand.y0) * hand.reveal;
        let mut wire = stroke(wire_w, false);
        wire.move_to(at(origin, hand.x, hand.y0));
        wire.line_to(at(origin, hand.x, y));
        paint(
            wire.dash_array(&[px(dash.0), px(dash.1)]),
            hue(hand.color).opacity(0.7 * hand.fade),
            window,
        );
    }
}

fn at(origin: Point<Pixels>, x: f32, y: f32) -> Point<Pixels> {
    point(origin.x + px(x), origin.y + px(y))
}

fn stroke(width: f32, round: bool) -> PathBuilder {
    let mut path = PathBuilder::stroke(px(width.max(0.6)));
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

fn hline(origin: Point<Pixels>, x1: f32, y: f32, width: f32) -> PathBuilder {
    let mut path = stroke(width, false);
    path.move_to(at(origin, 0., y));
    path.line_to(at(origin, x1, y));
    path
}

fn vline(origin: Point<Pixels>, x: f32, y0: f32, y1: f32) -> PathBuilder {
    let mut path = stroke(1., false);
    path.move_to(at(origin, x, y0));
    path.line_to(at(origin, x, y1));
    path
}

fn quad(
    path: &mut PathBuilder,
    origin: Point<Pixels>,
    x0: f32,
    y0: f32,
    cx: f32,
    cy: f32,
    x: f32,
    y: f32,
) {
    let c1x = x0 + (2. / 3.) * (cx - x0);
    let c1y = y0 + (2. / 3.) * (cy - y0);
    let c2x = x + (2. / 3.) * (cx - x);
    let c2y = y + (2. / 3.) * (cy - y);
    path.cubic_bezier_to(at(origin, x, y), at(origin, c1x, c1y), at(origin, c2x, c2y));
}

fn signal_line(origin: Point<Pixels>, g: &Geom, width: f32) -> PathBuilder {
    let mut path = stroke(width, true);
    let (x0, x1, y, from, base) = (g.x0, g.x1, g.y, g.from, g.base);
    if (from - y).abs() < 0.2 {
        path.move_to(at(origin, x0, y));
    } else if g.r_in < 0.2 {
        path.move_to(at(origin, x0, from));
        path.line_to(at(origin, x0, y));
    } else {
        let sign = (y - from).signum();
        path.move_to(at(origin, x0 - g.r_in, from));
        quad(
            &mut path,
            origin,
            x0 - g.r_in,
            from,
            x0,
            from,
            x0,
            from + sign * g.r_in,
        );
        path.line_to(at(origin, x0, y - sign * g.r_in));
        quad(
            &mut path,
            origin,
            x0,
            y - sign * g.r_in,
            x0,
            y,
            x0 + g.r_in,
            y,
        );
    }
    if g.open {
        path.line_to(at(origin, x1, y));
    } else if g.to_y.is_none() {
        if g.drop < 0.999 && g.r_out >= 0.2 {
            path.line_to(at(origin, x1 - g.r_out, y));
            quad(&mut path, origin, x1 - g.r_out, y, x1, y, x1, y + g.r_out);
            let end = (y + g.r_out).max(y + (base - y) * g.drop);
            path.line_to(at(origin, x1, end));
        } else if g.drop < 0.999 {
            path.line_to(at(origin, x1, y + (base - y) * g.drop));
        } else if g.r_out < 0.2 {
            path.line_to(at(origin, x1, y));
            path.line_to(at(origin, x1, base));
        } else {
            path.line_to(at(origin, x1 - g.r_out, y));
            quad(&mut path, origin, x1 - g.r_out, y, x1, y, x1, y + g.r_out);
            path.line_to(at(origin, x1, base - g.r_out));
            quad(
                &mut path,
                origin,
                x1,
                base - g.r_out,
                x1,
                base,
                x1 + g.r_out,
                base,
            );
        }
    } else {
        let same = g.to_y.is_some_and(|ty| (ty - y).abs() < 0.2);
        path.line_to(at(origin, x1 - if same { 0. } else { g.r_out }, y));
    }
    path
}

fn signal_area(origin: Point<Pixels>, g: &Geom) -> PathBuilder {
    let mut path = PathBuilder::fill();
    let l = if (g.from - g.y).abs() < 0.2 {
        0.
    } else {
        g.r_in
    };
    let u = if g.open || g.to_y.is_some_and(|ty| ty <= g.y + 0.2) {
        0.
    } else {
        g.r_out
    };
    path.move_to(at(origin, g.x0, g.base));
    if l < 0.2 {
        path.line_to(at(origin, g.x0, g.y));
    } else {
        path.line_to(at(origin, g.x0, g.y + l));
        quad(&mut path, origin, g.x0, g.y + l, g.x0, g.y, g.x0 + l, g.y);
    }
    if u < 0.2 {
        path.line_to(at(origin, g.x1, g.y));
    } else {
        path.line_to(at(origin, g.x1 - u, g.y));
        quad(&mut path, origin, g.x1 - u, g.y, g.x1, g.y, g.x1, g.y + u);
    }
    path.line_to(at(origin, g.x1, g.base));
    path.close();
    path
}

fn paint(path: PathBuilder, color: impl Into<Background>, window: &mut Window) {
    if let Ok(path) = path.build() {
        window.paint_path(path, color);
    }
}
