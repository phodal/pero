//! Lines, marks, and logos for the Agent State Machine preview.
//!
//! Node positions are the affectUI layout at a 786px track (column pitch 196).

use std::time::Duration;

use gpui_kit::prelude::*;
use gpui_kit::*;

use super::agent_state_machine::{
    clock, grouped, nums, spent, text_w, tile, AgentStateMachineState, Kind, Open, Skin, DETAIL,
    LABEL, STATES,
};
use super::gallery::Gallery;

pub(super) const TRACK_W: f32 = 786.;
pub(super) const TRACK_H: f32 = 376.;
pub(super) const CARD_W: f32 = 150.;
pub(super) const CARD_H: f32 = 58.;

pub(super) const NODES: [(f32, f32); 10] = [
    (44., 64.),
    (44., 180.),
    (240., 64.),
    (240., 180.),
    (240., 296.),
    (436., 64.),
    (436., 180.),
    (436., 296.),
    (632., 64.),
    (632., 180.),
];

/// (from, to) in transition order. State indexes match the preview nodes.
pub(super) const LINK: [(u8, u8); 16] = [
    (0, 1),
    (1, 0),
    (0, 2),
    (2, 2),
    (2, 5),
    (5, 0),
    (0, 3),
    (3, 2),
    (0, 4),
    (4, 5),
    (5, 6),
    (6, 7),
    (7, 6),
    (6, 8),
    (5, 8),
    (8, 9),
];

#[derive(Clone, Copy)]
enum Shape {
    Flat {
        x0: f32,
        x1: f32,
        y: f32,
    },
    Vert {
        x: f32,
        y0: f32,
        y1: f32,
    },
    Elbow {
        x0: f32,
        y0: f32,
        x1: f32,
        y1: f32,
        rail: f32,
    },
    Loop {
        right: f32,
        left: f32,
        y: f32,
        top: f32,
        end: f32,
    },
    Over {
        x0: f32,
        y0: f32,
        x1: f32,
        y1: f32,
        rail: f32,
    },
}

#[derive(Clone, Copy)]
pub(super) struct Wire {
    pub from: u8,
    pub to: u8,
    pub way: u8,
    pub dot: (f32, f32),
    pub chip: (f32, f32),
    pub len: f32,
    shape: Shape,
    head: (f32, f32, u8),
}

#[derive(Clone, Copy)]
pub(super) struct Board {
    pub wires: [Wire; 16],
}

pub(super) fn layout() -> Board {
    let mut wires = WIRES;
    for wire in &mut wires {
        wire.len = poly_len(&samples(&cmds(wire.shape)));
    }
    Board { wires }
}

#[derive(Clone, Copy)]
pub(super) struct EdgePaint {
    pub color: Hsla,
    pub head: f32,
    pub reveal: f32,
    pub light: f32,
    pub fade: f32,
}

#[derive(Clone, Copy)]
pub(super) struct StartPaint {
    pub line: Hsla,
    pub dot: Hsla,
    pub reveal: f32,
    pub head: f32,
}

pub(super) fn paint_scene(
    bounds: Bounds<Pixels>,
    board: &Board,
    ink: &[EdgePaint; 16],
    start: StartPaint,
    window: &mut Window,
) {
    let origin = bounds.origin;
    paint_start(origin, start, window);
    for (wire, paint) in board.wires.iter().zip(ink.iter()) {
        let cmds = cmds(wire.shape);
        paint_cmds(origin, &cmds, paint.color, paint.reveal, wire.len, window);
        if paint.head > 0.02 {
            arrow(origin, wire.head, paint.color.opacity(paint.head), window);
        }
        if paint.light >= 0. {
            comet(
                origin,
                &samples(&cmds),
                wire.len,
                paint.light,
                paint.fade,
                window,
            );
        }
    }
}

pub(super) fn hue(color: u32) -> Hsla {
    rgba(color).into()
}

pub(super) fn ease_ui(clean: bool, t: f32) -> f32 {
    if clean {
        bez(t, 0.32, 0.72, 0.24, 1.)
    } else {
        bez(t, 0.22, 1., 0.36, 1.)
    }
}

pub(super) fn ease_css(t: f32) -> f32 {
    bez(t, 0.25, 0.1, 0.25, 1.)
}

pub(super) fn ease_io(t: f32) -> f32 {
    bez(t, 0.42, 0., 0.58, 1.)
}

pub(super) fn ease_light(t: f32) -> f32 {
    bez(t, 0.45, 0., 0.3, 1.)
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

#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) enum Logo {
    Claude,
    Notion,
    GitHub,
    Linear,
    Slack,
}

pub(super) fn logo(kind: Logo, size: f32, ink: Hsla) -> AnyElement {
    canvas(
        move |_, _, _| {},
        move |bounds, _, window, _| paint_logo(kind, ink, bounds, window),
    )
    .size(px(size))
    .flex_shrink_0()
    .into_any_element()
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) enum Mark {
    Normal,
    Waiting,
    Error,
    Final,
}

