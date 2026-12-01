//! Marks for Reasoning Summary.
//!
//! Logos and icons are the demo SVGs. GPUI paints an SVG as one alpha mask,
//! tinted by `text_color`, so Figma is five stacked masks.

use std::sync::Arc;

use gpui_kit::prelude::*;
use gpui_kit::*;

use crate::look::Look;
use std::f32::consts::TAU;

pub(crate) const RUN_END: f32 = 9_000.;
pub(crate) const HOLD: f32 = 4_500.;
const FADE: f32 = 400.;
pub(crate) const CYCLE: f32 = RUN_END + HOLD + FADE;
const ESTIMATE: f32 = 11_000.;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Kind {
    Search,
    Analyze,
    Code,
    Test,
}

impl Kind {
    pub(crate) fn name(self) -> &'static str {
        match self {
            Self::Search => "Search",
            Self::Analyze => "Analyze",
            Self::Code => "Code",
            Self::Test => "Test",
        }
    }

    pub(crate) fn color(self) -> u32 {
        match self {
            Self::Search => 0xf04438ff,
            Self::Analyze => 0xe8b000ff,
            Self::Code => 0x5fc88aff,
            Self::Test => 0x0190feff,
        }
    }

    pub(crate) fn glyph(self) -> Glyph {
        match self {
            Self::Search => Glyph::Search,
            Self::Analyze => Glyph::Analyze,
            Self::Code => Glyph::Code,
            Self::Test => Glyph::Test,
        }
    }
}

pub(crate) struct Step {
    pub(crate) kind: Kind,
    pub(crate) label: &'static str,
    pub(crate) model: usize,
    pub(crate) ms: f32,
}

pub(crate) const STEPS: [Step; 6] = [
    Step {
        kind: Kind::Search,
        label: "Searched the docs for rate limits",
        model: 0,
        ms: 1_800.,
    },
    Step {
        kind: Kind::Search,
        label: "Searched GitHub issues for 429 errors",
        model: 0,
        ms: 1_500.,
    },
    Step {
        kind: Kind::Analyze,
        label: "Compared the limits across three plans",
        model: 1,
        ms: 2_200.,
    },
    Step {
        kind: Kind::Code,
        label: "Wrote a retry with backoff",
        model: 2,
        ms: 1_600.,
    },
    Step {
        kind: Kind::Test,
        label: "Ran it against the sandbox",
        model: 2,
        ms: 2_600.,
    },
    Step {
        kind: Kind::Test,
        label: "Checked it stays under the limit",
        model: 2,
        ms: 1_100.,
    },
];

pub(crate) struct Model {
    pub(crate) name: &'static str,
    pub(crate) logo: Logo,
    pub(crate) effort: u8,
    pub(crate) role: &'static str,
    pub(crate) provider: &'static str,
    pub(crate) note: &'static str,
    pub(crate) input: f64,
    pub(crate) output: f64,
    pub(crate) cost: f64,
}

pub(crate) const MODELS: [Model; 3] = [
    Model {
        name: "Claude Opus 5.5",
        logo: Logo::Claude,
        effort: 2,
        role: "Researching",
        provider: "Anthropic",
        note: "Picked for long docs and issue threads",
        input: 18_400.,
        output: 2_100.,
        cost: 0.06,
    },
    Model {
        name: "Grok 5",
        logo: Logo::Grok,
        effort: 3,
        role: "Analyzing",
        provider: "xAI",
        note: "Picked for comparing numbers across sources",
        input: 9_600.,
        output: 1_200.,
        cost: 0.03,
    },
    Model {
        name: "GPT-5.5",
        logo: Logo::OpenAi,
        effort: 4,
        role: "Solving",
        provider: "OpenAI",
        note: "Picked for writing and running code",
        input: 24_100.,
        output: 3_900.,
        cost: 0.09,
    },
];

pub(crate) struct Source {
    pub(crate) name: &'static str,
    pub(crate) logo: Logo,
    pub(crate) detail: &'static str,
}

pub(crate) const SOURCES: [Source; 4] = [
    Source {
        name: "GitHub",
        logo: Logo::GitHub,
        detail: "11 issues · 3 PRs",
    },
    Source {
        name: "Notion",
        logo: Logo::Notion,
        detail: "API limits",
    },
    Source {
        name: "Linear",
        logo: Logo::Linear,
        detail: "6 tickets",
    },
    Source {
        name: "Figma",
        logo: Logo::Figma,
        detail: "Rate limit banner",
    },
];

pub(crate) const SOURCE_COUNT: usize = 24;

pub(crate) struct Frame {
    pub(crate) count: usize,
    pub(crate) running: Option<usize>,
    pub(crate) elapsed: f32,
    pub(crate) opacity: f32,
}

pub(crate) fn frame(clock: f32) -> Frame {
    let opacity = if clock <= RUN_END + HOLD {
        1.
    } else {
        let u = ((clock - (RUN_END + HOLD)) / FADE).clamp(0., 1.);
        1. - ease_css(u)
    };
    if clock >= RUN_END {
        return Frame {
            count: STEPS.len(),
            running: None,
            elapsed: 0.,
            opacity,
        };
    }
    let mut acc = 0.;
    for index in 1..STEPS.len() {
        let dur = STEPS[index].ms;
        if clock < acc + dur {
            return Frame {
                count: index + 1,
                running: Some(index),
                elapsed: clock - acc,
                opacity,
            };
        }
        acc += dur;
    }
    Frame {
        count: STEPS.len(),
        running: None,
        elapsed: 0.,
        opacity,
    }
}

