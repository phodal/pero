//! The review document: proposal, diff, note and empty state.

use std::ops::Range;

use gpui_kit::prelude::*;
use gpui_kit::*;

use super::data::{diff_lines, doc, draft_body, meta, notes, DiffKind, Seg, CLAUSE};
use super::mark::{icon, logo, Icon, Logo};
use super::skin::{avatar_shadow, card_shadow, inset, pop_shadow, Skin};
use super::{Enter, Id, Mode, ReviewCenterState, Risk};
use crate::gallery::Gallery;

pub(crate) fn pane(
    state: &ReviewCenterState,
    sk: &Skin,
    ease: fn(f32) -> f32,
    cx: &mut Context<Gallery>,
) -> AnyElement {
    let mut scroll = div().id("rvc-stage").flex_1().min_h(px(0.)).overflow_y_scroll();
    scroll = if let Some(id) = state.shown {
        scroll.child(detail(state, id, sk, ease, cx))
    } else {
        scroll.child(empty(state, sk, ease))
    };
    let mut frame = div().relative().flex_1().min_h(px(0.)).flex().flex_col().child(scroll);
    if state.mode != Mode::Edit {
        if let Some(note) = tip(state, sk, ease) {
            frame = frame.child(note);
        }
    }
    frame.into_any_element()
}

fn detail(state: &ReviewCenterState, id: Id, sk: &Skin, ease: fn(f32) -> f32, cx: &mut Context<Gallery>) -> AnyElement {
    let item = meta(id);
    let body = doc(id);
    let (opacity, shift) = enter_shift(state, ease);
    let mut flag = 0u8;
    let mut proposal = div().pt(px(2.)).flex().flex_col().gap(px(16.));
    let mut has_proposal = false;
    if !body.fields.is_empty() {
        proposal = proposal.child(fields(state, body.fields, &mut flag, sk, cx));
        has_proposal = true;
    }
    if state.mode == Mode::Edit && !body.body.is_empty() {
        proposal = proposal.child(editor(id, state.draft, sk));
        skip_flags(body.body, &mut flag);
        has_proposal = true;
    } else if !body.body.is_empty() {
        proposal = proposal.child(prose_block(state, body.body, &mut flag, sk, cx));
        has_proposal = true;
    }
    if !body.files.is_empty() {
        proposal = proposal.child(files(state, body.files, &mut flag, sk, cx));
        has_proposal = true;
    }
    if !body.steps.is_empty() {
        proposal = proposal.child(steps(state, body.steps, &mut flag, sk, cx));
        has_proposal = true;
    }
    if !body.sources.is_empty() {
        proposal = proposal.child(sources(body.sources, sk));
        has_proposal = true;
    }
    let mut column = div()
        .pt(px(22.))
        .px(px(if sk.clean { 24. } else { 26. }))
        .pb(px(24.))
        .flex()
        .flex_col()
        .gap(px(16.))
        .opacity(opacity)
        .mt(px(shift))
        .child(who(id, sk))
        .child(title_line(&item.title, sk));
    if !item.why.is_empty() {
        column = column.child(why_line(item.why, sk));
    }
    if has_proposal {
        column = column.child(proposal);
    }
    let _ = flag;
    column.into_any_element()
}

