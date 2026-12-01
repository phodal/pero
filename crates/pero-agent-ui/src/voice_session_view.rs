//! Voice Session card. Clean and Default share the script. The look changes
//! type, radii, the footer icons, and the pause-label shape.

use gpui_kit::prelude::*;
use gpui_kit::*;

use super::paint::*;
use super::super::gallery::Gallery;
use crate::look::Look;
use super::chrome::{backdrop, footer, menu};
use super::{
    cut_at, fmt_ms, percents, tokens, tone, Gap, Line, Phase, Tone, VoiceSessionState, CARD, LANE,
    PARTS, PART_COLOR, SAMPLE,
};

pub fn voice_session_view(
    state: &VoiceSessionState,
    look: Look,
    cx: &mut Context<Gallery>,
) -> AnyElement {
    let sk = tone(look == Look::Clean);
    let mut card = div()
        .id("vsn-card")
        .relative()
        .w(px(CARD))
        .flex()
        .flex_col()
        .rounded(px(if sk.clean { 10. } else { 20. }))
        .bg(hue(0xffffffff))
        .shadow(card_shadow(sk.clean))
        .font_family("Inter")
        .font_features(nums())
        .text_size(px(if sk.clean { 13. } else { 14. }))
        .line_height(px(if sk.clean { 20. } else { 22. }))
        .text_color(hue(sk.ink))
        .child(header(state, &sk, cx))
        .child(talk_panel(state, &sk, cx))
        .child(latency_panel(state, &sk, cx))
        .child(footer(state, &sk, cx));
    if !sk.clean {
        card = card.border_1().border_color(hue(sk.line));
    }
    if state.menu {
        card = card.child(backdrop(cx)).child(menu(state, &sk, cx));
    }
    card.into_any_element()
}

fn header(state: &VoiceSessionState, sk: &Tone, cx: &mut Context<Gallery>) -> AnyElement {
    let busy = state.is_busy();
    let clock = if busy { (state.motion - state.busy_at).max(0.) } else { 0. };
    let icon = if sk.clean { 28. } else { 32. };
    let fill = sk.fill;
    let ink = sk.ink;
    let mut gear = div()
        .id("vsn-settings")
        .ml_auto()
        .size(px(icon))
        .rounded(px(if sk.clean { 6. } else { 999. }))
        .flex()
        .flex_shrink_0()
        .items_center()
        .justify_center()
        .cursor_pointer()
        .text_color(hue(if state.menu { sk.ink } else { sk.icon }))
        .hover(move |el| el.bg(hue(fill)).text_color(hue(ink)))
        .child(glyph(SETTINGS, 16., if state.menu { sk.ink } else { sk.icon }))
        .on_click(cx.listener(|g, _, _, cx| {
            g.voice_session.toggle_menu();
            cx.notify();
        }));
    if state.menu {
        gear = gear.bg(hue(sk.fill));
    }
    div()
        .h(px(icon))
        .mt(px(if sk.clean { 16. } else { 18. }))
        .ml(px(if sk.clean { 20. } else { 22. }))
        .mr(px(if sk.clean { 14. } else { 16. }))
        .flex()
        .items_center()
        .gap(px(if sk.clean { 8. } else { 10. }))
        .min_w_0()
        .child(pixels(busy, clock, sk.agent))
        .child(
            div()
                .flex_shrink_1()
                .min_w_0()
                .overflow_hidden()
                .text_ellipsis()
                .whitespace_nowrap()
                .text_size(px(if sk.clean { 13. } else { 16. }))
                .line_height(px(icon))
                .font_weight(FontWeight::MEDIUM)
                .text_color(hue(sk.strong))
                .child("Atlas"),
        )
        .child(
            div()
                .flex_shrink(2.)
                .min_w_0()
                .overflow_hidden()
                .text_ellipsis()
                .whitespace_nowrap()
                .line_height(px(icon))
                .text_color(hue(sk.muted))
                .child("Billing support"),
        )
        .child(gear)
        .into_any_element()
}