pub(super) fn glyph(mark: Mark, live: bool, color: Hsla) -> AnyElement {
    canvas(
        move |_, _, _| {},
        move |bounds, _, window, _| {
            let s = bounds.size.width.as_f32() / 24.;
            let ox = bounds.origin.x.as_f32();
            let oy = bounds.origin.y.as_f32();
            let at = |x: f32, y: f32| point(px(ox + x * s), px(oy + y * s));
            match mark {
                Mark::Final => {
                    ring(window, &at, 12., 12., 9., 2. * s, color);
                    let mut dot = PathBuilder::fill();
                    disk(&mut dot, &at, 12., 12., if live { 5. } else { 4. });
                    fill(dot, color, window);
                }
                Mark::Waiting => {
                    ring(window, &at, 12., 12., 8.5, 2. * s, color);
                    let mut pen = stroke(2. * s, LineCap::Round);
                    pen.move_to(at(12., 7.5));
                    pen.line_to(at(12., 12.));
                    pen.line_to(at(15., 14.));
                    fill(pen, color, window);
                }
                Mark::Error => {
                    ring(window, &at, 12., 12., 8.5, 2. * s, color);
                    let mut pen = stroke(2. * s, LineCap::Round);
                    pen.move_to(at(9.5, 9.5));
                    pen.line_to(at(14.5, 14.5));
                    pen.move_to(at(14.5, 9.5));
                    pen.line_to(at(9.5, 14.5));
                    fill(pen, color, window);
                }
                Mark::Normal => ring(window, &at, 12., 12., 6., 2.2 * s, color),
            }
        },
    )
    .size(px(12.))
    .flex_shrink_0()
    .into_any_element()
}

pub(super) fn icon_x(color: Hsla) -> AnyElement {
    icon(color, 2., |pen, at| {
        pen.move_to(at(6., 6.));
        pen.line_to(at(18., 18.));
        pen.move_to(at(18., 6.));
        pen.line_to(at(6., 18.));
    })
}

pub(super) fn icon_to(color: Hsla) -> AnyElement {
    icon(color, 1.8, |pen, at| {
        pen.move_to(at(5., 12.));
        pen.line_to(at(19., 12.));
        pen.move_to(at(14., 7.));
        pen.line_to(at(19., 12.));
        pen.line_to(at(14., 17.));
    })
}

fn icon(
    color: Hsla,
    width: f32,
    draw: impl Fn(&mut PathBuilder, &dyn Fn(f32, f32) -> Point<Pixels>) + 'static,
) -> AnyElement {
    canvas(
        move |_, _, _| {},
        move |bounds, _, window, _| {
            let s = bounds.size.width.as_f32() / 24.;
            let ox = bounds.origin.x.as_f32();
            let oy = bounds.origin.y.as_f32();
            let at = |x: f32, y: f32| point(px(ox + x * s), px(oy + y * s));
            let mut pen = stroke(width * s, LineCap::Round);
            draw(&mut pen, &at);
            fill(pen, color, window);
        },
    )
    .size(px(12.))
    .flex_shrink_0()
    .into_any_element()
}