fn who(id: Id, sk: &Skin) -> AnyElement {
    let item = meta(id);
    let mut name = div().w_full().flex().items_center().gap(px(8.)).min_w(px(0.)).child(
        div()
            .min_w(px(0.))
            .overflow_hidden()
            .text_ellipsis()
            .whitespace_nowrap()
            .text_size(px(sk.agent))
            .line_height(px(if sk.clean { 20. } else { 18. }))
            .font_weight(sk.agent_w)
            .text_color(if sk.clean { sk.strong } else { sk.ink })
            .child(item.agent),
    );
    if item.risk != Risk::Low {
        let (bg, fg) = risk_colors(item.risk, sk);
        name = name.child(
            div()
                .h(px(20.))
                .px(px(if sk.clean { 7. } else { 8. }))
                .rounded(px(sk.risk_r))
                .flex()
                .items_center()
                .flex_shrink_0()
                .bg(bg)
                .text_size(px(if sk.clean { 12. } else { 11.5 }))
                .line_height(px(20.))
                .font_weight(FontWeight::MEDIUM)
                .text_color(fg)
                .child(item.risk.label()),
        );
    }
    div()
        .flex()
        .items_center()
        .gap(px(10.))
        .child(avatar(item.logo, sk))
        .child(
            div()
                .flex_1()
                .min_w(px(0.))
                .flex()
                .flex_col()
                .gap(px(if sk.clean { 0. } else { 1. }))
                .child(name)
                .child(
                    div()
                        .overflow_hidden()
                        .text_ellipsis()
                        .whitespace_nowrap()
                        .text_size(px(if sk.clean { 12. } else { 12.5 }))
                        .line_height(px(16.))
                        .text_color(sk.muted)
                        .child(item.model),
                ),
        )
        .into_any_element()
}

fn avatar(kind: Logo, sk: &Skin) -> AnyElement {
    div()
        .size(px(sk.who))
        .rounded(px(sk.who_r))
        .flex()
        .items_center()
        .justify_center()
        .bg(sk.card)
        .shadow(if sk.clean { card_shadow(sk) } else { avatar_shadow(sk) })
        .flex_shrink_0()
        .child(logo(kind, sk.who_icon, sk.ink))
        .into_any_element()
}

fn title_line(title: &str, sk: &Skin) -> AnyElement {
    div()
        .text_size(px(sk.title))
        .line_height(px(24.))
        .font_weight(sk.weight)
        .text_color(sk.strong)
        .child(title.to_string())
        .into_any_element()
}

fn why_line(why: &str, sk: &Skin) -> AnyElement {
    div()
        .mt(px(-6.))
        .text_size(px(13.))
        .line_height(px(20.))
        .text_color(sk.muted)
        .child(
            StyledText::new(format!("Why {why}")).with_highlights(vec![(
                0..4,
                HighlightStyle { color: Some(sk.text), font_weight: Some(FontWeight::MEDIUM), ..Default::default() },
            )]),
        )
        .into_any_element()
}

fn fields(
    state: &ReviewCenterState,
    rows: &[super::data::Field],
    flag: &mut u8,
    sk: &Skin,
    cx: &mut Context<Gallery>,
) -> AnyElement {
    let mut wrap = div().flex().flex_wrap().gap_x(px(36.)).gap_y(px(12.));
    for field in rows {
        let mut value = div().flex().items_center().gap(px(0.));
        for seg in field.value {
            value = value.child(seg_el(state, seg, flag, false, sk, cx));
        }
        let mut cell = div().flex().flex_col().gap(px(1.)).child(
            div()
                .text_size(px(12.))
                .line_height(px(16.))
                .text_color(sk.muted)
                .child(field.label),
        );
        cell = if state.mode == Mode::Edit {
            cell.child(
                div()
                    .min_w(px(132.))
                    .h(px(24.))
                    .mx(px(-6.))
                    .px(px(6.))
                    .rounded(px(if sk.clean { 5. } else { 6. }))
                    .bg(sk.wash)
                    .shadow(vec![inset(1., sk.line)])
                    .flex()
                    .items_center()
                    .text_size(px(if sk.clean { 13. } else { 13.5 }))
                    .line_height(px(24.))
                    .font_weight(FontWeight::MEDIUM)
                    .text_color(sk.ink)
                    .child(value),
            )
        } else {
            cell.child(
                div()
                    .text_size(px(if sk.clean { 13. } else { 13.5 }))
                    .line_height(px(22.))
                    .font_weight(FontWeight::MEDIUM)
                    .text_color(sk.ink)
                    .child(value),
            )
        };
        wrap = wrap.child(cell);
    }
    wrap.into_any_element()
}

