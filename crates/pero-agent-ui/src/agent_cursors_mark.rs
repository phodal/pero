//! Paint, measurement, and the two Agent Cursors skins.
//!
//! Paths are in the canvas box; paint adds `bounds.origin`. Curves go through
//! `cubic_bezier_to`. Arrow rotation is applied in user space before the viewBox
//! map. Pop and press change the drawn size; there is no element scale or rotate.

use std::collections::HashMap;
use std::f32::consts::TAU;
use std::time::Duration;

use gpui_kit::prelude::*;
use gpui_kit::*;

pub(super) fn hue(color: u32) -> Hsla {
    rgba(color).into()
}

pub(super) fn ease(clean: bool, t: f32) -> f32 {
    let t = t.clamp(0., 1.);
    if clean {
        bez(t, 0.32, 0.72, 0.24, 1.)
    } else {
        bez(t, 0.22, 1., 0.36, 1.)
    }
}

fn bez(t: f32, x1: f32, y1: f32, x2: f32, y2: f32) -> f32 {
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

pub(super) fn money(v: f32) -> String {
    if v != 0. && v.abs() < 0.005 {
        return format!("{}<$0.01", if v < 0. { "-" } else { "" });
    }
    format!("{}${:.2}", if v < 0. { "-" } else { "" }, v.abs())
}

pub(super) struct Skin {
    pub clean: bool,
    pub sheet: Hsla,
    pub tray: Hsla,
    pub card: Hsla,
    pub ink: Hsla,
    pub strong: Hsla,
    pub text: Hsla,
    pub muted: Hsla,
    pub faint: Hsla,
    pub line: Hsla,
    pub stroke: Hsla,
    pub grid: Hsla,
    pub code_bg: Hsla,
    pub chip: Hsla,
    pub solid: Hsla,
    pub on_solid: Hsla,
    pub agent: Hsla,
    pub flag: Hsla,
    pub flag_ink: Hsla,
    pub soft: Hsla,
    pub shimmer: Hsla,
    pub shine: Hsla,
    pub doc: Hsla,
    pub page: Hsla,
    pub ins: Hsla,
    pub ins_hot: Hsla,
    pub del_hot: Hsla,
    pub mark: Hsla,
    pub wash: Hsla,
    pub w: f32,
    pub h: f32,
    pub bar: f32,
    pub pad_x: f32,
    pub pad_t: f32,
    pub gap: f32,
    pub body: f32,
    pub body_lh: f32,
    pub title_px: f32,
    pub title_lh: f32,
    pub title_w: FontWeight,
    pub head_px: f32,
    pub head_lh: f32,
    pub head_w: FontWeight,
    pub code_px: f32,
    pub code_lh: f32,
    pub code_pad_x: f32,
    pub code_pad_y: f32,
    pub sheet_r: f32,
    pub paper_r: f32,
    pub code_r: f32,
    pub img_r: f32,
    pub face: f32,
    pub logo: f32,
    pub pin: f32,
    pub caret_w: f32,
    pub caret_x: f32,
    pub arrow_w: f32,
    pub arrow_h: f32,
    pub ul: f32,
    pub row_h: f32,
    pub foot_h: f32,
}

pub(super) fn skin(clean: bool) -> Skin {
    let c = |n| hue(n);
    Skin {
        clean,
        sheet: if clean { c(0xffffffff) } else { c(0xf0f0f0ff) },
        tray: c(0xf0f0f0ff),
        card: c(0xffffffff),
        ink: if clean { c(0x000000e0) } else { c(0x171717ff) },
        strong: if clean { c(0x000000ff) } else { c(0x171717ff) },
        text: if clean { c(0x000000b8) } else { c(0x3d3d3dff) },
        muted: if clean { c(0x00000073) } else { c(0x8a8a8aff) },
        faint: c(0x00000045),
        line: if clean { c(0x0000000f) } else { c(0xecececff) },
        stroke: if clean { c(0x0000000d) } else { c(0xefefefff) },
        grid: if clean { c(0x0000000d) } else { c(0xf0f0f0ff) },
        code_bg: if clean { c(0x00000006) } else { c(0x00000009) },
        chip: if clean { c(0x0000000f) } else { c(0xf5f5f5ff) },
        solid: if clean { c(0x000000e0) } else { c(0x171717ff) },
        on_solid: if clean { c(0xfcfcfcff) } else { c(0xffffffff) },
        agent: c(0x1f1f22ff),
        flag: c(0x141416ff),
        flag_ink: c(0xffffffff),
        soft: c(0xffffff24),
        shimmer: if clean { c(0x0000000a) } else { c(0xf0f0f0ff) },
        shine: if clean { c(0x00000004) } else { c(0xfafafaff) },
        doc: if clean { c(0x00000072) } else { c(0x8a8a8aff) },
        page: c(0xf7f7f8ff),
        ins: c(if clean { 0x1f1f221a } else { 0x1f1f221f }),
        ins_hot: c(0x1f1f2238),
        del_hot: c(0x1f1f221a),
        mark: c(if clean { 0x1f1f2229 } else { 0x1f1f2233 }),
        wash: c(0xdbdbdcff),
        w: 620.,
        h: 620.,
        bar: if clean { 44. } else { 48. },
        pad_x: if clean { 44. } else { 48. },
        pad_t: if clean { 32. } else { 36. },
        gap: if clean { 16. } else { 18. },
        body: if clean { 13.5 } else { 14. },
        body_lh: if clean { 22. } else { 23. },
        title_px: if clean { 20. } else { 22. },
        title_lh: 28.,
        title_w: if clean {
            FontWeight::MEDIUM
        } else {
            FontWeight(650.)
        },
        head_px: if clean { 14.5 } else { 15.5 },
        head_lh: if clean { 22. } else { 24. },
        head_w: if clean {
            FontWeight::MEDIUM
        } else {
            FontWeight::SEMIBOLD
        },
        code_px: if clean { 12. } else { 12.5 },
        code_lh: if clean { 19. } else { 20. },
        code_pad_x: if clean { 14. } else { 16. },
        code_pad_y: if clean { 12. } else { 14. },
        sheet_r: if clean { 12. } else { 20. },
        paper_r: 16.,
        code_r: if clean { 8. } else { 12. },
        img_r: if clean { 8. } else { 12. },
        face: if clean { 24. } else { 28. },
        logo: if clean { 12. } else { 14. },
        pin: if clean { 28. } else { 30. },
        caret_w: if clean { 1.5 } else { 2. },
        caret_x: if clean { -0.75 } else { -1. },
        arrow_w: if clean { 17. } else { 19. },
        arrow_h: if clean { 21. } else { 23. },
        ul: if clean { 1. } else { 1.5 },
        row_h: 40.,
        foot_h: if clean { 40. } else { 44. },
    }
}

pub(super) fn pen(ts: &TextSystem, family: &str, weight: FontWeight, _size: f32) -> FontId {
    let mut face = font(family);
    face.weight = weight;
    ts.resolve_font(&face)
}

pub(super) fn advance(
    ts: &TextSystem,
    id: FontId,
    size: f32,
    ch: char,
    cache: &mut HashMap<(usize, u32, char), f32>,
) -> f32 {
    let key = (id.0, size.to_bits(), ch);
    if let Some(w) = cache.get(&key) {
        return *w;
    }
    let w = ts.layout_width(id, px(size), ch).as_f32();
    cache.insert(key, w);
    w
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) enum Key {
    At(u16),
    In(&'static str, u16),
}

pub(super) struct SugBit<'a> {
    pub id: &'static str,
    pub at: usize,
    pub remove: usize,
    pub insert: &'a str,
}

pub(super) struct Run {
    pub x: f32,
    pub y: f32,
    pub w: f32,
    pub h: f32,
    pub text: String,
    pub kind: u8,
    pub sug: Option<&'static str>,
    pub face: u8,
    pub color: u8,
    pub pill: u8,
}

pub(super) struct Hit {
    pub key: Key,
    pub x: f32,
    pub y: f32,
    pub w: f32,
    pub h: f32,
    pub sug: Option<&'static str>,
    pub kind: u8,
}

pub(super) struct Flow {
    pub runs: Vec<Run>,
    pub hits: Vec<Hit>,
    pub h: f32,
}

struct Pc {
    ch: char,
    key: Key,
    sug: Option<&'static str>,
    kind: u8,
}

pub(super) fn flow(
    text: &str,
    sugs: &[SugBit<'_>],
    x0: f32,
    y0: f32,
    max_w: f32,
    lh: f32,
    ts: &TextSystem,
    font_id: FontId,
    size: f32,
    face: u8,
    color: u8,
    pill: u8,
    cache: &mut HashMap<(usize, u32, char), f32>,
) -> Flow {
    let chars: Vec<char> = text.chars().collect();
    let mut order: Vec<&SugBit<'_>> = sugs.iter().collect();
    order.sort_by_key(|s| s.at);
    let mut pcs = Vec::new();
    let mut o = 0usize;
    for sug in order {
        let at = sug.at.min(chars.len());
        if at > o {
            push_plain(&mut pcs, &chars[o..at], o);
        }
        let end = (at + sug.remove).min(chars.len());
        for (i, ch) in chars[at..end].iter().enumerate() {
            pcs.push(Pc {
                ch: *ch,
                key: Key::At((at + i) as u16),
                sug: Some(sug.id),
                kind: 1,
            });
        }
        let ins: Vec<char> = sug.insert.chars().collect();
        if ins.is_empty() {
            pcs.push(Pc {
                ch: '\0',
                key: Key::In(sug.id, 0),
                sug: Some(sug.id),
                kind: 2,
            });
        } else {
            for (i, ch) in ins.iter().enumerate() {
                pcs.push(Pc {
                    ch: *ch,
                    key: Key::In(sug.id, i as u16),
                    sug: Some(sug.id),
                    kind: 2,
                });
            }
        }
        o = end;
    }
    if o < chars.len() {
        push_plain(&mut pcs, &chars[o..], o);
    } else if pcs.is_empty() {
        pcs.push(Pc {
            ch: '\0',
            key: Key::At(0),
            sug: None,
            kind: 0,
        });
    }
    let lines = wrap(pcs, max_w, ts, font_id, size, cache);
    let mut runs = Vec::new();
    let mut hits = Vec::new();
    for (li, line) in lines.iter().enumerate() {
        let y = y0 + li as f32 * lh;
        let mut x = x0;
        let mut buf = String::new();
        let mut rw = 0.;
        let mut rx = x;
        let mut rkind = 0u8;
        let mut rsug: Option<&'static str> = None;
        let mut open = false;
        let flush = |runs: &mut Vec<Run>,
                     buf: &mut String,
                     rw: &mut f32,
                     rx: f32,
                     y: f32,
                     kind: u8,
                     sug: Option<&'static str>,
                     open: &mut bool| {
            if *open && !buf.is_empty() {
                runs.push(Run {
                    x: rx,
                    y,
                    w: *rw,
                    h: lh,
                    text: buf.clone(),
                    kind,
                    sug,
                    face,
                    color,
                    pill,
                });
            }
            buf.clear();
            *rw = 0.;
            *open = false;
        };
        for (pc, w) in line {
            if open && (rkind != pc.kind || rsug != pc.sug) {
                flush(&mut runs, &mut buf, &mut rw, rx, y, rkind, rsug, &mut open);
            }
            if !open {
                rx = x;
                rkind = pc.kind;
                rsug = pc.sug;
                open = true;
            }
            if pc.ch != '\0' {
                buf.push(pc.ch);
                rw += *w;
            }
            hits.push(Hit {
                key: pc.key,
                x,
                y,
                w: *w,
                h: lh,
                sug: pc.sug,
                kind: pc.kind,
            });
            x += *w;
        }
        flush(&mut runs, &mut buf, &mut rw, rx, y, rkind, rsug, &mut open);
    }
    let h = lines.len().max(1) as f32 * lh;
    Flow { runs, hits, h }
}

fn push_plain(pcs: &mut Vec<Pc>, chars: &[char], from: usize) {
    for (i, ch) in chars.iter().enumerate() {
        pcs.push(Pc {
            ch: *ch,
            key: Key::At((from + i) as u16),
            sug: None,
            kind: 0,
        });
    }
}

fn wrap(
    pcs: Vec<Pc>,
    max_w: f32,
    ts: &TextSystem,
    font_id: FontId,
    size: f32,
    cache: &mut HashMap<(usize, u32, char), f32>,
) -> Vec<Vec<(Pc, f32)>> {
    let mut lines = Vec::new();
    let mut line: Vec<(Pc, f32)> = Vec::new();
    let mut width = 0.;
    let mut space_at: Option<usize> = None;
    for pc in pcs {
        if pc.ch == '\n' {
            lines.push(std::mem::take(&mut line));
            width = 0.;
            space_at = None;
            continue;
        }
        let w = if pc.ch == '\0' {
            0.
        } else {
            advance(ts, font_id, size, pc.ch, cache)
        };
        if width + w > max_w.max(8.) && !line.is_empty() {
            if let Some(i) = space_at {
                let rest = line.split_off(i + 1);
                let rest_w = rest.iter().map(|(_, gw)| *gw).sum();
                lines.push(std::mem::take(&mut line));
                line = rest;
                width = rest_w;
            } else {
                lines.push(std::mem::take(&mut line));
                width = 0.;
            }
            space_at = None;
        }
        if pc.ch == ' ' {
            space_at = Some(line.len());
        }
        line.push((pc, w));
        width += w;
    }
    if !line.is_empty() || lines.is_empty() {
        lines.push(line);
    }
    lines
}

const CLAUDE: &str = "M 233.959793 800.214905 L 468.644287 668.536987 L 472.590637 657.100647 L 468.644287 650.738403 L 457.208069 650.738403 L 417.986633 648.322144 L 283.892639 644.69812 L 167.597321 639.865845 L 54.926208 633.825623 L 26.577238 627.785339 L 3.3e-05 592.751709 L 2.73832 575.27533 L 26.577238 559.248352 L 60.724873 562.228149 L 136.187973 567.382629 L 249.422867 575.194763 L 331.570496 580.026978 L 453.261841 592.671082 L 472.590637 592.671082 L 475.328857 584.859009 L 468.724915 580.026978 L 463.570557 575.194763 L 346.389313 495.785217 L 219.543671 411.865906 L 153.100723 363.543762 L 117.181267 339.060425 L 99.060455 316.107361 L 91.248367 266.01355 L 123.865784 230.093994 L 167.677887 233.073853 L 178.872513 236.053772 L 223.248367 270.201477 L 318.040283 343.570496 L 441.825592 434.738342 L 459.946411 449.798706 L 467.194672 444.64447 L 468.080597 441.020203 L 459.946411 427.409485 L 392.617493 305.718323 L 320.778564 181.932983 L 288.80542 130.630859 L 280.348999 99.865845 C 277.369171 87.221436 275.194641 76.590698 275.194641 63.624268 L 312.322174 13.20813 L 332.8591 6.604126 L 382.389313 13.20813 L 403.248352 31.328979 L 434.013519 101.71814 L 483.865753 212.537048 L 561.181274 363.221497 L 583.812134 407.919434 L 595.892639 449.315491 L 600.40271 461.959839 L 608.214783 461.959839 L 608.214783 454.711609 L 614.577271 369.825623 L 626.335632 265.61084 L 637.771851 131.516846 L 641.718201 93.745117 L 660.402832 48.483276 L 697.530334 24.000122 L 726.52356 37.852417 L 750.362549 72 L 747.060486 94.067139 L 732.886047 186.201416 L 705.100708 330.52356 L 686.979919 427.167847 L 697.530334 427.167847 L 709.61084 415.087341 L 758.496704 350.174561 L 840.644348 247.490051 L 876.885925 206.738342 L 919.167847 161.71814 L 946.308838 140.29541 L 997.61084 140.29541 L 1035.38269 196.429626 L 1018.469849 254.416199 L 965.637634 321.422852 L 921.825562 378.201538 L 859.006714 462.765259 L 819.785278 530.41626 L 823.409424 535.812073 L 832.75177 534.92627 L 974.657776 504.724915 L 1051.328979 490.872559 L 1142.818848 475.167786 L 1184.214844 494.496582 L 1188.724854 514.147644 L 1172.456421 554.335693 L 1074.604126 578.496765 L 959.838989 601.449829 L 788.939636 641.879272 L 786.845764 643.409485 L 789.261841 646.389343 L 866.255127 653.637634 L 899.194702 655.409424 L 979.812134 655.409424 L 1129.932861 666.604187 L 1169.154419 692.537109 L 1192.671265 724.268677 L 1188.724854 748.429688 L 1128.322144 779.194641 L 1046.818848 759.865845 L 856.590759 714.604126 L 791.355774 698.335754 L 782.335693 698.335754 L 782.335693 703.731567 L 836.69812 756.885986 L 936.322205 846.845581 L 1061.073975 962.81897 L 1067.436279 991.490112 L 1051.409424 1014.120911 L 1034.496704 1011.704712 L 924.885986 929.234924 L 882.604126 892.107544 L 786.845764 811.48999 L 780.483276 811.48999 L 780.483276 819.946289 L 802.550415 852.241699 L 919.087341 1027.409424 L 925.127625 1081.127686 L 916.671204 1098.604126 L 886.469849 1109.154419 L 853.288696 1103.114136 L 785.073914 1007.355835 L 714.684631 899.516785 L 657.906067 802.872498 L 650.979858 806.81897 L 617.476624 1167.704834 L 601.771851 1186.147705 L 565.530212 1200 L 535.328857 1177.046997 L 519.302124 1139.919556 L 535.328857 1066.550537 L 554.657776 970.792053 L 570.362488 894.68457 L 584.536926 800.134277 L 592.993347 768.724976 L 592.429626 766.630859 L 585.503479 767.516968 L 514.22821 865.369263 L 405.825531 1011.865906 L 320.053711 1103.677979 L 299.516815 1111.812256 L 263.919525 1093.369263 L 267.221497 1060.429688 L 287.114136 1031.114136 L 405.825531 880.107361 L 477.422913 786.52356 L 523.651062 732.483276 L 523.328918 724.671265 L 520.590698 724.671265 L 205.288605 929.395935 L 149.154434 936.644409 L 124.993355 914.01355 L 127.973183 876.885986 L 139.409409 864.80542 L 234.201385 799.570435 L 233.879227 799.8927 Z";
const OPENAI: &str = "M22.2819 9.8211a5.9847 5.9847 0 0 0-.5157-4.9108 6.0462 6.0462 0 0 0-6.5098-2.9A6.0651 6.0651 0 0 0 4.9807 4.1818a5.9847 5.9847 0 0 0-3.9977 2.9 6.0462 6.0462 0 0 0 .7427 7.0966 5.98 5.98 0 0 0 .511 4.9107 6.051 6.051 0 0 0 6.5146 2.9001A5.9847 5.9847 0 0 0 13.2599 24a6.0557 6.0557 0 0 0 5.7718-4.2058 5.9894 5.9894 0 0 0 3.9977-2.9001 6.0557 6.0557 0 0 0-.7475-7.0729zm-9.022 12.6081a4.4755 4.4755 0 0 1-2.8764-1.0408l.1419-.0804 4.7783-2.7582a.7948.7948 0 0 0 .3927-.6813v-6.7369l2.02 1.1686a.071.071 0 0 1 .038.052v5.5826a4.504 4.504 0 0 1-4.4945 4.4944zm-9.6607-4.1254a4.4708 4.4708 0 0 1-.5346-3.0137l.142.0852 4.783 2.7582a.7712.7712 0 0 0 .7806 0l5.8428-3.3685v2.3324a.0804.0804 0 0 1-.0332.0615L9.74 19.9502a4.4992 4.4992 0 0 1-6.1408-1.6464zM2.3408 7.8956a4.485 4.485 0 0 1 2.3655-1.9728V11.6a.7664.7664 0 0 0 .3879.6765l5.8144 3.3543-2.0201 1.1685a.0757.0757 0 0 1-.071 0l-4.8303-2.7865A4.504 4.504 0 0 1 2.3408 7.872zm16.5963 3.8558L13.1038 8.364 15.1192 7.2a.0757.0757 0 0 1 .071 0l4.8303 2.7913a4.4944 4.4944 0 0 1-.6765 8.1042v-5.6772a.79.79 0 0 0-.407-.667zm2.0107-3.0231l-.142-.0852-4.7735-2.7818a.7759.7759 0 0 0-.7854 0L9.409 9.2297V6.8974a.0662.0662 0 0 1 .0284-.0615l4.8303-2.7866a4.4992 4.4992 0 0 1 6.6802 4.66zM8.3065 12.863l-2.02-1.1638a.0804.0804 0 0 1-.038-.0567V6.0742a4.4992 4.4992 0 0 1 7.3757-3.4537l-.142.0805L8.704 5.459a.7948.7948 0 0 0-.3927.6813zm1.0976-2.3654l2.602-1.4998 2.6069 1.4998v2.9994l-2.5974 1.4997-2.6067-1.4997Z";
const GEMINI: &str = "M11.04 19.32Q12 21.51 12 24q0-2.49.93-4.68.96-2.19 2.58-3.81t3.81-2.55Q21.51 12 24 12q-2.49 0-4.68-.93a12.3 12.3 0 0 1-3.81-2.58 12.3 12.3 0 0 1-2.58-3.81Q12 2.49 12 0q0 2.49-.96 4.68-.93 2.19-2.55 3.81a12.3 12.3 0 0 1-3.81 2.58Q2.49 12 0 12q2.49 0 4.68.96 2.19.93 3.81 2.55t2.55 3.81";
const ARROW: &str = "M13.92 4.07c1.69.66 3.03 1.18 3.94 1.68.46.25.87.53 1.16.86.31.35.51.79.48 1.29-.03.51-.27.92-.62 1.23-.33.3-.77.53-1.25.74-.96.4-2.36.78-4.12 1.26-.56.15-.98.27-1.26.37-.26.1-.38.18-.47.27-.09.09-.17.21-.27.47-.1.28-.22.7-.37 1.26-.48 1.76-.86 3.16-1.26 4.12-.2.49-.44.93-.74 1.25-.32.35-.72.6-1.23.62-.51.03-.94-.17-1.29-.48-.33-.29-.61-.7-.86-1.16-.5-.91-1.02-2.25-1.68-3.94L1.66 7.76C.96 5.99.41 4.59.16 3.51-.09 2.44-.12 1.39.63.63 1.39-.12 2.44-.09 3.51.16c1.08.25 2.48.8 4.25 1.5l6.16 2.41Z";
const DOC_A: &str = "M14 2.5H7.5a2 2 0 0 0-2 2v15a2 2 0 0 0 2 2h9a2 2 0 0 0 2-2V7z";
const DOC_B: &str = "M14 2.5V7h4.5M9 12.5h6M9 16h4";
const PLUS: &str = "M12 5v14M5 12h14";
const CHECK: &str = "M5 12.5l4.5 4.5L19 7.5";

pub(super) fn logo(which: u8, size: f32) -> AnyElement {
    match which {
        0 => glyph(
            CLAUDE,
            [0., 0., 1200., 1200.],
            size,
            size,
            Some(hue(0xd97757ff)),
            None,
            0.,
            1.,
        ),
        1 => glyph(
            GEMINI,
            [0., 0., 24., 24.],
            size,
            size,
            Some(hue(0x1c69ffff)),
            None,
            0.,
            1.,
        ),
        2 => mistral(size),
        _ => glyph(
            OPENAI,
            [0., 0., 24., 24.],
            size,
            size,
            Some(hue(0x1f1f22ff)),
            None,
            0.,
            1.,
        ),
    }
}

pub(super) fn doc_icon(color: Hsla) -> AnyElement {
    let a = glyph(
        DOC_A,
        [0., 0., 24., 24.],
        16.,
        16.,
        None,
        Some((color, 1.8)),
        0.,
        1.,
    );
    let b = glyph(
        DOC_B,
        [0., 0., 24., 24.],
        16.,
        16.,
        None,
        Some((color, 1.8)),
        0.,
        1.,
    );
    div()
        .relative()
        .size(px(16.))
        .child(div().absolute().inset_0().child(a))
        .child(div().absolute().inset_0().child(b))
        .into_any_element()
}

pub(super) fn plus_icon(color: Hsla) -> AnyElement {
    glyph(
        PLUS,
        [0., 0., 24., 24.],
        14.,
        14.,
        None,
        Some((color, 2.)),
        0.,
        1.,
    )
}

pub(super) fn check_icon(color: Hsla) -> AnyElement {
    glyph(
        CHECK,
        [0., 0., 24., 24.],
        14.,
        14.,
        None,
        Some((color, 2.6)),
        0.,
        1.,
    )
}

pub(super) fn arrow_mark(color: Hsla, w: f32, h: f32, press: f32) -> AnyElement {
    glyph(
        ARROW,
        [-2.186, -0.256, 18.514, 22.277],
        w,
        h,
        Some(color),
        Some((hue(0xffffffff), 1.4)),
        21.37,
        press,
    )
}

pub(super) fn spin_ring(id: String, color: Hsla) -> AnyElement {
    div()
        .absolute()
        .inset_0()
        .with_animation(
            id,
            Animation::new(Duration::from_millis(850)).repeat(),
            move |el, t| {
                el.child(
                    canvas(
                        move |_, _, _| {},
                        move |bounds, _, window, _| ring(bounds, color, t, window),
                    )
                    .size_full(),
                )
            },
        )
        .into_any_element()
}

pub(super) fn shimmer(id: String, shine: Hsla) -> AnyElement {
    div()
        .absolute()
        .inset_0()
        .with_animation(
            id,
            Animation::new(Duration::from_millis(1600)).repeat(),
            move |el, t| {
                el.child(
                    canvas(
                        move |_, _, _| {},
                        move |bounds, _, window, _| band(bounds, shine, t, window),
                    )
                    .size_full(),
                )
            },
        )
        .into_any_element()
}

fn mistral(size: f32) -> AnyElement {
    let rows: [(&[u8], u32); 5] = [
        (&[0, 4], 0xffd800ff),
        (&[0, 1, 3, 4], 0xffaf00ff),
        (&[0, 1, 2, 3, 4], 0xff8205ff),
        (&[0, 2, 4], 0xfa500fff),
        (&[0, 4], 0xe10500ff),
    ];
    canvas(
        move |_, _, _| {},
        move |bounds, _, window, _| {
            let ox = bounds.origin.x.as_f32();
            let oy = bounds.origin.y.as_f32();
            let s = bounds.size.width.as_f32() / 29.;
            for (row, (cols, color)) in rows.iter().enumerate() {
                for col in *cols {
                    let x = ox + (*col as f32 * 5. + 2.) * s;
                    let y = oy + (row as f32 * 5. + 2.) * s;
                    let mut path = PathBuilder::fill();
                    rect(&mut path, x, y, 5. * s, 5. * s);
                    paint(path, hue(*color), window);
                }
            }
        },
    )
    .size(px(size))
    .into_any_element()
}

fn glyph(
    d: &str,
    vb: [f32; 4],
    w: f32,
    h: f32,
    fill: Option<Hsla>,
    stroke: Option<(Hsla, f32)>,
    rot: f32,
    press: f32,
) -> AnyElement {
    let segs = parse(d);
    canvas(
        move |_, _, _| {},
        move |bounds, _, window, _| {
            let ox = bounds.origin.x.as_f32();
            let oy = bounds.origin.y.as_f32();
            let sx = bounds.size.width.as_f32() / vb[2];
            let sy = bounds.size.height.as_f32() / vb[3];
            let map = |x: f32, y: f32| {
                let (x, y) = turn(x, y, rot);
                let mut mx = ox + (x - vb[0]) * sx;
                let mut my = oy + (y - vb[1]) * sy;
                if press < 0.999 {
                    let ax = ox + 2.;
                    let ay = oy + 1.;
                    mx = ax + (mx - ax) * press;
                    my = ay + (my - ay) * press;
                }
                point(px(mx), px(my))
            };
            if let Some((color, width)) = stroke {
                paint(
                    build(&segs, &map, sx, sy, Some(width * (sx + sy) * 0.5)),
                    color,
                    window,
                );
            }
            if let Some(color) = fill {
                if stroke.is_some() {
                    let shadow = |x: f32, y: f32| {
                        let p = map(x, y);
                        point(px(p.x.as_f32() + 1.), px(p.y.as_f32() + 1.5))
                    };
                    paint(build(&segs, &shadow, sx, sy, None), hue(0x00000038), window);
                }
                paint(build(&segs, &map, sx, sy, None), color, window);
            }
        },
    )
    .w(px(w))
    .h(px(h))
    .into_any_element()
}

fn ring(bounds: Bounds<Pixels>, color: Hsla, t: f32, window: &mut Window) {
    let w = bounds.size.width.as_f32();
    let ox = bounds.origin.x.as_f32() + w * 0.5;
    let oy = bounds.origin.y.as_f32() + w * 0.5;
    let r = (w * 0.5 - 1.1).max(1.);
    let a0 = t * TAU - 1.2;
    let mut path = stroke_pen(1.6);
    arc(&mut path, ox, oy, r, a0, a0 + TAU * 0.72);
    paint(path, color, window);
}

fn band(bounds: Bounds<Pixels>, shine: Hsla, t: f32, window: &mut Window) {
    let ox = bounds.origin.x.as_f32();
    let oy = bounds.origin.y.as_f32();
    let w = bounds.size.width.as_f32();
    let h = bounds.size.height.as_f32();
    let bw = w * 0.28;
    let x = ox + w * (1.15 - t * 1.3) - bw;
    let mut path = PathBuilder::fill();
    path.move_to(point(px(x), px(oy)));
    path.line_to(point(px(x + bw), px(oy)));
    path.line_to(point(px(x + bw * 0.45), px(oy + h)));
    path.line_to(point(px(x - bw * 0.55), px(oy + h)));
    path.close();
    paint(path, shine, window);
}

fn rect(path: &mut PathBuilder, x: f32, y: f32, w: f32, h: f32) {
    path.move_to(point(px(x), px(y)));
    path.line_to(point(px(x + w), px(y)));
    path.line_to(point(px(x + w), px(y + h)));
    path.line_to(point(px(x), px(y + h)));
    path.close();
}

fn arc(path: &mut PathBuilder, cx: f32, cy: f32, r: f32, a0: f32, a1: f32) {
    let steps = ((a1 - a0).abs() / std::f32::consts::FRAC_PI_2)
        .ceil()
        .max(1.) as i32;
    let da = (a1 - a0) / steps as f32;
    for i in 0..steps {
        let a = a0 + da * i as f32;
        let b = a + da;
        let k = (4. / 3.) * (da / 4.).tan();
        let (x0, y0) = (cx + r * a.cos(), cy + r * a.sin());
        let (x3, y3) = (cx + r * b.cos(), cy + r * b.sin());
        if i == 0 {
            path.move_to(point(px(x0), px(y0)));
        }
        path.cubic_bezier_to(
            point(px(x3), px(y3)),
            point(px(x0 - k * r * a.sin()), px(y0 + k * r * a.cos())),
            point(px(x3 + k * r * b.sin()), px(y3 - k * r * b.cos())),
        );
    }
}

fn stroke_pen(width: f32) -> PathBuilder {
    let mut path = PathBuilder::stroke(px(width.max(0.4)));
    if let PathStyle::Stroke(opt) = &mut path.style {
        opt.line_cap = LineCap::Round;
        opt.line_join = LineJoin::Round;
    }
    path
}

fn build(
    segs: &[Seg],
    map: &impl Fn(f32, f32) -> Point<Pixels>,
    sx: f32,
    sy: f32,
    stroke_w: Option<f32>,
) -> PathBuilder {
    let mut path = if let Some(w) = stroke_w {
        stroke_pen(w)
    } else {
        PathBuilder::fill()
    };
    for seg in segs {
        match *seg {
            Seg::M(x, y) => path.move_to(map(x, y)),
            Seg::L(x, y) => path.line_to(map(x, y)),
            Seg::C(x, y, c1x, c1y, c2x, c2y) => {
                path.cubic_bezier_to(map(x, y), map(c1x, c1y), map(c2x, c2y))
            }
            Seg::A(x, y, rx, ry, ang, large, sweep) => {
                if rx < 0.01 || ry < 0.01 {
                    path.line_to(map(x, y));
                } else {
                    path.arc_to(
                        point(px(rx * sx), px(ry * sy)),
                        px(ang),
                        large,
                        sweep,
                        map(x, y),
                    );
                }
            }
            Seg::Z => path.close(),
        }
    }
    if stroke_w.is_none() {
        path.close();
    }
    path
}

fn paint(path: PathBuilder, color: Hsla, window: &mut Window) {
    if let Ok(path) = path.build() {
        window.paint_path(path, color);
    }
}

fn turn(x: f32, y: f32, deg: f32) -> (f32, f32) {
    if deg.abs() < 0.01 {
        return (x, y);
    }
    let r = deg.to_radians();
    let (c, s) = (r.cos(), r.sin());
    (x * c - y * s, x * s + y * c)
}

#[derive(Clone, Copy)]
enum Seg {
    M(f32, f32),
    L(f32, f32),
    C(f32, f32, f32, f32, f32, f32),
    A(f32, f32, f32, f32, f32, bool, bool),
    Z,
}

struct Scan<'a> {
    s: &'a [u8],
    i: usize,
}

impl Scan<'_> {
    fn peek(&self) -> Option<u8> {
        self.s.get(self.i).copied()
    }
    fn skip(&mut self) {
        while matches!(self.peek(), Some(b' ' | b',' | b'\n' | b'\t' | b'\r')) {
            self.i += 1;
        }
    }
    fn num(&mut self) -> Option<f32> {
        self.skip();
        let start = self.i;
        if matches!(self.peek(), Some(b'+' | b'-')) {
            self.i += 1;
        }
        let mut digit = false;
        let mut dot = false;
        while let Some(c) = self.peek() {
            match c {
                b'0'..=b'9' => {
                    digit = true;
                    self.i += 1;
                }
                b'.' if !dot => {
                    dot = true;
                    self.i += 1;
                }
                b'e' | b'E' if digit => {
                    self.i += 1;
                    if matches!(self.peek(), Some(b'+' | b'-')) {
                        self.i += 1;
                    }
                    while matches!(self.peek(), Some(b'0'..=b'9')) {
                        self.i += 1;
                    }
                    break;
                }
                _ => break,
            }
        }
        if self.i == start || !digit && !dot {
            return None;
        }
        std::str::from_utf8(&self.s[start..self.i])
            .ok()
            .and_then(|t| t.parse().ok())
    }
    fn pair(&mut self) -> Option<(f32, f32)> {
        Some((self.num()?, self.num()?))
    }
}

