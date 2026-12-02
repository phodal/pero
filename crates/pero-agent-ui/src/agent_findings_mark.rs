//! Avatar, spark, severity, and close marks for Agent Findings.
//! Paths are the affectUI demo SVGs. Paint adds `bounds.origin`.
//! Curves go through `cubic_bezier_to` (arcs and quadratics are converted).

use gpui_kit::prelude::*;
use gpui_kit::*;

#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) enum Logo {
    Claude,
    OpenAi,
    Gemini,
}

const CLAUDE: &str = "M 233.959793 800.214905 L 468.644287 668.536987 L 472.590637 657.100647 L 468.644287 650.738403 L 457.208069 650.738403 L 417.986633 648.322144 L 283.892639 644.69812 L 167.597321 639.865845 L 54.926208 633.825623 L 26.577238 627.785339 L 3.3e-05 592.751709 L 2.73832 575.27533 L 26.577238 559.248352 L 60.724873 562.228149 L 136.187973 567.382629 L 249.422867 575.194763 L 331.570496 580.026978 L 453.261841 592.671082 L 472.590637 592.671082 L 475.328857 584.859009 L 468.724915 580.026978 L 463.570557 575.194763 L 346.389313 495.785217 L 219.543671 411.865906 L 153.100723 363.543762 L 117.181267 339.060425 L 99.060455 316.107361 L 91.248367 266.01355 L 123.865784 230.093994 L 167.677887 233.073853 L 178.872513 236.053772 L 223.248367 270.201477 L 318.040283 343.570496 L 441.825592 434.738342 L 459.946411 449.798706 L 467.194672 444.64447 L 468.080597 441.020203 L 459.946411 427.409485 L 392.617493 305.718323 L 320.778564 181.932983 L 288.80542 130.630859 L 280.348999 99.865845 C 277.369171 87.221436 275.194641 76.590698 275.194641 63.624268 L 312.322174 13.20813 L 332.8591 6.604126 L 382.389313 13.20813 L 403.248352 31.328979 L 434.013519 101.71814 L 483.865753 212.537048 L 561.181274 363.221497 L 583.812134 407.919434 L 595.892639 449.315491 L 600.40271 461.959839 L 608.214783 461.959839 L 608.214783 454.711609 L 614.577271 369.825623 L 626.335632 265.61084 L 637.771851 131.516846 L 641.718201 93.745117 L 660.402832 48.483276 L 697.530334 24.000122 L 726.52356 37.852417 L 750.362549 72 L 747.060486 94.067139 L 732.886047 186.201416 L 705.100708 330.52356 L 686.979919 427.167847 L 697.530334 427.167847 L 709.61084 415.087341 L 758.496704 350.174561 L 840.644348 247.490051 L 876.885925 206.738342 L 919.167847 161.71814 L 946.308838 140.29541 L 997.61084 140.29541 L 1035.38269 196.429626 L 1018.469849 254.416199 L 965.637634 321.422852 L 921.825562 378.201538 L 859.006714 462.765259 L 819.785278 530.41626 L 823.409424 535.812073 L 832.75177 534.92627 L 974.657776 504.724915 L 1051.328979 490.872559 L 1142.818848 475.167786 L 1184.214844 494.496582 L 1188.724854 514.147644 L 1172.456421 554.335693 L 1074.604126 578.496765 L 959.838989 601.449829 L 788.939636 641.879272 L 786.845764 643.409485 L 789.261841 646.389343 L 866.255127 653.637634 L 899.194702 655.409424 L 979.812134 655.409424 L 1129.932861 666.604187 L 1169.154419 692.537109 L 1192.671265 724.268677 L 1188.724854 748.429688 L 1128.322144 779.194641 L 1046.818848 759.865845 L 856.590759 714.604126 L 791.355774 698.335754 L 782.335693 698.335754 L 782.335693 703.731567 L 836.69812 756.885986 L 936.322205 846.845581 L 1061.073975 962.81897 L 1067.436279 991.490112 L 1051.409424 1014.120911 L 1034.496704 1011.704712 L 924.885986 929.234924 L 882.604126 892.107544 L 786.845764 811.48999 L 780.483276 811.48999 L 780.483276 819.946289 L 802.550415 852.241699 L 919.087341 1027.409424 L 925.127625 1081.127686 L 916.671204 1098.604126 L 886.469849 1109.154419 L 853.288696 1103.114136 L 785.073914 1007.355835 L 714.684631 899.516785 L 657.906067 802.872498 L 650.979858 806.81897 L 617.476624 1167.704834 L 601.771851 1186.147705 L 565.530212 1200 L 535.328857 1177.046997 L 519.302124 1139.919556 L 535.328857 1066.550537 L 554.657776 970.792053 L 570.362488 894.68457 L 584.536926 800.134277 L 592.993347 768.724976 L 592.429626 766.630859 L 585.503479 767.516968 L 514.22821 865.369263 L 405.825531 1011.865906 L 320.053711 1103.677979 L 299.516815 1111.812256 L 263.919525 1093.369263 L 267.221497 1060.429688 L 287.114136 1031.114136 L 405.825531 880.107361 L 477.422913 786.52356 L 523.651062 732.483276 L 523.328918 724.671265 L 520.590698 724.671265 L 205.288605 929.395935 L 149.154434 936.644409 L 124.993355 914.01355 L 127.973183 876.885986 L 139.409409 864.80542 L 234.201385 799.570435 L 233.879227 799.8927 Z";
const OPENAI: &str = "M22.2819 9.8211a5.9847 5.9847 0 0 0-.5157-4.9108 6.0462 6.0462 0 0 0-6.5098-2.9A6.0651 6.0651 0 0 0 4.9807 4.1818a5.9847 5.9847 0 0 0-3.9977 2.9 6.0462 6.0462 0 0 0 .7427 7.0966 5.98 5.98 0 0 0 .511 4.9107 6.051 6.051 0 0 0 6.5146 2.9001A5.9847 5.9847 0 0 0 13.2599 24a6.0557 6.0557 0 0 0 5.7718-4.2058 5.9894 5.9894 0 0 0 3.9977-2.9001 6.0557 6.0557 0 0 0-.7475-7.0729zm-9.022 12.6081a4.4755 4.4755 0 0 1-2.8764-1.0408l.1419-.0804 4.7783-2.7582a.7948.7948 0 0 0 .3927-.6813v-6.7369l2.02 1.1686a.071.071 0 0 1 .038.052v5.5826a4.504 4.504 0 0 1-4.4945 4.4944zm-9.6607-4.1254a4.4708 4.4708 0 0 1-.5346-3.0137l.142.0852 4.783 2.7582a.7712.7712 0 0 0 .7806 0l5.8428-3.3685v2.3324a.0804.0804 0 0 1-.0332.0615L9.74 19.9502a4.4992 4.4992 0 0 1-6.1408-1.6464zM2.3408 7.8956a4.485 4.485 0 0 1 2.3655-1.9728V11.6a.7664.7664 0 0 0 .3879.6765l5.8144 3.3543-2.0201 1.1685a.0757.0757 0 0 1-.071 0l-4.8303-2.7865A4.504 4.504 0 0 1 2.3408 7.872zm16.5963 3.8558L13.1038 8.364 15.1192 7.2a.0757.0757 0 0 1 .071 0l4.8303 2.7913a4.4944 4.4944 0 0 1-.6765 8.1042v-5.6772a.79.79 0 0 0-.407-.667zm2.0107-3.0231l-.142-.0852-4.7735-2.7818a.7759.7759 0 0 0-.7854 0L9.409 9.2297V6.8974a.0662.0662 0 0 1 .0284-.0615l4.8303-2.7866a4.4992 4.4992 0 0 1 6.6802 4.66zM8.3065 12.863l-2.02-1.1638a.0804.0804 0 0 1-.038-.0567V6.0742a4.4992 4.4992 0 0 1 7.3757-3.4537l-.142.0805L8.704 5.459a.7948.7948 0 0 0-.3927.6813zm1.0976-2.3654l2.602-1.4998 2.6069 1.4998v2.9994l-2.5974 1.4997-2.6067-1.4997Z";
const GEMINI: &str = "M11.04 19.32Q12 21.51 12 24q0-2.49.93-4.68.96-2.19 2.58-3.81t3.81-2.55Q21.51 12 24 12q-2.49 0-4.68-.93a12.3 12.3 0 0 1-3.81-2.58 12.3 12.3 0 0 1-2.58-3.81Q12 2.49 12 0q0 2.49-.96 4.68-.93 2.19-2.55 3.81a12.3 12.3 0 0 1-3.81 2.58Q2.49 12 0 12q2.49 0 4.68.96 2.19.93 3.81 2.55t2.55 3.81Z";
const SPARK: &str = "M7 1.2c.4 2.9 1.9 4.4 4.8 4.8-2.9.4-4.4 1.9-4.8 4.8C6.6 7.9 5.1 6.4 2.2 6 5.1 5.6 6.6 4.1 7 1.2Z";