const WIRES: [Wire; 16] = [
    Wire {
        from: 0,
        to: 1,
        way: 0,
        dot: (137., 122.),
        chip: (137., 150.5),
        len: 0.,
        shape: Shape::Vert {
            x: 137.,
            y0: 122.,
            y1: 173.,
        },
        head: (137., 179., 1),
    },
    Wire {
        from: 1,
        to: 0,
        way: 0,
        dot: (101., 180.),
        chip: (101., 151.5),
        len: 0.,
        shape: Shape::Vert {
            x: 101.,
            y0: 180.,
            y1: 129.,
        },
        head: (101., 123., 2),
    },
    Wire {
        from: 0,
        to: 2,
        way: 0,
        dot: (194., 93.),
        chip: (216.5, 93.),
        len: 0.,
        shape: Shape::Flat {
            x0: 194.,
            x1: 233.,
            y: 93.,
        },
        head: (239., 93., 0),
    },
    Wire {
        from: 2,
        to: 2,
        way: 2,
        dot: (342., 64.),
        chip: (315., 44.),
        len: 0.,
        shape: Shape::Loop {
            right: 342.,
            left: 288.,
            y: 64.,
            top: 44.,
            end: 57.,
        },
        head: (288., 63.5, 1),
    },
    Wire {
        from: 2,
        to: 5,
        way: 0,
        dot: (390., 93.),
        chip: (412.5, 93.),
        len: 0.,
        shape: Shape::Flat {
            x0: 390.,
            x1: 429.,
            y: 93.,
        },
        head: (435., 93., 0),
    },
    Wire {
        from: 5,
        to: 0,
        way: 1,
        dot: (497., 64.),
        chip: (315., 16.),
        len: 0.,
        shape: Shape::Over {
            x0: 497.,
            y0: 64.,
            x1: 133.,
            y1: 57.,
            rail: 16.,
        },
        head: (133., 63., 1),
    },
    Wire {
        from: 0,
        to: 3,
        way: 0,
        dot: (194., 93.),
        chip: (217., 151.),
        len: 0.,
        shape: Shape::Elbow {
            x0: 194.,
            y0: 93.,
            x1: 233.,
            y1: 209.,
            rail: 217.,
        },
        head: (239., 209., 0),
    },
    Wire {
        from: 3,
        to: 2,
        way: 0,
        dot: (297., 180.),
        chip: (297., 151.5),
        len: 0.,
        shape: Shape::Vert {
            x: 297.,
            y0: 180.,
            y1: 129.,
        },
        head: (297., 123., 2),
    },
    Wire {
        from: 0,
        to: 4,
        way: 0,
        dot: (194., 93.),
        chip: (217., 209.),
        len: 0.,
        shape: Shape::Elbow {
            x0: 194.,
            y0: 93.,
            x1: 233.,
            y1: 325.,
            rail: 217.,
        },
        head: (239., 325., 0),
    },
    Wire {
        from: 4,
        to: 5,
        way: 0,
        dot: (390., 325.),
        chip: (413., 209.),
        len: 0.,
        shape: Shape::Elbow {
            x0: 390.,
            y0: 325.,
            x1: 429.,
            y1: 93.,
            rail: 413.,
        },
        head: (435., 93., 0),
    },
    Wire {
        from: 5,
        to: 6,
        way: 0,
        dot: (529., 122.),
        chip: (529., 150.5),
        len: 0.,
        shape: Shape::Vert {
            x: 529.,
            y0: 122.,
            y1: 173.,
        },
        head: (529., 179., 1),
    },
    Wire {
        from: 6,
        to: 7,
        way: 0,
        dot: (529., 238.),
        chip: (529., 266.5),
        len: 0.,
        shape: Shape::Vert {
            x: 529.,
            y0: 238.,
            y1: 289.,
        },
        head: (529., 295., 1),
    },
    Wire {
        from: 7,
        to: 6,
        way: 0,
        dot: (493., 296.),
        chip: (493., 267.5),
        len: 0.,
        shape: Shape::Vert {
            x: 493.,
            y0: 296.,
            y1: 245.,
        },
        head: (493., 239., 2),
    },
    Wire {
        from: 6,
        to: 8,
        way: 0,
        dot: (586., 209.),
        chip: (609., 151.),
        len: 0.,
        shape: Shape::Elbow {
            x0: 586.,
            y0: 209.,
            x1: 625.,
            y1: 93.,
            rail: 609.,
        },
        head: (631., 93., 0),
    },
    Wire {
        from: 5,
        to: 8,
        way: 0,
        dot: (586., 93.),
        chip: (608.5, 93.),
        len: 0.,
        shape: Shape::Flat {
            x0: 586.,
            x1: 625.,
            y: 93.,
        },
        head: (631., 93., 0),
    },
    Wire {
        from: 8,
        to: 9,
        way: 0,
        dot: (725., 122.),
        chip: (725., 150.5),
        len: 0.,
        shape: Shape::Vert {
            x: 725.,
            y0: 122.,
            y1: 173.,
        },
        head: (725., 179., 1),
    },
];

enum Cmd {
    Move(f32, f32),
    Line(f32, f32),
    Quad(f32, f32, f32, f32),
}

fn cmds(shape: Shape) -> Vec<Cmd> {
    match shape {
        Shape::Flat { x0, x1, y } => vec![Cmd::Move(x0, y), Cmd::Line(x1, y)],
        Shape::Vert { x, y0, y1 } => vec![Cmd::Move(x, y0), Cmd::Line(x, y1)],
        Shape::Elbow {
            x0,
            y0,
            x1,
            y1,
            rail,
        } => {
            let sign = if y1 > y0 { 1. } else { -1. };
            vec![
                Cmd::Move(x0, y0),
                Cmd::Line(rail - 4., y0),
                Cmd::Quad(rail, y0, rail, y0 + sign * 4.),
                Cmd::Line(rail, y1 - sign * 4.),
                Cmd::Quad(rail, y1, rail + 4., y1),
                Cmd::Line(x1, y1),
            ]
        }
        Shape::Loop {
            right,
            left,
            y,
            top,
            end,
        } => vec![
            Cmd::Move(right, y),
            Cmd::Line(right, top + 4.),
            Cmd::Quad(right, top, right - 4., top),
            Cmd::Line(left + 4., top),
            Cmd::Quad(left, top, left, top + 4.),
            Cmd::Line(left, end),
        ],
        Shape::Over {
            x0,
            y0,
            x1,
            y1,
            rail,
        } => vec![
            Cmd::Move(x0, y0),
            Cmd::Line(x0, rail + 4.),
            Cmd::Quad(x0, rail, x0 - 4., rail),
            Cmd::Line(x1 + 4., rail),
            Cmd::Quad(x1, rail, x1, rail + 4.),
            Cmd::Line(x1, y1),
        ],
    }
}

fn samples(cmds: &[Cmd]) -> Vec<(f32, f32)> {
    let mut pts = Vec::new();
    let mut x = 0.;
    let mut y = 0.;
    for cmd in cmds {
        match *cmd {
            Cmd::Move(nx, ny) | Cmd::Line(nx, ny) => {
                x = nx;
                y = ny;
                pts.push((x, y));
            }
            Cmd::Quad(cx, cy, nx, ny) => {
                push_quad(&mut pts, x, y, cx, cy, nx, ny);
                x = nx;
                y = ny;
            }
        }
    }
    pts
}