fn talk_panel(state: &VoiceSessionState, sk: &Tone, cx: &mut Context<Gallery>) -> AnyElement {
    let mut panel = div().pt(px(18.)).px(px(20.)).pb(px(30.)).child(status_row(state, sk));
    if state.transcript {
        panel = panel.child(transcript(state, sk));
    }
    panel.child(lanes_block(state, sk, cx)).into_any_element()
}

fn status_row(state: &VoiceSessionState, sk: &Tone) -> AnyElement {
    let people = state.lines.iter().filter(|line| !line.agent).count();
    let turn = if people == 0 { "Waiting".to_string() } else { format!("Turn {people}") };
    let h = if sk.clean { 20. } else { 24. };
    div()
        .h(px(h))
        .flex()
        .items_center()
        .gap(px(8.))
        .child(
            div()
                .flex_shrink_0()
                .line_height(px(h))
                .font_weight(FontWeight::MEDIUM)
                .text_color(hue(sk.strong))
                .child(turn),
        )
        .child(status_badge(state, sk))
        .into_any_element()
}

fn status_badge(state: &VoiceSessionState, sk: &Tone) -> AnyElement {
    let (label, tone_i) = if state.paused {
        ("Paused", 0)
    } else {
        match state.phase {
            Phase::Think => ("Thinking", 2),
            Phase::Agent | Phase::AgentGap => ("Speaking", 2),
            Phase::Ended => ("Ended", 0),
            _ => ("Listening", 1),
        }
    };
    badge(label, tone_i, false, sk)
}

fn badge(label: &str, tone_i: u8, lift: bool, sk: &Tone) -> AnyElement {
    let (bg, fg) = match tone_i {
        1 => (sk.green_bg, sk.green),
        2 => (sk.blue_bg, sk.blue),
        3 => (sk.red_bg, sk.red),
        _ => (sk.fill, sk.text),
    };
    let h = if sk.clean { 20. } else { 22. };
    let mut el = div()
        .h(px(h))
        .px(px(if sk.clean { 6. } else { 9. }))
        .rounded(px(if sk.clean { 5. } else { 999. }))
        .bg(hue(bg))
        .flex()
        .flex_shrink_0()
        .items_center()
        .text_size(px(12.))
        .line_height(px(h))
        .font_weight(FontWeight::MEDIUM)
        .text_color(hue(fg))
        .whitespace_nowrap()
        .child(label.to_string());
    if lift {
        el = el.mt(px(4.));
    }
    el.into_any_element()
}

fn transcript(state: &VoiceSessionState, sk: &Tone) -> AnyElement {
    let pair = visible_pair(&state.lines);
    let mut block = div()
        .mt(px(if sk.clean { 12. } else { 14. }))
        .min_h(px(if sk.clean { 64. } else { 72. }))
        .flex()
        .flex_col()
        .gap(px(if sk.clean { 4. } else { 6. }));
    for index in pair {
        block = block.child(utterance(state, index, sk));
    }
    block.into_any_element()
}

fn visible_pair(lines: &[Line]) -> Vec<usize> {
    let person = lines.iter().rposition(|line| !line.agent);
    let agent = lines.iter().rposition(|line| line.agent);
    match (person, agent) {
        (Some(person), Some(agent)) if agent > person => vec![person, agent],
        (Some(person), _) => match lines[..person].iter().rposition(|line| line.agent) {
            Some(agent) => vec![agent, person],
            None => vec![person],
        },
        (None, Some(agent)) => vec![agent],
        _ => Vec::new(),
    }
}

fn utterance(state: &VoiceSessionState, index: usize, sk: &Tone) -> AnyElement {
    let line = &state.lines[index];
    let h = if sk.clean { 20. } else { 22. };
    div()
        .flex()
        .items_start()
        .child(speaker(line.agent, h, sk))
        .child(words(state, line, index, sk))
        .into_any_element()
}