fn prose_block(
    state: &ReviewCenterState,
    segs: &[Seg],
    flag: &mut u8,
    sk: &Skin,
    cx: &mut Context<Gallery>,
) -> AnyElement {
    let (text, highs, ids) = prose(segs, state.tip_index(), flag, sk);
    let size = if sk.clean { 13. } else { 13.5 };
    let rule = if sk.clean { 0.5 } else { 1. };
    let mut block = div()
        .id("rvc-body")
        .pl(px(14.))
        .shadow(vec![BoxShadow::new(px(rule), px(0.), sk.line_strong).inset()])
        .text_size(px(size))
        .line_height(px(22.))
        .text_color(sk.ink)
        .child(lined(&text, highs, 22.));
    if let Some(first) = ids.first().copied() {
        let ids = ids.clone();
        block = block
            .cursor_pointer()
            .on_hover(cx.listener(move |g, on: &bool, _, cx| {
                g.review_center.hover(first, *on);
                cx.notify();
            }))
            .on_click(cx.listener(move |g, _, _, cx| {
                cx.stop_propagation();
                let cur = g.review_center.tip_index();
                let next = ids.iter().copied().find(|item| cur.is_none_or(|at| *item > at)).unwrap_or(ids[0]);
                g.review_center.show_flag(next);
                cx.notify();
            }));
    }
    block.into_any_element()
}

fn editor(id: Id, draft: u8, sk: &Skin) -> AnyElement {
    let original = if id == Id::Clause { CLAUSE.to_string() } else { joined(doc(id).body) };
    let now = if id == Id::Clause { draft_body(draft) } else { original.clone() };
    let mut highs = Vec::new();
    if let Some(range) = changed(&original, &now) {
        highs.push((
            range,
            HighlightStyle {
                color: Some(sk.ins_ink),
                background_color: Some(sk.ins_bg),
                ..Default::default()
            },
        ));
    }
    div()
        .mt(px(-6.))
        .mx(px(-8.))
        .mb(px(-6.))
        .rounded(px(if sk.clean { 8. } else { 10. }))
        .px(px(8.))
        .py(px(6.))
        .shadow(vec![inset(1., sk.editor)])
        .text_size(px(if sk.clean { 13. } else { 13.5 }))
        .line_height(px(22.))
        .text_color(sk.ink)
        .child(lined(&now, highs, 22.))
        .into_any_element()
}

fn files(
    state: &ReviewCenterState,
    rows: &[super::data::CodeFile],
    flag: &mut u8,
    sk: &Skin,
    cx: &mut Context<Gallery>,
) -> AnyElement {
    let mut card = div().rounded(px(sk.code_r)).overflow_hidden().bg(sk.card).shadow(card_shadow(sk));
    for (index, file) in rows.iter().enumerate() {
        if index > 0 {
            card = card.child(div().h(px(sk.rule)).bg(sk.line));
        }
        card = card.child(file_head(file.path, file.add, file.del, sk));
        if !file.diff.is_empty() {
            let lines = diff_lines(file.diff, file.start, flag);
            let mut diff = div()
                .id(format!("rvc-diff-{index}"))
                .pt(px(8.))
                .pb(px(2.))
                .border_t(px(sk.rule))
                .border_color(sk.line)
                .overflow_x_scroll()
                .font_family("Menlo")
                .text_size(px(13.))
                .line_height(px(20.));
            for line in lines {
                diff = diff.child(code_line(state, &line, sk, cx));
            }
            card = card.child(diff);
        }
    }
    card.into_any_element()
}