fn push_quad(pts: &mut Vec<(f32, f32)>, x0: f32, y0: f32, cx: f32, cy: f32, x1: f32, y1: f32) {
    let c1x = x0 + (cx - x0) * 2. / 3.;
    let c1y = y0 + (cy - y0) * 2. / 3.;
    let c2x = x1 + (cx - x1) * 2. / 3.;
    let c2y = y1 + (cy - y1) * 2. / 3.;
    for i in 1..=8 {
        let t = i as f32 / 8.;
        let u = 1. - t;
        pts.push((
            u * u * u * x0 + 3. * u * u * t * c1x + 3. * u * t * t * c2x + t * t * t * x1,
            u * u * u * y0 + 3. * u * u * t * c1y + 3. * u * t * t * c2y + t * t * t * y1,
        ));
    }
}

fn poly_len(pts: &[(f32, f32)]) -> f32 {
    pts.windows(2)
        .map(|w| {
            let (dx, dy) = (w[1].0 - w[0].0, w[1].1 - w[0].1);
            (dx * dx + dy * dy).sqrt()
        })
        .sum()
}

fn paint_cmds(
    origin: Point<Pixels>,
    cmds: &[Cmd],
    color: Hsla,
    reveal: f32,
    len: f32,
    window: &mut Window,
) {
    let dashed = reveal < 0.;
    if !dashed && reveal < 0.02 {
        return;
    }
    let dash = if dashed {
        Some((3., 4.))
    } else if reveal < 0.999 {
        let shown = (len * reveal).max(0.4);
        Some((shown, len + 24.))
    } else {
        None
    };
    let mut path = stroke(1.5, LineCap::Round);
    if let Some((a, b)) = dash {
        path = path.dash_array(&[px(a), px(b)]);
    }
    let mut x = 0.;
    let mut y = 0.;
    let at = |x: f32, y: f32| point(origin.x + px(x), origin.y + px(y));
    for cmd in cmds {
        match *cmd {
            Cmd::Move(nx, ny) => {
                path.move_to(at(nx, ny));
                x = nx;
                y = ny;
            }
            Cmd::Line(nx, ny) => {
                path.line_to(at(nx, ny));
                x = nx;
                y = ny;
            }
            Cmd::Quad(cx, cy, nx, ny) => {
                let c1x = x + (cx - x) * 2. / 3.;
                let c1y = y + (cy - y) * 2. / 3.;
                let c2x = nx + (cx - nx) * 2. / 3.;
                let c2y = ny + (cy - ny) * 2. / 3.;
                path.cubic_bezier_to(at(nx, ny), at(c1x, c1y), at(c2x, c2y));
                x = nx;
                y = ny;
            }
        }
    }
    fill(path, color, window);
}

fn paint_start(origin: Point<Pixels>, start: StartPaint, window: &mut Window) {
    let at = |x: f32, y: f32| point(origin.x + px(x), origin.y + px(y));
    let mut dot = PathBuilder::fill();
    disk(&mut dot, &at, 8., 93., 6.);
    fill(dot, start.dot, window);
    if start.reveal >= 0.02 {
        let end = 14. + (37. - 14.) * start.reveal.min(1.);
        let mut path = stroke(1.5, LineCap::Round);
        if start.reveal < 0.999 {
            path = path.dash_array(&[px((end - 14.).max(0.4)), px(40.)]);
        }
        path.move_to(at(14., 93.));
        path.line_to(at(end, 93.));
        fill(path, start.line, window);
    }
    if start.head > 0.02 {
        arrow(
            origin,
            (43., 93., 0),
            start.line.opacity(start.head),
            window,
        );
    }
}

fn arrow(origin: Point<Pixels>, head: (f32, f32, u8), color: Hsla, window: &mut Window) {
    let (x, y, dir) = head;
    let (b, c) = match dir {
        0 => ((x - 7., y - 4.), (x - 7., y + 4.)),
        1 => ((x - 4., y - 7.), (x + 4., y - 7.)),
        _ => ((x - 4., y + 7.), (x + 4., y + 7.)),
    };
    let at = |p: (f32, f32)| point(origin.x + px(p.0), origin.y + px(p.1));
    let mut path = PathBuilder::fill();
    path.move_to(at((x, y)));
    path.line_to(at(b));
    path.line_to(at(c));
    path.close();
    fill(path, color, window);
}

fn comet(
    origin: Point<Pixels>,
    pts: &[(f32, f32)],
    len: f32,
    travel: f32,
    fade: f32,
    window: &mut Window,
) {
    if pts.len() < 2 || len < 1. {
        return;
    }
    let head = travel.clamp(0., 1.) * (len + 56.);
    let tail = head - 56.;
    let agent = hue(0x0060e2c7);
    let mut acc = 0.;
    for pair in pts.windows(2) {
        let (dx, dy) = (pair[1].0 - pair[0].0, pair[1].1 - pair[0].1);
        let dist = (dx * dx + dy * dy).sqrt();
        if dist < 0.2 {
            acc += dist;
            continue;
        }
        let a0 = acc;
        let a1 = acc + dist;
        let lo = a0.max(tail).max(0.);
        let hi = a1.min(head).min(len);
        if hi > lo + 0.4 {
            let t0 = (lo - a0) / dist;
            let t1 = (hi - a0) / dist;
            let p0 = (pair[0].0 + dx * t0, pair[0].1 + dy * t0);
            let p1 = (pair[0].0 + dx * t1, pair[0].1 + dy * t1);
            let along = (((lo + hi) * 0.5 - tail) / 56.).clamp(0., 1.);
            let alpha = fade * (0.08 + 0.7 * along * along);
            let mut glow = stroke(3.2, LineCap::Butt);
            let mut core = stroke(1.5, LineCap::Butt);
            let a = point(origin.x + px(p0.0), origin.y + px(p0.1));
            let b = point(origin.x + px(p1.0), origin.y + px(p1.1));
            glow.move_to(a);
            glow.line_to(b);
            core.move_to(a);
            core.line_to(b);
            fill(glow, agent.opacity(alpha * 0.45), window);
            fill(core, agent.opacity(alpha), window);
        }
        acc = a1;
    }
}