pub(crate) fn phase_start(index: usize) -> f32 {
    if index <= 1 {
        0.
    } else {
        STEPS[1..index].iter().map(|step| step.ms).sum()
    }
}

pub(crate) fn step_ms(index: usize, live: &Frame) -> f32 {
    if live.running == Some(index) {
        live.elapsed
    } else if index < live.count {
        STEPS[index].ms
    } else {
        0.
    }
}

pub(crate) fn total_ms(live: &Frame) -> f32 {
    (0..live.count).map(|index| step_ms(index, live)).sum()
}

pub(crate) fn kind_ms(kind: Kind, live: &Frame) -> f32 {
    (0..live.count)
        .filter(|index| STEPS[*index].kind == kind)
        .map(|index| step_ms(index, live))
        .sum()
}

pub(crate) fn model_ms(model: usize, live: &Frame) -> f32 {
    (0..live.count)
        .filter(|index| STEPS[*index].model == model)
        .map(|index| step_ms(index, live))
        .sum()
}

pub(crate) fn model_steps(model: usize, live: &Frame) -> usize {
    (0..live.count)
        .filter(|index| STEPS[*index].model == model)
        .count()
}

pub(crate) fn visible_kinds(live: &Frame) -> Vec<Kind> {
    let mut kinds = Vec::new();
    for index in 0..live.count {
        if !kinds.contains(&STEPS[index].kind) {
            kinds.push(STEPS[index].kind);
        }
    }
    kinds
}

pub(crate) fn dominant(model: usize, live: &Frame) -> Option<Kind> {
    let mut best: Option<(Kind, f32)> = None;
    for index in 0..live.count {
        if STEPS[index].model != model {
            continue;
        }
        let ms = step_ms(index, live);
        match best {
            Some((_, time)) if ms > time => best = Some((STEPS[index].kind, ms)),
            None => best = Some((STEPS[index].kind, ms)),
            _ => {}
        }
    }
    best.map(|(kind, _)| kind)
}

pub(crate) fn horizon(total: f32, running: bool) -> f32 {
    let pace = if running { total / 0.82 } else { 0. };
    total.max(ESTIMATE).max(pace).max(1.)
}

pub(crate) fn reveal(index: usize, clock: f32, clean: bool) -> f32 {
    if index < 2 {
        return 1.;
    }
    let age = clock - phase_start(index);
    if age >= 700. {
        1.
    } else {
        ease((age / 700.).max(0.), clean)
    }
}

pub(crate) fn intro(age: f32, clean: bool) -> (f32, f32) {
    let t = ease((age / 360.).clamp(0., 1.), clean);
    (t, 4. * (1. - t))
}

pub(crate) fn kinds_h(clock: f32, clean: bool) -> f32 {
    let rows = ((visible_kinds(&frame(clock)).len().max(1) + 1) / 2) as f32;
    let full = 12. + rows * 28.;
    if rows < 2. {
        return full;
    }
    let age = clock - phase_start(3);
    if age >= 360. {
        return full;
    }
    let prev = 12. + 28.;
    prev + (full - prev) * ease((age / 360.).max(0.), clean)
}

pub(crate) fn detail_h(steps: usize) -> f32 {
    if steps == 0 { 51. } else { 61. }
}

pub(crate) fn list_h(rows: usize, border: f32) -> f32 {
    if rows == 0 {
        return 0.;
    }
    border + 16. + rows as f32 * 30. + (rows - 1) as f32 * 2.
}

fn js_fixed(x: f64, digits: u32) -> String {
    let neg = x.is_sign_negative();
    let x = x.abs();
    if x == 0. {
        return format!("0.{}", "0".repeat(digits as usize));
    }
    let scale = 10u128.pow(digits);
    let bits = x.to_bits();
    let raw_exp = ((bits >> 52) & 0x7ff) as i32;
    let frac = bits & ((1u64 << 52) - 1);
    let (mant, exp) = if raw_exp == 0 {
        (frac, -1022 - 52)
    } else {
        (frac | (1u64 << 52), raw_exp - 1023 - 52)
    };
    let n = if exp >= 0 {
        (mant as u128)
            .saturating_mul(scale)
            .saturating_mul(1u128 << exp)
    } else {
        let den = 1u128 << (-exp as u32);
        let num = (mant as u128).saturating_mul(scale);
        let q = num / den;
        let r = num % den;
        if r * 2 >= den { q + 1 } else { q }
    };
    let whole = n / scale;
    let frac = n % scale;
    let body = format!("{whole}.{frac:0width$}", width = digits as usize);
    if neg && n != 0 {
        format!("-{body}")
    } else {
        body
    }
}

pub(crate) fn fmt_ms(ms: f32) -> String {
    let t = f64::from(ms.max(0.)) / 1_000.;
    if t < 60. {
        if t < 10. {
            format!("{}s", js_fixed(t, 1))
        } else {
            format!("{}s", t.round() as i64)
        }
    } else {
        let minutes = (t / 60.).floor() as i64;
        if minutes < 60 {
            format!("{minutes}m {:02}s", (t % 60.).round() as i64)
        } else {
            format!("{}h {:02}m", minutes / 60, minutes % 60)
        }
    }
}

pub(crate) fn token_label(n: f64) -> String {
    if n >= 1_000_000. {
        format!("{}M", js_fixed(n / 1_000_000., 1))
    } else if n >= 1_000. {
        format!("{}k", js_fixed(n / 1_000., 1))
    } else {
        format!("{}", n.round() as i64)
    }
}