fn file_head(path: &str, add: u16, del: u16, sk: &Skin) -> AnyElement {
    let (dir, name) = match path.rfind('/') {
        Some(at) => (&path[..=at], &path[at + 1..]),
        None => ("", path),
    };
    div()
        .h(px(36.))
        .pl(px(15.6))
        .pr(px(12.))
        .flex()
        .items_center()
        .gap(px(8.))
        .text_size(px(13.))
        .line_height(px(20.))
        .child(
            div()
                .flex_1()
                .min_w(px(0.))
                .flex()
                .overflow_hidden()
                .child(div().text_color(sk.muted).whitespace_nowrap().child(dir.to_string()))
                .child(div().text_color(sk.ink).whitespace_nowrap().text_ellipsis().overflow_hidden().child(name.to_string())),
        )
        .when(add > 0, |row| {
            row.child(div().text_size(px(12.)).text_color(sk.add_fg).child(format!("+{add}")))
        })
        .when(del > 0, |row| {
            row.child(div().text_size(px(12.)).text_color(sk.del_fg).child(format!("−{del}")))
        })
        .into_any_element()
}

fn code_line(state: &ReviewCenterState, line: &super::data::DiffLine, sk: &Skin, cx: &mut Context<Gallery>) -> AnyElement {
    if line.kind == DiffKind::Hunk {
        let text: String = line.parts.iter().map(|part| part.text.as_str()).collect();
        return div()
            .h(px(20.))
            .pl(px(46.8))
            .pr(px(7.8))
            .text_color(sk.code_num)
            .whitespace_nowrap()
            .child(text)
            .into_any_element();
    }
    let bg = match line.kind {
        DiffKind::Add => sk.add_bg,
        DiffKind::Del => sk.del_bg,
        _ => hue_clear(),
    };
    let sign = match line.kind {
        DiffKind::Add => ("+", sk.add_fg),
        DiffKind::Del => ("−", sk.del_fg),
        _ => ("", sk.code_num),
    };
    let mut body = div().flex().items_center().h(px(20.)).px(px(7.8)).whitespace_nowrap();
    for part in &line.parts {
        if let Some(index) = part.flag {
            body = body.child(flag_chip(&part.text, index, state.tip_index() == Some(index), true, sk, cx));
        } else {
            body = body.child(StyledText::new(part.text.clone()).with_highlights(tokens(&part.text, sk)));
        }
    }
    div()
        .h(px(20.))
        .flex()
        .items_center()
        .bg(bg)
        .text_color(sk.code)
        .whitespace_nowrap()
        .child(
            div()
                .relative()
                .w(px(39.))
                .pl(px(15.6))
                .pr(px(7.8))
                .flex_shrink_0()
                .flex()
                .justify_end()
                .text_color(sk.code_num)
                .child(if sign.0.is_empty() {
                    div().into_any_element()
                } else {
                    div().absolute().left(px(4.)).text_size(px(11.)).text_color(sign.1).child(sign.0).into_any_element()
                })
                .child(format!("{}", line.num)),
        )
        .child(body)
        .into_any_element()
}

fn steps(
    state: &ReviewCenterState,
    rows: &[super::data::Step],
    flag: &mut u8,
    sk: &Skin,
    cx: &mut Context<Gallery>,
) -> AnyElement {
    let mut list = div().flex().flex_col().gap(px(12.));
    for (index, step) in rows.iter().enumerate() {
        let flagged = step.title.iter().any(|seg| matches!(seg, Seg::F(..)));
        let mut title = div()
            .flex()
            .flex_wrap()
            .items_baseline()
            .pt(px(1.))
            .gap_x(px(10.))
            .gap_y(px(2.))
            .text_size(px(if sk.clean { 13. } else { 13.5 }))
            .line_height(px(20.))
            .text_color(sk.ink);
        for seg in step.title {
            title = title.child(seg_el(state, seg, flag, false, sk, cx));
        }
        if let Some(tool) = step.tool {
            title = title.child(
                div()
                    .flex()
                    .items_center()
                    .gap(px(5.))
                    .text_size(px(12.))
                    .line_height(px(20.))
                    .text_color(sk.muted)
                    .children(step.logo.map(|kind| {
                        div()
                            .size(px(14.))
                            .flex()
                            .items_center()
                            .justify_center()
                            .flex_shrink_0()
                            .child(logo(kind, if sk.clean { 12. } else { 13. }, sk.muted))
                    }))
                    .child(tool),
            );
        }
        let (bg, edge, fg) = if flagged {
            (sk.flag_bg, sk.flag_edge, sk.flag_ink)
        } else {
            (hue_clear(), sk.line_strong, sk.muted)
        };
        list = list.child(
            div().flex().gap(px(12.)).child(
                div()
                    .size(px(22.))
                    .rounded(px(11.))
                    .flex()
                    .items_center()
                    .justify_center()
                    .bg(bg)
                    .shadow(vec![inset(if sk.clean { 0.5 } else { 1. }, edge)])
                    .text_size(px(11.5))
                    .line_height(px(22.))
                    .font_weight(FontWeight::MEDIUM)
                    .text_color(fg)
                    .child(format!("{}", index + 1)),
            )
            .child(title),
        );
    }
    list.into_any_element()
}