fn paint_logo(kind: Logo, ink: Hsla, bounds: Bounds<Pixels>, window: &mut Window) {
    let ox = bounds.origin.x.as_f32();
    let oy = bounds.origin.y.as_f32();
    let s = bounds.size.width.as_f32() / 24.;
    let at = |x: f32, y: f32| point(px(ox + x * s), px(oy + y * s));
    match kind {
        Logo::Claude => {
            let mut path = PathBuilder::fill();
            path.move_to(at(12., 1.6));
            path.cubic_bezier_to(at(14.2, 9.2), at(13.4, 4.2), at(15.6, 6.4));
            path.cubic_bezier_to(at(22.4, 12.), at(18.2, 8.6), at(21.2, 10.4));
            path.cubic_bezier_to(at(14.2, 14.8), at(18.6, 12.6), at(16.2, 15.4));
            path.cubic_bezier_to(at(12., 22.4), at(15.4, 17.6), at(13.6, 20.2));
            path.cubic_bezier_to(at(9.8, 14.8), at(10.6, 19.8), at(8.8, 17.4));
            path.cubic_bezier_to(at(1.6, 12.), at(6.2, 15.6), at(3.2, 13.8));
            path.cubic_bezier_to(at(9.8, 9.2), at(5.4, 11.2), at(7.6, 8.4));
            path.cubic_bezier_to(at(12., 1.6), at(8.4, 6.6), at(10.4, 3.8));
            path.close();
            fill(path, hue(0xd97757ff), window);
        }
        Logo::Notion => {
            let mut pen = stroke(1.7 * s, LineCap::Round);
            pen.move_to(at(7., 3.2));
            pen.line_to(at(7., 20.6));
            pen.move_to(at(17., 3.4));
            pen.line_to(at(17., 20.8));
            pen.move_to(at(7.2, 4.2));
            pen.line_to(at(16.6, 20.2));
            fill(pen, ink, window);
        }
        Logo::GitHub => {
            let mut path = PathBuilder::fill();
            disk(&mut path, &at, 12., 13.2, 6.4);
            disk(&mut path, &at, 8.3, 7.2, 2.15);
            disk(&mut path, &at, 15.7, 7.2, 2.15);
            fill(path, ink, window);
        }
        Logo::Linear => {
            let mut path = PathBuilder::fill();
            disk(&mut path, &at, 12., 12., 9.);
            fill(path, hue(0x5e6ad2ff), window);
            let mut cut = PathBuilder::fill();
            cut.move_to(at(12., 12.));
            cut.line_to(at(20.2, 4.6));
            cut.line_to(at(20.6, 12.));
            cut.close();
            fill(cut, hue(0xffffffff), window);
        }
        Logo::Slack => {
            slack_pill(window, &at, 1.2, 7.6, 10.2, 4.4, hue(0x36c5f0ff));
            slack_pill(window, &at, 6.6, 1.2, 4.4, 10.6, hue(0x36c5f0ff));
            slack_pill(window, &at, 12.6, 1.2, 4.4, 10.6, hue(0x2eb67dff));
            slack_pill(window, &at, 12.6, 7.6, 10.2, 4.4, hue(0x2eb67dff));
            slack_pill(window, &at, 1.2, 12., 10.2, 4.4, hue(0xe01e5aff));
            slack_pill(window, &at, 6.6, 12., 4.4, 10.6, hue(0xe01e5aff));
            slack_pill(window, &at, 12.6, 12., 10.2, 4.4, hue(0xecb22eff));
            slack_pill(window, &at, 12.6, 12., 4.4, 10.6, hue(0xecb22eff));
        }
    }
}

fn slack_pill(
    window: &mut Window,
    at: &impl Fn(f32, f32) -> Point<Pixels>,
    x: f32,
    y: f32,
    w: f32,
    h: f32,
    color: Hsla,
) {
    let mut path = PathBuilder::fill();
    let r = 2.2_f32.min(w * 0.5).min(h * 0.5);
    let k = r * 0.5522848;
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
    fill(path, color, window);
}

fn ring(
    window: &mut Window,
    at: &impl Fn(f32, f32) -> Point<Pixels>,
    cx: f32,
    cy: f32,
    r: f32,
    width: f32,
    color: Hsla,
) {
    let mut path = stroke(width, LineCap::Butt);
    disk(&mut path, at, cx, cy, r);
    fill(path, color, window);
}