fn speaker(agent: bool, h: f32, sk: &Tone) -> AnyElement {
    div()
        .w(px(LANE))
        .h(px(h))
        .pr(px(6.))
        .flex()
        .flex_shrink_0()
        .items_center()
        .gap(px(6.))
        .text_size(px(12.))
        .line_height(px(h))
        .text_color(hue(sk.text))
        .child(if agent { pixels(false, 0., sk.agent) } else { avatar(sk) })
        .child(
            div()
                .min_w_0()
                .overflow_hidden()
                .text_ellipsis()
                .whitespace_nowrap()
                .child(if agent { "Atlas" } else { "Maya" }),
        )
        .into_any_element()
}

fn avatar(sk: &Tone) -> AnyElement {
    div()
        .size(px(16.))
        .rounded_full()
        .flex_shrink_0()
        .flex()
        .items_center()
        .justify_center()
        .bg(hue(sk.fill))
        .shadow(vec![BoxShadow::new(px(0.), px(0.), hue(sk.line)).spread_radius(px(if sk.clean { 0.5 } else { 1. }))])
        .text_size(px(9.))
        .line_height(px(16.))
        .font_weight(FontWeight::MEDIUM)
        .text_color(hue(sk.text))
        .child("M")
        .into_any_element()
}

fn words(state: &VoiceSessionState, line: &Line, index: usize, sk: &Tone) -> AnyElement {
    let lh = if sk.clean { 20. } else { 22. };
    let max_h = if sk.clean { 40. } else { 44. };
    let (source, spoken, interrupted) = shown_source(line);
    let toks = tokens(&source);
    let fading = if line.agent && !interrupted && state.phase == Phase::Agent && index + 1 == state.lines.len() {
        toks.iter().rposition(|(start, _)| *start < spoken)
    } else {
        None
    };
    let mut row = div().flex().flex_wrap();
    for (i, (start, end)) in toks.iter().copied().enumerate() {
        let said = !line.agent || interrupted || start < spoken;
        let t = if !said {
            0.
        } else if fading == Some(i) {
            ease_css((state.into / 220.).clamp(0., 1.))
        } else {
            1.
        };
        row = row.child(word(&source[start..end], mix(sk.faint, sk.ink, t), lh));
    }
    if interrupted {
        row = row.child(interrupted_chip(sk));
    }
    div()
        .flex_1()
        .min_w_0()
        .max_h(px(max_h))
        .overflow_hidden()
        .flex()
        .flex_col()
        .justify_end()
        .text_size(px(if sk.clean { 13. } else { 14. }))
        .line_height(px(lh))
        .child(row)
        .into_any_element()
}

fn shown_source(line: &Line) -> (String, usize, bool) {
    if !line.agent {
        let end = line.shown.min(line.text.len());
        return (line.text[..end].to_string(), end, false);
    }
    let spoken = line.spoken.min(line.text.len());
    if line.interrupted {
        return (cut_at(line.text, spoken).to_string(), spoken, true);
    }
    if spoken < line.text.len() {
        let mut text = line.text[..spoken].to_string();
        text.push_str(lookahead(line.text, spoken));
        return (text, spoken, false);
    }
    (line.text.to_string(), spoken, false)
}

fn lookahead(text: &str, spoken: usize) -> &str {
    let rest = &text[spoken.min(text.len())..];
    let words = tokens(rest);
    if words.is_empty() {
        return "";
    }
    let end = words[words.len().min(6) - 1].1;
    &rest[..end]
}

fn word(text: &str, color: u32, lh: f32) -> AnyElement {
    div()
        .flex_shrink_0()
        .line_height(px(lh))
        .text_color(hue(color))
        .child(text.to_string())
        .into_any_element()
}

fn interrupted_chip(sk: &Tone) -> AnyElement {
    let h = if sk.clean { 18. } else { 20. };
    div()
        .ml(px(if sk.clean { 4. } else { 6. }))
        .h(px(h))
        .px(px(if sk.clean { 6. } else { 8. }))
        .rounded(px(if sk.clean { 5. } else { 999. }))
        .bg(hue(sk.fill))
        .flex()
        .flex_shrink_0()
        .items_center()
        .text_size(px(11.))
        .line_height(px(h))
        .font_weight(FontWeight::MEDIUM)
        .text_color(hue(sk.text))
        .whitespace_nowrap()
        .child("Interrupted")
        .into_any_element()
}