fn sources(rows: &[super::data::Source], sk: &Skin) -> AnyElement {
    let mut row = div().flex().flex_wrap().items_center().gap_x(px(14.)).gap_y(px(4.));
    for source in rows {
        let mark = match source.logo {
            Some(kind) => logo(kind, if sk.clean { 12. } else { 13. }, sk.muted),
            None => icon(Icon::Link, if sk.clean { 12. } else { 13. }, sk.muted),
        };
        row = row.child(
            div()
                .flex()
                .items_center()
                .gap(px(6.))
                .text_size(px(if sk.clean { 12. } else { 12.5 }))
                .line_height(px(20.))
                .text_color(sk.muted)
                .whitespace_nowrap()
                .child(div().size(px(14.)).flex().items_center().justify_center().child(mark))
                .child(source.label),
        );
    }
    row.into_any_element()
}

fn empty(state: &ReviewCenterState, sk: &Skin, ease: fn(f32) -> f32) -> AnyElement {
    let (reviewed, total) = state.progress();
    let pending = state.counts().0;
    let (opacity, shift) = enter_shift(state, ease);
    let title = if pending > 0 { "Nothing matches this filter" } else { "All caught up" };
    let copy = if pending > 0 {
        format!("{pending} more in the queue under All")
    } else {
        format!("{reviewed} of {total} reviewed – new items from your agents show up here")
    };
    let mark = if sk.clean {
        let mut shadow = card_shadow(sk);
        shadow.push(BoxShadow::new(px(0.), px(0.), sk.low_bg).spread_radius(px(4.)));
        div().size(px(sk.empty)).rounded(px(sk.empty_r)).bg(sk.card).shadow(shadow)
    } else {
        div().size(px(sk.empty)).rounded(px(sk.empty_r)).bg(sk.low_bg).shadow(vec![inset(1., sk.low_edge)])
    };
    div()
        .min_h(px(sk.card_h - if sk.clean { 52. } else { 60. }))
        .w_full()
        .flex()
        .flex_col()
        .items_center()
        .justify_center()
        .gap(px(if sk.clean { 2. } else { 4. }))
        .px(px(24.))
        .py(px(48.))
        .opacity(opacity)
        .mt(px(shift))
        .child(
            mark.mb(px(if sk.clean { 10. } else { 8. }))
                .flex()
                .items_center()
                .justify_center()
                .child(icon(Icon::Badge, 22., sk.low_fg)),
        )
        .child(
            div()
                .text_size(px(15.))
                .line_height(px(if sk.clean { 24. } else { 22. }))
                .font_weight(sk.weight)
                .text_color(sk.strong)
                .child(title),
        )
        .child(
            div()
                .max_w(px(280.))
                .text_center()
                .text_size(px(13.))
                .line_height(px(if sk.clean { 20. } else { 19. }))
                .text_color(sk.muted)
                .child(copy),
        )
        .into_any_element()
}