fn disk(path: &mut PathBuilder, at: &impl Fn(f32, f32) -> Point<Pixels>, cx: f32, cy: f32, r: f32) {
    let k = r * 0.5522848;
    path.move_to(at(cx + r, cy));
    path.cubic_bezier_to(at(cx, cy + r), at(cx + r, cy + k), at(cx + k, cy + r));
    path.cubic_bezier_to(at(cx - r, cy), at(cx - k, cy + r), at(cx - r, cy + k));
    path.cubic_bezier_to(at(cx, cy - r), at(cx - r, cy - k), at(cx - k, cy - r));
    path.cubic_bezier_to(at(cx + r, cy), at(cx + k, cy - r), at(cx + r, cy - k));
    path.close();
}

fn stroke(width: f32, cap: LineCap) -> PathBuilder {
    let mut path = PathBuilder::stroke(px(width));
    if let PathStyle::Stroke(opt) = &mut path.style {
        opt.line_cap = cap;
        opt.line_join = LineJoin::Round;
    }
    path
}

fn fill(path: PathBuilder, color: Hsla, window: &mut Window) {
    if let Ok(path) = path.build() {
        window.paint_path(path, color);
    }
}

// Inspector for one state or one edge.
pub(super) struct PopAt {
    pub(super) left: f32,
    pub(super) top: f32,
    pub(super) above: bool,
    pub(super) extra: f32,
}

pub(super) fn pop_at(
    state: &AgentStateMachineState,
    scene: &Board,
    tally: &[u32; 16],
    clean: bool,
) -> Option<PopAt> {
    let (ax, ay, aw, ah, ph) = match state.open {
        Open::State(id) => {
            let (x, y) = NODES[id as usize];
            (x, y, CARD_W, CARD_H, state_pop_h(id, clean))
        }
        Open::Edge(id) => {
            let wire = scene.wires[id as usize];
            let w = 10. + text_w(&format!("{}×", grouped(tally[id as usize])), 11.);
            (
                wire.chip.0 - w * 0.5,
                wire.chip.1 - 9.,
                w,
                18.,
                edge_pop_h(id),
            )
        }
        Open::None => return None,
    };
    let left = (ax + aw * 0.5 - 128.).clamp(0., TRACK_W - 256.);
    let below = ay + ah + 8.;
    let above = ay - 8. - ph;
    if below + ph > TRACK_H && above >= 4. {
        Some(PopAt {
            left,
            top: above,
            above: true,
            extra: 0.,
        })
    } else {
        Some(PopAt {
            left,
            top: below,
            above: false,
            extra: (below + ph - TRACK_H).max(0.) + 8.,
        })
    }
}

fn state_pop_h(id: u8, clean: bool) -> f32 {
    let node = &STATES[id as usize];
    let mut h = if clean { 21. } else { 25. };
    h += 20. + 8. + 18.;
    if !node.blurb.is_empty() {
        h += 8. + 34.;
    }
    if !node.tools.is_empty() {
        h += 8. + node.tools.len() as f32 * 22.;
    }
    h += 44.;
    let exits = LINK.iter().filter(|link| link.0 == id).count();
    if exits > 0 {
        h += 8. + exits as f32 * 20.;
    } else if node.kind == Kind::Final {
        h += 24.;
    }
    if node.kind == Kind::Waiting {
        h += 44.;
    }
    h + 12.
}

fn edge_pop_h(id: u8) -> f32 {
    let mut h = 21. + 20. + 8. + 18. + 8. + 16. + 44.;
    if !DETAIL[id as usize].is_empty() {
        h += 36.;
    }
    h
}

pub(super) fn popover(
    state: &AgentStateMachineState,
    skin: &Skin,
    scene: &Board,
    tally: &[u32; 16],
    seen: &[u32; 10],
    cur: u8,
    at: PopAt,
    cx: &mut Context<Gallery>,
) -> AnyElement {
    let body = match state.open {
        Open::State(id) => state_pop(state, skin, id, cur, seen, tally, cx),
        Open::Edge(id) => edge_pop(skin, scene, id, tally, cx),
        Open::None => return div().into_any_element(),
    };
    let clean = skin.clean;
    let left = at.left;
    let top = at.top;
    let above = at.above;
    let n = state.open_n;
    div()
        .id(format!("asm-card-{n}"))
        .on_click(cx.listener(|_, _, _, cx| cx.stop_propagation()))
        .absolute()
        .w(px(256.))
        .pt(px(if clean { 10. } else { 12. }))
        .px(px(if clean { 10. } else { 12. }))
        .pb(px(if clean { 11. } else { 13. }))
        .rounded(px(skin.pop_r))
        .bg(hue(0xffffffff))
        .shadow(skin.pop.clone())
        .flex()
        .flex_col()
        .gap(px(8.))
        .text_size(px(12.))
        .line_height(px(16.))
        .text_color(skin.text)
        .child(body)
        .with_animation(
            format!("asm-pop-{n}"),
            Animation::new(Duration::from_millis(180)).with_easing(move |t| ease_ui(clean, t)),
            move |el, t| {
                let w = 256. * (0.98 + 0.02 * t);
                let dy = if above { 3. * (1. - t) } else { -3. * (1. - t) };
                el.left(px(left + (256. - w) / 2.))
                    .top(px(top + dy))
                    .w(px(w))
                    .opacity(t)
            },
        )
        .into_any_element()
}

