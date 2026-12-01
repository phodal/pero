//! Rows, bars, and marks for Parallel Attempts.

use std::f32::consts::{FRAC_PI_2, TAU};
use std::sync::Arc;
use std::time::{Duration, Instant};

use gpui_kit::prelude::*;
use gpui_kit::*;

use super::gallery::Gallery;
use super::lanes::Look;
use super::parallel_attempts::{
    board, ease_clean, ease_css, ease_default, ease_in_out, elapsed, hue, mix, money, Attempt,
    Board, Logo, ParallelAttemptsState, Phase, RowMotion, Shot, Tone, ATTEMPTS,
};

struct Skin {
    clean: bool,
    tray: u32,
    strong: u32,
    ink: u32,
    text: u32,
    muted: u32,
    faint: u32,
    accent: u32,
    run_ink: u32,
    done_ink: u32,
    fail_ink: u32,
    fill: u32,
    wash: u32,
    line: u32,
    track: u32,
    done_edge: u32,
    logo_ink: u32,
}

fn skin(clean: bool) -> Skin {
    if clean {
        Skin {
            clean,
            tray: 0xffffffff,
            strong: 0x000000ff,
            ink: 0x000000e0,
            text: 0x0000009c,
            muted: 0x00000073,
            faint: 0x00000045,
            accent: 0x0060e2c3,
            run_ink: 0x0070d6ff,
            done_ink: 0x007d2ee0,
            fail_ink: 0xd72400da,
            fill: 0x0000000f,
            wash: 0xf9fdfbff,
            line: 0x0000000f,
            track: 0x00000009,
            done_edge: 0x5fc88a52,
            logo_ink: 0x000000ff,
        }
    } else {
        Skin {
            clean,
            tray: 0xf0f0f0ff,
            strong: 0x171717ff,
            ink: 0x171717ff,
            text: 0x6b6b6bff,
            muted: 0x8a8a8aff,
            faint: 0xc2c2c2ff,
            accent: 0x4fb0feff,
            run_ink: 0x0190feff,
            done_ink: 0x1e8a4fff,
            fail_ink: 0xc4320aff,
            fill: 0x0000000d,
            wash: 0xf3fbf6ff,
            line: 0xecececff,
            track: 0xf2f2f2ff,
            done_edge: 0x9fd9b7ff,
            logo_ink: 0x171717ff,
        }
    }
}

fn tone_bg(tone: Tone, clean: bool) -> u32 {
    match (clean, tone) {
        (false, Tone::Run) => 0xe3f3ffff,
        (false, Tone::Done) => 0xddf2e6ff,
        (false, Tone::Fail) => 0xfde3dfff,
        (false, Tone::Best) => 0xc5ead4ff,
        (true, Tone::Run) => 0x0060e21f,
        (true, Tone::Done) => 0x5fc88a24,
        (true, Tone::Fail) => 0xf52b0020,
        (true, Tone::Best) => 0x5fc88a3d,
    }
}

fn tone_edge(tone: Tone, clean: bool) -> u32 {
    match (clean, tone) {
        (false, Tone::Run) => 0xa9d9ffff,
        (false, Tone::Done) => 0x9fd9b7ff,
        (false, Tone::Fail) => 0xff8a7aff,
        (false, Tone::Best) => 0x5fc88aff,
        (true, Tone::Run) => 0x0060e257,
        (true, Tone::Done) => 0x5fc88a52,
        (true, Tone::Fail) => 0xf044385c,
        (true, Tone::Best) => 0x5fc88a7a,
    }
}

fn tone_color(motion: &RowMotion, now: Instant, clean: bool, edge: bool) -> u32 {
    let t = ease_css((elapsed(motion.tone_at, now) / 400.).clamp(0., 1.));
    let paint = if edge { tone_edge } else { tone_bg };
    mix(paint(motion.tone_from, clean), paint(motion.tone_to, clean), t)
}

fn shade(y: f32, blur: f32, spread: f32, color: u32) -> BoxShadow {
    BoxShadow::new(px(0.), px(y), hue(color)).blur_radius(px(blur)).spread_radius(px(spread))
}

