//! Footer, settings menu, and the click-away backdrop for Voice Session.

use gpui_kit::prelude::*;
use gpui_kit::*;

use super::paint::*;
use super::super::gallery::Gallery;
use super::{fmt_clock, fmt_ms, p50, Act, Phase, Tone, VoiceSessionState};

pub(super) fn footer(state: &VoiceSessionState, sk: &Tone, cx: &mut Context<Gallery>) -> AnyElement {
    let people = state.lines.iter().filter(|line| !line.agent).count();
    let turns = if people == 1 { "1 turn".to_string() } else { format!("{people} turns") };
    let sums: Vec<u32> = state.lines.iter().filter(|line| line.agent).map(|line| line.parts.iter().sum()).collect();
    let mut stats = div()
        .flex_1()
        .min_w_0()
        .flex()
        .items_center()
        .gap(px(if sk.clean { 6. } else { 4. }))
        .overflow_hidden();
    if state.phase == Phase::Ended {
        stats = stats.child(stat(None, "Call ended".to_string(), sk));
    }
    let icons = sk.clean;
    stats = stats
        .child(stat(icons.then_some(CLOCK), fmt_clock(state.call_ms), sk))
        .child(stat(icons.then_some(TURNS), turns, sk));
    if let Some(median) = p50(&sums) {
        stats = stats.child(stat(icons.then_some(GAUGE), format!("P50 {}", fmt_ms(median as f32)), sk));
    }
    let mut foot = div()
        .min_h(px(if sk.clean { 64. } else { 68. }))
        .pl(px(if sk.clean { 20. } else { 22. }))
        .pr(px(if sk.clean { 14. } else { 16. }))
        .border_t(px(if sk.clean { 0.5 } else { 1. }))
        .border_color(hue(sk.line))
        .flex()
        .items_center()
        .gap(px(8.))
        .child(stats);
    if state.phase != Phase::Ended {
        foot = foot.child(
            div()
                .ml_auto()
                .flex()
                .flex_shrink_0()
                .items_center()
                .gap(px(6.))
                .child(action("vsn-pause", if state.paused { "Resume" } else { "Pause" }, if state.paused { PLAY } else { PAUSE }, false, true, sk, cx))
                .child(action("vsn-barge", "Barge in", MIC, true, false, sk, cx)),
        );
    }
    foot.into_any_element()
}

fn stat(icon: Option<&[&str]>, label: String, sk: &Tone) -> AnyElement {
    let h = if sk.clean { 22. } else { 24. };
    let mut el = div()
        .h(px(h))
        .flex_shrink_0()
        .flex()
        .items_center()
        .gap(px(5.))
        .rounded(px(if sk.clean { 6. } else { 999. }))
        .bg(hue(sk.tag))
        .text_size(px(12.))
        .line_height(px(h))
        .text_color(hue(sk.text))
        .whitespace_nowrap();
    if sk.clean {
        el = el.pl(px(6.)).pr(px(7.));
    } else {
        el = el.px(px(8.));
    }
    if let Some(icon) = icon {
        el = el.child(glyph(icon, 14., sk.icon));
    }
    el.child(label).into_any_element()
}

fn action(
    id: &'static str,
    label: &'static str,
    icon: &[&str],
    main: bool,
    pause: bool,
    sk: &Tone,
    cx: &mut Context<Gallery>,
) -> AnyElement {
    let h = if sk.clean { 28. } else { 32. };
    let mut button = div()
        .id(id)
        .h(px(h))
        .pl(px(if sk.clean { 8. } else { 11. }))
        .pr(px(if sk.clean { 10. } else { 13. }))
        .rounded(px(if sk.clean { 6. } else { 999. }))
        .flex()
        .flex_shrink_0()
        .items_center()
        .gap(px(6.))
        .cursor_pointer()
        .text_size(px(13.))
        .line_height(px(h))
        .font_weight(FontWeight::MEDIUM)
        .whitespace_nowrap();
    if main {
        button = button.bg(hue(sk.main)).text_color(hue(sk.main_ink)).child(glyph(icon, 16., 0xfcfcfccc)).child(label);
    } else {
        let clean = sk.clean;
        button = button
            .bg(hue(0xffffffff))
            .text_color(hue(sk.strong))
            .shadow(button_shadow(clean))
            .hover(move |el| el.shadow(button_shadow_hot(clean)))
            .child(glyph(icon, 16., sk.icon))
            .child(label);
    }
    button
        .on_click(cx.listener(move |g, _, _, cx| {
            if pause {
                g.voice_session.toggle_pause();
            } else {
                g.voice_session.barge_in();
            }
            cx.notify();
        }))
        .into_any_element()
}