fn state_pop(
    state: &AgentStateMachineState,
    skin: &Skin,
    id: u8,
    cur: u8,
    seen: &[u32; 10],
    tally: &[u32; 16],
    cx: &mut Context<Gallery>,
) -> AnyElement {
    let node = &STATES[id as usize];
    let now = cur == id;
    let (bg, fg) = kind_colors(node.kind, skin);
    let mut body = div()
        .flex()
        .flex_col()
        .gap(px(8.))
        .child(
            div()
                .flex()
                .items_center()
                .gap(px(4.))
                .min_h(px(20.))
                .child(pill(kind_word(node.kind), bg, fg, skin))
                .when(now, |row| {
                    row.child(pill("Now", skin.run_bg, skin.run_fg, skin))
                })
                .child(close_btn(skin, cx)),
        )
        .child(
            div()
                .text_size(px(13.))
                .line_height(px(18.))
                .font_weight(skin.heading)
                .text_color(skin.strong)
                .child(node.label),
        );
    if !node.blurb.is_empty() {
        body = body.child(div().whitespace_normal().child(node.blurb));
    }
    if !node.tools.is_empty() {
        let mut list = div().flex().flex_col().gap(px(4.));
        for tool in node.tools {
            list = list.child(
                div()
                    .flex()
                    .items_center()
                    .gap(px(6.))
                    .min_w(px(0.))
                    .text_color(skin.ink)
                    .child(tile(tool.logo, skin.strong, skin))
                    .child(
                        div()
                            .min_w(px(0.))
                            .overflow_hidden()
                            .text_ellipsis()
                            .whitespace_nowrap()
                            .child(tool.name),
                    ),
            );
        }
        body = body.child(list);
    }
    let time = spent(id as usize, seen[id as usize])
        .map(clock)
        .unwrap_or_else(|| "–".to_string());
    let entered = if seen[id as usize] == 0 {
        "Not yet".to_string()
    } else {
        format!("{}×", grouped(seen[id as usize]))
    };
    body = body.child(
        div()
            .pt(px(8.))
            .border_t(px(0.5))
            .border_color(skin.line)
            .flex()
            .gap(px(6.))
            .child(stat("Time here", time, skin))
            .child(stat("Entered", entered, skin)),
    );
    let mut exits = Vec::new();
    for (edge, link) in LINK.iter().enumerate() {
        if link.0 == id {
            exits.push(edge);
        }
    }
    if !exits.is_empty() {
        let mut list = div()
            .pt(px(8.))
            .border_t(px(0.5))
            .border_color(skin.line)
            .flex()
            .flex_col()
            .gap(px(4.));
        for edge in exits {
            list = list.child(exit_row(skin, edge, tally[edge]));
        }
        body = body.child(list);
    } else if node.kind == Kind::Final {
        body = body.child(div().text_color(skin.muted).child("The run ends here"));
    }
    if now && node.kind == Kind::Waiting {
        let primary_w = if skin.clean {
            FontWeight::MEDIUM
        } else {
            FontWeight::SEMIBOLD
        };
        let on = skin.on.clone();
        let rest = skin.rest.clone();
        body = body.child(
            div()
                .pt(px(8.))
                .border_t(px(0.5))
                .border_color(skin.line)
                .flex()
                .justify_end()
                .gap(px(6.))
                .child(
                    div()
                        .id("asm-reject")
                        .on_click(cx.listener(|g, _, _, cx| {
                            g.agent_state_machine.reject();
                            cx.stop_propagation();
                            cx.notify();
                        }))
                        .h(px(28.))
                        .px(px(skin.btn_px))
                        .rounded(px(skin.btn_r))
                        .flex()
                        .items_center()
                        .bg(hue(0xffffffff))
                        .text_color(skin.strong)
                        .shadow(rest)
                        .text_size(px(13.))
                        .font_weight(FontWeight::MEDIUM)
                        .cursor_pointer()
                        .hover(move |el| el.shadow(on))
                        .child("Reject"),
                )
                .child(
                    div()
                        .id("asm-approve")
                        .on_click(cx.listener(|g, _, _, cx| {
                            g.agent_state_machine.approve();
                            cx.stop_propagation();
                            cx.notify();
                        }))
                        .h(px(28.))
                        .px(px(skin.btn_px))
                        .rounded(px(skin.btn_r))
                        .flex()
                        .items_center()
                        .bg(skin.strong)
                        .text_color(hue(0xffffffff))
                        .text_size(px(13.))
                        .font_weight(primary_w)
                        .cursor_pointer()
                        .hover(|el| el.opacity(0.88))
                        .child("Approve"),
                ),
        );
    }
    let _ = state;
    body.into_any_element()
}