fn row_shadow(clean: bool, ring: u32) -> Vec<BoxShadow> {
    if clean {
        vec![
            shade(0., 0., 0.5, 0x0000000f),
            shade(1., 1., -1., 0x0000001a),
            shade(1., 2., 0., 0x0000000d),
            shade(0., 0., 0.5, ring),
        ]
    } else {
        vec![shade(0., 0., 1., ring), shade(1., 2., 0., 0x0000000a)]
    }
}

fn emphasis(clean: bool) -> FontWeight {
    if clean { FontWeight::MEDIUM } else { FontWeight::SEMIBOLD }
}

fn nums() -> FontFeatures {
    FontFeatures(Arc::new(vec![("tnum".into(), 1)]))
}

fn txt(text: String, size: f32, lh: f32, weight: FontWeight, color: Hsla) -> Div {
    div()
        .h(px(lh))
        .flex()
        .items_center()
        .text_size(px(size))
        .line_height(px(lh))
        .font_weight(weight)
        .text_color(color)
        .child(text)
}

pub(crate) fn parallel_attempts_view(
    state: &ParallelAttemptsState,
    look: Look,
    cx: &mut Context<Gallery>,
) -> AnyElement {
    let clean = look == Look::Clean;
    state.clean.set(clean);
    let skin = skin(clean);
    let now = Instant::now();
    let board = board(state.ms);
    let mut root = div()
        .id("parallel-attempts")
        .w(px(720.))
        .font_family("Inter")
        .text_size(px(if clean { 13. } else { 14. }))
        .line_height(px(20.))
        .text_color(hue(skin.text))
        .cursor_pointer()
        .on_click(cx.listener(|g, _, _, cx| {
            g.parallel_attempts.auto = false;
            cx.notify();
        }));
    if !clean {
        root = root.p(px(4.)).rounded(px(20.)).bg(hue(skin.tray));
    }
    let mut rows = Vec::new();
    for index in 0..3 {
        rows.push(attempt_row(state, index, &board, &skin, now, cx));
    }
    root.child(header(&board, &skin))
        .child(
            div()
                .flex()
                .flex_col()
                .gap(px(if clean { 8. } else { 4. }))
                .children(rows),
        )
        .into_any_element()
}

fn header(board: &Board, skin: &Skin) -> AnyElement {
    let clean = skin.clean;
    let weight = emphasis(clean);
    let size = if clean { 13. } else { 14. };
    let sum = if clean { 12. } else { 13. };
    let sum_lh = if clean { 16. } else { 18. };
    let mut bar = div().flex().flex_wrap().items_center().gap_x(px(8.)).gap_y(px(4.));
    if clean {
        bar = bar.mb(px(16.));
    } else {
        bar = bar.pt(px(8.)).px(px(12.)).pb(px(12.));
    }
    bar.child(mark(hue(skin.accent)))
        .child(
            txt(format!("Best of {}", board.rows.len()), size, 20., weight, hue(skin.strong))
                .flex_shrink_0()
                .whitespace_nowrap(),
        )
        .child(
            txt("Fix the flaky checkout test".into(), if clean { 13. } else { 13. }, 20., FontWeight::NORMAL, hue(skin.muted))
                .min_w_0()
                .overflow_hidden()
                .whitespace_nowrap()
                .text_ellipsis(),
        )
        .child(
            div()
                .ml_auto()
                .flex()
                .flex_shrink_0()
                .items_center()
                .gap(px(14.))
                .font_features(nums())
                .child(count_line(board.done, board.rows.len(), sum, sum_lh, skin))
                .child(txt(money(board.cost), sum, sum_lh, weight, hue(skin.ink)).font_features(nums())),
        )
        .into_any_element()
}