pub(super) fn logo(kind: Logo, ink: Hsla) -> AnyElement {
    canvas(
        move |_, _, _| {},
        move |bounds, _, window, _| match kind {
            Logo::Claude => fill_d(CLAUDE, 1200., bounds, hue(0xd97757ff), window),
            Logo::OpenAi => fill_d(OPENAI, 24., bounds, ink, window),
            Logo::Gemini => fill_d(
                GEMINI,
                24.,
                bounds,
                linear_gradient(
                    45.,
                    LinearColorStop {
                        color: hue(0x1c7dffff),
                        percentage: 0.,
                    },
                    LinearColorStop {
                        color: hue(0xb04dffff),
                        percentage: 1.,
                    },
                ),
                window,
            ),
        },
    )
    .size(px(14.))
    .flex_shrink_0()
    .into_any_element()
}

pub(super) fn spark(color: Hsla) -> AnyElement {
    canvas(
        move |_, _, _| {},
        move |bounds, _, window, _| {
            fill_d(SPARK, 14., bounds, color, window);
            let (ox, oy, s) = map_of(bounds, 14.);
            let at = |x: f32, y: f32| point(px(ox + x * s), px(oy + y * s));
            let mut path = fill_pen();
            circle(&mut path, 11.6, 11.4, 1.1, &at);
            paint(path, color.opacity(0.55), window);
        },
    )
    .size(px(14.))
    .flex_shrink_0()
    .into_any_element()
}