fn is_cmd(c: u8) -> bool {
    matches!(
        c,
        b'M' | b'm'
            | b'L'
            | b'l'
            | b'H'
            | b'h'
            | b'V'
            | b'v'
            | b'C'
            | b'c'
            | b'S'
            | b's'
            | b'Q'
            | b'q'
            | b'T'
            | b't'
            | b'A'
            | b'a'
            | b'Z'
            | b'z'
    )
}

fn parse(d: &str) -> Vec<Seg> {
    let mut p = Scan {
        s: d.as_bytes(),
        i: 0,
    };
    let mut out = Vec::new();
    let mut cmd = b'M';
    let mut cx = 0.;
    let mut cy = 0.;
    let mut sx = 0.;
    let mut sy = 0.;
    let mut quad: Option<(f32, f32)> = None;
    let mut cubic: Option<(f32, f32)> = None;
    p.skip();
    while p.i < p.s.len() {
        let before = p.i;
        p.skip();
        let Some(c) = p.peek() else { break };
        if is_cmd(c) {
            cmd = c;
            p.i += 1;
        } else if !matches!(c, b'+' | b'-' | b'.' | b'0'..=b'9') {
            break;
        }
        let ok = match cmd {
            b'M' | b'm' => p
                .pair()
                .map(|(x, y)| {
                    let (nx, ny) = if cmd == b'm' {
                        (cx + x, cy + y)
                    } else {
                        (x, y)
                    };
                    out.push(Seg::M(nx, ny));
                    cx = nx;
                    cy = ny;
                    sx = nx;
                    sy = ny;
                    cmd = if cmd == b'm' { b'l' } else { b'L' };
                    quad = None;
                    cubic = None;
                })
                .is_some(),
            b'L' | b'l' => p
                .pair()
                .map(|(x, y)| {
                    let (nx, ny) = if cmd == b'l' {
                        (cx + x, cy + y)
                    } else {
                        (x, y)
                    };
                    out.push(Seg::L(nx, ny));
                    cx = nx;
                    cy = ny;
                    quad = None;
                    cubic = None;
                })
                .is_some(),
            b'H' | b'h' => p
                .num()
                .map(|x| {
                    let nx = if cmd == b'h' { cx + x } else { x };
                    out.push(Seg::L(nx, cy));
                    cx = nx;
                    quad = None;
                    cubic = None;
                })
                .is_some(),
            b'V' | b'v' => p
                .num()
                .map(|y| {
                    let ny = if cmd == b'v' { cy + y } else { y };
                    out.push(Seg::L(cx, ny));
                    cy = ny;
                    quad = None;
                    cubic = None;
                })
                .is_some(),
            b'C' | b'c' => {
                let rel = cmd == b'c';
                match (p.pair(), p.pair(), p.pair()) {
                    (Some((x1, y1)), Some((x2, y2)), Some((x, y))) => {
                        let (c1x, c1y, c2x, c2y, nx, ny) = if rel {
                            (cx + x1, cy + y1, cx + x2, cy + y2, cx + x, cy + y)
                        } else {
                            (x1, y1, x2, y2, x, y)
                        };
                        out.push(Seg::C(nx, ny, c1x, c1y, c2x, c2y));
                        cubic = Some((c2x, c2y));
                        quad = None;
                        cx = nx;
                        cy = ny;
                        true
                    }
                    _ => false,
                }
            }
            b'S' | b's' => {
                let rel = cmd == b's';
                match (p.pair(), p.pair()) {
                    (Some((x2, y2)), Some((x, y))) => {
                        let (c2x, c2y, nx, ny) = if rel {
                            (cx + x2, cy + y2, cx + x, cy + y)
                        } else {
                            (x2, y2, x, y)
                        };
                        let (c1x, c1y) = cubic
                            .map(|(px, py)| (2. * cx - px, 2. * cy - py))
                            .unwrap_or((cx, cy));
                        out.push(Seg::C(nx, ny, c1x, c1y, c2x, c2y));
                        cubic = Some((c2x, c2y));
                        quad = None;
                        cx = nx;
                        cy = ny;
                        true
                    }
                    _ => false,
                }
            }
            b'Q' | b'q' => {
                let rel = cmd == b'q';
                match (p.pair(), p.pair()) {
                    (Some((x1, y1)), Some((x, y))) => {
                        let (qx, qy, nx, ny) = if rel {
                            (cx + x1, cy + y1, cx + x, cy + y)
                        } else {
                            (x1, y1, x, y)
                        };
                        out.push(quad_to(cx, cy, qx, qy, nx, ny));
                        quad = Some((qx, qy));
                        cubic = None;
                        cx = nx;
                        cy = ny;
                        true
                    }
                    _ => false,
                }
            }
            b'T' | b't' => p
                .pair()
                .map(|(x, y)| {
                    let (nx, ny) = if cmd == b't' {
                        (cx + x, cy + y)
                    } else {
                        (x, y)
                    };
                    let (qx, qy) = quad
                        .map(|(px, py)| (2. * cx - px, 2. * cy - py))
                        .unwrap_or((cx, cy));
                    out.push(quad_to(cx, cy, qx, qy, nx, ny));
                    quad = Some((qx, qy));
                    cubic = None;
                    cx = nx;
                    cy = ny;
                })
                .is_some(),
            b'A' | b'a' => {
                let rel = cmd == b'a';
                match (p.num(), p.num(), p.num(), p.num(), p.num(), p.pair()) {
                    (Some(rx), Some(ry), Some(ang), Some(large), Some(sweep), Some((x, y))) => {
                        let (nx, ny) = if rel { (cx + x, cy + y) } else { (x, y) };
                        out.push(Seg::A(
                            nx,
                            ny,
                            rx.abs(),
                            ry.abs(),
                            ang,
                            large >= 0.5,
                            sweep >= 0.5,
                        ));
                        quad = None;
                        cubic = None;
                        cx = nx;
                        cy = ny;
                        true
                    }
                    _ => false,
                }
            }
            b'Z' | b'z' => {
                out.push(Seg::Z);
                cx = sx;
                cy = sy;
                quad = None;
                cubic = None;
                true
            }
            _ => false,
        };
        if !ok || p.i == before {
            break;
        }
    }
    out
}

fn quad_to(x0: f32, y0: f32, qx: f32, qy: f32, x: f32, y: f32) -> Seg {
    Seg::C(
        x,
        y,
        x0 + 2. / 3. * (qx - x0),
        y0 + 2. / 3. * (qy - y0),
        x + 2. / 3. * (qx - x),
        y + 2. / 3. * (qy - y),
    )
}