fn count_line(done: usize, total: usize, size: f32, lh: f32, skin: &Skin) -> Div {
    let weight = emphasis(skin.clean);
    div()
        .flex()
        .items_center()
        .h(px(lh))
        .font_features(nums())
        .child(txt(done.to_string(), size, lh, weight, hue(skin.ink)))
        .child(txt(" of ".into(), size, lh, FontWeight::NORMAL, hue(skin.muted)))
        .child(txt(total.to_string(), size, lh, FontWeight::NORMAL, hue(skin.muted)))
        .child(txt(" done".into(), size, lh, FontWeight::NORMAL, hue(skin.muted)))
}

fn attempt_row(
    state: &ParallelAttemptsState,
    index: usize,
    board: &Board,
    skin: &Skin,
    now: Instant,
    cx: &mut Context<Gallery>,
) -> AnyElement {
    let clean = skin.clean;
    let shot = &board.rows[index];
    let motion = &state.rows[index];
    let attempt = &ATTEMPTS[index];
    let chosen = state.chosen(board);
    let picked = chosen == Some(index);
    let wash_t = motion.wash.shown(now, 500., ease_css);
    let ring_t = motion.ring.shown(now, 300., ease_css);
    let quiet_t = motion.quiet.shown(now, 320., ease_css);
    let floor = if clean { 0.5 } else { 0.55 };
    let rest = 1. - quiet_t * (1. - floor);
    let ring = if clean {
        mix(0x5fc88a00, skin.done_edge, ring_t)
    } else {
        mix(skin.line, skin.done_edge, ring_t)
    };
    let bg = mix(0xffffffff, skin.wash, wash_t);
    let row = div()
        .id(format!("pa-row-{index}"))
        .flex()
        .items_center()
        .gap(px(14.))
        .py(px(if clean { 12. } else { 14. }))
        .pl(px(if clean { 12. } else { 14. }))
        .pr(px(if clean { 16. } else { 18. }))
        .rounded(px(if clean { 10. } else { 16. }))
        .bg(hue(bg))
        .shadow(row_shadow(clean, ring))
        .cursor_pointer()
        .on_hover(cx.listener(move |g, on: &bool, _, cx| {
            g.parallel_attempts.hover(index, *on);
            cx.notify();
        }))
        .on_click(cx.listener(|g, _, _, cx| {
            g.parallel_attempts.auto = false;
            cx.notify();
        }))
        .child(logo_tile(attempt.logo, skin))
        .child(who(shot, attempt, skin, state.epoch, index))
        .child(lane(state, index, shot, motion, skin, now))
        .child(end_col(state, index, shot, motion, skin, now, picked, board.settled, cx));
    let delay = (index as u64).min(12) * 70;
    let ease = if clean { ease_clean } else { ease_default };
    let enter = move |el: Stateful<Div>, t: f32, done: bool| {
        let (opacity, y) = if !done && t < 1. {
            (t.max(0.001), 4. * (1. - t))
        } else {
            (rest, 0.)
        };
        el.relative().opacity(opacity).top(px(y))
    };
    if delay == 0 {
        row.with_animation(
            format!("pa-in-{}-{index}", state.epoch),
            Animation::new(Duration::from_millis(420)).with_easing(ease),
            move |el, t| enter(el, t, false),
        )
        .into_any_element()
    } else {
        row.with_animations(
            format!("pa-in-{}-{index}", state.epoch),
            vec![
                Animation::new(Duration::from_millis(delay)),
                Animation::new(Duration::from_millis(420)).with_easing(ease),
            ],
            move |el, ix, t| {
                if ix == 0 {
                    el.relative().opacity(0.001).top(px(4.))
                } else {
                    enter(el, t, false)
                }
            },
        )
        .into_any_element()
    }
}