fn lanes_block(state: &VoiceSessionState, sk: &Tone, cx: &mut Context<Gallery>) -> AnyElement {
    let head = state.head();
    let frac = state.wave_acc / SAMPLE;
    div()
        .relative()
        .mt(px(16.))
        .h(px(TRACK_H))
        .w_full()
        .child(lane_name(false, 8., sk))
        .child(lane_name(true, 60., sk))
        .child(
            div()
                .absolute()
                .left(px(LANE))
                .top_0()
                .w(px(TRACK_W))
                .h(px(TRACK_H))
                .child(lanes(
                    state.samples.clone(),
                    state.origin,
                    head,
                    frac,
                    state.wave_ms,
                    sk.person,
                    sk.agent,
                    sk.dot,
                ))
                .children(gap_chips(state, head, frac, sk, cx)),
        )
        .into_any_element()
}

fn lane_name(agent: bool, top: f32, sk: &Tone) -> AnyElement {
    div()
        .absolute()
        .left_0()
        .top(px(top))
        .w(px(66.))
        .h(px(16.))
        .flex()
        .items_center()
        .gap(px(6.))
        .overflow_hidden()
        .text_size(px(12.))
        .line_height(px(16.))
        .text_color(hue(sk.text))
        .child(if agent { pixels(false, 0., sk.agent) } else { avatar(sk) })
        .child(
            div()
                .min_w_0()
                .overflow_hidden()
                .text_ellipsis()
                .whitespace_nowrap()
                .child(if agent { "Atlas" } else { "Maya" }),
        )
        .into_any_element()
}

fn gap_chips(
    state: &VoiceSessionState,
    head: i32,
    frac: f32,
    sk: &Tone,
    cx: &mut Context<Gallery>,
) -> Vec<AnyElement> {
    let mut chips = Vec::new();
    for gap in &state.gaps {
        let Some(spot) = place(gap.from, gap.to as f32, head, frac, gap.ms as f32, sk) else { continue };
        let hot = state.hot_gap == Some(gap.id);
        chips.push(pause_label(gap, &spot, false, state.budget, sk, cx));
        if hot {
            chips.push(tooltip(gap, spot.center, state.budget, sk));
        }
    }
    if state.phase == Phase::Think {
        let shown = think_shown(state);
        if let Some(spot) = place(state.think_from, head as f32 + frac, head, frac, shown, sk) {
            let live = Gap { id: 0, from: state.think_from, to: head, ms: shown.round() as u32, parts: [0; 5] };
            chips.push(pause_label(&live, &spot, true, state.budget, sk, cx));
        }
    }
    chips
}

fn think_shown(state: &VoiceSessionState) -> f32 {
    let frac = state.wave_acc / SAMPLE;
    ((state.head() as f32 + frac - state.think_from as f32) * SAMPLE).max(0.)
}

struct Spot {
    center: f32,
    fade: f32,
    label: String,
    half: f32,
}

fn place(from: i32, right_index: f32, head: i32, frac: f32, shown: f32, sk: &Tone) -> Option<Spot> {
    let left = wave_x(from as f32, head, frac, TRACK_W) + 3.;
    let right = wave_x(right_index, head, frac, TRACK_W);
    let width = (right - left).max(0.);
    if left + width < 0. {
        return None;
    }
    let mid = (left.max(0.) + left + width) / 2.;
    let fade = ((mid - 10.) / (TRACK_W * 0.2)).clamp(0., 1.);
    if fade < 0.02 {
        return None;
    }
    let label = fmt_ms(shown);
    let pad = if sk.clean { 10. } else { 14. };
    let half = (measure(&label) + pad) / 2.;
    Some(Spot { center: mid.min(TRACK_W - 2. - half), fade, label, half })
}