fn tip(state: &ReviewCenterState, sk: &Skin, ease: fn(f32) -> f32) -> Option<AnyElement> {
    let index = state.tip_index()?;
    let id = state.shown?;
    let note = notes(id).into_iter().find(|item| item.index == index)?;
    let t = ease((state.wall.saturating_sub(state.peek_at) as f32 / 200.).clamp(0., 1.));
    let head = if sk.clean { "AGENT'S NOTE" } else { "Agent's note" };
    Some(
        div()
            .absolute()
            .left(px(24.))
            .top(px(tip_top(id, index)))
            .w(px(300.))
            .px(px(12.))
            .pt(px(10.))
            .pb(px(if sk.clean { 10. } else { 11. }))
            .rounded(px(sk.tip_r))
            .bg(sk.card)
            .shadow(pop_shadow(sk))
            .opacity(t.max(0.001))
            .mt(px(4. * (1. - t)))
            .flex()
            .flex_col()
            .gap(px(if sk.clean { 2. } else { 4. }))
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap(px(6.))
                    .text_size(px(if sk.clean { 10. } else { 11.5 }))
                    .line_height(px(16.))
                    .font_weight(if sk.clean { FontWeight::MEDIUM } else { FontWeight::SEMIBOLD })
                    .text_color(sk.mid_fg)
                    .child(icon(Icon::Alert, if sk.clean { 12. } else { 14. }, sk.mid_fg))
                    .child(head),
            )
            .child(
                div()
                    .text_size(px(if sk.clean { 13. } else { 12.5 }))
                    .line_height(px(if sk.clean { 20. } else { 18. }))
                    .text_color(sk.ink)
                    .child(note.note),
            )
            .child(
                div()
                    .mt(px(if sk.clean { 4. } else { 2. }))
                    .h(px(if sk.clean { 20. } else { 18. }))
                    .px(px(if sk.clean { 6. } else { 7. }))
                    .rounded(px(if sk.clean { 5. } else { 6. }))
                    .bg(sk.chip)
                    .flex()
                    .items_center()
                    .text_size(px(if sk.clean { 12. } else { 11.5 }))
                    .line_height(px(if sk.clean { 20. } else { 18. }))
                    .text_color(sk.text)
                    .child(note.source),
            )
            .into_any_element(),
    )
}

fn seg_el(
    state: &ReviewCenterState,
    seg: &Seg,
    flag: &mut u8,
    mono: bool,
    sk: &Skin,
    cx: &mut Context<Gallery>,
) -> AnyElement {
    match *seg {
        Seg::T(text) => div().child(text.to_string()).into_any_element(),
        Seg::F(text, _, _) => {
            let index = *flag;
            *flag += 1;
            flag_chip(text, index, state.tip_index() == Some(index), mono, sk, cx)
        }
    }
}

fn flag_chip(text: &str, index: u8, hot: bool, mono: bool, sk: &Skin, cx: &mut Context<Gallery>) -> AnyElement {
    let h = if mono { 20. } else { 22. };
    let underline = BoxShadow::new(px(0.), px(-sk.flag_ul), sk.flag_edge).blur_radius(px(0.)).inset();
    let ring = if sk.clean { 0.5 } else { 1. };
    div()
        .id(format!("rvc-flag-{index}"))
        .h(px(h))
        .px(px(if mono { 1. } else { 2. }))
        .mx(px(if mono { 0. } else { -1. }))
        .rounded(px(sk.flag_r))
        .flex()
        .items_center()
        .bg(if hot { sk.flag_hot } else { sk.flag_bg })
        .text_color(sk.flag_ink)
        .font_family(if mono { "Menlo" } else { "Inter" })
        .text_size(px(if mono { 13. } else { if sk.clean { 13. } else { 13.5 } }))
        .line_height(px(h))
        .shadow(if hot { vec![inset(ring, sk.flag_edge)] } else { vec![underline] })
        .cursor_pointer()
        .on_hover(cx.listener(move |g, on: &bool, _, cx| {
            g.review_center.hover(index, *on);
            cx.notify();
        }))
        .on_click(cx.listener(move |g, _, _, cx| {
            cx.stop_propagation();
            g.review_center.show_flag(index);
            cx.notify();
        }))
        .child(text.to_string())
        .into_any_element()
}