fn who(shot: &Shot, attempt: &Attempt, skin: &Skin, epoch: u16, index: usize) -> AnyElement {
    let clean = skin.clean;
    let size = if clean { 13. } else { 14. };
    let line_size = if clean { 12. } else { 13. };
    let line_lh = if clean { 18. } else { 19. };
    let color = match shot.phase {
        Phase::Running => skin.run_ink,
        Phase::Failed => skin.fail_ink,
        Phase::Done => skin.text,
    };
    div()
        .flex_1()
        .min_w_0()
        .flex()
        .flex_col()
        .child(
            div()
                .h(px(20.))
                .flex()
                .items_center()
                .gap(px(6.))
                .min_w_0()
                .child(
                    txt(attempt.name.into(), size, 20., emphasis(clean), hue(skin.ink))
                        .flex_shrink_0()
                        .whitespace_nowrap(),
                )
                .child(
                    div()
                        .min_w_0()
                        .flex_1()
                        .h(px(20.))
                        .flex()
                        .items_center()
                        .overflow_hidden()
                        .child(
                            txt("·".into(), size, 20., FontWeight::NORMAL, hue(skin.faint))
                                .mr(px(6.))
                                .flex_shrink_0(),
                        )
                        .child(
                            txt(attempt.approach.into(), size, 20., FontWeight::NORMAL, hue(skin.muted))
                                .min_w_0()
                                .overflow_hidden()
                                .whitespace_nowrap()
                                .text_ellipsis(),
                        ),
                ),
        )
        .child(fade(
            format!("pa-line-{epoch}-{index}-{}", phase_key(shot.phase)),
            txt(shot.line.clone(), line_size, line_lh, FontWeight::NORMAL, hue(color))
                .w_full()
                .overflow_hidden()
                .whitespace_nowrap()
                .text_ellipsis(),
        ))
        .into_any_element()
}

fn lane(
    state: &ParallelAttemptsState,
    index: usize,
    shot: &Shot,
    motion: &RowMotion,
    skin: &Skin,
    now: Instant,
) -> AnyElement {
    let clean = skin.clean;
    let height = if clean { 8. } else { 10. };
    let radius = height / 2.;
    let shown = motion.bar.shown(now, 600., state.width_ease()).clamp(0.03, 1.);
    let bg = tone_color(motion, now, clean, false);
    let edge = tone_color(motion, now, clean, true);
    let mut fill = div()
        .relative()
        .h_full()
        .w(relative(shown))
        .rounded(px(radius))
        .overflow_hidden()
        .bg(hue(bg))
        .shadow(vec![shade(0., 0., if clean { 0.5 } else { 1. }, edge).inset()]);
    if shot.phase == Phase::Running {
        let peak = if clean { 0xffffffd9 } else { 0xffffffe6 };
        fill = fill
            .child(shine(index, state.epoch, if clean { 0.8 } else { 0.85 }, peak))
            .child(glow(index, state.epoch, hue(edge)));
    }
    div()
        .flex_shrink_0()
        .relative()
        .h(px(height))
        .w(relative(0.36))
        .min_w(px(120.))
        .ml(px(6.))
        .rounded(px(radius))
        .bg(hue(skin.track))
        .overflow_hidden()
        .child(fill)
        .into_any_element()
}

fn end_col(
    state: &ParallelAttemptsState,
    index: usize,
    shot: &Shot,
    motion: &RowMotion,
    skin: &Skin,
    now: Instant,
    picked: bool,
    settled: bool,
    cx: &mut Context<Gallery>,
) -> AnyElement {
    let clean = skin.clean;
    let score_size = if clean { 13. } else { 14. };
    let meta_size = if clean { 12. } else { 13. };
    let meta_lh = if clean { 18. } else { 19. };
    let meta_o = motion.meta.shown(now, 160., ease_css);
    let use_o = motion.use_o.shown(now, 160., ease_css);
    let mut score = div().h(px(20.)).flex().items_center().justify_end().gap(px(6.)).font_features(nums());
    match shot.phase {
        Phase::Running => {
            score = score.child(txt(format!("{}%", shot.percent), score_size, 20., FontWeight::NORMAL, hue(skin.muted)));
        }
        Phase::Failed => {
            score = score.child(txt("Failed".into(), score_size, 20., FontWeight::MEDIUM, hue(skin.fail_ink)));
        }
        Phase::Done => {
            if shot.best {
                score = score.child(best_pill(state.epoch, skin));
            }
            score = score.child(txt(shot.score.unwrap_or(0).to_string(), score_size, 20., emphasis(clean), hue(skin.ink)));
        }
    }
    let meta = meta_line(shot);
    let mut slot = div()
        .relative()
        .h(px(meta_lh))
        .w_full()
        .flex()
        .justify_end()
        .items_center()
        .child(
            txt(meta, meta_size, meta_lh, FontWeight::NORMAL, hue(skin.muted))
                .opacity(meta_o)
                .font_features(nums())
                .whitespace_nowrap(),
        );
    if shot.phase == Phase::Done && settled {
        slot = slot.child(use_button(index, skin, picked, use_o, cx));
    }
    div()
        .flex_shrink_0()
        .min_w(px(if clean { 96. } else { 100. }))
        .flex()
        .flex_col()
        .items_end()
        .child(fade(format!("pa-score-{}-{index}-{}", state.epoch, phase_key(shot.phase)), score))
        .child(slot)
        .into_any_element()
}