fn pause_label(
    gap: &Gap,
    spot: &Spot,
    live: bool,
    budget: u32,
    sk: &Tone,
    cx: &mut Context<Gallery>,
) -> AnyElement {
    let slow = !live && gap.ms as f32 > budget as f32;
    let color = if live { sk.blue } else if slow { sk.red } else { sk.muted };
    let id = if live { "vsn-gap-live".to_string() } else { format!("vsn-gap-{}", gap.id) };
    let mut label = div()
        .id(id)
        .absolute()
        .top(px(33.))
        .left(px(spot.center - spot.half))
        .h(px(18.))
        .px(px(if sk.clean { 5. } else { 7. }))
        .rounded(px(if sk.clean { 5. } else { 999. }))
        .flex()
        .items_center()
        .opacity(spot.fade)
        .text_size(px(11.))
        .line_height(px(18.))
        .font_weight(FontWeight::MEDIUM)
        .text_color(hue(color))
        .whitespace_nowrap();
    if slow {
        label = label.bg(hue(sk.red_bg));
    }
    label = label.child(spot.label.clone());
    if !live {
        let id = gap.id;
        label = label
            .cursor_pointer()
            .on_hover(cx.listener(move |g, on: &bool, _, cx| {
                if *on {
                    g.voice_session.hot_gap = Some(id);
                } else if g.voice_session.hot_gap == Some(id) {
                    g.voice_session.hot_gap = None;
                }
                cx.notify();
            }))
            .on_click(cx.listener(|g, _, _, cx| {
                g.voice_session.auto = false;
                cx.notify();
            }));
    }
    label.into_any_element()
}

fn tooltip(gap: &Gap, center: f32, budget: u32, sk: &Tone) -> AnyElement {
    let over = gap.ms as f32 > budget as f32;
    let note = if over {
        format!("{} over", fmt_ms(gap.ms as f32 - budget as f32))
    } else {
        "voice to voice".to_string()
    };
    let left = (center - 92.).clamp(0., (TRACK_W - 184.).max(0.));
    let pct = percents(gap.parts);
    let mut rows: Vec<(usize, u32, u32)> = (0..5).map(|i| (i, gap.parts[i], pct[i])).collect();
    rows.sort_by(|a, b| b.1.cmp(&a.1).then(a.0.cmp(&b.0)));
    let mut parts = div()
        .mt(px(6.))
        .pt(px(6.))
        .border_t(px(0.5))
        .border_color(hue(sk.chip_line))
        .flex()
        .flex_col()
        .gap(px(3.));
    for (index, _ms, percent) in rows {
        let text = if percent == 0 { "<1%".to_string() } else { format!("{percent}%") };
        parts = parts.child(
            div()
                .flex()
                .items_center()
                .gap(px(8.))
                .child(
                    div()
                        .size(px(6.))
                        .rounded(px(1.5))
                        .flex_shrink_0()
                        .bg(hue(PART_COLOR[index])),
                )
                .child(
                    div()
                        .flex_1()
                        .min_w_0()
                        .overflow_hidden()
                        .text_ellipsis()
                        .whitespace_nowrap()
                        .opacity(0.72)
                        .child(PARTS[index].to_string()),
                )
                .child(
                    div()
                        .flex_shrink_0()
                        .font_weight(FontWeight::MEDIUM)
                        .child(text),
                ),
        );
    }
    div()
        .absolute()
        .left(px(left))
        .bottom(px(59.))
        .w(px(184.))
        .pt(px(7.))
        .px(px(10.))
        .pb(px(8.))
        .rounded(px(if sk.clean { 8. } else { 12. }))
        .bg(hue(sk.chip))
        .text_size(px(11.))
        .line_height(px(16.))
        .text_color(hue(sk.chip_ink))
        .child(
            div()
                .flex()
                .items_baseline()
                .gap(px(6.))
                .child(
                    div()
                        .font_weight(FontWeight::MEDIUM)
                        .child(fmt_ms(gap.ms as f32)),
                )
                .child(div().opacity(0.66).child(note)),
        )
        .child(parts)
        .into_any_element()
}