pub(crate) fn money(cost: f64) -> String {
    if cost < 0.01 {
        format!("${}", js_fixed(cost, 3))
    } else {
        format!("${}", js_fixed(cost, 2))
    }
}

pub(crate) fn steps_word(n: usize) -> String {
    format!("{n} {}", if n == 1 { "step" } else { "steps" })
}

fn mix(a: u32, b: u32, t: f32) -> u32 {
    let t = t.clamp(0., 1.);
    let channel = |shift: u32| {
        let from = (a >> shift) & 0xff;
        let to = (b >> shift) & 0xff;
        (f32::from(from as u8) + (f32::from(to as u8) - f32::from(from as u8)) * t).round() as u32
    };
    (channel(24) << 24) | (channel(16) << 16) | (channel(8) << 8) | channel(0)
}

pub(crate) fn live_mix(text: u32, strong: u32, clock: f32) -> u32 {
    let t = (clock % 2_000.) / 2_000.;
    let peak = 0.5 - 0.5 * (t * TAU).cos();
    mix(text, strong, 0.2 + 0.8 * peak)
}

pub(crate) fn tint(color: u32, alpha: u32) -> u32 {
    (color & 0xffff_ff00) | (alpha & 0xff)
}

pub(crate) fn hue(color: u32) -> Hsla {
    rgba(color).into()
}

pub(crate) fn nums() -> FontFeatures {
    FontFeatures(Arc::new(vec![("tnum".into(), 1)]))
}

pub(crate) fn ease(t: f32, clean: bool) -> f32 {
    let t = t.clamp(0., 1.);
    if clean {
        bez(t, 0.32, 0.72, 0.24, 1.)
    } else {
        bez(t, 0.22, 1., 0.36, 1.)
    }
}

pub(crate) fn ease_css(t: f32) -> f32 {
    bez(t.clamp(0., 1.), 0.25, 0.1, 0.25, 1.)
}