fn meta_line(shot: &Shot) -> String {
    match &shot.took {
        Some(took) => format!("{took} · {}", money(shot.cost)),
        None => money(shot.cost),
    }
}

fn use_button(
    index: usize,
    skin: &Skin,
    picked: bool,
    opacity: f32,
    cx: &mut Context<Gallery>,
) -> AnyElement {
    let clean = skin.clean;
    let height = if clean { 24. } else { 26. };
    let font = if clean { 12. } else { 13. };
    let pad = if clean { 6. } else { 9. };
    let radius = if clean { 6. } else { 999. };
    let top = if clean { -3. } else { -4. };
    let right = if clean { -6. } else { -8. };
    let color = if picked { skin.done_ink } else { skin.text };
    let mut button = div()
        .id(format!("pa-use-{index}"))
        .absolute()
        .top(px(top))
        .right(px(right))
        .h(px(height))
        .px(px(pad))
        .rounded(px(radius))
        .flex()
        .items_center()
        .gap(px(4.))
        .opacity(opacity)
        .text_size(px(font))
        .line_height(px(height))
        .font_weight(FontWeight::MEDIUM)
        .text_color(hue(color))
        .whitespace_nowrap()
        .cursor_pointer()
        .on_click(cx.listener(move |g, _, _, cx| {
            cx.stop_propagation();
            g.parallel_attempts.pick(index);
            cx.notify();
        }));
    if picked {
        button = button.child(check_icon(hue(skin.done_ink))).child("In use");
    } else {
        let fill = hue(skin.fill);
        let ink = hue(skin.ink);
        button = button.hover(move |style| style.bg(fill).text_color(ink)).child("Use this one");
    }
    button.into_any_element()
}

fn best_pill(epoch: u16, skin: &Skin) -> AnyElement {
    let clean = skin.clean;
    let height = if clean { 18. } else { 20. };
    let font = if clean { 11. } else { 12. };
    let pad = if clean { 6. } else { 8. };
    let radius = if clean { 4. } else { 999. };
    let ease = if clean { ease_clean } else { ease_default };
    div()
        .h(px(height))
        .px(px(pad))
        .rounded(px(radius))
        .bg(hue(tone_bg(Tone::Done, clean)))
        .flex()
        .flex_shrink_0()
        .items_center()
        .text_size(px(font))
        .line_height(px(height))
        .font_weight(FontWeight::MEDIUM)
        .text_color(hue(skin.done_ink))
        .child("Best")
        .with_animation(format!("pa-pop-{epoch}"), Animation::new(Duration::from_millis(420)), move |el, t| {
            let (opacity, scale) = pop(t, ease);
            let h = height * scale;
            el.opacity(opacity.max(0.001)).h(px(h)).line_height(px(h)).text_size(px(font * scale)).px(px(pad * scale))
        })
        .into_any_element()
}

fn pop(t: f32, ease: fn(f32) -> f32) -> (f32, f32) {
    if t < 0.6 {
        let u = ease(t / 0.6);
        (u, 0.8 + 0.26 * u)
    } else {
        let u = ease((t - 0.6) / 0.4);
        (1., 1.06 - 0.06 * u)
    }
}