fn edge_pop(
    skin: &Skin,
    scene: &Board,
    id: u8,
    tally: &[u32; 16],
    cx: &mut Context<Gallery>,
) -> AnyElement {
    let wire = scene.wires[id as usize];
    let from = STATES[wire.from as usize].label;
    let to = STATES[wire.to as usize].label;
    let total: u32 = (0..16)
        .filter(|&edge| scene.wires[edge].from == wire.from)
        .map(|edge| tally[edge])
        .sum();
    let share = if total == 0 {
        "–".to_string()
    } else {
        format!(
            "{}%",
            ((tally[id as usize] as f32 / total as f32) * 100.).round() as u32
        )
    };
    let taken = if tally[id as usize] == 0 {
        "Never".to_string()
    } else {
        format!("{}×", grouped(tally[id as usize]))
    };
    let mut body = div()
        .flex()
        .flex_col()
        .gap(px(8.))
        .child(
            div()
                .flex()
                .items_center()
                .gap(px(4.))
                .min_h(px(20.))
                .child(pill(way_word(wire.way), skin.tag, skin.text, skin))
                .child(close_btn(skin, cx)),
        )
        .child(
            div()
                .text_size(px(13.))
                .line_height(px(18.))
                .font_weight(skin.heading)
                .text_color(skin.strong)
                .child(LABEL[id as usize]),
        )
        .child(
            div()
                .flex()
                .items_center()
                .gap(px(5.))
                .min_w(px(0.))
                .text_color(skin.muted)
                .child(
                    div()
                        .min_w(px(0.))
                        .overflow_hidden()
                        .text_ellipsis()
                        .whitespace_nowrap()
                        .font_weight(FontWeight::MEDIUM)
                        .text_color(skin.ink)
                        .child(from),
                )
                .child(icon_to(skin.muted))
                .child(
                    div()
                        .min_w(px(0.))
                        .overflow_hidden()
                        .text_ellipsis()
                        .whitespace_nowrap()
                        .font_weight(FontWeight::MEDIUM)
                        .text_color(skin.ink)
                        .child(to),
                ),
        );
    if !DETAIL[id as usize].is_empty() {
        body = body.child(div().whitespace_normal().child(DETAIL[id as usize]));
    }
    body.child(
        div()
            .pt(px(8.))
            .border_t(px(0.5))
            .border_color(skin.line)
            .flex()
            .gap(px(6.))
            .child(stat("Taken", taken, skin))
            .child(stat("Share of exits", share, skin)),
    )
    .into_any_element()
}

fn exit_row(skin: &Skin, edge: usize, n: u32) -> Div {
    let to = STATES[LINK[edge].1 as usize].label;
    div()
        .flex()
        .items_center()
        .gap(px(5.))
        .min_w(px(0.))
        .text_color(skin.muted)
        .child(
            div()
                .min_w(px(0.))
                .overflow_hidden()
                .text_ellipsis()
                .whitespace_nowrap()
                .text_color(skin.text)
                .child(LABEL[edge]),
        )
        .child(icon_to(skin.muted))
        .child(
            div()
                .min_w(px(0.))
                .overflow_hidden()
                .text_ellipsis()
                .whitespace_nowrap()
                .font_weight(FontWeight::MEDIUM)
                .text_color(skin.ink)
                .child(to),
        )
        .child(
            div()
                .ml_auto()
                .flex_shrink_0()
                .text_color(skin.muted)
                .font_features(nums())
                .child(format!("{}×", grouped(n))),
        )
}

fn stat(label: &'static str, value: String, skin: &Skin) -> Div {
    div()
        .flex_1()
        .min_w(px(0.))
        .child(
            div()
                .text_size(px(11.))
                .line_height(px(14.))
                .text_color(skin.muted)
                .child(label),
        )
        .child(
            div()
                .font_weight(FontWeight::MEDIUM)
                .text_color(skin.ink)
                .font_features(nums())
                .child(value),
        )
}

fn pill(text: &'static str, bg: Hsla, fg: Hsla, skin: &Skin) -> Div {
    div()
        .px(px(if skin.clean { 6. } else { 8. }))
        .py(px(1.))
        .rounded(px(skin.chip_r))
        .bg(bg)
        .text_color(fg)
        .text_size(px(11.))
        .line_height(px(16.))
        .font_weight(FontWeight::MEDIUM)
        .whitespace_nowrap()
        .child(text)
}

fn close_btn(skin: &Skin, cx: &mut Context<Gallery>) -> AnyElement {
    let tag = skin.tag;
    let ink = skin.ink;
    div()
        .id("asm-close")
        .on_click(cx.listener(|g, _, _, cx| {
            g.agent_state_machine.take();
            g.agent_state_machine.open = Open::None;
            cx.stop_propagation();
            cx.notify();
        }))
        .mt(px(-2.))
        .mr(px(-4.))
        .mb(px(-2.))
        .ml_auto()
        .size(px(22.))
        .rounded(px(5.))
        .flex()
        .items_center()
        .justify_center()
        .text_color(skin.muted)
        .cursor_pointer()
        .hover(move |el| el.bg(tag).text_color(ink))
        .child(icon_x(skin.muted))
        .into_any_element()
}

fn kind_word(kind: Kind) -> &'static str {
    match kind {
        Kind::Normal => "State",
        Kind::Waiting => "Waits for a person",
        Kind::Error => "Error",
        Kind::Final => "Final state",
    }
}

fn way_word(way: u8) -> &'static str {
    match way {
        2 => "Retry",
        1 => "Back",
        _ => "Transition",
    }
}

fn kind_colors(kind: Kind, skin: &Skin) -> (Hsla, Hsla) {
    match kind {
        Kind::Waiting => (skin.warn_bg, skin.warn_fg),
        Kind::Error => (skin.bad_bg, skin.bad_fg),
        Kind::Final => (skin.ok_bg, skin.ok_fg),
        Kind::Normal => (skin.tag, skin.text),
    }
}
