macro_rules! keep { ($($it:item)*) => { $($it)* }; }
#[rustfmt::skip]
keep! {
// Chart, rows, and motion for the Rate Limit Planner preview.

use std::cell::RefCell;
use std::sync::Arc;
use std::sync::atomic::{AtomicU32, Ordering};

use gpui_kit::prelude::*;
use gpui_kit::*;

use super::gallery::Gallery;
use crate::look::Look;
use super::rate_limit_planner::{
    BUFFER, CARD, CHART_H, CHART_W, CHECK, DAY, LANE, LIMIT, NOW, Readout, Run, SAMPLES, START,
    WHO, clock, ease_css, started, tail, visible, window_of, RateLimitPlannerState,
};

fn hue(color: u32) -> Hsla {
    rgba(color).into()
}

const Y_CAP: f32 = 1.3;

pub(crate) struct Spot {
    x: AtomicU32, y: AtomicU32, w: AtomicU32, h: AtomicU32, }

impl Spot {
    pub(crate) fn new() -> Arc<Self> {
        Arc::new(Self {
            x: AtomicU32::new(0), y: AtomicU32::new(0), w: AtomicU32::new(0), h: AtomicU32::new(0), }) }

    fn put(&self, bounds: Bounds<Pixels>) {
        self.x .store(bounds.origin.x.as_f32().to_bits(), Ordering::Relaxed);
        self.y .store(bounds.origin.y.as_f32().to_bits(), Ordering::Relaxed);
        self.w .store(bounds.size.width.as_f32().to_bits(), Ordering::Relaxed);
        self.h .store(bounds.size.height.as_f32().to_bits(), Ordering::Relaxed); }

    pub(crate) fn get(&self) -> (f32, f32, f32, f32) {
        ( f32::from_bits(self.x.load(Ordering::Relaxed)), f32::from_bits(self.y.load(Ordering::Relaxed)),
            f32::from_bits(self.w.load(Ordering::Relaxed)), f32::from_bits(self.h.load(Ordering::Relaxed)), )
    } }

pub(crate) struct Plot {
    pub total: Vec<f32>,
    pub plan: Vec<f32>,
    pub selected: Vec<f32>,
    pub actual: Vec<f32>,
    pub now_min: f32,
    pub checkpoint_min: Option<f32>,
    pub hover_min: Option<f32>,
    pub accent: u32,
    pub stroke: u32,
    pub actual_ink: u32,
    pub warn: u32,
    pub hair: u32,
    pub wash: u32, }

pub(crate) struct VLine {
    pub x: f32,
    pub color: u32,
    pub width: f32,
    pub dashed: bool, }

pub(crate) fn plot(plot: Plot, spot: Arc<Spot>) -> AnyElement {
    let watch = spot.clone();
    canvas( move |bounds, _, _| watch.put(bounds),
        move |bounds, _, window, _| paint_plot(&plot, bounds, window), ) .absolute() .inset_0()
    .into_any_element() }

pub(crate) fn vlines(lines: Vec<VLine>) -> AnyElement {
    canvas( |_, _, _| {}, move |bounds, _, window, _| {
            let h = bounds.size.height.as_f32().max(1.);
            for line in &lines {
                if line.dashed {
                    let mut y = 0.;
                    while y < h {
                        let mut path = pen(line.width, &[], false);
                        path.move_to(at(bounds.origin, line.x, y));
                        path.line_to(at(bounds.origin, line.x, (y + 2.).min(h)));
                        paint(path, hue(line.color), window);
                        y += 5.; } } else {
                    let mut path = pen(line.width, &[], false);
                    path.move_to(at(bounds.origin, line.x, 0.));
                    path.line_to(at(bounds.origin, line.x, h));
                    paint(path, hue(line.color), window); } } }, ) .absolute() .inset_0() .into_any_element()
}

pub(crate) fn wave_icon(color: Hsla) -> AnyElement {
    glyph(16., 1.4, color, |path, p| {
        path.move_to(p(2.5, 11.5));
        path.cubic_bezier_to(p(6., 5.5), p(4.1, 11.5), p(4.5, 5.5));
        path.cubic_bezier_to(p(9.5, 11.5), p(7.5, 5.5), p(7.9, 11.5));
        path.cubic_bezier_to(p(13., 5.5), p(11.1, 11.5), p(11.4, 5.5));
        path.move_to(p(2.5, 13.5));
        path.line_to(p(13.5, 13.5)); }) }

pub(crate) fn plus_icon(color: Hsla, size: f32) -> AnyElement {
    glyph(size, 1.5, color, move |path, p| {
        let s = size / 16.;
        path.move_to(p(8. * s, 3.5 * s));
        path.line_to(p(8. * s, 12.5 * s));
        path.move_to(p(3.5 * s, 8. * s));
        path.line_to(p(12.5 * s, 8. * s)); }) }

pub(crate) fn cross_icon(color: Hsla, size: f32) -> AnyElement {
    glyph(size, 1.5, color, move |path, p| {
        let s = size / 16.;
        path.move_to(p(4.5 * s, 4.5 * s));
        path.line_to(p(11.5 * s, 11.5 * s));
        path.move_to(p(11.5 * s, 4.5 * s));
        path.line_to(p(4.5 * s, 11.5 * s)); }) }

pub(crate) fn dots_icon(color: Hsla, size: f32) -> AnyElement {
    canvas( |_, _, _| {}, move |bounds, _, window, _| {
            let s = size / 16.;
            for cx in [3.5, 8., 12.5] {
                disk(bounds.origin, cx * s, 8. * s, 1.25 * s, color, window); } }, ) .w(px(size)) .h(px(size))
    .into_any_element() }

pub(crate) fn mark_icon(bits: [u8; 9], color: Hsla) -> AnyElement {
    let mut grid = div().w(px(16.)).h(px(16.)).relative();
    for i in 0..9 {
        if bits[i] == 0 {
            continue; }
        let x = 2. + (i % 3) as f32 * 4.5;
        let y = 2. + (i / 3) as f32 * 4.5;
        grid = grid.child( div() .absolute() .left(px(x)) .top(px(y)) .size(px(3.)) .rounded(px(0.75))
                .bg(color), ); }
    grid.into_any_element() }

fn glyph( size: f32, stroke: f32, color: Hsla,
    draw: impl Fn(&mut PathBuilder, &dyn Fn(f32, f32) -> Point<Pixels>) + 'static, ) -> AnyElement {
    canvas( |_, _, _| {}, move |bounds, _, window, _| {
            let origin = bounds.origin;
            let p = move |x, y| at(origin, x, y);
            let mut path = pen(stroke * size / 16., &[], true);
            draw(&mut path, &p);
            paint(path, color, window); }, ) .w(px(size)) .h(px(size)) .into_any_element() }

fn slash(color: u32, stripe: f32, period: f32) -> Background {
    // The slash shader shortens spacing by sin(45°). Scale so the drawn band matches CSS px.
    let s = std::f32::consts::SQRT_2;
    pattern_slash(hue(color), stripe * s, (period - stripe) * s) }

fn paint_plot(plot: &Plot, bounds: Bounds<Pixels>, window: &mut Window) {
    let w = bounds.size.width.as_f32().max(1.);
    let h = bounds.size.height.as_f32().max(1.);
    let origin = bounds.origin;
    let n = plot.total.len().max(plot.plan.len());
    if n < 2 {
        return; }
    let samples = |src: &[f32]| -> Vec<(f32, f32)> {
        let count = src.len();
        (0..count) .map(|i| {
                let x = i as f32 / (count - 1) as f32 * w;
                (x, y_of(src[i], h)) }) .collect() };
    let plan = samples(&plot.plan);
    let selected = samples(&plot.selected);
    let now_x = (plot.now_min / 1440.).clamp(0., 1.) * w;
    let from = plan .iter() .position(|(x, _)| *x >= now_x - 0.5) .unwrap_or(0);

    let buffer_y = y_of(0.8, h).round() + 0.5;
    rule(origin, w, buffer_y, 1., &[2., 3.], hue(plot.hair), window);
    for (x, width) in hatch_spans(&plot.total, w) {
        fill_rect(origin, x, 0., width, h, hue(0xf044380d), window);
        fill_rect( origin, x, 0., width, h, slash(0xf044384d, 1.5, 6.), window, ); }
    fill_under(&plan, from, h, hue(plot.wash), origin, window);
    fill_under( &selected, 0, h, hue(plot.accent).opacity(0.15), origin, window, );
    rule( origin, w, y_of(1., h), 1., &[3., 4.], hue(plot.warn).opacity(0.6), window, );
    stroke_range( &plan, from, plan.len(), 1.5, &[4., 4.], hue(plot.stroke), true, origin, window, );
    let actual = actual_pts(&plot.actual, plot.now_min, plot.plan.len().max(2), w, h);
    stroke_range( &actual, 0, actual.len(), 1.5, &[], hue(plot.actual_ink), true, origin, window, );
    stroke_range( &selected, 0, selected.len(), 1.5, &[], hue(plot.accent), true, origin, window, );
    for (a, b) in over_ranges(&plot.plan) {
        stroke_range(&plan, a, b, 1.5, &[], hue(plot.warn), true, origin, window); }
    if let Some(minute) = plot.checkpoint_min {
        let x = minute / 1440. * w;
        let mut y = 0.;
        while y < h {
            let mut path = pen(1., &[], false);
            path.move_to(at(origin, x, y));
            path.line_to(at(origin, x, (y + 2.).min(h)));
            paint(path, hue(plot.hair), window);
            y += 5.; } }
    let mut now = pen(1., &[], false);
    now.move_to(at(origin, now_x, 0.));
    now.line_to(at(origin, now_x, h));
    paint(now, hue(plot.actual_ink), window);
    if let Some(minute) = plot.hover_min {
        let x = minute / 1440. * w;
        let mut guide = pen(1., &[], false);
        guide.move_to(at(origin, x, 0.));
        guide.line_to(at(origin, x, h));
        paint(guide, hue(plot.hair), window); } }

fn actual_pts(actual: &[f32], now_min: f32, count: usize, w: f32, h: f32) -> Vec<(f32, f32)> {
    if actual.is_empty() || count < 2 {
        return Vec::new(); }
    let last_minute = (now_min.min(actual.len() as f32) - 1.).max(0.);
    let end = ((last_minute / 1439. * (count - 1) as f32).round() as usize).min(count - 1);
    let mut pts = Vec::with_capacity(end + 2);
    for i in 0..=end {
        let minute = ((i as f32 / (count - 1) as f32) * 1439.).round() as usize;
        let minute = minute.min(actual.len() - 1);
        let x = i as f32 / (count - 1) as f32 * w;
        pts.push((x, y_of(actual[minute], h))); }
    let tip = (now_min.min(actual.len() as f32) as usize) .saturating_sub(1) .min(actual.len() - 1);
    pts.push((now_min / 1440. * w, y_of(actual[tip], h)));
    pts }

fn y_of(value: f32, h: f32) -> f32 {
    h * (1. - value.clamp(0., Y_CAP) / Y_CAP) }

fn hatch_spans(samples: &[f32], w: f32) -> Vec<(f32, f32)> {
    let n = samples.len();
    if n < 2 {
        return Vec::new(); }
    let x_at = |i: f32| i / (n - 1) as f32 * w;
    let mut spans = Vec::new();
    let mut i = 0;
    while i < n {
        if samples[i] <= 1. {
            i += 1;
            continue; }
        let start = i;
        while i < n && samples[i] > 1. {
            i += 1; }
        let end = i - 1;
        let x0 = x_at((start as f32 - 0.5).max(0.));
        let x1 = x_at((end as f32 + 0.5).min((n - 1) as f32));
        spans.push((x0, (x1 - x0).max(2.))); }
    spans }

fn over_ranges(samples: &[f32]) -> Vec<(usize, usize)> {
    let mut ranges = Vec::new();
    let mut i = 0;
    while i < samples.len() {
        if samples[i] <= 1. {
            i += 1;
            continue; }
        let start = i;
        while i < samples.len() && samples[i] > 1. {
            i += 1; }
        ranges.push((start, i)); }
    ranges }

fn fill_under( pts: &[(f32, f32)], from: usize, h: f32, top: Hsla, origin: Point<Pixels>, window: &mut Window,
) {
    if pts.len() < 2 || from >= pts.len().saturating_sub(1) {
        return; }
    for band in 0..8 {
        let y0 = h * band as f32 / 8.;
        let y1 = h * (band + 1) as f32 / 8.;
        let fade = 1. - (y0 + y1) * 0.5 / h;
        if fade < 0.02 {
            continue; }
        let mut path = PathBuilder::fill();
        let mut any = false;
        for i in from..pts.len() - 1 {
            let (x0, c0) = pts[i];
            let (x1, c1) = pts[i + 1];
            let t0 = c0.clamp(y0, y1);
            let b0 = h.clamp(y0, y1);
            let t1 = c1.clamp(y0, y1);
            let b1 = h.clamp(y0, y1);
            if (b0 - t0).abs() < 0.2 && (b1 - t1).abs() < 0.2 {
                continue; }
            path.move_to(at(origin, x0, t0));
            path.line_to(at(origin, x1, t1));
            path.line_to(at(origin, x1, b1));
            path.line_to(at(origin, x0, b0));
            path.close();
            any = true; }
        if any {
            paint(path, top.opacity(fade), window); } } }

fn stroke_range( pts: &[(f32, f32)], from: usize, to: usize, width: f32, dash: &[f32], color: Hsla,
    round: bool, origin: Point<Pixels>, window: &mut Window, ) {
    if pts.len() < 2 || to <= from + 0 {
        return; }
    let to = to.min(pts.len());
    let from = from.min(to.saturating_sub(1));
    if to <= from + 1 && to < 2 {
        return; }
    let mut path = pen(width, dash, round);
    path.move_to(at(origin, pts[from].0, pts[from].1));
    let last = to - 1;
    if last <= from {
        paint(path, color, window);
        return; }
    for n in from..last {
        let p0 = pts[n.saturating_sub(1)];
        let p1 = pts[n];
        let p2 = pts[n + 1];
        let p3 = pts[(n + 2).min(pts.len() - 1)];
        let c1 = (p1.0 + (p2.0 - p0.0) / 6., p1.1 + (p2.1 - p0.1) / 6.);
        let c2 = (p2.0 - (p3.0 - p1.0) / 6., p2.1 - (p3.1 - p1.1) / 6.);
        path.cubic_bezier_to( at(origin, p2.0, p2.1), at(origin, c1.0, c1.1), at(origin, c2.0, c2.1), ); }
    paint(path, color, window); }

fn rule( origin: Point<Pixels>, w: f32, y: f32, width: f32, dash: &[f32], color: Hsla, window: &mut Window,
) {
    let mut path = pen(width, dash, false);
    path.move_to(at(origin, 0., y));
    path.line_to(at(origin, w, y));
    paint(path, color, window); }

fn fill_rect( origin: Point<Pixels>, x: f32, y: f32, w: f32, h: f32, color: impl Into<Background>,
    window: &mut Window, ) {
    let mut path = PathBuilder::fill();
    path.move_to(at(origin, x, y));
    path.line_to(at(origin, x + w, y));
    path.line_to(at(origin, x + w, y + h));
    path.line_to(at(origin, x, y + h));
    path.close();
    paint(path, color, window); }

fn disk(origin: Point<Pixels>, cx: f32, cy: f32, r: f32, color: Hsla, window: &mut Window) {
    let k = 0.55228475;
    let mut path = PathBuilder::fill();
    path.move_to(at(origin, cx + r, cy));
    path.cubic_bezier_to( at(origin, cx, cy + r), at(origin, cx + r, cy + k * r),
        at(origin, cx + k * r, cy + r), );
    path.cubic_bezier_to( at(origin, cx - r, cy), at(origin, cx - k * r, cy + r),
        at(origin, cx - r, cy + k * r), );
    path.cubic_bezier_to( at(origin, cx, cy - r), at(origin, cx - r, cy - k * r),
        at(origin, cx - k * r, cy - r), );
    path.cubic_bezier_to( at(origin, cx + r, cy), at(origin, cx + k * r, cy - r),
        at(origin, cx + r, cy - k * r), );
    path.close();
    paint(path, color, window); }

fn at(origin: Point<Pixels>, x: f32, y: f32) -> Point<Pixels> {
    point(origin.x + px(x), origin.y + px(y)) }

fn pen(width: f32, dash: &[f32], round: bool) -> PathBuilder {
    let mut path = PathBuilder::stroke(px(width.max(0.4)));
    if !dash.is_empty() {
        let dashes: Vec<Pixels> = dash.iter().copied().map(px).collect();
        path = path.dash_array(&dashes); }
    if let PathStyle::Stroke(opt) = &mut path.style {
        opt.line_cap = if round { LineCap::Round } else { LineCap::Butt };
        opt.line_join = LineJoin::Round; }
    path }

fn paint(path: PathBuilder, color: impl Into<Background>, window: &mut Window) {
    if let Ok(path) = path.build() {
        window.paint_path(path, color); } }

const PALETTE: [u32; 7] = [
    0x0190feff, 0xa651f0ff, 0x13b3a0ff, 0xee3e9eff, 0x14b3f0ff, 0x5fc88aff, 0xe8b000ff, ];

#[derive(Clone, Copy, PartialEq, Eq)]
enum Phase {
    Running, Done, }

struct Skin {
    clean: bool, card: u32, strong: u32, ink: u32, text: u32, muted: u32, faint: u32, line: u32, hair: u32, fill: u32,
    warn: u32, warn_ink: u32, ok: u32, ok_bg: u32, close: u32, close_bg: u32, warn_bg: u32, button: u32,
    on_button: u32, tag: u32, tag_over: u32, card_r: f32, badge_r: f32, ctrl_r: f32, sm_r: f32, pop_r: f32,
    title: f32, title_w: FontWeight, badge_x: f32, axis: f32, axis_c: u32, }

fn with_alpha(color: u32, alpha: f32) -> u32 {
    (color & 0xffff_ff00) | (alpha.clamp(0., 1.) * 255.).round() as u32 }

fn mix(a: u32, b: u32, t: f32) -> u32 {
    let t = t.clamp(0., 1.);
    let ch = |shift: u32| {
        let av = (a >> shift) & 255;
        let bv = (b >> shift) & 255;
        (av as f32 * t + bv as f32 * (1. - t)).round() as u32 };
    (ch(24) << 24) | (ch(16) << 16) | (ch(8) << 8) | ch(0) }

fn phase(run: &Run) -> Option<Phase> {
    if !started(run.at) {
        return None; }
    let t = window_of(run.at);
    let span = tail(run).min(DAY - t);
    if window_of(NOW) < t + span {
        Some(Phase::Running) } else {
        Some(Phase::Done) } }

fn adjusted(total: &[f32], actual: &[f64]) -> Vec<f32> {
    let mut out = total.to_vec();
    if actual.is_empty() || out.len() < 2 {
        return out; }
    let now = window_of(NOW);
    let k = ((now as f32 / 1439.) * (out.len() - 1) as f32).round() as usize;
    let k = k.min(out.len() - 1);
    let tip = actual[(now as usize).min(actual.len()).saturating_sub(1)];
    let delta = (tip / LIMIT) as f32 - out[k];
    let n = out.len();
    for i in k..n {
        let minutes = (i - k) as f32 / (n - 1) as f32 * 1440.;
        out[i] = (out[i] + delta * (-minutes / 40.).exp()).max(0.); }
    out }

fn compact(n: f64) -> String {
    if n >= 1_000_000. {
        let digits = if n >= 10_000_000. { 0 } else { 1 };
        format!("{:.*}M", digits, n / 1_000_000.) } else if n >= 1_000. {
        format!("{}k", (n / 1_000.).round() as i64) } else {
        format!("{}", n.round() as i64) } }

fn percent(value: f64) -> String {
    format!("{}%", (value / LIMIT * 100.).round() as i64) }

fn color_of(runs: &[Run], id: &str) -> u32 {
    let index = runs.iter().position(|run| run.id == id).unwrap_or(0);
    PALETTE[index % PALETTE.len()] }

fn mark_bits(id: &str) -> [u8; 9] {
    let mut hash: u32 = 0;
    for byte in id.bytes() {
        hash = hash.wrapping_mul(31).wrapping_add(byte as u32); }
    for i in 0..64 {
        let n = (hash >> (i % 26)) & 63;
        let mut bits = [0u8; 9];
        let mut on = 0u32;
        for row in 0..3 {
            let lo = ((n >> (row * 2)) & 1) as u8;
            let hi = ((n >> (row * 2 + 1)) & 1) as u8;
            bits[row * 3] = lo;
            bits[row * 3 + 1] = hi;
            bits[row * 3 + 2] = lo;
            on += lo as u32 + hi as u32 + lo as u32; }
        if on >= 5 {
            return bits; }
        hash = hash.wrapping_mul(1_103_515_245).wrapping_add(12345); }
    [1, 0, 1, 0, 1, 0, 1, 0, 1] }

fn nums() -> FontFeatures {
    FontFeatures(Arc::new(vec![("tnum".into(), 1)])) }

fn text_px(text: &str, size: f32) -> f32 {
    text.chars().count() as f32 * size * 0.56 }

fn card_shadow(clean: bool) -> Vec<BoxShadow> {
    if clean {
        vec![
            BoxShadow::new(px(0.), px(0.), hue(0x0000000f)).spread_radius(px(0.5)),
            BoxShadow::new(px(0.), px(1.), hue(0x0000001a)) .blur_radius(px(1.)) .spread_radius(px(-1.)),
            BoxShadow::new(px(0.), px(1.), hue(0x0000000d)).blur_radius(px(2.)), ] } else {
        vec![
            BoxShadow::new(px(0.), px(0.), hue(0xecececff)).spread_radius(px(1.)),
            BoxShadow::new(px(0.), px(1.), hue(0x0000000a)).blur_radius(px(2.)), ] } }

fn pop_shadow(clean: bool) -> Vec<BoxShadow> {
    if clean {
        vec![
            BoxShadow::new(px(0.), px(0.), hue(0x00000014)).spread_radius(px(0.5)),
            BoxShadow::new(px(0.), px(8.), hue(0x00000024)) .blur_radius(px(24.)) .spread_radius(px(-6.)),
            BoxShadow::new(px(0.), px(2.), hue(0x0000000f)) .blur_radius(px(6.)) .spread_radius(px(-2.)), ] } else {
        vec![
            BoxShadow::new(px(0.), px(0.), hue(0x0000000f)).spread_radius(px(1.)),
            BoxShadow::new(px(0.), px(18.), hue(0x0000002e)) .blur_radius(px(40.)) .spread_radius(px(-12.)),
            BoxShadow::new(px(0.), px(4.), hue(0x0000000f)) .blur_radius(px(12.)) .spread_radius(px(-4.)), ] } }

fn hover_shadow(hair: u32) -> Vec<BoxShadow> {
    vec![
        BoxShadow::new(px(0.), px(0.), hue(hair)).spread_radius(px(0.5)),
        BoxShadow::new(px(0.), px(1.), hue(0x00000014)).blur_radius(px(3.)), ] }

fn inset(color: u32, spread: f32) -> BoxShadow {
    BoxShadow::new(px(0.), px(0.), hue(color)) .spread_radius(px(spread)) .inset() }

fn skin(look: Look) -> Skin {
    let clean = look == Look::Clean;
    if clean {
        Skin {
            clean, card: 0xffffffff, strong: 0x000000e0, ink: 0x000000e0, text: 0x00000073, muted: 0x00000073,
            faint: 0x0000004d, line: 0x00000014, hair: 0x00000021, fill: 0x00000008, warn: 0xf04438ff,
            warn_ink: 0xc4320aff, ok: 0x1e8a4fff, ok_bg: 0x5fc88a24, close: 0xb25e00ff, close_bg: 0xf28a2e1f,
            warn_bg: 0xf044381a, button: 0x000000e0, on_button: 0xffffffff, tag: mix(0x000000ff, 0xffffffff, 0.06),
            tag_over: mix(0xf04438ff, 0xffffffff, 0.11), card_r: 10., badge_r: 7., ctrl_r: 7., sm_r: 5., pop_r: 10.,
            title: 15., title_w: FontWeight::MEDIUM, badge_x: 8., axis: 0.5, axis_c: 0x00000021, } } else {
        Skin {
            clean, card: 0xffffffff, strong: 0x171717ff, ink: 0x171717ff, text: 0x8f8f8fff, muted: 0x8f8f8fff,
            faint: 0xb5b5b5ff, line: 0xe6e6e8ff, hair: 0xd4d4d8ff, fill: 0xf0f0f0ff, warn: 0xf04438ff,
            warn_ink: 0xc4320aff, ok: 0x1e8a4fff, ok_bg: 0x5fc88a24, close: 0xb25e00ff, close_bg: 0xf28a2e1f,
            warn_bg: 0xf044381a, button: 0x171717ff, on_button: 0xffffffff, tag: mix(0x000000ff, 0xffffffff, 0.06),
            tag_over: mix(0xf04438ff, 0xffffffff, 0.11), card_r: 20., badge_r: 999., ctrl_r: 10., sm_r: 7.,
            pop_r: 16., title: 16., title_w: FontWeight::SEMIBOLD, badge_x: 10., axis: 1., axis_c: 0xe6e6e8ff, } } }

fn focus_of(cell: &RefCell<Option<FocusHandle>>, cx: &mut Context<Gallery>) -> FocusHandle {
    if cell.borrow().is_none() {
        *cell.borrow_mut() = Some(cx.focus_handle()); }
    cell.borrow().clone().unwrap() }

fn row_box(state: &RateLimitPlannerState, id: &str) -> (f32, f32, f32) {
    if let Some((_, at)) = state.leaving.iter().find(|(item, _)| item == id) {
        let t = ease_css(((state.clock - at) / 240.).clamp(0., 1.));
        return (LANE * (1. - t), (1. - t).max(0.001), 1.); }
    if let Some((_, at)) = state.fresh.as_ref().filter(|(item, _)| item == id) {
        let open = ease_css(((state.clock - at) / 360.).clamp(0., 1.));
        let grow = ease_css(((state.clock - at - 120.) / 520.).clamp(0., 1.));
        return (LANE * open, open.max(0.001), grow); }
    (LANE, 1., 1.) }

pub(crate) fn view( state: &RateLimitPlannerState, look: Look, cx: &mut Context<Gallery>,
) -> AnyElement {
    let sk = skin(look);
    let read = state.readout();
    let focus = focus_of(&state.focus, cx);
    let plan = adjusted(&state.shown_total, &state.actual);
    let accent = color_of(&state.runs, &state.selected);
    let root = div() .id("rate-limit-planner") .w(px(CARD)) .font_family("Inter") .font_features(nums())
        .text_size(px(13.)) .line_height(px(20.)) .text_color(hue(sk.text)) .rounded(px(sk.card_r)) .bg(hue(sk.card))
        .shadow(card_shadow(sk.clean)) .track_focus(&focus) .tab_index(-1) .on_mouse_down( MouseButton::Left,
            cx.listener(|g, _, window, cx| {
                g.rate_limit_planner.auto = false;
                if let Some(handle) = g.rate_limit_planner.focus.borrow().clone() {
                    handle.focus(window, cx); }
                cx.notify(); }), ) .on_mouse_move(cx.listener(|g, ev: &MouseMoveEvent, _, cx| {
            g.rate_limit_planner .pointer(ev.position.x.as_f32(), ev.position.y.as_f32());
            cx.notify(); })) .on_mouse_up( MouseButton::Left, cx.listener(|g, _: &MouseUpEvent, _, cx| {
                g.rate_limit_planner.drag = None;
                cx.notify(); }), ) .on_mouse_up_out( MouseButton::Left, cx.listener(|g, _: &MouseUpEvent, _, cx| {
                g.rate_limit_planner.drag = None;
                cx.notify(); }), ) .on_key_down(cx.listener(|g, ev: &KeyDownEvent, _, cx| {
            let ch = ev.keystroke.key_char.clone();
            if g.rate_limit_planner.on_key( &ev.keystroke.key, ch.as_deref(), ev.keystroke.modifiers.shift, ) {
                cx.stop_propagation(); }
            cx.notify(); })) .child(header(state, &read, &sk, cx)) .child(body(state, &read, &plan, accent, &sk, cx))
        .child(footer(state, &read, &sk, cx));
    root.into_any_element() }

fn header( state: &RateLimitPlannerState, read: &Readout, sk: &Skin, cx: &mut Context<Gallery>,
) -> impl IntoElement {
    let (label, bg, fg) = if let (Some(first), Some(last)) = (read.over.first(), read.over.last()) {
        ( format!( "Over limit · {}–{}", clock(first.0 + START), clock(last.1 + START + 1) ), sk.warn_bg, sk.warn_ink,
        ) } else if read.peak > LIMIT * BUFFER {
        ( format!("Close to limit · peak {}", percent(read.peak)), sk.close_bg, sk.close, ) } else {
        ( format!("Under limit · peak {}", percent(read.peak)), sk.ok_bg, sk.ok, ) };
    let noun = if read.count == 1 { "run" } else { "runs" };
    let can = state .runs .iter() .any(|run| visible(run) && !started(run.at));
    let mut spread = div() .id("rlp-spread") .h(px(28.)) .pl(px(8.)) .pr(px(10.)) .flex() .items_center() .gap(px(6.))
        .rounded(px(sk.ctrl_r)) .bg(hue(sk.card)) .shadow(card_shadow(sk.clean)) .text_size(px(12.5))
        .line_height(px(28.)) .font_weight(FontWeight::MEDIUM) .text_color(hue(sk.ink))
        .child(wave_icon(hue(sk.muted))) .child("Spread out");
    spread = if can {
        spread .cursor_pointer() .on_click(cx.listener(|g, _, _, cx| {
                g.rate_limit_planner.spread();
                cx.notify(); })) .hover({
                let hair = sk.hair;
                move |el| el.shadow(hover_shadow(hair)) }) } else {
        spread.opacity(0.45) };
    div() .flex() .items_start() .justify_between() .gap(px(12.)) .pt(px(16.)) .px(px(16.)) .child( div() .min_w_0()
                .child( div() .h(px(24.)) .line_height(px(24.)) .text_size(px(sk.title)) .font_weight(sk.title_w)
                        .text_color(hue(sk.strong)) .child("Rate limit"), ) .child( div() .mt(px(2.)) .h(px(18.))
                        .line_height(px(18.)) .text_size(px(12.)) .text_color(hue(sk.muted)) .child(format!(
                            "{} {noun} · {} tokens · {} / min", read.count, compact(read.amount), compact(LIMIT) )),
                ), ) .child( div() .flex() .flex_wrap() .items_center() .justify_end() .gap(px(8.)) .child( div()
                        .h(px(22.)) .px(px(sk.badge_x)) .flex() .items_center() .rounded(px(sk.badge_r)) .bg(hue(bg))
                        .text_size(px(12.)) .line_height(px(22.)) .font_weight(FontWeight::MEDIUM)
                        .text_color(hue(fg)) .whitespace_nowrap() .child(label), ) .child(spread), ) }

fn body( state: &RateLimitPlannerState, read: &Readout, plan: &[f32], accent: u32, sk: &Skin,
    cx: &mut Context<Gallery>, ) -> impl IntoElement {
    let now = window_of(NOW) as f32;
    let cp = window_of(CHECK) as f32;
    let peak_x = read.peak_at as f32 / 1440. * CHART_W - START as f32 / 1440. * CHART_W;
    let now_x = now / 1440. * CHART_W;
    let cp_x = cp / 1440. * CHART_W;
    let quiet_now = read.peak > 0. && (peak_x - now_x).abs() < 110.;
    let quiet_cp = read.peak > 0. && (peak_x - cp_x).abs() < 110.;
    let mut lanes = Vec::new();
    for run in state.runs.iter().filter(|run| visible(run)) {
        lanes.push(lane(state, run, read, sk, cx)); }
    if lanes.is_empty() {
        lanes.push(empty_lane(sk)); }
    lanes.push(add_row(state, sk, cx));
    div() .relative() .pt(px(30.)) .pr(px(16.)) .pb(px(4.)) .child( div() .flex() .h(px(CHART_H)) .child(scale(sk))
                .child(chart(state, read, plan, accent, quiet_now, quiet_cp, sk)), ) .child(axis(sk)) .child( div()
                .relative() .child( div() .absolute() .left(px(WHO)) .right(px(0.)) .top(px(0.)) .bottom(px(LANE))
                        .child(vlines(lane_lines(sk))), ) .children(lanes), ) }

fn scale(sk: &Skin) -> impl IntoElement {
    div() .relative() .w(px(WHO)) .h(px(CHART_H)) .child(scale_label(LIMIT, true, sk))
        .child(scale_label(LIMIT * BUFFER, false, sk)) }

fn scale_label(value: f64, limit: bool, sk: &Skin) -> impl IntoElement {
    let y = CHART_H * (1. - ((value / LIMIT) as f32).clamp(0., 1.3) / 1.3);
    div() .absolute() .right(px(10.)) .top(px(y - 8.)) .h(px(16.)) .line_height(px(16.)) .text_size(px(11.))
        .text_color(hue(if limit { sk.warn_ink } else { sk.faint })) .child(compact(value)) }

fn chart( state: &RateLimitPlannerState, read: &Readout, plan: &[f32], accent: u32, quiet_now: bool, quiet_cp: bool,
    sk: &Skin, ) -> impl IntoElement {
    let data = Plot {
        total: state.shown_total.clone(), plan: plan.to_vec(), selected: state.shown_sel.clone(), actual: state
            .actual .iter() .map(|value| (value / LIMIT) as f32) .collect(), now_min: window_of(NOW) as f32,
        checkpoint_min: Some(window_of(CHECK) as f32), hover_min: state.hover.map(|minute| minute as f32), accent,
        stroke: sk.hair, actual_ink: sk.text, warn: sk.warn, hair: sk.hair, wash: sk.fill, };
    div() .relative() .w(px(CHART_W)) .h(px(CHART_H)) .border_b(px(sk.axis)) .border_color(hue(sk.axis_c))
        .cursor(CursorStyle::Crosshair) .child(plot(data, state.chart.clone())) .child(flag(
            &format!("Now {}", clock(NOW)), window_of(NOW) as f32 / 1440. * CHART_W, true, false, quiet_now, sk, ))
        .child(flag( &format!("Nightly batch {}", clock(CHECK)), window_of(CHECK) as f32 / 1440. * CHART_W, false,
            true, quiet_cp, sk, )) .child(peak_mark(state, read, sk))
        .children(state.hover.map(|minute| tip(state, read, minute, sk))) }

fn flag( text: &str, x: f32, now: bool, checkpoint: bool, quiet: bool, sk: &Skin, ) -> impl IntoElement {
    let width = text_px(text, 11.).max(36.);
    let left_side = checkpoint && x + 170. > CHART_W;
    let mut el = div() .absolute() .top(px(-20.)) .h(px(16.)) .line_height(px(16.)) .text_size(px(11.))
        .whitespace_nowrap() .text_color(hue(if now { sk.text } else { sk.muted }))
        .opacity(if quiet { 0. } else { 1. });
    if now {
        el = el .font_weight(FontWeight::MEDIUM) .left(px(x - width / 2.)) .w(px(width)) .text_center();
    } else if left_side {
        el = el.left(px(x - 6. - width)).w(px(width)).text_right(); } else {
        el = el.left(px(x + 6.)); }
    el.child(text.to_string()) }

fn peak_mark(state: &RateLimitPlannerState, read: &Readout, sk: &Skin) -> impl IntoElement {
    let samples = &state.shown_total;
    let mut index = 0usize;
    for i in 1..samples.len() {
        if samples[i] > samples[index] {
            index = i; } }
    let value = samples.get(index).copied().unwrap_or(0.);
    let x = index as f32 / (SAMPLES - 1) as f32 * CHART_W;
    let y = CHART_H * (1. - value.clamp(0., 1.3) / 1.3);
    let over = value > 1.;
    let side = index as f32 > (SAMPLES - 1) as f32 * 0.72;
    let text = format!("Peak {} · {}", compact(read.peak), clock(read.peak_at));
    let width = text_px(&text, 11.5) + 14.;
    let label = div() .absolute() .bottom(px(8.)) .h(px(20.)) .line_height(px(20.)) .px(px(7.)) .rounded(px(sk.sm_r))
        .bg(hue(if over { sk.tag_over } else { sk.tag })) .text_size(px(11.5)) .font_weight(FontWeight::MEDIUM)
        .text_color(hue(if over { sk.warn_ink } else { sk.ink })) .whitespace_nowrap()
        .when(!side, |el| el.left(px(-width / 2.))) .when(side, |el| el.right(px(0.))) .child(text);
    div() .absolute() .left(px(x)) .top(px(y)) .w(px(0.)) .h(px(0.)) .opacity(if read.peak > 0. { 1. } else { 0. })
        .child( div() .absolute() .left(px(-3.5)) .top(px(-3.5)) .size(px(7.)) .rounded(px(3.5)) .bg(hue(sk.card))
                .shadow(vec![inset(if over { sk.warn } else { sk.hair }, 1.5)]), ) .child(label) }

fn tip(state: &RateLimitPlannerState, read: &Readout, minute: i32, sk: &Skin) -> AnyElement {
    let measured = minute < window_of(NOW);
    let (total, _) = state.series();
    let load = if measured {
        state.actual.get(minute as usize).copied().unwrap_or(0.) } else {
        total.get(minute as usize).copied().unwrap_or(0.) };
    let text = format!( "{} · {} / min{}", clock(minute + START), compact(load),
        if measured { " measured" } else { "" } );
    let x = minute as f32 / 1440. * CHART_W;
    let y = CHART_H * (1. - ((load / LIMIT) as f32).clamp(0., 1.3) / 1.3);
    let width = text_px(&text, 11.) + 12.;
    let left = if minute > (DAY as f32 * 0.72) as i32 {
        x - 8. - width } else {
        x + 8. };
    let _ = read;
    div() .absolute() .left(px(left)) .top(px(y - 30.)) .h(px(20.)) .px(px(6.)) .flex() .items_center()
        .rounded(px(sk.sm_r)) .bg(hue(sk.ink)) .text_size(px(11.)) .line_height(px(16.)) .text_color(hue(sk.card))
        .whitespace_nowrap() .child(text) .into_any_element() }

fn axis(sk: &Skin) -> impl IntoElement {
    let mut labels = Vec::new();
    for i in 0..8 {
        let text = format!("{:02}:00", (6 + i * 3) % 24);
        let x = (i * 180) as f32 / 1440. * CHART_W;
        let mut label = div() .absolute() .top(px(5.)) .h(px(16.)) .line_height(px(16.)) .text_size(px(11.))
            .text_color(hue(sk.faint)) .child(text);
        label = if i == 0 {
            label.left(px(0.)) } else {
            label.left(px(x - 18.)).w(px(36.)).text_center() };
        labels.push(label); }
    div() .flex() .h(px(26.)) .child(div().w(px(WHO)))
        .child(div().relative().w(px(CHART_W)).h(px(26.)).children(labels)) }

fn lane_lines(sk: &Skin) -> Vec<VLine> {
    let mut lines = Vec::new();
    for i in 1..8 {
        lines.push(VLine {
            x: (i * 180) as f32 / 1440. * CHART_W, color: sk.line, width: 0.5, dashed: false, }); }
    lines.push(VLine {
        x: window_of(CHECK) as f32 / 1440. * CHART_W, color: sk.hair, width: 0.5, dashed: true, });
    lines.push(VLine {
        x: window_of(NOW) as f32 / 1440. * CHART_W, color: sk.text, width: 1., dashed: false, });
    lines }

fn lane( state: &RateLimitPlannerState, run: &Run, read: &Readout, sk: &Skin, cx: &mut Context<Gallery>,
) -> AnyElement {
    let id = run.id.clone();
    let tone = color_of(&state.runs, &run.id);
    let on = state.selected == run.id;
    let kind = phase(run);
    let (height, opacity, reveal) = row_box(state, &run.id);
    let editing = state.editor.as_deref() == Some(run.id.as_str());
    let hot = state.hot.as_deref() == Some(run.id.as_str()) || editing;
    let mut row = div() .id(format!("rlp-lane-{id}")) .relative() .h(px(height)) .opacity(opacity) .bg(if on {
            hue(with_alpha(tone, 0.05)) } else {
            hue(0x00000000) }) .on_hover(cx.listener({
            let id = id.clone();
            move |g, over: &bool, _, cx| {
                if *over {
                    g.rate_limit_planner.hot = Some(id.clone());
                } else if g.rate_limit_planner.hot.as_deref() == Some(id.as_str()) {
                    g.rate_limit_planner.hot = None; }
                cx.notify(); } })) .on_mouse_down( MouseButton::Left, cx.listener({
                let id = id.clone();
                move |g, _: &MouseDownEvent, window, cx| {
                    g.rate_limit_planner.auto = false;
                    g.rate_limit_planner.selected = id.clone();
                    if g.rate_limit_planner.hold_editor {
                        g.rate_limit_planner.hold_editor = false; } else if g.rate_limit_planner.editor.is_some() {
                        g.rate_limit_planner.editor = None;
                        g.rate_limit_planner.field = None; }
                    if let Some(handle) = g.rate_limit_planner.focus.borrow().clone() {
                        handle.focus(window, cx); }
                    cx.notify(); } }), );
    if !editing {
        row = row.overflow_hidden(); }
    let mut slot = div() .relative() .flex_1() .h_full()
        .child(bar(state, run, read, tone, on, kind, reveal, sk, cx));
    if hot && kind.is_none() {
        slot = slot.child(tools(state, run, sk, cx)); }
    if editing {
        slot = slot.child(editor(state, run, sk, cx)); }
    row.child( div() .flex() .h_full() .child(who(run, tone, on, kind, sk)) .child(slot), ) .into_any_element() }

fn who(run: &Run, tone: u32, on: bool, kind: Option<Phase>, sk: &Skin) -> impl IntoElement {
    let time = if kind == Some(Phase::Running) {
        "Running".into() } else {
        clock(run.at) };
    div() .w(px(WHO)) .h_full() .flex() .items_center() .gap(px(8.)) .pl(px(16.)) .pr(px(12.)) .child( div()
                .opacity(if kind.is_some() { 0.55 } else { 1. }) .child(mark_icon(mark_bits(&run.id), hue(tone))), )
        .child( div() .flex_1() .min_w_0() .overflow_hidden() .text_ellipsis() .whitespace_nowrap()
                .line_height(px(LANE)) .text_color(hue(if kind.is_some() { sk.muted } else { sk.ink }))
                .child(run.name.clone()), ) .child( div() .ml_auto() .line_height(px(LANE)) .text_size(px(12.))
                .whitespace_nowrap() .text_color(hue(if on { tone } else { sk.muted })) .child(time), ) }

fn bar( state: &RateLimitPlannerState, run: &Run, read: &Readout, tone: u32, on: bool, kind: Option<Phase>,
    reveal: f32, sk: &Skin, cx: &mut Context<Gallery>, ) -> AnyElement {
    let (mins, width_mins) = state.bar_minutes(run);
    let left = (mins / 1440. * CHART_W).min(CHART_W - 18.);
    let raw = width_mins / 1440. * CHART_W * reveal;
    let width = if reveal >= 1. { raw.max(18.) } else { raw };
    let (bg, edge, ink) = if kind.is_some() {
        (sk.fill, sk.hair, sk.muted) } else if on {
        ( with_alpha(tone, 0.15), with_alpha(tone, 0.50), mix(tone, sk.ink, 0.85), ) } else {
        ( with_alpha(tone, 0.08), with_alpha(tone, 0.30), mix(tone, sk.ink, 0.70), ) };
    let id = run.id.clone();
    let dragging = state.drag.as_ref().is_some_and(|drag| drag.id == run.id);
    let mut el = div() .id(format!("rlp-bar-{id}")) .absolute() .top(px(9.)) .left(px(left)) .w(px(width.max(0.)))
        .h(px(16.)) .rounded(px(sk.sm_r)) .overflow_hidden() .bg(hue(bg)) .shadow(vec![inset(edge, 0.5)]) .flex()
        .items_center() .justify_end() .px(px(6.)) .text_size(px(10.5)) .line_height(px(16.))
        .font_weight(FontWeight::MEDIUM) .text_color(hue(ink));
    if kind.is_none() {
        let hover_edge = with_alpha(tone, 0.40);
        el = el.hover(move |style| style.shadow(vec![inset(hover_edge, 1.)])); }
    if kind.is_none() {
        let id = id.clone();
        el = el .cursor(if dragging {
                CursorStyle::ClosedHand } else {
                CursorStyle::OpenHand }) .on_mouse_down( MouseButton::Left,
                cx.listener(move |g, ev: &MouseDownEvent, _, cx| {
                    g.rate_limit_planner.press_bar(&id, ev.position.x.as_f32());
                    cx.notify(); }), ); }
    let start = mins.round() as i32;
    let span = width_mins.max(1.);
    for (index, (a, b)) in read.over.iter().enumerate() {
        let lo = (*a).max(start);
        let hi = (b + 1).min(start + span as i32);
        if hi <= lo || width < 1. {
            continue; }
        el = el.child( div() .absolute() .top(px(0.)) .bottom(px(0.)) .left(relative((lo - start) as f32 / span))
                .w(relative((hi - lo) as f32 / span)) .bg(hue(0xf044380d)) .child( div() .absolute() .inset_0()
                        .bg(slash(0xf044384d, 1.5, 4.5)), ) .id(format!("rlp-over-{id}-{index}")), ); }
    if width >= 38. {
        el = el.child(compact(run.peak)); }
    el.into_any_element() }

fn set_icon_hot(g: &mut Gallery, over: &bool, key: &str) {
    let slot = &mut g.rate_limit_planner.icon_hot;
    if *over {
        *slot = Some(key.to_string()); } else if slot.as_deref() == Some(key) {
        *slot = None; } }

fn tools( state: &RateLimitPlannerState, run: &Run, sk: &Skin, cx: &mut Context<Gallery>, ) -> impl IntoElement {
    let id = run.id.clone();
    let remove_id = id.clone();
    let edit_id = id.clone();
    let remove_key = format!("x-{id}");
    let edit_key = format!("e-{id}");
    let open = state.editor.as_deref() == Some(run.id.as_str());
    let remove_ink = state.icon_hot.as_deref() == Some(remove_key.as_str());
    let edit_ink = open || state.icon_hot.as_deref() == Some(edit_key.as_str());
    div() .absolute() .top(px(7.)) .right(px(0.)) .flex() .gap(px(4.)) .child( div() .id(format!("rlp-remove-{id}"))
                .size(px(20.)) .rounded(px(sk.sm_r)) .flex() .items_center() .justify_center() .bg(hue(0x0000000d))
                .cursor_pointer() .hover(|el| el.bg(hue(0x00000017))) .on_hover({
                    let key = remove_key.clone();
                    cx.listener(move |g, over: &bool, _, cx| {
                        set_icon_hot(g, over, &key);
                        cx.notify(); }) }) .on_mouse_down( MouseButton::Left,
                    cx.listener(move |g, _: &MouseDownEvent, _, cx| {
                        g.rate_limit_planner.hold_editor = true;
                        g.rate_limit_planner.remove(&remove_id);
                        cx.notify(); }), ) .child(cross_icon(hue(if remove_ink { sk.ink } else { sk.text }), 12.)), )
        .child( div() .id(format!("rlp-edit-{id}")) .size(px(20.)) .rounded(px(sk.sm_r)) .flex() .items_center()
                .justify_center() .bg(hue(if open { 0x00000017 } else { 0x0000000d })) .cursor_pointer()
                .hover(|el| el.bg(hue(0x00000017))) .on_hover({
                    let key = edit_key.clone();
                    cx.listener(move |g, over: &bool, _, cx| {
                        set_icon_hot(g, over, &key);
                        cx.notify(); }) }) .on_mouse_down( MouseButton::Left,
                    cx.listener(move |g, _: &MouseDownEvent, _, cx| {
                        g.rate_limit_planner.toggle_editor(&edit_id);
                        cx.notify(); }), ) .child(dots_icon(hue(if edit_ink { sk.ink } else { sk.text }), 12.)), ) }

fn editor( state: &RateLimitPlannerState, run: &Run, sk: &Skin, cx: &mut Context<Gallery>, ) -> impl IntoElement {
    let t = ease_css(((state.clock - state.editor_at) / 200.).clamp(0., 1.));
    let id = run.id.clone();
    div() .id(format!("rlp-editor-{id}")) .absolute() .right(px(0.)) .bottom(px(32. - 4. * (1. - t))) .w(px(272.))
        .p(px(12.)) .rounded(px(sk.pop_r)) .bg(hue(sk.card)) .shadow(pop_shadow(sk.clean)) .opacity(t.max(0.001))
        .flex() .flex_col() .gap(px(10.)) .on_mouse_down( MouseButton::Left,
            cx.listener(|g, _: &MouseDownEvent, _, _| {
                g.rate_limit_planner.hold_editor = true; }), )
        .child(field(state, run, 0, "Name", run.name.clone(), None, sk, cx)) .child( div() .flex() .gap(px(10.))
                .child(field(state, run, 1, "Starts", clock(run.at), None, sk, cx)) .child(field( state, run, 2,
                    "Peak", format!("{}", (run.peak / 1000.).round() as i64), Some("k / min"), sk, cx, )), ) .child(
            div() .flex() .gap(px(10.)) .child(field( state, run, 3, "Climbs for",
                    format!("{}", run.rise.round() as i64), Some("min"), sk, cx, )) .child(field( state, run, 4,
                    "Halves every", format!("{}", run.half.round() as i64), Some("min"), sk, cx, )), ) .child(
            div().flex().justify_end().child( div() .id(format!("rlp-done-{id}")) .h(px(26.)) .px(px(10.))
                    .rounded(px(sk.ctrl_r)) .flex() .items_center() .bg(hue(sk.button)) .text_size(px(12.))
                    .line_height(px(26.)) .font_weight(FontWeight::MEDIUM) .text_color(hue(sk.on_button))
                    .cursor_pointer() .hover(|el| el.opacity(0.86)) .on_click(cx.listener(|g, _, _, cx| {
                        g.rate_limit_planner.editor = None;
                        g.rate_limit_planner.field = None;
                        cx.notify(); })) .child("Done"), ), ) }

fn field( state: &RateLimitPlannerState, run: &Run, index: u8, label: &'static str, value: String,
    unit: Option<&'static str>, sk: &Skin, cx: &mut Context<Gallery>, ) -> impl IntoElement {
    let on = state.field == Some(index);
    let shown = if on { state.draft.clone() } else { value };
    let id = run.id.clone();
    let mut input = div() .id(format!("rlp-field-{id}-{index}")) .relative() .h(px(28.)) .w_full() .pl(px(8.))
        .pr(px(if unit.is_some() { 52. } else { 8. })) .rounded(px(sk.ctrl_r)) .bg(hue(sk.card))
        .shadow(vec![inset(if on { sk.hair } else { sk.line }, 1.)]) .flex() .items_center() .text_size(px(12.5))
        .line_height(px(28.)) .text_color(hue(sk.ink)) .cursor(CursorStyle::IBeam) .on_mouse_down( MouseButton::Left,
            cx.listener(move |g, _: &MouseDownEvent, window, cx| {
                g.rate_limit_planner.focus_field(&id, index);
                if let Some(handle) = g.rate_limit_planner.focus.borrow().clone() {
                    handle.focus(window, cx); }
                cx.notify(); }), ) .child(shown);
    if let Some(unit) = unit {
        input = input.child( div() .absolute() .right(px(8.)) .top(px(0.)) .h(px(28.)) .line_height(px(28.))
                .text_size(px(11.5)) .text_color(hue(sk.faint)) .child(unit), ); }
    div() .flex_1() .min_w_0() .flex() .flex_col() .gap(px(4.)) .child( div() .h(px(16.)) .line_height(px(16.))
                .text_size(px(11.)) .font_weight(FontWeight::MEDIUM) .text_color(hue(sk.muted)) .child(label), )
        .child(input) }

fn empty_lane(sk: &Skin) -> AnyElement {
    div() .h(px(LANE)) .flex() .items_center() .child(div().w(px(WHO))) .child( div() .flex_1() .h(px(LANE))
                .line_height(px(LANE)) .text_size(px(12.5)) .text_color(hue(sk.faint))
                .child("No runs planned for today yet"), ) .into_any_element() }

fn add_row(state: &RateLimitPlannerState, sk: &Skin, cx: &mut Context<Gallery>) -> AnyElement {
    let hot = state.icon_hot.as_deref() == Some("add");
    let ink = if hot { sk.ink } else { sk.muted };
    div() .h(px(LANE)) .flex() .items_center() .child( div() .w(px(WHO)) .h(px(LANE)) .flex() .items_center()
                .pl(px(10.)) .child( div() .id("rlp-add") .h(px(24.)) .pl(px(6.)) .pr(px(8.)) .flex() .items_center()
                        .gap(px(6.)) .rounded(px(sk.sm_r)) .text_size(px(12.5)) .line_height(px(24.))
                        .text_color(hue(ink)) .cursor_pointer() .hover({
                            let fill = sk.fill;
                            let ink = sk.ink;
                            move |el| el.bg(hue(fill)).text_color(hue(ink)) }) .on_hover(cx.listener(
                            |g, over: &bool, _, cx| {
                                set_icon_hot(g, over, "add");
                                cx.notify(); })) .on_click(cx.listener(|g, _, _, cx| {
                            g.rate_limit_planner.add();
                            cx.notify(); })) .child(plus_icon(hue(ink), 14.)) .child("Add run"), ), )
        .into_any_element() }

fn footer( state: &RateLimitPlannerState, read: &Readout, sk: &Skin, cx: &mut Context<Gallery>,
) -> impl IntoElement {
    div() .flex() .items_center() .justify_between() .gap(px(12.)) .min_h(px(48.)) .mt(px(2.)) .pt(px(4.))
        .pr(px(12.)) .pb(px(10.)) .pl(px(16.)) .child(verdict(read, sk))
        .children(read.fit.map(|at| move_button(state, at, sk, cx))) }

fn verdict(read: &Readout, sk: &Skin) -> AnyElement {
    let text = hue(sk.text);
    if !read.over.is_empty() {
        let line = if read.over_without {
            format!( "Over the limit even without {} – try Spread out, or move another run", if read.missing {
                    "this run".into() } else {
                    read.name.clone() } ) } else {
            let mut line = format!( "{} takes the day over the limit at {}.", if read.missing {
                    "This run".into() } else {
                    read.name.clone() }, clock(read.over[0].0 + START) );
            if let Some(at) = read.fit {
                line.push_str(&format!(" It fits at {}.", clock(at))); }
            line };
        return div() .text_size(px(12.5)) .line_height(px(18.)) .text_color(text) .child(line) .into_any_element(); }
    if read.ratio.is_some_and(|ratio| (ratio - 1.).abs() >= 0.03) {
        let ratio = read.ratio.unwrap_or(1.);
        let dir = if ratio > 1. { "above" } else { "below" };
        return div() .flex() .flex_wrap() .items_center() .text_size(px(12.5)) .line_height(px(18.)) .text_color(text)
            .child("Today runs ") .child(num( &format!("{}%", ((ratio - 1.).abs() * 100.).round() as i64), 3.9, sk, ))
            .child(format!(" {dir} plan – at this pace the peak reaches "))
            .child(num(&percent(read.forecast_peak), 4.9, sk))
            .child(format!(" of the limit at {}", clock(read.forecast_at))) .into_any_element(); }
    if read.checkpoint_load >= LIMIT / 100. {
        return div() .flex() .flex_wrap() .items_center() .text_size(px(12.5)) .line_height(px(18.)) .text_color(text)
            .child(num(&compact(read.checkpoint_load), 3.9, sk)) .child(format!(
                " / min still running when the nightly batch starts at {}", clock(CHECK) )) .into_any_element(); }
    div() .text_size(px(12.5)) .line_height(px(18.)) .text_color(text) .child(format!(
            "All quiet by the nightly batch at {}", clock(CHECK) )) .into_any_element() }

fn num(text: &str, ch: f32, sk: &Skin) -> AnyElement {
    div() .min_w(px(ch * 7.5)) .h(px(18.)) .line_height(px(18.)) .text_right() .text_size(px(12.5))
        .text_color(hue(sk.text)) .child(text.to_string()) .into_any_element() }

fn move_button( state: &RateLimitPlannerState, at: i32, sk: &Skin, cx: &mut Context<Gallery>, ) -> AnyElement {
    let _ = state;
    div() .id("rlp-move") .h(px(28.)) .px(px(10.)) .flex_shrink_0() .flex() .items_center() .rounded(px(sk.ctrl_r))
        .bg(hue(sk.button)) .text_size(px(12.5)) .line_height(px(28.)) .font_weight(FontWeight::MEDIUM)
        .text_color(hue(sk.on_button)) .cursor_pointer() .hover(|el| el.opacity(0.86))
        .on_click(cx.listener(move |g, _, _, cx| {
            let id = g.rate_limit_planner.selected.clone();
            g.rate_limit_planner.auto = false;
            g.rate_limit_planner .set_window(&id, window_of(at) as f32, true);
            cx.notify(); })) .child(format!("Move to {}", clock(at))) .into_any_element() }
}