fn fade(id: String, el: Div) -> AnyElement {
    el.with_animation(id, Animation::new(Duration::from_millis(320)).with_easing(ease_css), |el, t| {
        el.opacity(t.max(0.001))
    })
    .into_any_element()
}

fn phase_key(phase: Phase) -> &'static str {
    match phase {
        Phase::Running => "run",
        Phase::Done => "done",
        Phase::Failed => "fail",
    }
}

fn shine(index: usize, epoch: u16, opacity: f32, peak: u32) -> AnyElement {
    let clear = hue(0xffffff00);
    let peak = hue(peak);
    div()
        .absolute()
        .top(px(0.))
        .bottom(px(0.))
        .w(px(60.))
        .flex()
        .opacity(opacity)
        .child(div().flex_1().h_full().bg(linear_gradient(
            90.,
            LinearColorStop { color: clear, percentage: 0. },
            LinearColorStop { color: peak, percentage: 1. },
        )))
        .child(div().flex_1().h_full().bg(linear_gradient(
            90.,
            LinearColorStop { color: peak, percentage: 0. },
            LinearColorStop { color: clear, percentage: 1. },
        )))
        .with_animation(
            format!("pa-shine-{epoch}-{index}"),
            Animation::new(Duration::from_millis(1_500)).repeat(),
            |el, t| el.left(px(-60. + 960. * t)),
        )
        .into_any_element()
}

fn glow(index: usize, epoch: u16, edge: Hsla) -> AnyElement {
    div()
        .absolute()
        .top(px(0.))
        .bottom(px(0.))
        .right(px(0.))
        .w(px(24.))
        .bg(linear_gradient(
            90.,
            LinearColorStop { color: edge.opacity(0.), percentage: 0. },
            LinearColorStop { color: edge, percentage: 1. },
        ))
        .with_animation(
            format!("pa-glow-{epoch}-{index}"),
            Animation::new(Duration::from_millis(2_200)).repeat(),
            |el, t| {
                let wave = if t < 0.5 { t * 2. } else { (1. - t) * 2. };
                el.opacity(0.45 + 0.55 * ease_in_out(wave))
            },
        )
        .into_any_element()
}

fn logo_tile(logo: Logo, skin: &Skin) -> AnyElement {
    let clean = skin.clean;
    let side = if clean { 28. } else { 32. };
    let mark = if clean { 14. } else { 16. };
    div()
        .flex_shrink_0()
        .size(px(side))
        .rounded(px(if clean { 7. } else { 9. }))
        .bg(hue(0xffffffff))
        .shadow(row_shadow(clean, if clean { 0x00000000 } else { skin.line }))
        .flex()
        .items_center()
        .justify_center()
        .child(logo_mark(logo, mark, hue(skin.logo_ink)))
        .into_any_element()
}

fn mark(color: Hsla) -> AnyElement {
    div()
        .relative()
        .flex_shrink_0()
        .w(px(16.))
        .h(px(16.))
        .child(bar(1.5, 2.5, 9., 1., color))
        .child(bar(1.5, 6.8, 12., 0.55, color))
        .child(bar(1.5, 11.1, 6., 0.3, color))
        .into_any_element()
}

fn bar(x: f32, y: f32, w: f32, opacity: f32, color: Hsla) -> AnyElement {
    div()
        .absolute()
        .left(px(x))
        .top(px(y))
        .w(px(w))
        .h(px(2.4))
        .rounded(px(1.2))
        .bg(color)
        .opacity(opacity)
        .into_any_element()
}

fn logo_mark(logo: Logo, size: f32, ink: Hsla) -> AnyElement {
    canvas(
        move |_, _, _| {},
        move |bounds, _, window, _| {
            let ox = bounds.origin.x.as_f32();
            let oy = bounds.origin.y.as_f32();
            match logo {
                Logo::Claude => burst(window, ox, oy, size, hue(0xd97757ff)),
                Logo::OpenAi => knot(window, ox, oy, size, ink),
                Logo::Gemini => spark(window, ox, oy, size * 0.5, size * 0.5, size * 0.46, hue(0x1c69ffff)),
            }
        },
    )
    .size(px(size))
    .into_any_element()
}