fn prose(segs: &[Seg], on: Option<u8>, flag: &mut u8, sk: &Skin) -> (String, Vec<(Range<usize>, HighlightStyle)>, Vec<u8>) {
    let mut text = String::new();
    let mut highs = Vec::new();
    let mut ids = Vec::new();
    for seg in segs {
        match *seg {
            Seg::T(bit) => text.push_str(bit),
            Seg::F(bit, _, _) => {
                let start = text.len();
                text.push_str(bit);
                let hot = on == Some(*flag);
                highs.push((
                    start..text.len(),
                    HighlightStyle {
                        color: Some(sk.flag_ink),
                        background_color: Some(if hot { sk.flag_hot } else { sk.flag_bg }),
                        underline: Some(UnderlineStyle {
                            thickness: px(if hot { if sk.clean { 0.5 } else { 1. } } else { sk.flag_ul }),
                            color: Some(sk.flag_edge),
                            wavy: false,
                        }),
                        ..Default::default()
                    },
                ));
                ids.push(*flag);
                *flag += 1;
            }
        }
    }
    (text, highs, ids)
}

fn lined(text: &str, highs: Vec<(Range<usize>, HighlightStyle)>, line: f32) -> AnyElement {
    let pieces: Vec<&str> = text.split('\n').collect();
    let mut column = div().flex().flex_col().flex_1().min_w(px(0.));
    let mut at = 0usize;
    for (index, bit) in pieces.iter().enumerate() {
        let end = at + bit.len();
        let local: Vec<_> = highs
            .iter()
            .filter_map(|(range, style)| {
                let start = range.start.max(at);
                let stop = range.end.min(end);
                (start < stop).then(|| (start - at..stop - at, *style))
            })
            .collect();
        let shown = if bit.is_empty() { " ".to_string() } else { (*bit).to_string() };
        column = column.child(
            div().min_h(px(line)).line_height(px(line)).child(StyledText::new(shown).with_highlights(local)),
        );
        if index + 1 < pieces.len() {
            at = end + 1;
        }
    }
    column.into_any_element()
}

fn tokens(text: &str, sk: &Skin) -> Vec<(Range<usize>, HighlightStyle)> {
    let bytes = text.as_bytes();
    let mut out = Vec::new();
    let mut i = 0;
    while i < bytes.len() {
        if bytes[i] == b'/' && bytes.get(i + 1) == Some(&b'/') {
            out.push((i..bytes.len(), color(sk.code_num)));
            break;
        }
        if bytes[i] == b'-' && bytes.get(i + 1) == Some(&b'-') && bytes.get(i + 2).is_some_and(u8::is_ascii_whitespace) {
            out.push((i..bytes.len(), color(sk.code_num)));
            break;
        }
        if matches!(bytes[i], b'"' | b'\'' | b'`') {
            let quote = bytes[i];
            let mut j = i + 1;
            while j < bytes.len() && bytes[j] != quote {
                j += 1;
            }
            if j < bytes.len() {
                j += 1;
            }
            out.push((i..j, color(sk.str_c)));
            i = j;
            continue;
        }
        if is_word(bytes[i]) {
            let start = i;
            while i < bytes.len() && is_word(bytes[i]) {
                i += 1;
            }
            let word = &text[start..i];
            let paint = if is_kw(word) || (word.len() >= 2 && word.bytes().all(|byte| byte.is_ascii_uppercase())) {
                Some(sk.kw)
            } else if bytes.get(i) == Some(&b'(') && (word.as_bytes()[0].is_ascii_lowercase() || word.as_bytes()[0] == b'_') {
                Some(sk.fn_c)
            } else if word.len() >= 2 && word.as_bytes()[0].is_ascii_uppercase() && word.bytes().all(|byte| byte.is_ascii_alphabetic()) {
                Some(sk.ty)
            } else {
                None
            };
            if let Some(paint) = paint {
                out.push((start..i, color(paint)));
            }
            continue;
        }
        i += 1;
    }
    out
}

