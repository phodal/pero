//! Paint, measure, and SVG for the decision tree.
//!
//! Wide layout only: the web stacks under 640px, and GPUI has no container query.
//! Letter-spacing and the Gemini gradient are not available here.
use std::time::Duration;
use gpui_kit::prelude::*;
use gpui_kit::*;
#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) enum Mark {
    Claude, OpenAi, Gemini, Vercel, GitHub, Slack, Status, Launch, Sentry, Salesforce, Stripe, Aws,
    Datadog, Pager, Tree, Check, Alert,
}
#[derive(Clone, Copy)]
pub(super) struct Bit { pub text: &'static str, pub note: Option<(&'static str, &'static str)> }
#[derive(Clone, Copy)]
pub(super) struct Line { pub bits: &'static [Bit] }
#[derive(Clone, Copy)]
pub(super) struct Branch {
    pub label: &'static str, pub mark: Option<Mark>, pub pick: bool, pub lines: &'static [Line],
    pub apps: &'static [Mark], pub next: Option<&'static Follow>,
}
#[derive(Clone, Copy)]
pub(super) struct Follow { pub question: &'static str, pub options: &'static [Branch] }
#[derive(Clone, Copy)]
pub(super) struct Card {
    pub question: &'static str, pub context: &'static str, pub agent: &'static str, pub model: &'static str,
    pub mark: Mark, pub high: bool, pub options: &'static [Branch],
}
#[derive(Clone, Copy)]
pub(super) struct Rect { pub x: f32, pub y: f32, pub w: f32, pub h: f32 }
impl Rect {
    pub fn right(self) -> f32 { self.x + self.w }
    pub fn bottom(self) -> f32 { self.y + self.h }
    pub fn cy(self) -> f32 { self.y + self.h * 0.5 }
}
#[derive(Clone)]
pub(super) struct Row { pub opt: Rect, pub leaf: Option<Rect>, pub subq: Option<Rect>, pub subs: Vec<Rect> }
#[derive(Clone)]
pub(super) struct Outcome { pub rect: Rect, pub other: bool, pub anchor: Rect }
#[derive(Clone)]
pub(super) struct Tree { pub w: f32, pub h: f32, pub root: Rect, pub rows: Vec<Row>, pub out: Option<Outcome>, pub flags: Vec<(u8, Rect)> }
#[derive(Clone, Copy)]
pub(super) struct Ink {
    pub x0: f32, pub y0: f32, pub x1: f32, pub y1: f32, pub down: bool, pub color: u32, pub width: f32,
    pub delay: f32, pub dur: f32,
}
pub(super) struct Paint {
    pub clean: bool, pub card: u32, pub strong: u32, pub ink: u32, pub text: u32, pub muted: u32, pub faint: u32,
    pub line: u32, pub line_strong: u32, pub fill: u32, pub leaf: u32, pub accent: u32, pub link: u32,
    pub link_pick: u32, pub link_hot: u32, pub link_pick_hot: u32, pub high_bg: u32, pub high_fg: u32,
    pub mid_bg: u32, pub mid_fg: u32, pub ok_bg: u32, pub ok_edge: u32, pub ok_fg: u32, pub flag_bg: u32,
    pub flag_edge: u32, pub flag_hot: u32, pub flag_ink: u32, pub tray: u32,
}
pub(super) fn paint(clean: bool) -> Paint {
    if clean {
        Paint {
            clean, card: 0xffffffff, strong: 0x000000ff, ink: 0x000000e0, text: 0x0000009c, muted: 0x00000073,
            faint: 0x00000045, line: 0x0000000f, line_strong: 0x0000001f, fill: 0x0000000f, leaf: 0x00000004,
            accent: 0x0060e2c3, link: 0x00000026, link_pick: 0x0060e26b, link_hot: 0x00000061, link_pick_hot: 0x0060e299,
            high_bg: 0xf52b0018, high_fg: 0xd72400da, mid_bg: 0xff9c0024, mid_fg: 0xb25e00ff, ok_bg: 0x00a43319,
            ok_edge: 0x5fc88a4d, ok_fg: 0x007d2ee0, flag_bg: 0xe8b00029, flag_edge: 0xf28a2e8c, flag_hot: 0xe8b00047,
            flag_ink: 0xb25e00ff, tray: 0xffffffff,
        }
    } else {
        Paint {
            clean, card: 0xffffffff, strong: 0x171717ff, ink: 0x171717ff, text: 0x5f5f5fff, muted: 0x8a8a8aff,
            faint: 0xb8b8b8ff, line: 0xecececff, line_strong: 0xdededeff, fill: 0xf3f3f3ff, leaf: 0xfafafaff,
            accent: 0x4fb0feff, link: 0xd6d6d6ff, link_pick: 0xa9d3f5ff, link_hot: 0xa3a3a3ff, link_pick_hot: 0x4fb0feff,
            high_bg: 0xfde8e5ff, high_fg: 0xc4320aff, mid_bg: 0xfff1e0ff, mid_fg: 0xb25e00ff, ok_bg: 0xe6f6edff,
            ok_edge: 0xa9dcbfff, ok_fg: 0x1e8a4fff, flag_bg: 0xfaf2d9ff, flag_edge: 0xe6c24dff, flag_hot: 0xf4e4b1ff,
            flag_ink: 0x6e3a00ff, tray: 0xf0f0f0ff,
        }
    }
}
pub(super) fn hue(color: u32) -> Hsla {
    rgba(color).into()
}
pub(super) fn mix(a: u32, b: u32, t: f32) -> u32 {
    let t = t.clamp(0., 1.);
    let ch = |shift: u32| {
        let av = ((a >> shift) & 0xff) as f32;
        let bv = ((b >> shift) & 0xff) as f32;
        (av + (bv - av) * t).round() as u32
    };
    (ch(24) << 24) | (ch(16) << 16) | (ch(8) << 8) | ch(0)
}
pub(super) fn scale_alpha(color: u32, alpha: f32) -> u32 {
    let a = (((color & 0xff) as f32) * alpha.clamp(0., 1.)).round() as u32;
    (color & 0xffff_ff00) | a.min(255)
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
pub(super) fn ease_clean(t: f32) -> f32 {
    bezier(t, 0.32, 0.72, 0.24, 1.)
}
pub(super) fn ease_soft(t: f32) -> f32 {
    bezier(t, 0.22, 1., 0.36, 1.)
}
pub(super) fn ease_css(t: f32) -> f32 {
    bezier(t, 0.25, 0.1, 0.25, 1.)
}
pub(super) fn ease_of(clean: bool) -> fn(f32) -> f32 {
    if clean { ease_clean } else { ease_soft }
}
fn layer(x: f32, y: f32, blur: f32, spread: f32, color: u32, inset: bool) -> BoxShadow {
    let mut shadow = BoxShadow::new(px(x), px(y), hue(color)).blur_radius(px(blur)).spread_radius(px(spread));
    if inset {
        shadow = shadow.inset();
    }
    shadow
}
pub(super) fn card_shadow(clean: bool) -> Vec<BoxShadow> {
    if clean {
        vec![layer(0., 0., 0., 0.5, 0x0000000f, false), layer(0., 1., 1., -1., 0x0000001a, false), layer(0., 1., 2., 0., 0x0000000d, false)]
    } else {
        vec![layer(0., 0., 0., 1., 0xecececff, false), layer(0., 1., 2., 0., 0x0000000a, false)]
    }
}
pub(super) fn raised_shadow(clean: bool) -> Vec<BoxShadow> {
    if clean {
        vec![layer(0., 0., 0., 0.5, 0x00000014, false), layer(0., 1., 1., -1., 0x0000001f, false), layer(0., 2., 4., 0., 0x0000000d, false)]
    } else {
        vec![layer(0., 0., 0., 1., 0xe8e8e8ff, false), layer(0., 1., 3., 0., 0x00000012, false)]
    }
}
pub(super) fn lift_shadow(clean: bool) -> Vec<BoxShadow> {
    if clean {
        vec![layer(0., 0., 0., 0.5, 0x0000000f, false), layer(0., 4., 12., -4., 0x00000024, false), layer(0., 1., 2., 0., 0x0000000f, false)]
    } else {
        vec![layer(0., 0., 0., 1., 0xecececff, false), layer(0., 4., 12., -4., 0x00000024, false), layer(0., 1., 2., 0., 0x0000000d, false)]
    }
}
pub(super) fn hot_shadow(clean: bool) -> Vec<BoxShadow> {
    if clean {
        vec![layer(0., 0., 0., 0.5, 0x00000012, false), layer(0., 8., 20., -6., 0x0000002e, false), layer(0., 1., 3., 0., 0x00000012, false)]
    } else {
        vec![layer(0., 0., 0., 1., 0xe8e8e8ff, false), layer(0., 8., 20., -6., 0x0000002e, false), layer(0., 1., 3., 0., 0x0000000f, false)]
    }
}
pub(super) fn pick_shadow(clean: bool) -> Vec<BoxShadow> {
    if clean {
        vec![layer(0., 0., 0., 0.5, 0x0060e23d, false), layer(0., 3., 8., -4., 0x0060e224, false), layer(0., 1., 2., 0., 0x0190fe0d, false)]
    } else {
        vec![layer(0., 0., 0., 1., 0x0060e233, false), layer(0., 3., 8., -4., 0x0060e224, false), layer(0., 1., 2., 0., 0x0190fe0d, false)]
    }
}
pub(super) fn pick_hot_shadow(clean: bool) -> Vec<BoxShadow> {
    if clean {
        vec![layer(0., 0., 0., 0.5, 0x0060e26b, false), layer(0., 8., 22., -6., 0x0060e257, false), layer(0., 2., 4., -1., 0x0060e229, false)]
    } else {
        vec![layer(0., 0., 0., 1., 0x0060e25c, false), layer(0., 8., 22., -6., 0x0060e257, false), layer(0., 2., 4., -1., 0x0060e229, false)]
    }
}
pub(super) fn pop_shadow(clean: bool) -> Vec<BoxShadow> {
    if clean {
        vec![layer(0., 0., 0., 0.5, 0x00000014, false), layer(0., 12., 28., -10., 0x0000002e, false), layer(0., 1., 2., 0., 0x0000000d, false)]
    } else {
        vec![layer(0., 0., 0., 1., 0xecececff, false), layer(0., 16., 36., -12., 0x00000038, false)]
    }
}
pub(super) fn opt_shadow(clean: bool, pick: bool, hot: bool) -> Vec<BoxShadow> {
    if pick && hot {
        pick_hot_shadow(clean)
    } else if pick {
        pick_shadow(clean)
    } else if hot {
        hot_shadow(clean)
    } else {
        card_shadow(clean)
    }
}
pub(super) fn leaf_shadow(clean: bool) -> Vec<BoxShadow> {
    vec![layer(0., 0., 0., if clean { 0.5 } else { 1. }, if clean { 0x0000000f } else { 0xecececff }, true)]
}
pub(super) fn flag_shadow(hot: bool, clean: bool) -> Vec<BoxShadow> {
    let edge = if clean { 0xf28a2e8c } else { 0xe6c24dff };
    if hot {
        vec![layer(0., 0., 0., if clean { 0.5 } else { 1. }, edge, true)]
    } else {
        vec![layer(0., if clean { -1. } else { -1.5 }, 0., 0., edge, true)]
    }
}
pub(super) fn other_shadow(open: bool, clean: bool) -> Vec<BoxShadow> {
    let color = if open { if clean { 0x00000061 } else { 0xa3a3a3ff } } else { if clean { 0x0000001f } else { 0xdededeff } };
    vec![layer(0., 0., 0., if clean { 0.5 } else { 1. }, color, true)]
}
pub(super) fn ok_shadow(clean: bool) -> Vec<BoxShadow> {
    let mut layers = raised_shadow(clean);
    layers.push(layer(0., 0., 0., if clean { 0.5 } else { 1. }, if clean { 0x5fc88a4d } else { 0xa9dcbfff }, false));
    layers
}
pub(super) fn avatar_shadow(clean: bool) -> Vec<BoxShadow> {
    if clean {
        card_shadow(true)
    } else {
        vec![layer(0., 0., 0., 1., 0xecececff, false), layer(0., 1., 2., 0., 0x0000000f, false)]
    }
}
pub(super) fn app_shadow(clean: bool) -> Vec<BoxShadow> {
    let mut layers = card_shadow(clean);
    layers.push(layer(0., 0., 0., 1.5, 0xffffffff, false));
    layers
}
pub(super) fn empty_shadow(clean: bool) -> Vec<BoxShadow> {
    let mut layers = card_shadow(clean);
    layers.push(layer(0., 0., 0., 4., if clean { 0x00a43319 } else { 0xe6f6edff }, false));
    layers
}
pub(super) fn body_shadow(clean: bool) -> Vec<BoxShadow> {
    if clean { vec![] } else { card_shadow(false) }
}
struct Metric {
    tree: f32,
    root: f32,
    gap: f32,
    opt: f32,
    row: f32,
}
fn metric(clean: bool) -> Metric {
    if clean {
        Metric { tree: 900., root: 204., gap: 28., opt: 184., row: 24. }
    } else {
        Metric { tree: 836., root: 210., gap: 44., opt: 200., row: 32. }
    }
}
pub(super) fn wrap_count(text: &str, width: f32, font: f32) -> u32 {
    if text.is_empty() {
        return 1;
    }
    let maxc = ((width / (font * 0.52)).floor() as usize).max(6);
    text.split('\n').map(|part| wrap_part(part, maxc).max(1)).sum::<u32>().max(1)
}
fn wrap_part(text: &str, maxc: usize) -> u32 {
    if text.is_empty() {
        return 1;
    }
    let mut lines = 1u32;
    let mut col = 0usize;
    for word in text.split(' ') {
        let w = word.chars().count().max(1);
        if col == 0 {
            col = place(w, maxc, &mut lines);
        } else if col + 1 + w > maxc {
            lines += 1;
            col = place(w, maxc, &mut lines);
        } else {
            col += 1 + w;
        }
    }
    lines
}
fn place(w: usize, maxc: usize, lines: &mut u32) -> usize {
    if w <= maxc {
        return w;
    }
    *lines += ((w - 1) / maxc) as u32;
    let col = w % maxc;
    if col == 0 { maxc } else { col }
}
fn text_px(text: &str, font: f32) -> f32 {
    text.chars().count() as f32 * font * 0.52
}
fn line_string(line: &Line) -> String {
    line.bits.iter().map(|bit| bit.text).collect()
}
pub(super) fn flag_bits(card: &Card) -> Vec<&Bit> {
    let mut out = Vec::new();
    for opt in card.options {
        if let Some(follow) = opt.next {
            for sub in follow.options {
                push_flags(&mut out, sub.lines);
            }
        } else {
            push_flags(&mut out, opt.lines);
        }
    }
    out
}
fn push_flags<'a>(out: &mut Vec<&'a Bit>, lines: &'a [Line]) {
    for line in lines {
        for bit in line.bits {
            if bit.note.is_some() {
                out.push(bit);
            }
        }
    }
}
fn root_h(card: &Card, clean: bool, inner: f32) -> f32 {
    let who = if clean { 35. } else { 59. };
    let q = wrap_count(card.question, inner, if clean { 13.5 } else { 14. }) as f32 * 20.;
    let c = wrap_count(card.context, inner, 12.) as f32 * 17.;
    14. + who + 10. + q + 6. + c + 15.
}
fn opt_h(opt: &Branch, clean: bool, opt_w: f32) -> f32 {
    let kbd = if clean { 16. } else { 18. };
    let icon = if clean && opt.mark.is_some() { 25. } else { 0. };
    let label_w = (opt_w - 24. - kbd - 8. - icon).max(40.);
    let top = (wrap_count(opt.label, label_w, 13.) as f32 * 18.).max(kbd);
    18. + top + if opt.pick { 16. } else { 0. }
}
fn said_h(draft: &str, opt_w: f32) -> f32 {
    (12. + wrap_count(draft, (opt_w - 24.).max(40.), 13.) as f32 * 20.).max(32.)
}
fn leaf_size(opt: &Branch, clean: bool, right_w: f32) -> (f32, f32) {
    let apps = opt.apps.len();
    let apps_w = if apps == 0 { 0. } else { apps as f32 * 20. - (apps - 1) as f32 * 3. + 12. };
    let text_w = (right_w - 24. - apps_w).max(48.);
    let mut text_h = 0f32;
    let mut widest = 0f32;
    for line in opt.lines {
        let text = line_string(line);
        let flagged = line.bits.iter().any(|bit| bit.note.is_some());
        text_h += wrap_count(&text, text_w, 12.5) as f32 * 18. + if flagged { 2. } else { 0. };
        widest = widest.max(text_px(&text, 12.5).min(text_w));
    }
    let gaps = opt.lines.len().saturating_sub(1) as f32 * if clean { 1. } else { 3. };
    let text_h = text_h + gaps;
    let h = 16. + text_h.max(if apps == 0 { 0. } else { 20. });
    let w = (24. + widest + apps_w).min(right_w).max(80.);
    (w, h.max(36.))
}
fn subq_size(question: &str, right_w: f32) -> (f32, f32) {
    let w = (text_px(question, 12.5) + 20.).min(right_w).max(80.);
    let n = wrap_count(question, (w - 20.).max(40.), 12.5) as f32;
    (w, 12. + n * 17.)
}
fn sopt_size(opt: &Branch, clean: bool, max_w: f32) -> (f32, f32) {
    let icon = if clean && opt.mark.is_some() { 25. } else { 0. };
    let label = text_px(opt.label, 12.5) + icon + if opt.pick { 78. } else { 0. };
    let mut effect_w = 0f32;
    let mut effect_h = 0f32;
    if !opt.lines.is_empty() || !opt.apps.is_empty() {
        let apps = opt.apps.len();
        let apps_w = if apps == 0 { 0. } else { apps as f32 * 20. - (apps - 1) as f32 * 3. + 10. };
        for line in opt.lines {
            let text = line_string(line);
            effect_w = effect_w.max(text_px(&text, 12.));
            effect_h += 17. + if line.bits.iter().any(|bit| bit.note.is_some()) { 2. } else { 0. };
        }
        effect_w += apps_w;
        effect_h += 2.;
    }
    let w = (20. + label.max(effect_w)).min(max_w).max(80.);
    (w, 13. + 18. + effect_h)
}
fn out_size(other: bool, answer: &str, show_answer: bool, agent: &str) -> (f32, f32) {
    if !other {
        return (188., 38.);
    }
    let head = text_px(&format!("Sent to the {}", agent.to_lowercase()), 13.) + 45.;
    if !show_answer {
        return (head.clamp(160., 280.), 59.);
    }
    let n = wrap_count(answer, 256., 12.5) as f32;
    let w = (text_px(answer, 12.5) + 24.).max(head).clamp(160., 280.);
    (w, 44. + n * 18.)
}
pub(super) fn layout(card: &Card, clean: bool, pick: Option<u8>, sub: Option<u8>, sent: bool, open: bool, field_h: f32, draft: &str, answer: &str, show_answer: bool) -> Tree {
    let m = metric(clean);
    let right_x = m.root + m.gap + m.opt + m.row;
    let right_w = (m.tree - right_x).max(120.);
    let mut rows = Vec::new();
    let mut y = 0.;
    for opt in card.options {
        let oh = opt_h(opt, clean, m.opt);
        let mut leaf = None;
        let mut subq = None;
        let mut subs = Vec::new();
        let mut right_h = 0.;
        if let Some(follow) = opt.next {
            let (qw, qh) = subq_size(follow.question, right_w);
            let mut sy = qh + 8.;
            for sub_opt in follow.options {
                let (sw, sh) = sopt_size(sub_opt, clean, (right_w - 22.).max(80.));
                subs.push(Rect { x: right_x + 22., y: sy, w: sw, h: sh });
                sy += sh + 6.;
            }
            if !subs.is_empty() {
                sy -= 6.;
            }
            subq = Some(Rect { x: right_x, y: 0., w: qw, h: qh });
            right_h = sy;
        } else if !opt.lines.is_empty() || !opt.apps.is_empty() {
            let (lw, lh) = leaf_size(opt, clean, right_w);
            leaf = Some(Rect { x: right_x, y: 0., w: lw, h: lh });
            right_h = lh;
        }
        let row_h = oh.max(right_h);
        let opt_y = y + (row_h - oh) * 0.5;
        let right_y = y + (row_h - right_h) * 0.5;
        if let Some(rect) = leaf.as_mut() {
            rect.y = right_y;
        }
        if let Some(rect) = subq.as_mut() {
            rect.y = right_y;
        }
        for rect in &mut subs {
            rect.y += right_y;
        }
        rows.push(Row { opt: Rect { x: m.root + m.gap, y: opt_y, w: m.opt, h: oh }, leaf, subq, subs });
        y += row_h + 14.;
    }
    let other_i = card.options.len() as u8;
    let other_h = if sent && pick == Some(other_i) {
        said_h(draft, m.opt)
    } else if open {
        field_h
    } else {
        36.
    };
    let other = Rect { x: m.root + m.gap, y, w: m.opt, h: other_h };
    rows.push(Row { opt: other, leaf: None, subq: None, subs: Vec::new() });
    y += other_h;
    let branches_h = y;
    let root = root_h(card, clean, m.root - 32.);
    let grid = root.max(branches_h);
    let root_y = (grid - root) * 0.5;
    let off = (grid - branches_h) * 0.5;
    for row in &mut rows {
        row.opt.y += off;
        if let Some(rect) = row.leaf.as_mut() {
            rect.y += off;
        }
        if let Some(rect) = row.subq.as_mut() {
            rect.y += off;
        }
        for rect in &mut row.subs {
            rect.y += off;
        }
    }
    let mut flags = Vec::new();
    let mut n = 0u8;
    for (i, opt) in card.options.iter().enumerate() {
        if let Some(follow) = opt.next {
            for (j, sub) in follow.options.iter().enumerate() {
                let before = n;
                for line in sub.lines {
                    for bit in line.bits {
                        if bit.note.is_some() {
                            n += 1;
                        }
                    }
                }
                if n > before {
                    if let Some(rect) = rows[i].subs.get(j).copied() {
                        for k in before..n {
                            flags.push((k, rect));
                        }
                    }
                }
            }
        } else if let Some(rect) = rows[i].leaf {
            for line in opt.lines {
                for bit in line.bits {
                    if bit.note.is_some() {
                        flags.push((n, rect));
                        n += 1;
                    }
                }
            }
        }
    }
    let show = match pick {
        Some(i) if i == other_i => sent,
        Some(i) => {
            let has_next = card.options.get(i as usize).and_then(|opt| opt.next).is_some();
            if has_next { sub.is_some() } else { true }
        }
        None => false,
    };
    let mut out = None;
    let mut h = grid;
    let mut w = m.tree;
    if show {
        if let Some(i) = pick {
            let anchor = if i == other_i {
                rows.last().map(|row| row.opt)
            } else if let Some(j) = sub {
                rows.get(i as usize).and_then(|row| row.subs.get(j as usize).copied())
            } else {
                rows.get(i as usize).and_then(|row| row.leaf.or(Some(row.opt)))
            };
            if let Some(anchor) = anchor {
                let other = i == other_i;
                let (ow, oh) = out_size(other, answer, show_answer, card.agent);
                let (x, y) = if other { (anchor.right() + 24., anchor.y) } else { (anchor.x + 24., anchor.bottom() + 14.) };
                let rect = Rect { x, y, w: ow.min((m.tree - x).max(120.)).clamp(120., 280.), h: oh };
                h = h.max(rect.bottom() + 8.);
                w = w.max(rect.right() + 8.);
                out = Some(Outcome { rect, other, anchor });
            }
        }
    }
    Tree { w, h, root: Rect { x: 0., y: root_y, w: m.root, h: root }, rows, out, flags }
}
pub(super) fn rise(el: impl IntoElement + 'static, id: impl Into<ElementId>, delay: u64, dur: u64, dx: f32, dy: f32, ease: fn(f32) -> f32, fill: bool) -> AnyElement {
    let shell = if fill { div().size_full().child(el) } else { div().child(el) };
    let id = id.into();
    if delay == 0 {
        shell.with_animation(id, Animation::new(Duration::from_millis(dur)).with_easing(ease), move |el, t| el.opacity(t.max(0.001)).ml(px(dx * (1. - t))).mt(px(dy * (1. - t)))).into_any_element()
    } else {
        shell.opacity(0.001).ml(px(dx)).mt(px(dy)).with_animations(id, vec![Animation::new(Duration::from_millis(delay)), Animation::new(Duration::from_millis(dur)).with_easing(ease)], move |el, ix, t| {
            if ix == 0 { el.opacity(0.001).ml(px(dx)).mt(px(dy)) } else { el.opacity(t.max(0.001)).ml(px(dx * (1. - t))).mt(px(dy * (1. - t))) }
        }).into_any_element()
    }
}
pub(super) fn link_layer(id: impl Into<ElementId>, w: f32, h: f32, span: f32, inks: Vec<Ink>, clean: bool) -> AnyElement {
    let ease = ease_of(clean);
    let span = span.max(1.);
    div().absolute().left(px(0.)).top(px(0.)).w(px(w.max(1.))).h(px(h.max(1.))).with_animation(
        id,
        Animation::new(Duration::from_millis(span as u64)),
        move |el, t| {
            let ms = t * span;
            let drawn = inks.clone();
            el.child(
                canvas(
                    |_, _, _| {},
                    move |bounds, _, window, _| {
                        let ox = bounds.origin.x.as_f32();
                        let oy = bounds.origin.y.as_f32();
                        for ink in &drawn {
                            paint_ink(ox, oy, ink, ms, ease, window);
                        }
                    },
                )
                .w(px(w.max(1.)))
                .h(px(h.max(1.))),
            )
        },
    )
    .into_any_element()
}
fn paint_ink(ox: f32, oy: f32, ink: &Ink, ms: f32, ease: fn(f32) -> f32, window: &mut Window) {
    let raw = ((ms - ink.delay) / ink.dur.max(1.)).clamp(0., 1.);
    if raw <= 0.001 || (ink.color & 0xff) == 0 || ink.width < 0.2 {
        return;
    }
    let progress = ease(raw);
    let (segs, len) = elbow(ink.x0, ink.y0, ink.x1, ink.y1, ink.down);
    if len < 0.5 {
        return;
    }
    let mut path = stroke_pen(ink.width);
    if progress < 0.985 {
        path = path.dash_array(&[px((len * progress).max(0.4)), px(len)]);
    }
    emit(&mut path, ox, oy, &segs);
    if let Ok(path) = path.build() {
        window.paint_path(path, hue(ink.color));
    }
}
enum Seg {
    M(f32, f32),
    L(f32, f32),
    C(f32, f32, f32, f32, f32, f32),
}
fn elbow(x0: f32, y0: f32, x1: f32, y1: f32, down: bool) -> (Vec<Seg>, f32) {
    let mut segs = vec![Seg::M(x0, y0)];
    let mut len = 0.;
    if down {
        if x1 - x0 < 2. {
            segs.push(Seg::L(x0, y1));
            return (segs, (y1 - y0).abs());
        }
        let rad = 8f32.min(((y1 - y0) * 0.5).max(0.)).min(((x1 - x0) * 0.5).max(0.));
        let yb = y1 - rad;
        segs.push(Seg::L(x0, yb));
        len += (yb - y0).abs();
        len += quad(&mut segs, (x0, yb), (x0, y1), (x0 + rad, y1));
        segs.push(Seg::L(x1, y1));
        len += (x1 - (x0 + rad)).abs();
    } else if (y1 - y0).abs() < 2. {
        segs.push(Seg::L(x1, y0));
        len += (x1 - x0).abs();
    } else {
        let mid = (x0 + (x1 - x0) * 0.5).round();
        let rad = 8f32.min((y1 - y0).abs() * 0.5).min(((x1 - x0) * 0.5).max(0.));
        let sgn = if y1 >= y0 { 1. } else { -1. };
        let x_in = mid - rad;
        segs.push(Seg::L(x_in, y0));
        len += (x_in - x0).abs();
        len += quad(&mut segs, (x_in, y0), (mid, y0), (mid, y0 + sgn * rad));
        let yb = y1 - sgn * rad;
        segs.push(Seg::L(mid, yb));
        len += (yb - (y0 + sgn * rad)).abs();
        len += quad(&mut segs, (mid, yb), (mid, y1), (mid + rad, y1));
        segs.push(Seg::L(x1, y1));
        len += (x1 - (mid + rad)).abs();
    }
    (segs, len)
}
fn quad(segs: &mut Vec<Seg>, p0: (f32, f32), q: (f32, f32), p1: (f32, f32)) -> f32 {
    let c1 = (p0.0 + (q.0 - p0.0) * 2. / 3., p0.1 + (q.1 - p0.1) * 2. / 3.);
    let c2 = (p1.0 + (q.0 - p1.0) * 2. / 3., p1.1 + (q.1 - p1.1) * 2. / 3.);
    segs.push(Seg::C(p1.0, p1.1, c1.0, c1.1, c2.0, c2.1));
    cubic_len(p0, c1, c2, p1)
}
fn cubic_len(p0: (f32, f32), c1: (f32, f32), c2: (f32, f32), p1: (f32, f32)) -> f32 {
    let mut len = 0.;
    let mut prev = p0;
    for i in 1..=8 {
        let t = i as f32 / 8.;
        let u = 1. - t;
        let p = (
            u * u * u * p0.0 + 3. * u * u * t * c1.0 + 3. * u * t * t * c2.0 + t * t * t * p1.0,
            u * u * u * p0.1 + 3. * u * u * t * c1.1 + 3. * u * t * t * c2.1 + t * t * t * p1.1,
        );
        len += ((p.0 - prev.0).powi(2) + (p.1 - prev.1).powi(2)).sqrt();
        prev = p;
    }
    len
}
fn emit(path: &mut PathBuilder, ox: f32, oy: f32, segs: &[Seg]) {
    let p = |x: f32, y: f32| point(px(ox + x), px(oy + y));
    for seg in segs {
        match *seg {
            Seg::M(x, y) => path.move_to(p(x, y)),
            Seg::L(x, y) => path.line_to(p(x, y)),
            Seg::C(x, y, c1x, c1y, c2x, c2y) => path.cubic_bezier_to(p(x, y), p(c1x, c1y), p(c2x, c2y)),
        }
    }
}
fn stroke_pen(width: f32) -> PathBuilder {
    let mut path = PathBuilder::stroke(px(width));
    if let PathStyle::Stroke(opt) = &mut path.style {
        opt.line_cap = LineCap::Round;
        opt.line_join = LineJoin::Round;
    }
    path
}
fn fill_pen() -> PathBuilder {
    let mut path = PathBuilder::fill();
    if let PathStyle::Fill(opt) = &mut path.style {
        opt.fill_rule = FillRule::NonZero;
    }
    path
}
pub(super) fn glyph(mark: Mark, size: f32, color: Hsla) -> AnyElement {
    canvas(
        |_, _, _| {},
        move |bounds, _, window, _| {
            paint_mark(mark, bounds.origin.x.as_f32(), bounds.origin.y.as_f32(), size, color, window);
        },
    )
    .w(px(size))
    .h(px(size))
    .into_any_element()
}
fn paint_mark(mark: Mark, ox: f32, oy: f32, size: f32, color: Hsla, window: &mut Window) {
    match mark {
        Mark::Check => stroke_at(CHECK_D, ox, oy, size / 24., 1.8, color, window),
        Mark::Alert => {
            let s = size / 24.;
            stroke_at(ALERT_0, ox, oy, s, 1.8, color, window);
            stroke_at(ALERT_1, ox, oy, s, 2., color, window);
            stroke_at(ALERT_2, ox, oy, s, 2.4, color, window);
        }
        Mark::Tree => tree_mark(ox, oy, size, color, window),
        Mark::Stripe => stripe_mark(ox, oy, size, window),
        Mark::Slack => {
            let s = size / 49.883;
            let fills = [0x36c5f0ff, 0x36c5f0ff, 0x2eb67dff, 0x2eb67dff, 0xe01e5aff, 0xe01e5aff, 0xecb22eff, 0xecb22eff];
            let paths = [SLACK_0, SLACK_1, SLACK_2, SLACK_3, SLACK_4, SLACK_5, SLACK_6, SLACK_7];
            for (d, fill) in paths.iter().zip(fills) {
                fill_at(d, ox, oy, s, hue(fill), window);
            }
        }
        Mark::Claude => fill_at(CLAUDE_D, ox, oy, size / 1200., hue(0xd97757ff), window),
        Mark::Gemini => fill_at(GEMINI_D, ox, oy, size / 24., hue(0x1c69ffff), window),
        Mark::Status => fill_at(STATUS_D, ox, oy, size / 24., hue(0x0052ccff), window),
        Mark::Salesforce => fill_at(SALES_D, ox, oy, size / 24., hue(0x00a1e0ff), window),
        Mark::Pager => fill_at(PAGER_D, ox, oy, size / 24., hue(0x06ac38ff), window),
        Mark::Datadog => fill_at(DATADOG_D, ox, oy, size / 24., hue(0x632ca6ff), window),
        Mark::OpenAi => fill_at(OPENAI_D, ox, oy, size / 24., color, window),
        Mark::Vercel => fill_at(VERCEL_D, ox, oy, size / 24., color, window),
        Mark::GitHub => fill_at(GITHUB_D, ox, oy, size / 24., color, window),
        Mark::Launch => fill_at(LAUNCH_D, ox, oy, size / 24., color, window),
        Mark::Sentry => fill_at(SENTRY_D, ox, oy, size / 24., color, window),
        Mark::Aws => fill_at(AWS_D, ox, oy, size / 24., color, window),
    }
}
fn stroke_at(d: &str, ox: f32, oy: f32, scale: f32, width: f32, color: Hsla, window: &mut Window) {
    let mut path = stroke_pen(width * scale);
    trace(d, &mut path, ox, oy, scale, scale);
    if let Ok(path) = path.build() {
        window.paint_path(path, color);
    }
}
fn fill_at(d: &str, ox: f32, oy: f32, scale: f32, color: Hsla, window: &mut Window) {
    let mut path = fill_pen();
    trace(d, &mut path, ox, oy, scale, scale);
    if !d.trim_end().ends_with(['z', 'Z']) {
        path.close();
    }
    if let Ok(path) = path.build() {
        window.paint_path(path, color);
    }
}
fn tree_mark(ox: f32, oy: f32, size: f32, color: Hsla, window: &mut Window) {
    let s = size / 16.;
    let mut path = stroke_pen(1.4 * s);
    for (cx, cy) in [(3.5, 8.), (12.5, 3.5), (12.5, 12.5)] {
        circle(&mut path, ox, oy, s, cx, cy, 2.);
    }
    trace(TREE_D, &mut path, ox, oy, s, s);
    if let Ok(path) = path.build() {
        window.paint_path(path, color);
    }
}
fn circle(path: &mut PathBuilder, ox: f32, oy: f32, s: f32, cx: f32, cy: f32, r: f32) {
    let k = 0.55228475;
    let p = |x: f32, y: f32| point(px(ox + x * s), px(oy + y * s));
    path.move_to(p(cx + r, cy));
    path.cubic_bezier_to(p(cx, cy + r), p(cx + r, cy + k * r), p(cx + k * r, cy + r));
    path.cubic_bezier_to(p(cx - r, cy), p(cx - k * r, cy + r), p(cx - r, cy + k * r));
    path.cubic_bezier_to(p(cx, cy - r), p(cx - r, cy - k * r), p(cx - k * r, cy - r));
    path.cubic_bezier_to(p(cx + r, cy), p(cx + k * r, cy - r), p(cx + r, cy - k * r));
    path.close();
}
fn stripe_mark(ox: f32, oy: f32, size: f32, window: &mut Window) {
    let s = size / 24.;
    let mut bg = fill_pen();
    round_rect(&mut bg, ox, oy, s, 24., 24., 6.);
    if let Ok(path) = bg.build() {
        window.paint_path(path, hue(0x635bffff));
    }
    let mut fg = fill_pen();
    trace(STRIPE_D, &mut fg, ox + 5. * s, oy + 5. * s, s * 0.5833, s * 0.5833);
    fg.close();
    if let Ok(path) = fg.build() {
        window.paint_path(path, hue(0xffffffff));
    }
}
fn round_rect(path: &mut PathBuilder, ox: f32, oy: f32, s: f32, w: f32, h: f32, r: f32) {
    let k = 0.55228475;
    let p = |x: f32, y: f32| point(px(ox + x * s), px(oy + y * s));
    path.move_to(p(r, 0.));
    path.line_to(p(w - r, 0.));
    path.cubic_bezier_to(p(w, r), p(w - r + k * r, 0.), p(w, r - k * r));
    path.line_to(p(w, h - r));
    path.cubic_bezier_to(p(w - r, h), p(w, h - r + k * r), p(w - k * r, h));
    path.line_to(p(r, h));
    path.cubic_bezier_to(p(0., h - r), p(r - k * r, h), p(0., h - r + k * r));
    path.line_to(p(0., r));
    path.cubic_bezier_to(p(r, 0.), p(0., r - k * r), p(r - k * r, 0.));
    path.close();
}
fn trace(d: &str, path: &mut PathBuilder, ox: f32, oy: f32, sx: f32, sy: f32) {
    let b = d.as_bytes();
    let mut i = 0usize;
    let mut cmd = 0u8;
    let mut cx = 0f32;
    let mut cy = 0f32;
    let mut sx0 = 0f32;
    let mut sy0 = 0f32;
    let mut ctrl = (0f32, 0f32);
    let mut cubic = false;
    let mut quad = false;
    let map = |x: f32, y: f32| point(px(ox + x * sx), px(oy + y * sy));
    while i < b.len() {
        skip(b, &mut i);
        if i >= b.len() {
            break;
        }
        if is_cmd(b[i]) {
            cmd = b[i];
            i += 1;
        } else if cmd == 0 || cmd == b'Z' || cmd == b'z' {
            break;
        }
        let rel = cmd.is_ascii_lowercase();
        match cmd {
            b'M' | b'm' => {
                let Some((x, y)) = pair(b, &mut i, rel, cx, cy) else { break };
                path.move_to(map(x, y));
                cx = x;
                cy = y;
                sx0 = x;
                sy0 = y;
                cubic = false;
                quad = false;
                cmd = if rel { b'l' } else { b'L' };
            }
            b'L' | b'l' => {
                let Some((x, y)) = pair(b, &mut i, rel, cx, cy) else { break };
                path.line_to(map(x, y));
                cx = x;
                cy = y;
                cubic = false;
                quad = false;
            }
            b'H' | b'h' => {
                let Some(x) = read_num(b, &mut i) else { break };
                let x = if rel { cx + x } else { x };
                path.line_to(map(x, cy));
                cx = x;
                cubic = false;
                quad = false;
            }
            b'V' | b'v' => {
                let Some(y) = read_num(b, &mut i) else { break };
                let y = if rel { cy + y } else { y };
                path.line_to(map(cx, y));
                cy = y;
                cubic = false;
                quad = false;
            }
            b'C' | b'c' => {
                let Some((x1, y1)) = pair(b, &mut i, rel, cx, cy) else { break };
                let Some((x2, y2)) = pair(b, &mut i, rel, cx, cy) else { break };
                let Some((x, y)) = pair(b, &mut i, rel, cx, cy) else { break };
                path.cubic_bezier_to(map(x, y), map(x1, y1), map(x2, y2));
                ctrl = (x2, y2);
                cubic = true;
                quad = false;
                cx = x;
                cy = y;
            }
            b'S' | b's' => {
                let Some((x2, y2)) = pair(b, &mut i, rel, cx, cy) else { break };
                let Some((x, y)) = pair(b, &mut i, rel, cx, cy) else { break };
                let c1 = if cubic { (2. * cx - ctrl.0, 2. * cy - ctrl.1) } else { (cx, cy) };
                path.cubic_bezier_to(map(x, y), map(c1.0, c1.1), map(x2, y2));
                ctrl = (x2, y2);
                cubic = true;
                quad = false;
                cx = x;
                cy = y;
            }
            b'Q' | b'q' | b'T' | b't' => {
                let q = if cmd == b'T' || cmd == b't' {
                    if quad { (2. * cx - ctrl.0, 2. * cy - ctrl.1) } else { (cx, cy) }
                } else {
                    let Some(q) = pair(b, &mut i, rel, cx, cy) else { break };
                    q
                };
                let Some((x, y)) = pair(b, &mut i, rel, cx, cy) else { break };
                let c1 = (cx + (q.0 - cx) * 2. / 3., cy + (q.1 - cy) * 2. / 3.);
                let c2 = (x + (q.0 - x) * 2. / 3., y + (q.1 - y) * 2. / 3.);
                path.cubic_bezier_to(map(x, y), map(c1.0, c1.1), map(c2.0, c2.1));
                ctrl = q;
                cubic = false;
                quad = true;
                cx = x;
                cy = y;
            }
            b'A' | b'a' => {
                let Some(rx) = read_num(b, &mut i) else { break };
                let Some(ry) = read_num(b, &mut i) else { break };
                let Some(rot) = read_num(b, &mut i) else { break };
                let Some(large) = read_num(b, &mut i) else { break };
                let Some(sweep) = read_num(b, &mut i) else { break };
                let Some((x, y)) = pair(b, &mut i, rel, cx, cy) else { break };
                if rx.abs() < 1e-4 || ry.abs() < 1e-4 {
                    path.line_to(map(x, y));
                } else {
                    path.arc_to(point(px(rx.abs() * sx.abs()), px(ry.abs() * sy.abs())), px(rot), large > 0.5, sweep > 0.5, map(x, y));
                }
                cx = x;
                cy = y;
                cubic = false;
                quad = false;
            }
            b'Z' | b'z' => {
                path.close();
                cx = sx0;
                cy = sy0;
                cubic = false;
                quad = false;
                cmd = 0;
            }
            _ => break,
        }
    }
}
fn pair(b: &[u8], i: &mut usize, rel: bool, cx: f32, cy: f32) -> Option<(f32, f32)> {
    let x = read_num(b, i)?;
    let y = read_num(b, i)?;
    if rel { Some((cx + x, cy + y)) } else { Some((x, y)) }
}
fn skip(b: &[u8], i: &mut usize) {
    while *i < b.len() && matches!(b[*i], b' ' | b',' | b'\n' | b'\t' | b'\r') {
        *i += 1;
    }
}
fn is_cmd(c: u8) -> bool {
    matches!(c, b'M' | b'm' | b'L' | b'l' | b'H' | b'h' | b'V' | b'v' | b'C' | b'c' | b'S' | b's' | b'Q' | b'q' | b'T' | b't' | b'A' | b'a' | b'Z' | b'z')
}
fn read_num(b: &[u8], i: &mut usize) -> Option<f32> {
    skip(b, i);
    if *i >= b.len() {
        return None;
    }
    let start = *i;
    if b[*i] == b'+' || b[*i] == b'-' {
        *i += 1;
    }
    let digits = *i;
    while *i < b.len() && b[*i].is_ascii_digit() {
        *i += 1;
    }
    if *i < b.len() && b[*i] == b'.' {
        *i += 1;
        while *i < b.len() && b[*i].is_ascii_digit() {
            *i += 1;
        }
    }
    if *i == digits || (*i == digits && start < *i && (b[start] == b'+' || b[start] == b'-') && *i == start + 1) {
        *i = start;
        return None;
    }
    if *i < b.len() && (b[*i] == b'e' || b[*i] == b'E') {
        let mark = *i;
        *i += 1;
        if *i < b.len() && (b[*i] == b'+' || b[*i] == b'-') {
            *i += 1;
        }
        let exp = *i;
        while *i < b.len() && b[*i].is_ascii_digit() {
            *i += 1;
        }
        if *i == exp {
            *i = mark;
        }
    }
    std::str::from_utf8(&b[start..*i]).ok().and_then(|text| text.parse().ok())
}
const CHECK_D: &str = "M5 14L8.5 17.5L19 6.5";
const ALERT_0: &str = "M13.9248 21H10.0752C5.44476 21 3.12955 21 2.27636 19.4939C1.42317 17.9879 2.60736 15.9914 4.97574 11.9985L6.90057 8.75333C9.17559 4.91778 10.3131 3 12 3C13.6869 3 14.8244 4.91777 17.0994 8.75332L19.0243 11.9985C21.3926 15.9914 22.5768 17.9879 21.7236 19.4939C20.8704 21 18.5552 21 13.9248 21Z";
const ALERT_1: &str = "M12 9V13";
const ALERT_2: &str = "M12 16.8V17";
const TREE_D: &str = "M5.5 8H7.5C8.3 8 8.5 7.6 8.5 6.8V5C8.5 4 9 3.5 10 3.5H10.5M8.5 8.2V11C8.5 12 9 12.5 10 12.5H10.5";
const CLAUDE_D: &str = "M 233.959793 800.214905 L 468.644287 668.536987 L 472.590637 657.100647 L 468.644287 650.738403 L 457.208069 650.738403 L 417.986633 648.322144 L 283.892639 644.69812 L 167.597321 639.865845 L 54.926208 633.825623 L 26.577238 627.785339 L 3.3e-05 592.751709 L 2.73832 575.27533 L 26.577238 559.248352 L 60.724873 562.228149 L 136.187973 567.382629 L 249.422867 575.194763 L 331.570496 580.026978 L 453.261841 592.671082 L 472.590637 592.671082 L 475.328857 584.859009 L 468.724915 580.026978 L 463.570557 575.194763 L 346.389313 495.785217 L 219.543671 411.865906 L 153.100723 363.543762 L 117.181267 339.060425 L 99.060455 316.107361 L 91.248367 266.01355 L 123.865784 230.093994 L 167.677887 233.073853 L 178.872513 236.053772 L 223.248367 270.201477 L 318.040283 343.570496 L 441.825592 434.738342 L 459.946411 449.798706 L 467.194672 444.64447 L 468.080597 441.020203 L 459.946411 427.409485 L 392.617493 305.718323 L 320.778564 181.932983 L 288.80542 130.630859 L 280.348999 99.865845 C 277.369171 87.221436 275.194641 76.590698 275.194641 63.624268 L 312.322174 13.20813 L 332.8591 6.604126 L 382.389313 13.20813 L 403.248352 31.328979 L 434.013519 101.71814 L 483.865753 212.537048 L 561.181274 363.221497 L 583.812134 407.919434 L 595.892639 449.315491 L 600.40271 461.959839 L 608.214783 461.959839 L 608.214783 454.711609 L 614.577271 369.825623 L 626.335632 265.61084 L 637.771851 131.516846 L 641.718201 93.745117 L 660.402832 48.483276 L 697.530334 24.000122 L 726.52356 37.852417 L 750.362549 72 L 747.060486 94.067139 L 732.886047 186.201416 L 705.100708 330.52356 L 686.979919 427.167847 L 697.530334 427.167847 L 709.61084 415.087341 L 758.496704 350.174561 L 840.644348 247.490051 L 876.885925 206.738342 L 919.167847 161.71814 L 946.308838 140.29541 L 997.61084 140.29541 L 1035.38269 196.429626 L 1018.469849 254.416199 L 965.637634 321.422852 L 921.825562 378.201538 L 859.006714 462.765259 L 819.785278 530.41626 L 823.409424 535.812073 L 832.75177 534.92627 L 974.657776 504.724915 L 1051.328979 490.872559 L 1142.818848 475.167786 L 1184.214844 494.496582 L 1188.724854 514.147644 L 1172.456421 554.335693 L 1074.604126 578.496765 L 959.838989 601.449829 L 788.939636 641.879272 L 786.845764 643.409485 L 789.261841 646.389343 L 866.255127 653.637634 L 899.194702 655.409424 L 979.812134 655.409424 L 1129.932861 666.604187 L 1169.154419 692.537109 L 1192.671265 724.268677 L 1188.724854 748.429688 L 1128.322144 779.194641 L 1046.818848 759.865845 L 856.590759 714.604126 L 791.355774 698.335754 L 782.335693 698.335754 L 782.335693 703.731567 L 836.69812 756.885986 L 936.322205 846.845581 L 1061.073975 962.81897 L 1067.436279 991.490112 L 1051.409424 1014.120911 L 1034.496704 1011.704712 L 924.885986 929.234924 L 882.604126 892.107544 L 786.845764 811.48999 L 780.483276 811.48999 L 780.483276 819.946289 L 802.550415 852.241699 L 919.087341 1027.409424 L 925.127625 1081.127686 L 916.671204 1098.604126 L 886.469849 1109.154419 L 853.288696 1103.114136 L 785.073914 1007.355835 L 714.684631 899.516785 L 657.906067 802.872498 L 650.979858 806.81897 L 617.476624 1167.704834 L 601.771851 1186.147705 L 565.530212 1200 L 535.328857 1177.046997 L 519.302124 1139.919556 L 535.328857 1066.550537 L 554.657776 970.792053 L 570.362488 894.68457 L 584.536926 800.134277 L 592.993347 768.724976 L 592.429626 766.630859 L 585.503479 767.516968 L 514.22821 865.369263 L 405.825531 1011.865906 L 320.053711 1103.677979 L 299.516815 1111.812256 L 263.919525 1093.369263 L 267.221497 1060.429688 L 287.114136 1031.114136 L 405.825531 880.107361 L 477.422913 786.52356 L 523.651062 732.483276 L 523.328918 724.671265 L 520.590698 724.671265 L 205.288605 929.395935 L 149.154434 936.644409 L 124.993355 914.01355 L 127.973183 876.885986 L 139.409409 864.80542 L 234.201385 799.570435 L 233.879227 799.8927 Z";
const OPENAI_D: &str = "M22.2819 9.8211a5.9847 5.9847 0 0 0-.5157-4.9108 6.0462 6.0462 0 0 0-6.5098-2.9A6.0651 6.0651 0 0 0 4.9807 4.1818a5.9847 5.9847 0 0 0-3.9977 2.9 6.0462 6.0462 0 0 0 .7427 7.0966 5.98 5.98 0 0 0 .511 4.9107 6.051 6.051 0 0 0 6.5146 2.9001A5.9847 5.9847 0 0 0 13.2599 24a6.0557 6.0557 0 0 0 5.7718-4.2058 5.9894 5.9894 0 0 0 3.9977-2.9001 6.0557 6.0557 0 0 0-.7475-7.0729zm-9.022 12.6081a4.4755 4.4755 0 0 1-2.8764-1.0408l.1419-.0804 4.7783-2.7582a.7948.7948 0 0 0 .3927-.6813v-6.7369l2.02 1.1686a.071.071 0 0 1 .038.052v5.5826a4.504 4.504 0 0 1-4.4945 4.4944zm-9.6607-4.1254a4.4708 4.4708 0 0 1-.5346-3.0137l.142.0852 4.783 2.7582a.7712.7712 0 0 0 .7806 0l5.8428-3.3685v2.3324a.0804.0804 0 0 1-.0332.0615L9.74 19.9502a4.4992 4.4992 0 0 1-6.1408-1.6464zM2.3408 7.8956a4.485 4.485 0 0 1 2.3655-1.9728V11.6a.7664.7664 0 0 0 .3879.6765l5.8144 3.3543-2.0201 1.1685a.0757.0757 0 0 1-.071 0l-4.8303-2.7865A4.504 4.504 0 0 1 2.3408 7.872zm16.5963 3.8558L13.1038 8.364 15.1192 7.2a.0757.0757 0 0 1 .071 0l4.8303 2.7913a4.4944 4.4944 0 0 1-.6765 8.1042v-5.6772a.79.79 0 0 0-.407-.667zm2.0107-3.0231l-.142-.0852-4.7735-2.7818a.7759.7759 0 0 0-.7854 0L9.409 9.2297V6.8974a.0662.0662 0 0 1 .0284-.0615l4.8303-2.7866a4.4992 4.4992 0 0 1 6.6802 4.66zM8.3065 12.863l-2.02-1.1638a.0804.0804 0 0 1-.038-.0567V6.0742a4.4992 4.4992 0 0 1 7.3757-3.4537l-.142.0805L8.704 5.459a.7948.7948 0 0 0-.3927.6813zm1.0976-2.3654l2.602-1.4998 2.6069 1.4998v2.9994l-2.5974 1.4997-2.6067-1.4997Z";
const VERCEL_D: &str = "M24 22.525H0l12-21.05 12 21.05z";
const GITHUB_D: &str = "M12 .297c-6.63 0-12 5.373-12 12 0 5.303 3.438 9.8 8.205 11.385.6.113.82-.258.82-.577 0-.285-.01-1.04-.015-2.04-3.338.724-4.042-1.61-4.042-1.61C4.422 18.07 3.633 17.7 3.633 17.7c-1.087-.744.084-.729.084-.729 1.205.084 1.838 1.236 1.838 1.236 1.07 1.835 2.809 1.305 3.495.998.108-.776.417-1.305.76-1.605-2.665-.3-5.466-1.332-5.466-5.93 0-1.31.465-2.38 1.235-3.22-.135-.303-.54-1.523.105-3.176 0 0 1.005-.322 3.3 1.23.96-.267 1.98-.399 3-.405 1.02.006 2.04.138 3 .405 2.28-1.552 3.285-1.23 3.285-1.23.645 1.653.24 2.873.12 3.176.765.84 1.23 1.91 1.23 3.22 0 4.61-2.805 5.625-5.475 5.92.42.36.81 1.096.81 2.22 0 1.606-.015 2.896-.015 3.286 0 .315.21.69.825.57C20.565 22.092 24 17.592 24 12.297c0-6.627-5.373-12-12-12";
const SLACK_0: &str = "M18.3549 10.4784C15.4713 10.4784 13.1157 8.12279 13.1157 5.2392C13.1157 2.35561 15.4713 0 18.3549 0C21.2385 0 23.5941 2.35561 23.5941 5.2392V10.4784H18.3549Z";
const SLACK_1: &str = "M18.3575 13.12C21.2411 13.12 23.5967 15.4756 23.5967 18.3592C23.5967 21.2428 21.2411 23.5984 18.3575 23.5984H5.2392C2.35561 23.5984 0 21.2428 0 18.3592C0 15.4756 2.35561 13.12 5.2392 13.12H18.3575Z";
const SLACK_2: &str = "M13.1244 18.3592C13.1244 15.4756 15.48 13.12 18.3636 13.12C21.2472 13.12 23.6028 15.4756 23.6028 18.3592C23.6028 21.2428 21.2472 23.5984 18.3636 23.5984H13.1244V18.3592Z";
const SLACK_3: &str = "M10.4785 18.3575C10.4785 21.2411 8.12286 23.5967 5.23927 23.5967C2.35568 23.5967 7.4362e-05 21.2411 7.4362e-05 18.3575V5.2392C7.4362e-05 2.35561 2.35568 0 5.23927 0C8.12286 0 10.4785 2.35561 10.4785 5.2392V18.3575Z";
const SLACK_4: &str = "M10.4784 5.2392C10.4784 8.12279 8.12279 10.4784 5.2392 10.4784C2.35561 10.4784 0 8.12279 0 5.2392C0 2.35561 2.35561 0 5.2392 0H10.4784V5.2392Z";
const SLACK_5: &str = "M13.1157 5.2392C13.1157 2.35561 15.4713 0 18.3549 0C21.2385 0 23.5941 2.35561 23.5941 5.2392V18.3575C23.5941 21.2411 21.2385 23.5967 18.3549 23.5967C15.4713 23.5967 13.1157 21.2411 13.1157 18.3575V5.2392Z";
const SLACK_6: &str = "M5.23927 13.1157C8.12286 13.1157 10.4785 15.4713 10.4785 18.3549C10.4785 21.2385 8.12286 23.5941 5.23927 23.5941C2.35568 23.5941 7.4362e-05 21.2385 7.4362e-05 18.3549V13.1157H5.23927Z";
const SLACK_7: &str = "M5.23927 10.4784C2.35568 10.4784 7.4362e-05 8.12279 7.4362e-05 5.2392C7.4362e-05 2.35561 2.35568 0 5.23927 0H18.3576C21.2412 0 23.5968 2.35561 23.5968 5.2392C23.5968 8.12279 21.2412 10.4784 18.3576 10.4784H5.23927Z";
const STRIPE_D: &str = "M13.976 9.15c-2.172-.806-3.356-1.426-3.356-2.409 0-.831.683-1.305 1.901-1.305 2.227 0 4.515.858 6.09 1.631l.89-5.494C18.252.975 15.697 0 12.165 0 9.667 0 7.589.654 6.104 1.872 4.56 3.147 3.757 4.992 3.757 7.218c0 4.039 2.467 5.76 6.476 7.219 2.585.92 3.445 1.574 3.445 2.583 0 .98-.84 1.545-2.354 1.545-1.875 0-4.965-.921-6.99-2.109l-.9 5.555C5.175 22.99 8.385 24 11.714 24c2.641 0 4.843-.624 6.328-1.813 1.664-1.305 2.525-3.236 2.525-5.732 0-4.128-2.524-5.851-6.594-7.305h.003z";
const GEMINI_D: &str = "M11.04 19.32Q12 21.51 12 24q0-2.49.93-4.68.96-2.19 2.58-3.81t3.81-2.55Q21.51 12 24 12q-2.49 0-4.68-.93a12.3 12.3 0 0 1-3.81-2.58 12.3 12.3 0 0 1-2.58-3.81Q12 2.49 12 0q0 2.49-.96 4.68-.93 2.19-2.55 3.81a12.3 12.3 0 0 1-3.81 2.58Q2.49 12 0 12q2.49 0 4.68.96 2.19.93 3.81 2.55t2.55 3.81";
const SENTRY_D: &str = "M13.91 2.505c-.873-1.448-2.972-1.448-3.844 0L6.904 7.92a15.478 15.478 0 0 1 8.53 12.811h-2.221A13.301 13.301 0 0 0 5.784 9.814l-2.926 5.06a7.65 7.65 0 0 1 4.435 5.848H2.194a.365.365 0 0 1-.298-.534l1.413-2.402a5.16 5.16 0 0 0-1.614-.913L.296 19.275a2.182 2.182 0 0 0 .812 2.999 2.24 2.24 0 0 0 1.086.288h6.983a9.322 9.322 0 0 0-3.845-8.318l1.11-1.922a11.47 11.47 0 0 1 4.95 10.24h5.915a17.242 17.242 0 0 0-7.885-15.28l2.244-3.845a.37.37 0 0 1 .504-.13c.255.14 9.75 16.708 9.928 16.9a.365.365 0 0 1-.327.543h-2.287c.029.612.029 1.223 0 1.831h2.297a2.206 2.206 0 0 0 1.922-3.31z";
const STATUS_D: &str = "M12.008 9.597a5.623 5.623 0 1 1 0 11.245 5.623 5.623 0 0 1 0-11.245zM.154 8.717l3.02 3.574a.639.639 0 0 0 .913.068c4.885-4.379 10.97-4.379 15.84 0a.642.642 0 0 0 .916-.068l3.006-3.574a.646.646 0 0 0-.075-.906c-7.1-6.204-16.462-6.204-23.555 0a.65.65 0 0 0-.065.906z";
const LAUNCH_D: &str = "M9.854 14.5 5 9.647.854 5.5A.5.5 0 0 0 0 5.854V8.44a.5.5 0 0 0 .146.353L5 13.647l.147.146L9.854 18.5l.146.147v-.049c.065.03.134.049.207.049h2.586a.5.5 0 0 0 .353-.854L9.854 14.5zm0-5-4-4a.487.487 0 0 0-.409-.144.515.515 0 0 0-.356.21.493.493 0 0 0-.089.288V8.44a.5.5 0 0 0 .147.353l9 9a.5.5 0 0 0 .853-.354v-2.585a.5.5 0 0 0-.146-.354l-5-5zm1-4a.5.5 0 0 0-.854.354V8.44a.5.5 0 0 0 .147.353l4 4a.5.5 0 0 0 .853-.354V9.854a.5.5 0 0 0-.146-.354l-4-4zm12.647 11.515a3.863 3.863 0 0 1-2.232-1.1l-4.708-4.707a.5.5 0 0 0-.854.354v6.585a.5.5 0 0 0 .5.5H23.5a.5.5 0 0 0 .5-.5v-.6c0-.276-.225-.497-.499-.532zm-5.394.032a.8.8 0 1 1 0-1.6.8.8 0 0 1 0 1.6zM.854 15.5a.5.5 0 0 0-.854.354v2.293a.5.5 0 0 0 .5.5h2.293c.222 0 .39-.135.462-.309a.493.493 0 0 0-.109-.545L.854 15.501zM5 14.647.854 10.5a.5.5 0 0 0-.854.353v2.586a.5.5 0 0 0 .146.353L4.854 18.5l.146.147h2.793a.5.5 0 0 0 .353-.854L5 14.647z";
const SALES_D: &str = "M10.006 5.415a4.195 4.195 0 013.045-1.306c1.56 0 2.954.9 3.69 2.205.63-.3 1.35-.45 2.1-.45 2.85 0 5.159 2.34 5.159 5.22s-2.31 5.22-5.176 5.22c-.345 0-.69-.044-1.02-.104a3.75 3.75 0 01-3.3 1.95c-.6 0-1.155-.15-1.65-.375A4.314 4.314 0 018.88 20.4a4.302 4.302 0 01-4.05-2.82c-.27.062-.54.076-.825.076-2.204 0-4.005-1.8-4.005-4.05 0-1.5.811-2.805 2.01-3.51-.255-.57-.39-1.2-.39-1.846 0-2.58 2.1-4.65 4.65-4.65 1.53 0 2.85.705 3.72 1.8";
const AWS_D: &str = "M6.763 10.036c0 .296.032.535.088.71.064.176.144.368.256.576.04.063.056.127.056.183 0 .08-.048.16-.152.24l-.503.335a.383.383 0 0 1-.208.072c-.08 0-.16-.04-.239-.112a2.47 2.47 0 0 1-.287-.375 6.18 6.18 0 0 1-.248-.471c-.622.734-1.405 1.101-2.347 1.101-.67 0-1.205-.191-1.596-.574-.391-.384-.59-.894-.59-1.533 0-.678.239-1.23.726-1.644.487-.415 1.133-.623 1.955-.623.272 0 .551.024.846.064.296.04.6.104.918.176v-.583c0-.607-.127-1.03-.375-1.277-.255-.248-.686-.367-1.3-.367-.28 0-.568.031-.863.103-.295.072-.583.16-.862.272a2.287 2.287 0 0 1-.28.104.488.488 0 0 1-.127.023c-.112 0-.168-.08-.168-.247v-.391c0-.128.016-.224.056-.28a.597.597 0 0 1 .224-.167c.279-.144.614-.264 1.005-.36a4.84 4.84 0 0 1 1.246-.151c.95 0 1.644.216 2.091.647.439.43.662 1.085.662 1.963v2.586zm-3.24 1.214c.263 0 .534-.048.822-.144.287-.096.543-.271.758-.51.128-.152.224-.32.272-.512.047-.191.08-.423.08-.694v-.335a6.66 6.66 0 0 0-.735-.136 6.02 6.02 0 0 0-.75-.048c-.535 0-.926.104-1.19.32-.263.215-.39.518-.39.917 0 .375.095.655.295.846.191.2.47.296.838.296zm6.41.862c-.144 0-.24-.024-.304-.08-.064-.048-.12-.16-.168-.311L7.586 5.55a1.398 1.398 0 0 1-.072-.32c0-.128.064-.2.191-.2h.783c.151 0 .255.025.31.08.065.048.113.16.16.312l1.342 5.284 1.245-5.284c.04-.16.088-.264.151-.312a.549.549 0 0 1 .32-.08h.638c.152 0 .256.025.32.08.063.048.12.16.151.312l1.261 5.348 1.381-5.348c.048-.16.104-.264.16-.312a.52.52 0 0 1 .311-.08h.743c.127 0 .2.065.2.2 0 .04-.009.08-.017.128a1.137 1.137 0 0 1-.056.2l-1.923 6.17c-.048.16-.104.263-.168.311a.51.51 0 0 1-.303.08h-.687c-.151 0-.255-.024-.32-.08-.063-.056-.119-.16-.15-.32l-1.238-5.148-1.23 5.14c-.04.16-.087.264-.15.32-.065.056-.177.08-.32.08zm10.256.215c-.415 0-.83-.048-1.229-.143-.399-.096-.71-.2-.918-.32-.128-.071-.215-.151-.247-.223a.563.563 0 0 1-.048-.224v-.407c0-.167.064-.247.183-.247.048 0 .096.008.144.024.048.016.12.048.2.08.271.12.566.215.878.279.319.064.63.096.95.096.502 0 .894-.088 1.165-.264a.86.86 0 0 0 .415-.758.777.777 0 0 0-.215-.559c-.144-.151-.416-.287-.807-.415l-1.157-.36c-.583-.183-1.014-.454-1.277-.813a1.902 1.902 0 0 1-.4-1.158c0-.335.073-.63.216-.886.144-.255.335-.479.575-.654.24-.184.51-.32.83-.415.32-.096.655-.136 1.006-.136.175 0 .359.008.535.032.183.024.35.056.518.088.16.04.312.08.455.127.144.048.256.096.336.144a.69.69 0 0 1 .24.2.43.43 0 0 1 .071.263v.375c0 .168-.064.256-.184.256a.83.83 0 0 1-.303-.096 3.652 3.652 0 0 0-1.532-.311c-.455 0-.815.071-1.062.223-.248.152-.375.383-.375.71 0 .224.08.416.24.567.159.152.454.304.877.44l1.134.358c.574.184.99.44 1.237.767.247.327.367.702.367 1.117 0 .343-.072.655-.207.926-.144.272-.336.511-.583.703-.248.2-.543.343-.886.447-.36.111-.734.167-1.142.167zM21.698 16.207c-2.626 1.94-6.442 2.969-9.722 2.969-4.598 0-8.74-1.7-11.87-4.526-.247-.223-.024-.527.272-.351 3.384 1.963 7.559 3.153 11.877 3.153 2.914 0 6.114-.607 9.06-1.852.439-.2.814.287.383.607zM22.792 14.961c-.336-.43-2.22-.207-3.074-.103-.255.032-.295-.192-.063-.36 1.5-1.053 3.967-.75 4.254-.399.287.36-.08 2.826-1.485 4.007-.215.184-.423.088-.327-.151.32-.79 1.03-2.57.695-2.994z";
const DATADOG_D: &str = "M19.57 17.04l-1.997-1.316-1.665 2.782-1.937-.567-1.706 2.604.087.82 9.274-1.71-.538-5.794zm-8.649-2.498l1.488-.204c.241.108.409.15.697.223.45.117.97.23 1.741-.16.18-.088.553-.43.704-.625l6.096-1.106.622 7.527-10.444 1.882zm11.325-2.712l-.602.115L20.488 0 .789 2.285l2.427 19.693 2.306-.334c-.184-.263-.471-.581-.96-.989-.68-.564-.44-1.522-.039-2.127.53-1.022 3.26-2.322 3.106-3.956-.056-.594-.15-1.368-.702-1.898-.02.22.017.432.017.432s-.227-.289-.34-.683c-.112-.15-.2-.199-.319-.4-.085.233-.073.503-.073.503s-.186-.437-.216-.807c-.11.166-.137.48-.137.48s-.241-.69-.186-1.062c-.11-.323-.436-.965-.343-2.424.6.421 1.924.321 2.44-.439.171-.251.288-.939-.086-2.293-.24-.868-.835-2.16-1.066-2.651l-.028.02c.122.395.374 1.223.47 1.625.293 1.218.372 1.642.234 2.204-.116.488-.397.808-1.107 1.165-.71.358-1.653-.514-1.713-.562-.69-.55-1.224-1.447-1.284-1.883-.062-.477.275-.763.445-1.153-.243.07-.514.192-.514.192s.323-.334.722-.624c.165-.109.262-.178.436-.323a9.762 9.762 0 0 0-.456.003s.42-.227.855-.392c-.318-.014-.623-.003-.623-.003s.937-.419 1.678-.727c.509-.208 1.006-.147 1.286.257.367.53.752.817 1.569.996.501-.223.653-.337 1.284-.509.554-.61.99-.688.99-.688s-.216.198-.274.51c.314-.249.66-.455.66-.455s-.134.164-.259.426l.03.043c.366-.22.797-.394.797-.394s-.123.156-.268.358c.277-.002.838.012 1.056.037 1.285.028 1.552-1.374 2.045-1.55.618-.22.894-.353 1.947.68.903.888 1.609 2.477 1.259 2.833-.294.295-.874-.115-1.516-.916a3.466 3.466 0 0 1-.716-1.562 1.533 1.533 0 0 0-.497-.85s.23.51.23.96c0 .246.03 1.165.424 1.68-.039.076-.057.374-.1.43-.458-.554-1.443-.95-1.604-1.067.544.445 1.793 1.468 2.273 2.449.453.927.186 1.777.416 1.997.065.063.976 1.197 1.15 1.767.306.994.019 2.038-.381 2.685l-1.117.174c-.163-.045-.273-.068-.42-.153.08-.143.241-.5.243-.572l-.063-.111c-.348.492-.93.97-1.414 1.245-.633.359-1.363.304-1.838.156-1.348-.415-2.623-1.327-2.93-1.566 0 0-.01.191.048.234.34.383 1.119 1.077 1.872 1.56l-1.605.177.759 5.908c-.337.048-.39.071-.757.124-.325-1.147-.946-1.895-1.624-2.332-.599-.384-1.424-.47-2.214-.314l-.05.059a2.851 2.851 0 0 1 1.863.444c.654.413 1.181 1.481 1.375 2.124.248.822.42 1.7-.248 2.632-.476.662-1.864 1.028-2.986.237.3.481.705.876 1.25.95.809.11 1.577-.03 2.106-.574.452-.464.69-1.434.628-2.456l.714-.104.258 1.834 11.827-1.424zM15.05 6.848c-.034.075-.085.125-.007.37l.004.014.013.032.032.073c.14.287.295.558.552.696.067-.011.136-.019.207-.023.242-.01.395.028.492.08.009-.048.01-.119.005-.222-.018-.364.072-.982-.626-1.308-.264-.122-.634-.084-.757.068a.302.302 0 0 1 .058.013c.186.066.06.13.027.207m1.958 3.392c-.092-.05-.52-.03-.821.005-.574.068-1.193.267-1.328.372-.247.191-.135.523.047.66.511.382.96.638 1.432.575.29-.038.546-.497.728-.914.124-.288.124-.598-.058-.698m-5.077-2.942c.162-.154-.805-.355-1.556.156-.554.378-.571 1.187-.041 1.646.053.046.096.078.137.104a4.77 4.77 0 0 1 1.396-.412c.113-.125.243-.345.21-.745-.044-.542-.455-.456-.146-.749";
const PAGER_D: &str = "M16.965 1.18C15.085.164 13.769 0 10.683 0H3.73v14.55h6.926c2.743 0 4.8-.164 6.61-1.37 1.975-1.303 3.004-3.484 3.004-6.007 0-2.716-1.262-4.896-3.305-5.994zm-5.5 10.326h-4.21V3.113l3.977-.027c3.62-.028 5.43 1.234 5.43 4.128 0 3.113-2.248 4.292-5.197 4.292zM3.73 17.61h3.525V24H3.73Z";