fn check_icon(color: Hsla) -> AnyElement {
    canvas(
        move |_, _, _| {},
        move |bounds, _, window, _| {
            let ox = bounds.origin.x.as_f32();
            let oy = bounds.origin.y.as_f32();
            let s = bounds.size.width.as_f32() / 24.;
            let p = |x: f32, y: f32| point(px(ox + x * s), px(oy + y * s));
            let mut path = stroke_pen(2.4 * s);
            path.move_to(p(5., 14.));
            path.line_to(p(8.5, 17.5));
            path.line_to(p(19., 6.5));
            paint(path, color, window);
        },
    )
    .size(px(12.))
    .flex_shrink_0()
    .into_any_element()
}

fn burst(window: &mut Window, ox: f32, oy: f32, size: f32, color: Hsla) {
    let c = size * 0.5;
    let mut path = stroke_pen(size * 0.14);
    for i in 0..4 {
        let angle = i as f32 * std::f32::consts::FRAC_PI_4;
        let (dx, dy) = (angle.cos(), angle.sin());
        let inner = size * 0.1;
        let outer = size * 0.46;
        path.move_to(point(px(ox + c + dx * inner), px(oy + c + dy * inner)));
        path.line_to(point(px(ox + c + dx * outer), px(oy + c + dy * outer)));
        path.move_to(point(px(ox + c - dx * inner), px(oy + c - dy * inner)));
        path.line_to(point(px(ox + c - dx * outer), px(oy + c - dy * outer)));
    }
    paint(path, color, window);
    disk(window, ox + c, oy + c, size * 0.12, color);
}

fn knot(window: &mut Window, ox: f32, oy: f32, size: f32, color: Hsla) {
    let c = size * 0.5;
    for i in 0..6 {
        let angle = i as f32 * TAU / 6. - FRAC_PI_2;
        disk(window, ox + c + angle.cos() * size * 0.28, oy + c + angle.sin() * size * 0.28, size * 0.16, color);
    }
}

fn spark(window: &mut Window, ox: f32, oy: f32, cx: f32, cy: f32, r: f32, color: Hsla) {
    let p = |x: f32, y: f32| point(px(ox + x), px(oy + y));
    let mut path = PathBuilder::fill();
    path.move_to(p(cx, cy - r));
    path.cubic_bezier_to(p(cx + r * 0.45, cy), p(cx + r * 0.15, cy - r), p(cx + r * 0.45, cy - r * 0.15));
    path.cubic_bezier_to(p(cx, cy + r), p(cx + r * 0.15, cy + r * 0.15), p(cx + r * 0.45, cy + r));
    path.cubic_bezier_to(p(cx - r * 0.45, cy), p(cx - r * 0.15, cy + r), p(cx - r * 0.45, cy + r * 0.15));
    path.cubic_bezier_to(p(cx, cy - r), p(cx - r * 0.45, cy - r * 0.15), p(cx - r * 0.15, cy - r));
    path.close();
    paint(path, color, window);
}

fn disk(window: &mut Window, x: f32, y: f32, r: f32, color: Hsla) {
    let mut path = PathBuilder::fill();
    circle(&mut path, x, y, r);
    paint(path, color, window);
}

fn circle(path: &mut PathBuilder, x: f32, y: f32, r: f32) {
    let k = r * 0.55228475;
    let p = |x: f32, y: f32| point(px(x), px(y));
    path.move_to(p(x + r, y));
    path.cubic_bezier_to(p(x, y + r), p(x + r, y + k), p(x + k, y + r));
    path.cubic_bezier_to(p(x - r, y), p(x - k, y + r), p(x - r, y + k));
    path.cubic_bezier_to(p(x, y - r), p(x - r, y - k), p(x - k, y - r));
    path.cubic_bezier_to(p(x + r, y), p(x + k, y - r), p(x + r, y - k));
    path.close();
}

fn stroke_pen(width: f32) -> PathBuilder {
    let mut path = PathBuilder::stroke(px(width.max(0.4)));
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