fn measure(text: &str) -> f32 {
    text.chars()
        .map(|ch| {
            if ch.is_ascii_digit() || ch == ',' || ch == '.' {
                6.6
            } else if ch == ' ' {
                3.2
            } else {
                6.0
            }
        })
        .sum()
}

fn latency_panel(state: &VoiceSessionState, sk: &Tone, cx: &mut Context<Gallery>) -> AnyElement {
    let measuring = state.phase == Phase::Think;
    let total: f32 = state.part_to.iter().sum();
    let (number, unit) = if measuring { split_pair(think_shown(state)) } else { split_pair(total) };
    let delta = total - state.budget as f32;
    let over = delta > 0.;
    let delta_label = format!("{} {}", fmt_ms(delta.abs()), if over { "over" } else { "under" });
    let bar_h = if sk.clean { 6. } else { 8. };
    div()
        .pt(px(28.))
        .px(px(20.))
        .pb(px(30.))
        .border_t(px(if sk.clean { 0.5 } else { 1. }))
        .border_color(hue(sk.line))
        .child(
            div()
                .flex()
                .items_start()
                .justify_between()
                .gap(px(8.))
                .child(
                    div()
                        .flex()
                        .items_baseline()
                        .gap(px(4.))
                        .child(
                            div()
                                .text_size(px(if sk.clean { 20. } else { 24. }))
                                .line_height(px(if sk.clean { 28. } else { 32. }))
                                .font_weight(FontWeight::MEDIUM)
                                .text_color(hue(sk.strong))
                                .child(number),
                        )
                        .child(quiet(unit, sk))
                        .child(quiet_ml("voice to voice", sk)),
                )
                .child(if measuring {
                    badge("Measuring", 0, true, sk)
                } else {
                    badge(&delta_label, if over { 3 } else { 1 }, true, sk)
                }),
        )
        .child(bar(state, bar_h, measuring, sk, cx))
        .child(legend(state, measuring, sk, cx))
        .into_any_element()
}

fn split_pair(ms: f32) -> (String, &'static str) {
    let label = fmt_ms(ms);
    match label.rsplit_once(' ') {
        Some((number, unit)) => (number.to_string(), if unit == "s" { "s" } else { "ms" }),
        None => (label, "ms"),
    }
}

fn quiet(text: &str, sk: &Tone) -> AnyElement {
    div()
        .text_size(px(12.))
        .line_height(px(16.))
        .text_color(hue(sk.muted))
        .child(text.to_string())
        .into_any_element()
}

fn quiet_ml(text: &str, sk: &Tone) -> AnyElement {
    div()
        .ml(px(6.))
        .text_size(px(12.))
        .line_height(px(16.))
        .text_color(hue(sk.muted))
        .child(text.to_string())
        .into_any_element()
}

fn bar(
    state: &VoiceSessionState,
    bar_h: f32,
    measuring: bool,
    sk: &Tone,
    cx: &mut Context<Gallery>,
) -> AnyElement {
    let widths = state.bar_now();
    let mut segs = div().absolute().inset_0().flex().gap(px(2.)).overflow_hidden();
    for i in 0..5 {
        segs = segs.child(segment(state, i, widths[i], bar_h, measuring, sk, cx));
    }
    div()
        .relative()
        .mt(px(14.))
        .h(px(bar_h))
        .w_full()
        .rounded(px(if sk.clean { 3. } else { 999. }))
        .bg(hue(sk.wash))
        .child(segs)
        .child(
            div()
                .absolute()
                .left(px(state.mark_now()))
                .top(px(-3.))
                .w(px(1.))
                .h(px(bar_h + 6.))
                .bg(hue(sk.faint)),
        )
        .into_any_element()
}