fn is_word(byte: u8) -> bool {
    byte.is_ascii_alphanumeric() || byte == b'_'
}

fn is_kw(word: &str) -> bool {
    matches!(
        word,
        "const"
            | "let"
            | "var"
            | "return"
            | "if"
            | "else"
            | "await"
            | "async"
            | "function"
            | "export"
            | "import"
            | "from"
            | "new"
            | "throw"
            | "for"
            | "of"
            | "in"
            | "try"
            | "catch"
            | "null"
            | "undefined"
            | "true"
            | "false"
            | "SELECT"
            | "FROM"
            | "WHERE"
            | "UPDATE"
            | "SET"
            | "ALTER"
            | "TABLE"
            | "ADD"
            | "DROP"
            | "COLUMN"
            | "CREATE"
            | "INDEX"
            | "ON"
            | "NOT"
            | "NULL"
            | "DEFAULT"
            | "BEGIN"
            | "COMMIT"
            | "AND"
            | "IS"
    )
}

fn color(paint: Hsla) -> HighlightStyle {
    HighlightStyle { color: Some(paint), ..Default::default() }
}

fn joined(segs: &[Seg]) -> String {
    let mut text = String::new();
    for seg in segs {
        match *seg {
            Seg::T(bit) | Seg::F(bit, _, _) => text.push_str(bit),
        }
    }
    text
}

fn skip_flags(segs: &[Seg], flag: &mut u8) {
    for seg in segs {
        if matches!(seg, Seg::F(..)) {
            *flag += 1;
        }
    }
}

fn changed(original: &str, now: &str) -> Option<Range<usize>> {
    if original == now {
        return None;
    }
    let left = original.as_bytes();
    let right = now.as_bytes();
    let mut head = 0;
    while head < left.len() && head < right.len() && left[head] == right[head] {
        head += 1;
    }
    let mut tail = 0;
    while tail < left.len() - head && tail < right.len() - head && left[left.len() - 1 - tail] == right[right.len() - 1 - tail] {
        tail += 1;
    }
    let range = head..right.len() - tail;
    (!range.is_empty()).then_some(range)
}

fn enter_shift(state: &ReviewCenterState, ease: fn(f32) -> f32) -> (f32, f32) {
    let age = state.wall.saturating_sub(state.enter_at);
    let (delay, dur, dist) = match state.enter {
        Enter::First => (120u32, 420u32, 8.),
        Enter::Decide => (90, 320, 8.),
        Enter::Down => (0, 280, 8.),
        Enter::Up => (0, 280, -8.),
        Enter::Fade => (0, 240, 0.),
    };
    if age <= delay {
        return (0.001, dist);
    }
    let t = ease(((age - delay) as f32 / dur as f32).clamp(0., 1.));
    (t.max(0.001), dist * (1. - t))
}

fn tip_top(id: Id, index: u8) -> f32 {
    match (id, index) {
        (Id::Retry, 0) => 168.,
        (Id::Retry, _) => 248.,
        (Id::Clause, n) => 188. + n as f32 * 36.,
        (Id::Invoice, _) => 210.,
        (Id::Migration, _) => 250.,
        (Id::Rotate, _) => 300.,
        (Id::Refund, _) => 196.,
        _ => 180.,
    }
}

fn risk_colors(risk: Risk, sk: &Skin) -> (Hsla, Hsla) {
    match risk {
        Risk::High => (sk.high_bg, sk.high_fg),
        Risk::Medium => (sk.mid_bg, sk.mid_fg),
        Risk::Low => (sk.low_bg, sk.low_fg),
    }
}

fn hue_clear() -> Hsla {
    rgba(0x00000000).into()
}