pub(super) fn squares(color: Hsla, alpha: [f32; 4]) -> AnyElement {
    canvas(
        move |_, _, _| {},
        move |bounds, _, window, _| {
            let (ox, oy, s) = map_of(bounds, 10.);
            let at = |x: f32, y: f32| point(px(ox + x * s), px(oy + y * s));
            let spots = [(0., 0.), (5.5, 0.), (0., 5.5), (5.5, 5.5)];
            for i in 0..4 {
                let mut path = fill_pen();
                round_rect(&mut path, spots[i].0, spots[i].1, 4.5, 4.5, 1., &at);
                paint(path, color.opacity(alpha[i]), window);
            }
        },
    )
    .size(px(10.))
    .flex_shrink_0()
    .into_any_element()
}

pub(super) fn close_x(color: Hsla) -> AnyElement {
    canvas(
        move |_, _, _| {},
        move |bounds, _, window, _| {
            stroke_d("M2.5 2.5l5 5M7.5 2.5l-5 5", 10., 1.4, bounds, color, window);
        },
    )
    .size(px(10.))
    .flex_shrink_0()
    .into_any_element()
}

fn hue(color: u32) -> Hsla {
    rgba(color).into()
}

fn map_of(bounds: Bounds<Pixels>, vb: f32) -> (f32, f32, f32) {
    (
        bounds.origin.x.as_f32(),
        bounds.origin.y.as_f32(),
        bounds.size.width.as_f32() / vb,
    )
}