fn segment(
    state: &VoiceSessionState,
    index: usize,
    width: f32,
    bar_h: f32,
    measuring: bool,
    sk: &Tone,
    cx: &mut Context<Gallery>,
) -> AnyElement {
    let i = index as u8;
    let dim = state.hot_part.is_some_and(|hot| hot != i);
    let opacity = if measuring { 0.45 } else if dim { 0.28 } else { 1. };
    let (tl, tr, br, bl) = if index == 0 {
        if sk.clean { (3., 2., 2., 3.) } else { (999., 2., 2., 999.) }
    } else if index == 4 && !sk.clean {
        (2., 999., 999., 2.)
    } else {
        (2., 2., 2., 2.)
    };
    div()
        .id(format!("vsn-seg-{i}"))
        .w(px(width.max(0.)))
        .h(px(bar_h))
        .flex_shrink_0()
        .rounded_tl(px(tl))
        .rounded_tr(px(tr))
        .rounded_br(px(br))
        .rounded_bl(px(bl))
        .bg(hue(PART_COLOR[index]))
        .opacity(opacity)
        .on_hover(cx.listener(move |g, on: &bool, _, cx| {
            if *on {
                g.voice_session.hot_part = Some(i);
            } else if g.voice_session.hot_part == Some(i) {
                g.voice_session.hot_part = None;
            }
            cx.notify();
        }))
        .into_any_element()
}

fn legend(state: &VoiceSessionState, measuring: bool, sk: &Tone, cx: &mut Context<Gallery>) -> AnyElement {
    div()
        .mt(px(16.))
        .flex()
        .flex_col()
        .gap(px(10.))
        .child(legend_row(state, 0, 3, measuring, sk, cx))
        .child(legend_row(state, 3, 5, measuring, sk, cx))
        .into_any_element()
}

fn legend_row(
    state: &VoiceSessionState,
    from: usize,
    to: usize,
    measuring: bool,
    sk: &Tone,
    cx: &mut Context<Gallery>,
) -> AnyElement {
    let width = (440. - 40.) / 3.;
    let ms = state.ms_now();
    let mut row = div().flex().gap(px(20.));
    for index in from..to {
        row = row.child(legend_item(state, index, width, ms[index], measuring, sk, cx));
    }
    row.into_any_element()
}

fn legend_item(
    state: &VoiceSessionState,
    index: usize,
    width: f32,
    ms: f32,
    measuring: bool,
    sk: &Tone,
    cx: &mut Context<Gallery>,
) -> AnyElement {
    let i = index as u8;
    let hot = state.hot_part == Some(i);
    let dim = state.hot_part.is_some_and(|hot| hot != i);
    let opacity = match (measuring, dim) {
        (true, true) => 0.45 * 0.28,
        (true, false) => 0.45,
        (false, true) => 0.28,
        (false, false) => 1.,
    };
    let pad_x = if sk.clean { 6. } else { 8. };
    let pad_y = if sk.clean { 4. } else { 5. };
    let row_h = 16. + pad_y * 2.;
    let wash = sk.wash;
    div()
        .id(format!("vsn-part-{i}"))
        .w(px(width + pad_x * 2.))
        .h(px(row_h))
        .mx(px(-pad_x))
        .my(px(-pad_y))
        .px(px(pad_x))
        .rounded(px(if sk.clean { 6. } else { 999. }))
        .flex()
        .items_center()
        .gap(px(8.))
        .opacity(opacity)
        .bg(hue(if hot { wash } else { 0x00000000 }))
        .on_hover(cx.listener(move |g, on: &bool, _, cx| {
            if *on {
                g.voice_session.hot_part = Some(i);
            } else if g.voice_session.hot_part == Some(i) {
                g.voice_session.hot_part = None;
            }
            cx.notify();
        }))
        .child(glyph(part_icon(index), 16., PART_COLOR[index]))
        .child(
            div()
                .flex_1()
                .min_w_0()
                .overflow_hidden()
                .text_ellipsis()
                .whitespace_nowrap()
                .text_size(px(12.))
                .line_height(px(row_h))
                .text_color(hue(sk.text))
                .child(PARTS[index].to_string()),
        )
        .child(
            div()
                .flex_shrink_0()
                .text_size(px(12.))
                .line_height(px(row_h))
                .font_weight(FontWeight::MEDIUM)
                .text_color(hue(sk.ink))
                .child(fmt_ms(ms)),
        )
        .into_any_element()
}