pub(super) fn backdrop(cx: &mut Context<Gallery>) -> AnyElement {
    div()
        .id("vsn-back")
        .absolute()
        .inset_0()
        .bg(hue(0x00000001))
        .on_click(cx.listener(|g, _, _, cx| {
            g.voice_session.close_menu();
            cx.notify();
        }))
        .into_any_element()
}

pub(super) fn menu(state: &VoiceSessionState, sk: &Tone, cx: &mut Context<Gallery>) -> AnyElement {
    let t = ease((state.menu_age / 180.).clamp(0., 1.));
    let dy = -4. * (1. - t);
    let top = (if sk.clean { 50. } else { 56. }) + dy;
    div()
        .absolute()
        .top(px(top))
        .right(px(if sk.clean { 14. } else { 16. }))
        .w(px(220.))
        .p(px(if sk.clean { 4. } else { 6. }))
        .rounded(px(if sk.clean { 10. } else { 14. }))
        .bg(hue(0xffffffff))
        .shadow(menu_shadow(sk.clean))
        .flex()
        .flex_col()
        .gap(px(4.))
        .opacity(t.max(0.001))
        .child(section(state, "Call", false, call_items(), sk, cx))
        .child(section(state, "Latency budget", true, budget_items(), sk, cx))
        .child(section(state, "", true, action_items(), sk, cx))
        .into_any_element()
}

struct Item {
    id: &'static str,
    label: &'static str,
    icon: &'static [&'static str],
    act: Act,
}

fn call_items() -> Vec<Item> {
    vec![
        Item { id: "vsn-transcript", label: "Show transcript", icon: LINES, act: Act::Flag(0) },
        Item { id: "vsn-noise", label: "Noise reduction", icon: NOISE, act: Act::Flag(1) },
        Item { id: "vsn-record", label: "Record call", icon: RECORD, act: Act::Flag(2) },
    ]
}

fn budget_items() -> Vec<Item> {
    vec![
        Item { id: "vsn-b600", label: "600 ms", icon: GAUGE, act: Act::Budget(600) },
        Item { id: "vsn-b800", label: "800 ms", icon: GAUGE, act: Act::Budget(800) },
        Item { id: "vsn-b1000", label: "1,000 ms", icon: GAUGE, act: Act::Budget(1000) },
    ]
}

fn action_items() -> Vec<Item> {
    vec![
        Item { id: "vsn-copy", label: "Copy transcript", icon: COPY, act: Act::Close },
        Item { id: "vsn-download", label: "Download recording", icon: DOWNLOAD, act: Act::Close },
    ]
}

fn section(
    state: &VoiceSessionState,
    title: &str,
    rule: bool,
    items: Vec<Item>,
    sk: &Tone,
    cx: &mut Context<Gallery>,
) -> AnyElement {
    let mut block = div().flex().flex_col();
    if rule {
        block = block
            .pt(px(4.))
            .border_t(px(if sk.clean { 0.5 } else { 1. }))
            .border_color(hue(sk.line));
    }
    if !title.is_empty() {
        block = block.child(
            div()
                .px(px(8.))
                .pt(px(6.))
                .pb(px(2.))
                .text_size(px(12.))
                .line_height(px(16.))
                .text_color(hue(sk.muted))
                .child(title.to_string()),
        );
    }
    for item in items {
        block = block.child(menu_item(state, item, sk, cx));
    }
    block.into_any_element()
}

fn menu_item(state: &VoiceSessionState, item: Item, sk: &Tone, cx: &mut Context<Gallery>) -> AnyElement {
    let h = if sk.clean { 32. } else { 34. };
    let checked = state.checked(item.act);
    let fill = sk.fill;
    let mut row = div()
        .id(item.id)
        .w_full()
        .h(px(h))
        .px(px(if sk.clean { 8. } else { 10. }))
        .rounded(px(if sk.clean { 6. } else { 9. }))
        .flex()
        .items_center()
        .gap(px(10.))
        .cursor_pointer()
        .text_size(px(if sk.clean { 13. } else { 14. }))
        .line_height(px(h))
        .text_color(hue(sk.ink))
        .hover(move |el| el.bg(hue(fill)))
        .child(glyph(item.icon, 16., sk.icon))
        .child(
            div()
                .flex_1()
                .min_w_0()
                .overflow_hidden()
                .text_ellipsis()
                .whitespace_nowrap()
                .child(item.label.to_string()),
        );
    if let Some(on) = checked {
        row = row.child(
            div()
                .size(px(16.))
                .flex_shrink_0()
                .flex()
                .items_center()
                .justify_center()
                .opacity(if on { 1. } else { 0. })
                .child(glyph(CHECK, 16., sk.ink)),
        );
    }
    let act = item.act;
    row.on_click(cx.listener(move |g, _, _, cx| {
        g.voice_session.apply(act);
        cx.notify();
    }))
    .into_any_element()
}