pub(crate) fn ease_io(t: f32) -> f32 {
    bez(t.clamp(0., 1.), 0.42, 0., 0.58, 1.)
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

pub(crate) fn card_shadow(clean: bool, line: u32) -> Vec<BoxShadow> {
    if clean {
        vec![
            BoxShadow::new(px(0.), px(0.), hue(0x0000000f)).spread_radius(px(0.5)),
            BoxShadow::new(px(0.), px(1.), hue(0x0000001a))
                .blur_radius(px(1.))
                .spread_radius(px(-1.)),
            BoxShadow::new(px(0.), px(1.), hue(0x0000000d)).blur_radius(px(2.)),
        ]
    } else {
        vec![
            BoxShadow::new(px(0.), px(0.), hue(line)).spread_radius(px(1.)),
            BoxShadow::new(px(0.), px(1.), hue(0x0000000a)).blur_radius(px(2.)),
        ]
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub(crate) enum Glyph {
    Search,
    Analyze,
    Code,
    Test,
    List,
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub(crate) enum Logo {
    Claude,
    OpenAi,
    Grok,
    GitHub,
    Notion,
    Linear,
    Figma,
}

pub(crate) fn glyph(kind: Glyph, size: f32, color: u32) -> AnyElement {
    let d = match kind {
        Glyph::Search => SEARCH,
        Glyph::Analyze => ANALYZE,
        Glyph::Code => CODE,
        Glyph::Test => TEST,
        Glyph::List => LIST,
    };
    let data = format!(
        r##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none" stroke="#000" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round"><path d="{d}"/></svg>"##
    );
    mask(&data, size, size, color)
}

pub(crate) fn logo(kind: Logo, height: f32, ink: u32) -> AnyElement {
    match kind {
        Logo::Figma => figma(height),
        Logo::Claude => mask(&filled("0 0 1200 1200", CLAUDE), height, height, 0xd97757ff),
        Logo::Linear => mask(&filled("0 0 24 24", LINEAR), height, height, 0x5e6ad2ff),
        Logo::OpenAi => mask(&filled("0 0 24 24", OPENAI), height, height, ink),
        Logo::GitHub => mask(&filled("0 0 24 24", GITHUB), height, height, ink),
        Logo::Notion => mask(&filled("0 0 24 24", NOTION), height, height, ink),
        Logo::Grok => {
            let data = format!(
                r##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 33.4 32"><path fill="#000" d="{GROK_A}"/><path fill="#000" d="{GROK_B}"/></svg>"##
            );
            mask(&data, height * 33.4 / 32., height, ink)
        }
    }
}

pub(crate) fn tile(
    mark: AnyElement,
    side: f32,
    radius: f32,
    clean: bool,
    line: u32,
    clip: bool,
) -> AnyElement {
    let mut el = div()
        .size(px(side))
        .rounded(px(radius))
        .flex_shrink_0()
        .flex()
        .items_center()
        .justify_center()
        .bg(hue(0xffffffff))
        .shadow(card_shadow(clean, line));
    if clip {
        el = el.overflow_hidden();
    }
    el.child(mark).into_any_element()
}

pub(crate) fn pixels(busy: bool, clock: f32, color: u32) -> AnyElement {
    const DELAY: [f32; 9] = [0., 120., 240., 120., 240., 360., 240., 360., 480.];
    let bits = pixel_bits("agent");
    let mut col = div()
        .w(px(16.))
        .h(px(16.))
        .flex_shrink_0()
        .flex()
        .flex_col()
        .items_center()
        .justify_center()
        .gap(px(1.5));
    for row in 0..3 {
        let mut line = div().flex().gap(px(1.5));
        for col_i in 0..3 {
            let i = row * 3 + col_i;
            line = line.child(
                div()
                    .size(px(3.))
                    .rounded(px(0.75))
                    .bg(hue(color))
                    .opacity(pixel_op(bits[i], busy, DELAY[i], clock)),
            );
        }
        col = col.child(line);
    }
    col.into_any_element()
}

pub(crate) fn pixel_bits(id: &str) -> [bool; 9] {
    let mut t: u32 = 0;
    for ch in id.chars() {
        t = t.wrapping_mul(31).wrapping_add(ch as u32);
    }
    for i in 0..64u32 {
        let n = (t >> (i % 26)) & 63;
        let mut bits = [false; 9];
        let mut count = 0u32;
        for row in 0..3u32 {
            let left = ((n >> (row * 2)) & 1) == 1;
            let mid = ((n >> (row * 2 + 1)) & 1) == 1;
            bits[(row * 3) as usize] = left;
            bits[(row * 3 + 1) as usize] = mid;
            bits[(row * 3 + 2) as usize] = left;
            count += u32::from(left) * 2 + u32::from(mid);
        }
        if count >= 5 {
            return bits;
        }
        t = t.wrapping_mul(1_103_515_245).wrapping_add(12_345);
    }
    [true, false, true, false, true, false, true, false, true]
}

fn pixel_op(on: bool, busy: bool, delay: f32, clock: f32) -> f32 {
    if !on {
        return if busy { 0.16 } else { 0. };
    }
    if !busy || clock < delay {
        return 1.;
    }
    let phase = ((clock - delay) % 1_200.) / 1_200.;
    let wave = if phase < 0.5 {
        ease_io(phase / 0.5)
    } else {
        ease_io((1. - phase) / 0.5)
    };
    1. - 0.8 * wave
}

fn figma(height: f32) -> AnyElement {
    let width = height * 38. / 57.;
    let paths = [FIGMA_0, FIGMA_1, FIGMA_2, FIGMA_3, FIGMA_4];
    let colors = [0x1abcfeff, 0x0acf83ff, 0xff7262ff, 0xf24e1eff, 0xa259ffff];
    let mut stack = div().relative().w(px(width)).h(px(height)).flex_shrink_0();
    for i in 0..5 {
        let data = filled("0 0 38 57", paths[i]);
        stack = stack.child(
            svg()
                .data(data.as_bytes())
                .absolute()
                .top_0()
                .left_0()
                .w(px(width))
                .h(px(height))
                .text_color(hue(colors[i])),
        );
    }
    stack.into_any_element()
}

fn filled(view: &str, d: &str) -> String {
    format!(
        r##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="{view}"><path fill="#000" d="{d}"/></svg>"##
    )
}

fn mask(data: &str, w: f32, h: f32, color: u32) -> AnyElement {
    svg()
        .data(data.as_bytes())
        .w(px(w))
        .h(px(h))
        .flex_shrink_0()
        .text_color(hue(color))
        .into_any_element()
}

const SEARCH: &str = "M17 17l4 4M19 11a8 8 0 1 0-16 0 8 8 0 0 0 16 0Z";
const ANALYZE: &str = "M3 3v15a3 3 0 0 0 3 3h15M8 16v-4M12.5 16V8M17 16v-6";
const CODE: &str = "M7.5 7.5 3 12l4.5 4.5M16.5 7.5 21 12l-4.5 4.5M14 4l-4 16";
const TEST: &str =
    "M9 3h6M10 3v6.5L4.6 18.4A1.7 1.7 0 0 0 6 21h12a1.7 1.7 0 0 0 1.4-2.6L14 9.5V3M7 15h10";
const LIST: &str = "M9 6h11M9 12h11M9 18h11M4.5 6h.01M4.5 12h.01M4.5 18h.01";
const CLAUDE: &str = "M 233.959793 800.214905 L 468.644287 668.536987 L 472.590637 657.100647 L 468.644287 650.738403 L 457.208069 650.738403 L 417.986633 648.322144 L 283.892639 644.69812 L 167.597321 639.865845 L 54.926208 633.825623 L 26.577238 627.785339 L 3.3e-05 592.751709 L 2.73832 575.27533 L 26.577238 559.248352 L 60.724873 562.228149 L 136.187973 567.382629 L 249.422867 575.194763 L 331.570496 580.026978 L 453.261841 592.671082 L 472.590637 592.671082 L 475.328857 584.859009 L 468.724915 580.026978 L 463.570557 575.194763 L 346.389313 495.785217 L 219.543671 411.865906 L 153.100723 363.543762 L 117.181267 339.060425 L 99.060455 316.107361 L 91.248367 266.01355 L 123.865784 230.093994 L 167.677887 233.073853 L 178.872513 236.053772 L 223.248367 270.201477 L 318.040283 343.570496 L 441.825592 434.738342 L 459.946411 449.798706 L 467.194672 444.64447 L 468.080597 441.020203 L 459.946411 427.409485 L 392.617493 305.718323 L 320.778564 181.932983 L 288.80542 130.630859 L 280.348999 99.865845 C 277.369171 87.221436 275.194641 76.590698 275.194641 63.624268 L 312.322174 13.20813 L 332.8591 6.604126 L 382.389313 13.20813 L 403.248352 31.328979 L 434.013519 101.71814 L 483.865753 212.537048 L 561.181274 363.221497 L 583.812134 407.919434 L 595.892639 449.315491 L 600.40271 461.959839 L 608.214783 461.959839 L 608.214783 454.711609 L 614.577271 369.825623 L 626.335632 265.61084 L 637.771851 131.516846 L 641.718201 93.745117 L 660.402832 48.483276 L 697.530334 24.000122 L 726.52356 37.852417 L 750.362549 72 L 747.060486 94.067139 L 732.886047 186.201416 L 705.100708 330.52356 L 686.979919 427.167847 L 697.530334 427.167847 L 709.61084 415.087341 L 758.496704 350.174561 L 840.644348 247.490051 L 876.885925 206.738342 L 919.167847 161.71814 L 946.308838 140.29541 L 997.61084 140.29541 L 1035.38269 196.429626 L 1018.469849 254.416199 L 965.637634 321.422852 L 921.825562 378.201538 L 859.006714 462.765259 L 819.785278 530.41626 L 823.409424 535.812073 L 832.75177 534.92627 L 974.657776 504.724915 L 1051.328979 490.872559 L 1142.818848 475.167786 L 1184.214844 494.496582 L 1188.724854 514.147644 L 1172.456421 554.335693 L 1074.604126 578.496765 L 959.838989 601.449829 L 788.939636 641.879272 L 786.845764 643.409485 L 789.261841 646.389343 L 866.255127 653.637634 L 899.194702 655.409424 L 979.812134 655.409424 L 1129.932861 666.604187 L 1169.154419 692.537109 L 1192.671265 724.268677 L 1188.724854 748.429688 L 1128.322144 779.194641 L 1046.818848 759.865845 L 856.590759 714.604126 L 791.355774 698.335754 L 782.335693 698.335754 L 782.335693 703.731567 L 836.69812 756.885986 L 936.322205 846.845581 L 1061.073975 962.81897 L 1067.436279 991.490112 L 1051.409424 1014.120911 L 1034.496704 1011.704712 L 924.885986 929.234924 L 882.604126 892.107544 L 786.845764 811.48999 L 780.483276 811.48999 L 780.483276 819.946289 L 802.550415 852.241699 L 919.087341 1027.409424 L 925.127625 1081.127686 L 916.671204 1098.604126 L 886.469849 1109.154419 L 853.288696 1103.114136 L 785.073914 1007.355835 L 714.684631 899.516785 L 657.906067 802.872498 L 650.979858 806.81897 L 617.476624 1167.704834 L 601.771851 1186.147705 L 565.530212 1200 L 535.328857 1177.046997 L 519.302124 1139.919556 L 535.328857 1066.550537 L 554.657776 970.792053 L 570.362488 894.68457 L 584.536926 800.134277 L 592.993347 768.724976 L 592.429626 766.630859 L 585.503479 767.516968 L 514.22821 865.369263 L 405.825531 1011.865906 L 320.053711 1103.677979 L 299.516815 1111.812256 L 263.919525 1093.369263 L 267.221497 1060.429688 L 287.114136 1031.114136 L 405.825531 880.107361 L 477.422913 786.52356 L 523.651062 732.483276 L 523.328918 724.671265 L 520.590698 724.671265 L 205.288605 929.395935 L 149.154434 936.644409 L 124.993355 914.01355 L 127.973183 876.885986 L 139.409409 864.80542 L 234.201385 799.570435 L 233.879227 799.8927 Z";
const OPENAI: &str = "M22.2819 9.8211a5.9847 5.9847 0 0 0-.5157-4.9108 6.0462 6.0462 0 0 0-6.5098-2.9A6.0651 6.0651 0 0 0 4.9807 4.1818a5.9847 5.9847 0 0 0-3.9977 2.9 6.0462 6.0462 0 0 0 .7427 7.0966 5.98 5.98 0 0 0 .511 4.9107 6.051 6.051 0 0 0 6.5146 2.9001A5.9847 5.9847 0 0 0 13.2599 24a6.0557 6.0557 0 0 0 5.7718-4.2058 5.9894 5.9894 0 0 0 3.9977-2.9001 6.0557 6.0557 0 0 0-.7475-7.0729zm-9.022 12.6081a4.4755 4.4755 0 0 1-2.8764-1.0408l.1419-.0804 4.7783-2.7582a.7948.7948 0 0 0 .3927-.6813v-6.7369l2.02 1.1686a.071.071 0 0 1 .038.052v5.5826a4.504 4.504 0 0 1-4.4945 4.4944zm-9.6607-4.1254a4.4708 4.4708 0 0 1-.5346-3.0137l.142.0852 4.783 2.7582a.7712.7712 0 0 0 .7806 0l5.8428-3.3685v2.3324a.0804.0804 0 0 1-.0332.0615L9.74 19.9502a4.4992 4.4992 0 0 1-6.1408-1.6464zM2.3408 7.8956a4.485 4.485 0 0 1 2.3655-1.9728V11.6a.7664.7664 0 0 0 .3879.6765l5.8144 3.3543-2.0201 1.1685a.0757.0757 0 0 1-.071 0l-4.8303-2.7865A4.504 4.504 0 0 1 2.3408 7.872zm16.5963 3.8558L13.1038 8.364 15.1192 7.2a.0757.0757 0 0 1 .071 0l4.8303 2.7913a4.4944 4.4944 0 0 1-.6765 8.1042v-5.6772a.79.79 0 0 0-.407-.667zm2.0107-3.0231l-.142-.0852-4.7735-2.7818a.7759.7759 0 0 0-.7854 0L9.409 9.2297V6.8974a.0662.0662 0 0 1 .0284-.0615l4.8303-2.7866a4.4992 4.4992 0 0 1 6.6802 4.66zM8.3065 12.863l-2.02-1.1638a.0804.0804 0 0 1-.038-.0567V6.0742a4.4992 4.4992 0 0 1 7.3757-3.4537l-.142.0805L8.704 5.459a.7948.7948 0 0 0-.3927.6813zm1.0976-2.3654l2.602-1.4998 2.6069 1.4998v2.9994l-2.5974 1.4997-2.6067-1.4997Z";
const GROK_A: &str = "M12.8734 20.5407L23.9549 12.3506C24.4982 11.9491 25.2747 12.1057 25.5336 12.7294C26.896 16.0185 26.2873 19.9712 23.5766 22.6851C20.866 25.3989 17.0944 25.9941 13.6471 24.6386L9.88123 26.3843C15.2826 30.0806 21.8416 29.1665 25.9403 25.0601C29.1914 21.8051 30.1983 17.3683 29.2568 13.3673L29.2653 13.3758C27.9 7.49809 29.601 5.14871 33.0853 0.344576C33.1677 0.230667 33.2502 0.116757 33.3327 0L28.7476 4.59055V4.57631L12.8706 20.5436";
const GROK_B: &str = "M10.5867 22.5312C6.70979 18.8234 7.37821 13.0852 10.6862 9.77618C13.1323 7.3271 17.14 6.32755 20.6385 7.79698L24.3959 6.05986C23.719 5.57005 22.8514 5.04322 21.8559 4.67301C17.3562 2.81914 11.969 3.7418 8.31115 7.40114C4.79271 10.9238 3.68626 16.3402 5.58628 20.9621C7.0056 24.4164 4.67893 26.8597 2.3352 29.3259C1.50465 30.2001 0.67126 31.0744 0 31.9999L10.5838 22.534";
const GITHUB: &str = "M12 .297c-6.63 0-12 5.373-12 12 0 5.303 3.438 9.8 8.205 11.385.6.113.82-.258.82-.577 0-.285-.01-1.04-.015-2.04-3.338.724-4.042-1.61-4.042-1.61C4.422 18.07 3.633 17.7 3.633 17.7c-1.087-.744.084-.729.084-.729 1.205.084 1.838 1.236 1.838 1.236 1.07 1.835 2.809 1.305 3.495.998.108-.776.417-1.305.76-1.605-2.665-.3-5.466-1.332-5.466-5.93 0-1.31.465-2.38 1.235-3.22-.135-.303-.54-1.523.105-3.176 0 0 1.005-.322 3.3 1.23.96-.267 1.98-.399 3-.405 1.02.006 2.04.138 3 .405 2.28-1.552 3.285-1.23 3.285-1.23.645 1.653.24 2.873.12 3.176.765.84 1.23 1.91 1.23 3.22 0 4.61-2.805 5.625-5.475 5.92.42.36.81 1.096.81 2.22 0 1.606-.015 2.896-.015 3.286 0 .315.21.69.825.57C20.565 22.092 24 17.592 24 12.297c0-6.627-5.373-12-12-12";
const NOTION: &str = "M4.459 4.208c.746.606 1.026.56 2.428.466l13.215-.793c.28 0 .047-.28-.046-.326L17.86 1.968c-.42-.326-.981-.7-2.055-.607L3.01 2.295c-.466.046-.56.28-.374.466zm.793 3.08v13.904c0 .747.373 1.027 1.214.98l14.523-.84c.841-.046.935-.56.935-1.167V6.354c0-.606-.233-.933-.748-.887l-15.177.887c-.56.047-.747.327-.747.933zm14.337.745c.093.42 0 .84-.42.888l-.7.14v10.264c-.608.327-1.168.514-1.635.514-.748 0-.935-.234-1.495-.933l-4.577-7.186v6.952L12.21 19s0 .84-1.168.84l-3.222.186c-.093-.186 0-.653.327-.746l.84-.233V9.854L7.822 9.76c-.094-.42.14-1.026.793-1.073l3.456-.233 4.764 7.279v-6.44l-1.215-.139c-.093-.514.28-.887.747-.933zM1.936 1.035l13.31-.98c1.634-.14 2.055-.047 3.082.7l4.249 2.986c.7.513.934.653.934 1.213v16.378c0 1.026-.373 1.634-1.68 1.726l-15.458.934c-.98.047-1.448-.093-1.962-.747l-3.129-4.06c-.56-.747-.793-1.306-.793-1.96V2.667c0-.839.374-1.54 1.447-1.632z";
const LINEAR: &str = "M2.886 4.18A11.982 11.982 0 0 1 11.99 0C18.624 0 24 5.376 24 12.009c0 3.64-1.62 6.903-4.18 9.105L2.887 4.18ZM1.817 5.626l16.556 16.556c-.524.33-1.075.62-1.65.866L.951 7.277c.247-.575.537-1.126.866-1.65ZM.322 9.163l14.515 14.515c-.71.172-1.443.282-2.195.322L0 11.358a12 12 0 0 1 .322-2.195Zm-.17 4.862 9.823 9.824a12.02 12.02 0 0 1-9.824-9.824Z";
const FIGMA_0: &str = "M19 28.5a9.5 9.5 0 1 1 19 0 9.5 9.5 0 0 1-19 0Z";
const FIGMA_1: &str = "M0 47.5A9.5 9.5 0 0 1 9.5 38H19v9.5a9.5 9.5 0 1 1-19 0Z";
const FIGMA_2: &str = "M19 0v19h9.5a9.5 9.5 0 1 0 0-19H19Z";
const FIGMA_3: &str = "M0 9.5A9.5 9.5 0 0 0 9.5 19H19V0H9.5A9.5 9.5 0 0 0 0 9.5Z";
const FIGMA_4: &str = "M0 28.5A9.5 9.5 0 0 0 9.5 38H19V19H9.5A9.5 9.5 0 0 0 0 28.5Z";

pub(crate) struct Skin {
    pub(crate) clean: bool,
    pub(crate) strong: u32,
    pub(crate) ink: u32,
    pub(crate) text: u32,
    pub(crate) muted: u32,
    pub(crate) line: u32,
    pub(crate) track: u32,
    pub(crate) tag: u32,
    pub(crate) blue: u32,
    pub(crate) mark: u32,
    pub(crate) radius: f32,
    pub(crate) body: f32,
    pub(crate) label: f32,
    pub(crate) step: f32,
    pub(crate) meta: f32,
    pub(crate) pad_x: f32,
    pub(crate) pad_y: f32,
    pub(crate) bar: f32,
    pub(crate) bar_gap: f32,
    pub(crate) models_y: f32,
    pub(crate) foot_y: f32,
    pub(crate) seg_r: f32,
    pub(crate) icon_r: f32,
    pub(crate) row_r: f32,
    pub(crate) logo_r: f32,
    pub(crate) ctrl_r: f32,
    pub(crate) border: f32,
    pub(crate) emph: FontWeight,
}

pub(crate) fn skin(look: Look) -> Skin {
    let clean = look == Look::Clean;
    if clean {
        Skin {
            clean,
            strong: 0x000000ff,
            ink: 0x000000e0,
            text: 0x0000009c,
            muted: 0x00000073,
            line: 0x0000000f,
            track: 0x0000000b,
            tag: 0x0000000a,
            blue: 0x0060e2c7,
            mark: 0x0060e2c7,
            radius: 12.,
            body: 13.,
            label: 13.,
            step: 12.,
            meta: 12.,
            pad_x: 16.,
            pad_y: 14.,
            bar: 7.,
            bar_gap: 2.,
            models_y: 8.,
            foot_y: 10.,
            seg_r: 2.,
            icon_r: 5.,
            row_r: 6.,
            logo_r: 6.,
            ctrl_r: 6.,
            border: 0.5,
            emph: FontWeight::MEDIUM,
        }
    } else {
        Skin {
            clean,
            strong: 0x171717ff,
            ink: 0x171717ff,
            text: 0x6b6b6bff,
            muted: 0x8a8a8aff,
            line: 0xecececff,
            track: 0xf0f0f0ff,
            tag: 0xf5f5f5ff,
            blue: 0x0060e2c7,
            mark: 0x0060e2c7,
            radius: 16.,
            body: 14.,
            label: 13.,
            step: 13.,
            meta: 13.,
            pad_x: 18.,
            pad_y: 16.,
            bar: 8.,
            bar_gap: 3.,
            models_y: 16.,
            foot_y: 16.,
            seg_r: 999.,
            icon_r: 999.,
            row_r: 10.,
            logo_r: 8.,
            ctrl_r: 999.,
            border: 1.,
            emph: FontWeight::SEMIBOLD,
        }
    }
}

pub(crate) fn sweep(clock: f32) -> AnyElement {
    let t = (clock % 2_400.) / 2_400.;
    div()
        .absolute()
        .top_0()
        .bottom_0()
        .w(px(48.))
        .left(relative(-0.5 + 1.7 * t))
        .flex()
        .child(div().w(px(24.)).h_full().bg(linear_gradient(
            90.,
            linear_color_stop(hue(0xffffff00), 0.),
            linear_color_stop(hue(0xffffff8c), 1.),
        )))
        .child(div().w(px(24.)).h_full().bg(linear_gradient(
            90.,
            linear_color_stop(hue(0xffffff8c), 0.),
            linear_color_stop(hue(0xffffff00), 1.),
        )))
        .into_any_element()
}

pub(crate) fn glow(clock: f32) -> AnyElement {
    let phase = (clock % 3_200.) / 3_200.;
    let wave = if phase < 0.5 {
        ease_io(phase * 2.)
    } else {
        ease_io((1. - phase) * 2.)
    };
    div()
        .absolute()
        .top_0()
        .bottom_0()
        .right_0()
        .w(px(12.))
        .bg(linear_gradient(
            90.,
            linear_color_stop(hue(0xffffff00), 0.),
            linear_color_stop(hue(0xffffff66), 1.),
        ))
        .opacity(0.45 + 0.55 * wave)
        .into_any_element()
}

pub(crate) fn icon_tile(kind: Kind, skin: &Skin) -> AnyElement {
    div()
        .size(px(20.))
        .rounded(px(skin.icon_r))
        .flex_shrink_0()
        .flex()
        .items_center()
        .justify_center()
        .bg(hue(tint(kind.color(), 0x1f)))
        .child(glyph(kind.glyph(), 13., kind.color()))
        .into_any_element()
}

pub(crate) fn effort_bars(level: u8, on: u32, off: u32) -> AnyElement {
    let mut row = div()
        .flex()
        .items_end()
        .flex_shrink_0()
        .gap(px(1.5))
        .h(px(9.))
        .px(px(2.));
    for mark in 1..=4u8 {
        let h = 3. + f32::from(mark) * 1.5;
        row = row.child(
            div()
                .w(px(2.5))
                .h(px(h))
                .rounded(px(0.75))
                .bg(hue(if mark <= level { on } else { off })),
        );
    }
    row.into_any_element()
}

pub(crate) fn clip(
    text: &str,
    size: f32,
    lh: f32,
    weight: FontWeight,
    color: u32,
    grow: bool,
) -> Div {
    let mut line = div()
        .min_w(px(0.))
        .overflow_hidden()
        .whitespace_nowrap()
        .text_ellipsis()
        .text_size(px(size))
        .line_height(px(lh))
        .font_weight(weight)
        .text_color(hue(color))
        .child(text.to_string());
    if grow {
        line = line.flex_1();
    } else {
        line = line.flex_shrink_0();
    }
    line
}

pub(crate) fn num(text: &str, size: f32, lh: f32, weight: FontWeight, color: u32) -> Div {
    div()
        .flex_shrink_0()
        .font_features(nums())
        .text_size(px(size))
        .line_height(px(lh))
        .font_weight(weight)
        .text_color(hue(color))
        .child(text.to_string())
}

#[cfg(test)]
mod checks {
    use super::{
        HOLD, Kind, MODELS, RUN_END, SOURCES, STEPS, dominant, fmt_ms, frame, kind_ms, list_h,
        model_ms, money, phase_start, pixel_bits, token_label, total_ms,
    };

    #[test]
    fn demo_clock_matches_the_preview() {
        let durations: f32 = STEPS.iter().map(|step| step.ms).sum();
        assert_eq!(durations, 10_800.);
        assert_eq!(
            phase_start(1) + STEPS[1..].iter().map(|step| step.ms).sum::<f32>(),
            9_000.
        );
        let open = frame(0.);
        assert_eq!(open.count, 2);
        assert_eq!(open.running, Some(1));
        assert_eq!(open.elapsed, 0.);
        assert_eq!(open.opacity, 1.);
        assert_eq!(frame(1_450.).elapsed, 1_450.);
        assert_eq!(frame(1_500.).count, 3);
        assert_eq!(frame(1_500.).running, Some(2));
        assert_eq!(frame(3_700.).count, 4);
        assert_eq!(frame(3_700.).running, Some(3));
        assert_eq!(frame(5_300.).running, Some(4));
        assert_eq!(frame(7_900.).running, Some(5));
        let done = frame(RUN_END);
        assert_eq!(done.count, 6);
        assert_eq!(done.running, None);
        assert_eq!(total_ms(&done), 10_800.);
        assert_eq!(frame(RUN_END + HOLD).opacity, 1.);
        assert!(frame(RUN_END + HOLD + 200.).opacity < 1.);
    }

    #[test]
    fn times_tokens_and_copy_match_javascript() {
        for (ms, text) in [
            (0., "0.0s"),
            (50., "0.1s"),
            (150., "0.1s"),
            (250., "0.3s"),
            (1_800., "1.8s"),
            (3_300., "3.3s"),
            (3_700., "3.7s"),
            (9_999., "10.0s"),
            (10_000., "10s"),
            (10_800., "11s"),
            (90_000., "1m 30s"),
            (7_200_000., "2h 00m"),
        ] {
            assert_eq!(fmt_ms(ms), text);
        }
        let done = frame(RUN_END);
        assert_eq!(kind_ms(Kind::Search, &done), 3_300.);
        assert_eq!(kind_ms(Kind::Analyze, &done), 2_200.);
        assert_eq!(kind_ms(Kind::Code, &done), 1_600.);
        assert_eq!(kind_ms(Kind::Test, &done), 3_700.);
        assert_eq!(fmt_ms(model_ms(0, &done)), "3.3s");
        assert_eq!(fmt_ms(model_ms(1, &done)), "2.2s");
        assert_eq!(fmt_ms(model_ms(2, &done)), "5.3s");
        assert_eq!(dominant(2, &frame(6_900.)), Some(Kind::Code));
        assert_eq!(dominant(2, &frame(6_950.)), Some(Kind::Test));
        assert_eq!(token_label(MODELS[0].input + MODELS[0].output), "20.5k");
        assert_eq!(token_label(MODELS[1].input + MODELS[1].output), "10.8k");
        assert_eq!(token_label(MODELS[2].input + MODELS[2].output), "28.0k");
        assert_eq!(money(0.06), "$0.06");
        assert_eq!(money(0.03), "$0.03");
        assert_eq!(money(0.09), "$0.09");
        assert_eq!(STEPS[0].label, "Searched the docs for rate limits");
        assert_eq!(STEPS[5].label, "Checked it stays under the limit");
        assert_eq!(MODELS[0].name, "Claude Opus 5.5");
        assert_eq!(MODELS[1].role, "Analyzing");
        assert_eq!(SOURCES[0].detail, "11 issues · 3 PRs");
        assert_eq!(SOURCES[3].detail, "Rate limit banner");
        assert_eq!(list_h(6, 0.5), 206.5);
        assert_eq!(list_h(5, 1.), 175.);
    }

    #[test]
    fn agent_mark_keeps_its_shape() {
        assert_eq!(
            pixel_bits("agent"),
            [true, false, true, true, true, true, false, true, false]
        );
    }
}