fn fill_d(
    d: &str,
    vb: f32,
    bounds: Bounds<Pixels>,
    color: impl Into<Background>,
    window: &mut Window,
) {
    let (ox, oy, s) = map_of(bounds, vb);
    let at = |x: f32, y: f32| point(px(ox + x * s), px(oy + y * s));
    let mut path = fill_pen();
    trace(&mut path, d, &at);
    paint(path, color, window);
}

fn stroke_d(
    d: &str,
    vb: f32,
    width: f32,
    bounds: Bounds<Pixels>,
    color: Hsla,
    window: &mut Window,
) {
    let (ox, oy, s) = map_of(bounds, vb);
    let at = |x: f32, y: f32| point(px(ox + x * s), px(oy + y * s));
    let mut path = pen(width * s);
    trace(&mut path, d, &at);
    paint(path, color, window);
}

fn fill_pen() -> PathBuilder {
    let mut path = PathBuilder::fill();
    if let PathStyle::Fill(ref mut opt) = path.style {
        opt.fill_rule = FillRule::NonZero;
    }
    path
}

fn pen(width: f32) -> PathBuilder {
    let mut path = PathBuilder::stroke(px(width.max(0.4)));
    if let PathStyle::Stroke(ref mut opt) = path.style {
        opt.line_cap = LineCap::Round;
        opt.line_join = LineJoin::Round;
    }
    path
}

fn paint(path: PathBuilder, color: impl Into<Background>, window: &mut Window) {
    if let Ok(path) = path.build() {
        window.paint_path(path, color);
    }
}

fn circle(
    path: &mut PathBuilder,
    cx: f32,
    cy: f32,
    r: f32,
    at: &impl Fn(f32, f32) -> Point<Pixels>,
) {
    let k = r * 0.552_284_8;
    path.move_to(at(cx + r, cy));
    path.cubic_bezier_to(at(cx, cy + r), at(cx + r, cy + k), at(cx + k, cy + r));
    path.cubic_bezier_to(at(cx - r, cy), at(cx - k, cy + r), at(cx - r, cy + k));
    path.cubic_bezier_to(at(cx, cy - r), at(cx - r, cy - k), at(cx - k, cy - r));
    path.cubic_bezier_to(at(cx + r, cy), at(cx + k, cy - r), at(cx + r, cy - k));
    path.close();
}

fn round_rect(
    path: &mut PathBuilder,
    x: f32,
    y: f32,
    w: f32,
    h: f32,
    r: f32,
    at: &impl Fn(f32, f32) -> Point<Pixels>,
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

fn quad(
    path: &mut PathBuilder,
    at: &impl Fn(f32, f32) -> Point<Pixels>,
    x0: f32,
    y0: f32,
    qx: f32,
    qy: f32,
    x: f32,
    y: f32,
) {
    let c1x = x0 + (qx - x0) * (2. / 3.);
    let c1y = y0 + (qy - y0) * (2. / 3.);
    let c2x = x + (qx - x) * (2. / 3.);
    let c2y = y + (qy - y) * (2. / 3.);
    path.cubic_bezier_to(at(x, y), at(c1x, c1y), at(c2x, c2y));
}

fn trace(path: &mut PathBuilder, d: &str, at: &impl Fn(f32, f32) -> Point<Pixels>) {
    let b = d.as_bytes();
    let mut i = 0usize;
    let mut cmd = b'M';
    let mut cx = 0.;
    let mut cy = 0.;
    let mut sx = 0.;
    let mut sy = 0.;
    let mut lx = 0.;
    let mut ly = 0.;
    let mut qx = 0.;
    let mut qy = 0.;
    let mut prev = b' ';
    let mut guard = 0;
    while i < b.len() && guard < 8000 {
        guard += 1;
        i = skip(b, i);
        if i >= b.len() {
            break;
        }
        if b[i].is_ascii_alphabetic() {
            cmd = b[i];
            i += 1;
        }
        let rel = cmd.is_ascii_lowercase();
        let smooth_c = matches!(prev, b'C' | b'c' | b'S' | b's');
        let smooth_q = matches!(prev, b'Q' | b'q' | b'T' | b't');
        let at_cmd = i;
        match cmd {
            b'M' | b'm' => {
                let Some((x, y, n)) = read2(b, i) else { break };
                i = n;
                if rel {
                    cx += x;
                    cy += y;
                } else {
                    cx = x;
                    cy = y;
                }
                path.move_to(at(cx, cy));
                sx = cx;
                sy = cy;
                lx = cx;
                ly = cy;
                while let Some((x, y, n)) = read2(b, i) {
                    i = n;
                    if rel {
                        cx += x;
                        cy += y;
                    } else {
                        cx = x;
                        cy = y;
                    }
                    path.line_to(at(cx, cy));
                    lx = cx;
                    ly = cy;
                }
                prev = if rel { b'l' } else { b'L' };
            }
            b'L' | b'l' => {
                while let Some((x, y, n)) = read2(b, i) {
                    i = n;
                    if rel {
                        cx += x;
                        cy += y;
                    } else {
                        cx = x;
                        cy = y;
                    }
                    path.line_to(at(cx, cy));
                    lx = cx;
                    ly = cy;
                }
                prev = cmd;
            }
            b'H' | b'h' => {
                while let Some((x, n)) = read1(b, i) {
                    i = n;
                    cx = if rel { cx + x } else { x };
                    path.line_to(at(cx, cy));
                    lx = cx;
                    ly = cy;
                }
                prev = cmd;
            }
            b'V' | b'v' => {
                while let Some((y, n)) = read1(b, i) {
                    i = n;
                    cy = if rel { cy + y } else { y };
                    path.line_to(at(cx, cy));
                    lx = cx;
                    ly = cy;
                }
                prev = cmd;
            }
            b'C' | b'c' => {
                while let Some((nums, n)) = read_n(b, i, 6) {
                    i = n;
                    let (x1, y1, x2, y2, x, y) =
                        (nums[0], nums[1], nums[2], nums[3], nums[4], nums[5]);
                    let (c1x, c1y, c2x, c2y, ex, ey) = if rel {
                        (cx + x1, cy + y1, cx + x2, cy + y2, cx + x, cy + y)
                    } else {
                        (x1, y1, x2, y2, x, y)
                    };
                    path.cubic_bezier_to(at(ex, ey), at(c1x, c1y), at(c2x, c2y));
                    cx = ex;
                    cy = ey;
                    lx = c2x;
                    ly = c2y;
                }
                prev = cmd;
            }
            b'S' | b's' => {
                while let Some((nums, n)) = read_n(b, i, 4) {
                    i = n;
                    let (x2, y2, x, y) = (nums[0], nums[1], nums[2], nums[3]);
                    let (c1x, c1y) = if smooth_c {
                        (2. * cx - lx, 2. * cy - ly)
                    } else {
                        (cx, cy)
                    };
                    let (c2x, c2y, ex, ey) = if rel {
                        (cx + x2, cy + y2, cx + x, cy + y)
                    } else {
                        (x2, y2, x, y)
                    };
                    path.cubic_bezier_to(at(ex, ey), at(c1x, c1y), at(c2x, c2y));
                    cx = ex;
                    cy = ey;
                    lx = c2x;
                    ly = c2y;
                }
                prev = cmd;
            }
            b'Q' | b'q' => {
                while let Some((nums, n)) = read_n(b, i, 4) {
                    i = n;
                    let (x1, y1, x, y) = (nums[0], nums[1], nums[2], nums[3]);
                    let (cpx, cpy, ex, ey) = if rel {
                        (cx + x1, cy + y1, cx + x, cy + y)
                    } else {
                        (x1, y1, x, y)
                    };
                    quad(path, at, cx, cy, cpx, cpy, ex, ey);
                    qx = cpx;
                    qy = cpy;
                    cx = ex;
                    cy = ey;
                    lx = cx;
                    ly = cy;
                }
                prev = cmd;
            }
            b'T' | b't' => {
                while let Some((x, y, n)) = read2(b, i) {
                    i = n;
                    let (ex, ey) = if rel { (cx + x, cy + y) } else { (x, y) };
                    let (cpx, cpy) = if smooth_q {
                        (2. * cx - qx, 2. * cy - qy)
                    } else {
                        (cx, cy)
                    };
                    quad(path, at, cx, cy, cpx, cpy, ex, ey);
                    qx = cpx;
                    qy = cpy;
                    cx = ex;
                    cy = ey;
                    lx = cx;
                    ly = cy;
                }
                prev = cmd;
            }
            b'A' | b'a' => {
                while let Some((nums, n)) = read_n(b, i, 7) {
                    i = n;
                    let (rx, ry, phi, large, sweep, x, y) = (
                        nums[0],
                        nums[1],
                        nums[2],
                        nums[3] >= 0.5,
                        nums[4] >= 0.5,
                        nums[5],
                        nums[6],
                    );
                    let (ex, ey) = if rel { (cx + x, cy + y) } else { (x, y) };
                    arc_to(path, at, cx, cy, rx, ry, phi, large, sweep, ex, ey);
                    cx = ex;
                    cy = ey;
                    lx = cx;
                    ly = cy;
                }
                prev = cmd;
            }
            b'Z' | b'z' => {
                path.close();
                cx = sx;
                cy = sy;
                lx = cx;
                ly = cy;
                prev = cmd;
            }
            _ => break,
        }
        if i == at_cmd && cmd != b'Z' && cmd != b'z' {
            break;
        }
    }
}

fn arc_to(
    path: &mut PathBuilder,
    at: &impl Fn(f32, f32) -> Point<Pixels>,
    x1: f32,
    y1: f32,
    mut rx: f32,
    mut ry: f32,
    phi_deg: f32,
    large: bool,
    sweep: bool,
    x2: f32,
    y2: f32,
) {
    if (x1 - x2).abs() < 1e-5 && (y1 - y2).abs() < 1e-5 {
        return;
    }
    rx = rx.abs();
    ry = ry.abs();
    if rx < 1e-5 || ry < 1e-5 {
        path.line_to(at(x2, y2));
        return;
    }
    let phi = phi_deg.to_radians();
    let (sp, cp) = (phi.sin(), phi.cos());
    let (dx, dy) = ((x1 - x2) / 2., (y1 - y2) / 2.);
    let x1p = cp * dx + sp * dy;
    let y1p = -sp * dx + cp * dy;
    let lam = (x1p * x1p) / (rx * rx) + (y1p * y1p) / (ry * ry);
    if lam > 1. {
        let scale = lam.sqrt();
        rx *= scale;
        ry *= scale;
    }
    let (rx2, ry2) = (rx * rx, ry * ry);
    let num = (rx2 * ry2 - rx2 * y1p * y1p - ry2 * x1p * x1p).max(0.);
    let den = (rx2 * y1p * y1p + ry2 * x1p * x1p).max(1e-12);
    let coef = (if large == sweep { -1. } else { 1. }) * (num / den).sqrt();
    let cxp = coef * rx * y1p / ry;
    let cyp = coef * -ry * x1p / rx;
    let cx = cp * cxp - sp * cyp + (x1 + x2) / 2.;
    let cy = sp * cxp + cp * cyp + (y1 + y2) / 2.;
    let theta1 = ang(1., 0., (x1p - cxp) / rx, (y1p - cyp) / ry);
    let mut dtheta = ang(
        (x1p - cxp) / rx,
        (y1p - cyp) / ry,
        (-x1p - cxp) / rx,
        (-y1p - cyp) / ry,
    );
    if !sweep && dtheta > 0. {
        dtheta -= std::f32::consts::TAU;
    }
    if sweep && dtheta < 0. {
        dtheta += std::f32::consts::TAU;
    }
    if dtheta.abs() < 1e-4 {
        path.line_to(at(x2, y2));
        return;
    }
    let segs = (dtheta.abs() / std::f32::consts::FRAC_PI_2)
        .ceil()
        .clamp(1., 8.) as i32;
    let dt = dtheta / segs as f32;
    let mut t0 = theta1;
    for _ in 0..segs {
        let t1 = t0 + dt;
        let k = (4. / 3.) * (dt / 4.).tan();
        let (c0, s0) = (t0.cos(), t0.sin());
        let (c1, s1) = (t1.cos(), t1.sin());
        let map = |x: f32, y: f32| {
            let (x, y) = (x * rx, y * ry);
            at(cx + cp * x - sp * y, cy + sp * x + cp * y)
        };
        path.cubic_bezier_to(
            map(c1, s1),
            map(c0 - k * s0, s0 + k * c0),
            map(c1 + k * s1, s1 - k * c1),
        );
        t0 = t1;
    }
    path.line_to(at(x2, y2));
}

fn ang(ux: f32, uy: f32, vx: f32, vy: f32) -> f32 {
    let ul = (ux * ux + uy * uy).sqrt();
    let vl = (vx * vx + vy * vy).sqrt();
    if ul < 1e-6 || vl < 1e-6 {
        return 0.;
    }
    let dot = ((ux * vx + uy * vy) / (ul * vl)).clamp(-1., 1.);
    let mut a = dot.acos();
    if ux * vy - uy * vx < 0. {
        a = -a;
    }
    a
}

fn skip(b: &[u8], mut i: usize) -> usize {
    while i < b.len() && (b[i].is_ascii_whitespace() || b[i] == b',') {
        i += 1;
    }
    i
}

fn read1(b: &[u8], i: usize) -> Option<(f32, usize)> {
    let i = skip(b, i);
    if i >= b.len() || b[i].is_ascii_alphabetic() {
        return None;
    }
    read_num(b, i)
}

fn read2(b: &[u8], i: usize) -> Option<(f32, f32, usize)> {
    let (x, i) = read1(b, i)?;
    let (y, i) = read1(b, i)?;
    Some((x, y, i))
}

fn read_n(b: &[u8], i: usize, n: usize) -> Option<(Vec<f32>, usize)> {
    let mut i = i;
    let mut nums = Vec::with_capacity(n);
    for _ in 0..n {
        let (v, next) = read1(b, i)?;
        nums.push(v);
        i = next;
    }
    Some((nums, i))
}

fn read_num(b: &[u8], i: usize) -> Option<(f32, usize)> {
    let i = skip(b, i);
    if i >= b.len() {
        return None;
    }
    let start = i;
    let mut i = i;
    if b[i] == b'+' || b[i] == b'-' {
        i += 1;
    }
    if i >= b.len() {
        return None;
    }
    let mut saw_digit = false;
    let mut saw_dot = false;
    while i < b.len() {
        let c = b[i];
        if c.is_ascii_digit() {
            saw_digit = true;
            i += 1;
        } else if c == b'.' && !saw_dot {
            saw_dot = true;
            i += 1;
        } else {
            break;
        }
    }
    if !saw_digit {
        return None;
    }
    if i < b.len() && (b[i] == b'e' || b[i] == b'E') {
        let mut j = i + 1;
        if j < b.len() && (b[j] == b'+' || b[j] == b'-') {
            j += 1;
        }
        let exp = j;
        while j < b.len() && b[j].is_ascii_digit() {
            j += 1;
        }
        if j > exp {
            i = j;
        }
    }
    let text = std::str::from_utf8(&b[start..i]).ok()?;
    Some((svg_num(text)?, i))
}

fn svg_num(text: &str) -> Option<f32> {
    if let Ok(v) = text.parse::<f32>() {
        return Some(v);
    }
    let fixed = if let Some(rest) = text.strip_prefix("-.") {
        format!("-0.{rest}")
    } else if let Some(rest) = text.strip_prefix("+.") {
        format!("0.{rest}")
    } else if let Some(rest) = text.strip_prefix('.') {
        format!("0.{rest}")
    } else {
        return None;
    };
    fixed.parse().ok()
}
