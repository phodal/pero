//! Permission Request layout for the Clean and Default looks.

use std::sync::Arc;
use std::time::Duration;

use gpui_kit::base::animation::{cubic_bezier, EffectTransition};
use gpui_kit::prelude::*;
use gpui_kit::*;

use super::mark::{badge_icon, logo, row_icon, status_glyph, tool, Badge, RowIcon, StatusMark};
use super::{
    allow_text, ask, choices, civil_from_ms, describe, preview_limit, preview_total, scope_text, shown_scope, Ask, Meta,
    PermissionRequestState, Risk, Run, Scope, VerdictKind, DESTRUCTIVE_HINT,
};
use crate::gallery::Gallery;
use crate::lanes::Look;

pub(crate) fn permission_request_view(state: &PermissionRequestState, look: Look, cx: &mut Context<Gallery>) -> AnyElement {
    let skin = skin(look);
    let shown = state.shown();
    let now_at = civil_from_ms(shown);
    let mut cards = Vec::new();
    for run in state.runs() {
        cards.push(run_card(run, shown, now_at, &skin, cx));
    }
    div()
        .id("pr-demo")
        .w(px(420.))
        .flex()
        .flex_col()
        .items_center()
        .gap(px(10.))
        .font_family("Inter")
        .text_size(px(skin.font))
        .line_height(px(20.))
        .text_color(skin.text)
        .on_click(cx.listener(|g, _, _, cx| {
            g.permission_request.halt();
            cx.notify();
        }))
        .children(cards)
        .into_any_element()
}

fn run_card(run: &Run, shown: i64, now_at: super::Civil, skin: &Skin, cx: &mut Context<Gallery>) -> AnyElement {
    let request = ask(run.req);
    let ease = ease_of(skin.clean);
    let inner = if let Some(decision) = run.decision {
        let at = civil_from_ms(decision.at);
        let until_at = decision.until.map(civil_from_ms);
        let verdict = describe(request, decision, shown, at, until_at, now_at);
        rise(
            result_row(run, request, &verdict, skin, cx),
            format!("pr-result-{}-{}", run.id, run.stamp),
            300,
            3.,
            ease,
        )
    } else {
        rise(ask_panel(run, request, skin, cx), format!("pr-ask-{}-{}", run.id, run.stamp), 260, 3., ease)
    };
    rise(frame(skin, run.id, inner, cx), format!("pr-run-{}", run.id), 320, 6., ease_demo)
}

fn frame(skin: &Skin, id: u32, body: AnyElement, cx: &mut Context<Gallery>) -> Stateful<Div> {
    let card = div()
        .id(format!("pr-card-{id}"))
        .w(px(skin.width))
        .on_click(cx.listener(|g, _, _, cx| {
            g.permission_request.halt();
            cx.notify();
        }));
    if skin.clean {
        card.rounded(px(skin.card_r)).bg(skin.card).overflow_hidden().shadow(soft_shadow(true)).child(body)
    } else {
        card.p(px(4.))
            .rounded(px(skin.outer_r))
            .bg(skin.tray)
            .overflow_hidden()
            .child(div().rounded(px(skin.card_r)).overflow_hidden().child(body))
    }
}

fn ask_panel(run: &Run, request: &Ask, skin: &Skin, cx: &mut Context<Gallery>) -> Div {
    let mut body = div().flex().flex_col().child(head(request, skin)).child(why(request, skin)).child(preview(run, request, skin, cx));
    if !skin.clean {
        body = body.rounded(px(skin.card_r)).bg(skin.card).shadow(soft_shadow(false));
    }
    div().flex().flex_col().child(body).child(answer(run, request, skin, cx))
}

fn head(request: &Ask, skin: &Skin) -> AnyElement {
    let sub = if request.target.is_empty() { request.model } else { request.target };
    div()
        .pt(px(skin.head_top))
        .pl(px(skin.head_left))
        .pr(px(skin.head_right))
        .flex()
        .items_center()
        .gap(px(skin.head_gap))
        .child(avatar(request, skin))
        .child(
            div()
                .flex_1()
                .min_w(px(0.))
                .flex()
                .flex_col()
                .child(title(request, skin))
                .child(
                    div()
                        .h(px(skin.sub_lh))
                        .min_w(px(0.))
                        .flex()
                        .items_center()
                        .gap(px(5.))
                        .child(tool(request.tool, skin.strong))
                        .child(
                            div()
                                .flex_1()
                                .min_w(px(0.))
                                .h(px(skin.sub_lh))
                                .flex()
                                .items_center()
                                .overflow_hidden()
                                .text_ellipsis()
                                .whitespace_nowrap()
                                .text_size(px(skin.sub))
                                .line_height(px(skin.sub_lh))
                                .text_color(skin.muted)
                                .child(sub.to_string()),
                        ),
                ),
        )
        .child(risk_badge(request.risk, skin))
        .into_any_element()
}

fn avatar(request: &Ask, skin: &Skin) -> AnyElement {
    div()
        .size(px(skin.avatar))
        .flex_shrink_0()
        .rounded(px(skin.avatar_r))
        .bg(skin.card)
        .shadow(avatar_shadow(skin.clean))
        .overflow_hidden()
        .flex()
        .items_center()
        .justify_center()
        .child(logo(request.avatar, skin.logo, skin.strong))
        .into_any_element()
}

fn title(request: &Ask, skin: &Skin) -> AnyElement {
    div()
        .flex()
        .flex_wrap()
        .items_center()
        .text_size(px(skin.font))
        .line_height(px(20.))
        .text_color(skin.text)
        .child(bold(request.name, skin))
        .child(" wants to ")
        .child(bold(request.action, skin))
        .into_any_element()
}

fn bold(text: &str, skin: &Skin) -> AnyElement {
    div()
        .h(px(20.))
        .flex()
        .items_center()
        .font_weight(skin.bold)
        .text_color(skin.strong)
        .line_height(px(20.))
        .child(text.to_string())
        .into_any_element()
}

fn why(request: &Ask, skin: &Skin) -> AnyElement {
    div()
        .mt(px(12.))
        .ml(px(skin.why_left))
        .mr(px(16.))
        .pl(px(10.))
        .border_l(px(2.))
        .border_color(if skin.clean { skin.fill } else { skin.line })
        .text_size(px(skin.why))
        .line_height(px(skin.why_lh))
        .text_color(skin.text)
        .whitespace_normal()
        .child(request.reason.to_string())
        .into_any_element()
}

fn preview(run: &Run, request: &Ask, skin: &Skin, cx: &mut Context<Gallery>) -> AnyElement {
    let total = preview_total(request);
    let shown = if run.open { total } else { total.min(preview_limit()) };
    let mut list = div().id(format!("pr-list-{}-{}", run.id, run.stamp)).flex().flex_col();
    if run.open {
        list = list.max_h(px(320.)).overflow_y_scroll();
    }
    let mut items = Vec::new();
    for i in 0..shown {
        let (label, meta, icon) = row_at(request, i);
        let delay = (i.min(12) as u64) * 40;
        items.push(rise_later(
            item_row(&label, meta, icon, skin),
            format!("pr-item-{}-{}-{i}", run.id, run.stamp),
            260,
            delay,
            3.,
            ease_of(skin.clean),
        ));
    }
    let mut block = div()
        .mt(px(14.))
        .pt(px(12.))
        .px(px(if skin.clean { 10. } else { 8. }))
        .pb(px(if skin.clean { 4. } else { 6. }))
        .border_t(px(if skin.clean { 0.5 } else { 1. }))
        .border_color(skin.line)
        .child(preview_label(request.title, total, skin))
        .child(list.children(items));
    if total > preview_limit() {
        let id = run.id;
        let label = if run.open { "Show less".to_string() } else { format!("{} more", total - preview_limit()) };
        let h = skin.label_lh + 4.;
        block = block.child(
            div()
                .id(format!("pr-more-{id}"))
                .ml(px(if skin.clean { 32. } else { 34. }))
                .mb(px(if skin.clean { 4. } else { 6. }))
                .h(px(h))
                .flex()
                .items_center()
                .text_size(px(skin.label))
                .line_height(px(h))
                .font_weight(if skin.clean { FontWeight::NORMAL } else { FontWeight::MEDIUM })
                .text_color(skin.muted)
                .cursor_pointer()
                .hover({
                    let ink = skin.ink;
                    move |el| el.text_color(ink)
                })
                .on_click(cx.listener(move |g, _, _, cx| {
                    g.permission_request.toggle_open(id);
                    cx.notify();
                }))
                .child(label),
        );
    }
    block.into_any_element()
}

fn preview_label(title: &str, total: usize, skin: &Skin) -> AnyElement {
    div()
        .mx(px(if skin.clean { 6. } else { 8. }))
        .mb(px(4.))
        .h(px(skin.label_lh))
        .flex()
        .items_center()
        .gap(px(6.))
        .text_size(px(skin.label))
        .line_height(px(skin.label_lh))
        .font_weight(if skin.clean { FontWeight::NORMAL } else { FontWeight::MEDIUM })
        .text_color(skin.muted)
        .child(title.to_string())
        .child(count_badge(total, skin))
        .into_any_element()
}

fn count_badge(total: usize, skin: &Skin) -> AnyElement {
    let mut badge = div()
        .min_w(px(skin.count_h))
        .h(px(skin.count_h))
        .px(px(if skin.clean { 4. } else { 5. }))
        .flex()
        .items_center()
        .justify_center()
        .rounded(px(skin.count_r))
        .text_size(px(skin.count))
        .line_height(px(skin.count_h))
        .text_color(skin.text)
        .font_features(nums())
        .child(total.to_string());
    if skin.clean {
        badge = badge.bg(skin.card).font_weight(FontWeight::MEDIUM).shadow(soft_shadow(true));
    } else {
        badge = badge.bg(skin.chip);
    }
    badge.into_any_element()
}

fn row_at(request: &Ask, index: usize) -> (String, Meta, RowIcon) {
    if index < request.rows.len() {
        let row = &request.rows[index];
        (row.label.to_string(), row.meta, row.icon)
    } else {
        (format!("customer{}@example.com", index + 1), Meta::None, RowIcon::Person)
    }
}

fn item_row(label: &str, meta: Meta, icon: RowIcon, skin: &Skin) -> Div {
    let h = skin.item_h;
    let mut row = div()
        .h(px(h))
        .px(px(if skin.clean { 6. } else { 8. }))
        .flex()
        .items_center()
        .gap(px(10.))
        .rounded(px(skin.item_r))
        .child(row_icon(icon, skin.icon))
        .child(
            div()
                .flex_1()
                .min_w(px(0.))
                .h(px(h))
                .flex()
                .items_center()
                .overflow_hidden()
                .text_ellipsis()
                .whitespace_nowrap()
                .text_size(px(skin.item))
                .line_height(px(h))
                .text_color(skin.ink)
                .child(label.to_string()),
        );
    if !matches!(meta, Meta::None) {
        row = row.child(meta_el(meta, skin));
    }
    row
}

fn meta_el(meta: Meta, skin: &Skin) -> AnyElement {
    let h = skin.item_h;
    match meta {
        Meta::None => div().into_any_element(),
        Meta::Text(text) => meta_span(text, skin.muted, skin.meta, h),
        Meta::Diff { add, del } => div()
            .h(px(h))
            .flex()
            .items_center()
            .gap(px(4.))
            .font_features(nums())
            .child(meta_span(&format!("+{add}"), skin.ok, skin.meta, h))
            .child(meta_span(&format!("\u{2212}{del}"), skin.danger_fg, skin.meta, h))
            .into_any_element(),
    }
}

fn meta_span(text: &str, color: Hsla, size: f32, h: f32) -> AnyElement {
    div()
        .h(px(h))
        .flex()
        .items_center()
        .flex_shrink_0()
        .whitespace_nowrap()
        .text_size(px(size))
        .line_height(px(h))
        .text_color(color)
        .font_features(nums())
        .child(text.to_string())
        .into_any_element()
}

fn answer(run: &Run, request: &Ask, skin: &Skin, cx: &mut Context<Gallery>) -> AnyElement {
    let scope = shown_scope(run.scope, request.risk);
    let mut block = div()
        .flex()
        .flex_col()
        .gap(px(12.))
        .pt(px(12.))
        .px(px(if skin.clean { 16. } else { 8. }))
        .pb(px(if skin.clean { 16. } else { 8. }))
        .child(scopes(run.id, request.risk, scope, skin, cx));
    if skin.clean {
        block = block.border_t(px(0.5)).border_color(skin.line);
    }
    if request.risk == Risk::Destructive {
        block = block.child(
            div()
                .mt(px(-6.))
                .mx(px(if skin.clean { 0. } else { 4. }))
                .text_size(px(if skin.clean { 11. } else { 12. }))
                .line_height(px(16.))
                .text_color(skin.muted)
                .child(DESTRUCTIVE_HINT),
        );
    }
    block.child(buttons(run.id, scope, request.risk, skin, cx)).into_any_element()
}

fn scopes(id: u32, risk: Risk, selected: Scope, skin: &Skin, cx: &mut Context<Gallery>) -> AnyElement {
    let mut row = div().flex().items_center();
    if skin.clean {
        row = row.gap(px(8.));
    } else {
        row = row.p(px(3.)).rounded(px(skin.scope_track_r)).bg(skin.track);
    }
    let mut buttons = Vec::new();
    for scope in choices(risk) {
        let scope = *scope;
        let on = scope == selected;
        let label = scope_text(scope);
        let h = skin.scope_h;
        let mut button = div()
            .id(format!("pr-scope-{id}-{}", scope_key(scope)))
            .flex_1()
            .h(px(h))
            .px(px(if skin.clean { 8. } else { 10. }))
            .flex()
            .items_center()
            .justify_center()
            .rounded(px(skin.scope_r))
            .text_size(px(skin.scope_font))
            .line_height(px(h))
            .font_weight(FontWeight::MEDIUM)
            .whitespace_nowrap()
            .cursor_pointer()
            .on_click(cx.listener(move |g, _, _, cx| {
                g.permission_request.choose(id, scope);
                cx.notify();
            }))
            .child(label);
        if on {
            button = button.bg(skin.card).text_color(if skin.clean { skin.strong } else { skin.ink }).shadow(if skin.clean {
                soft_shadow(true)
            } else {
                scope_shadow()
            });
        } else if skin.clean {
            let ink = skin.ink;
            let hover_bg = hue(0x00000014);
            button = button.bg(skin.fill).text_color(skin.text).hover(move |el| el.bg(hover_bg).text_color(ink));
        } else {
            let ink = skin.ink;
            button = button.text_color(skin.muted).hover(move |el| el.text_color(ink));
        }
        buttons.push(button.into_any_element());
    }
    row.children(buttons).into_any_element()
}

fn buttons(id: u32, scope: Scope, risk: Risk, skin: &Skin, cx: &mut Context<Gallery>) -> AnyElement {
    let allow = allow_text(scope);
    let mut row = div().flex().items_center().gap(px(8.));
    if skin.clean {
        row = row.justify_end();
    }
    row.child(action_button(
        format!("pr-deny-{id}"),
        "Deny".to_string(),
        "Esc",
        false,
        false,
        if skin.clean { 0. } else { 1. },
        skin,
        cx.listener(move |g, _, _, cx| {
            g.permission_request.deny(id);
            cx.notify();
        }),
    ))
    .child(action_button(
        format!("pr-allow-{id}"),
        allow,
        "\u{21b5}",
        true,
        risk == Risk::Destructive,
        if skin.clean { 0. } else { 1.4 },
        skin,
        cx.listener(move |g, _, _, cx| {
            g.permission_request.allow(id);
            cx.notify();
        }),
    ))
    .into_any_element()
}

fn action_button(
    id: String,
    label: String,
    key: &str,
    primary: bool,
    danger: bool,
    grow: f32,
    skin: &Skin,
    click: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
) -> AnyElement {
    let h = skin.btn_h;
    let mut button = div()
        .id(id.clone())
        .h(px(h))
        .flex()
        .items_center()
        .justify_center()
        .gap(px(8.))
        .rounded(px(skin.btn_r))
        .text_size(px(skin.btn_font))
        .line_height(px(h))
        .font_weight(FontWeight::MEDIUM)
        .whitespace_nowrap()
        .cursor_pointer();
    if skin.clean {
        button = button.pl(px(12.)).pr(px(8.));
    } else {
        button = button.px(px(14.)).flex_grow(grow).flex_shrink(1.).flex_basis(px(0.));
    }
    let (kbd_bg, kbd_fg) = if primary {
        button = button.bg(if danger { skin.danger_fg } else { skin.primary }).text_color(skin.on_primary).hover(|el| el.opacity(0.88));
        (hue(0xffffff29), hue(0xffffffb8))
    } else {
        let hover = skin.deny_hover;
        button = button.bg(skin.card).text_color(skin.ink).shadow(soft_shadow(skin.clean)).hover(move |el| el.bg(hover));
        (if skin.clean { skin.fill } else { skin.chip }, skin.muted)
    };
    let text = div().h(px(h)).flex().items_center().whitespace_nowrap().line_height(px(h)).child(label.clone());
    let text = if primary {
        rise(text, format!("{id}-{}", label.replace(' ', "-")), 220, 2., ease_of(skin.clean))
    } else {
        text.into_any_element()
    };
    let kh = skin.kbd_h;
    button.on_click(click).child(text).child(
        div()
            .min_w(px(if skin.clean { 18. } else { 20. }))
            .h(px(kh))
            .px(px(if skin.clean { 4. } else { 5. }))
            .flex_shrink_0()
            .flex()
            .items_center()
            .justify_center()
            .rounded(px(skin.kbd_r))
            .bg(kbd_bg)
            .text_color(kbd_fg)
            .text_size(px(skin.kbd_font))
            .line_height(px(kh))
            .font_weight(FontWeight::MEDIUM)
            .child(key.to_string()),
    ).into_any_element()
}

fn result_row(run: &Run, request: &Ask, verdict: &super::Verdict, skin: &Skin, cx: &mut Context<Gallery>) -> Stateful<Div> {
    let kind = match verdict.kind {
        VerdictKind::Allowed => StatusMark::Allowed,
        VerdictKind::Denied => StatusMark::Denied,
        VerdictKind::Expired => StatusMark::Expired,
    };
    let color = match verdict.kind {
        VerdictKind::Allowed => skin.ok,
        VerdictKind::Denied => skin.danger_fg,
        VerdictKind::Expired => skin.muted,
    };
    let id = run.id;
    let head_color = if skin.clean { skin.strong } else { skin.ink };
    let mut row = div()
        .id(format!("pr-status-{id}"))
        .relative()
        .min_h(px(if skin.clean { 56. } else { 60. }))
        .pt(px(10.))
        .pb(px(10.))
        .pl(px(16.))
        .pr(px(10.))
        .flex()
        .items_center()
        .gap(px(if skin.clean { 10. } else { 12. }));
    if !skin.clean {
        row = row.overflow_hidden().rounded(px(skin.card_r)).bg(skin.card).shadow(soft_shadow(false));
    }
    row = row
        .child(pop_icon(kind, color, skin.icon_slot, skin.clean, format!("pr-pop-{id}-{}", run.stamp)))
        .child(
            div().flex_1().min_w(px(0.)).flex().flex_col().child(
                div().h(px(20.)).min_w(px(0.)).flex().items_center().overflow_hidden()
                    .child(clip(verdict.head.clone(), skin.font, 20., head_color, skin.bold, false))
                    .child(clip(format!(" · {}", request.action), skin.font, 20., skin.muted, FontWeight::NORMAL, true)),
            ).child(
                clip(verdict.note.clone(), skin.note, skin.note_lh, skin.muted, FontWeight::NORMAL, true).font_features(nums()),
            ),
        )
        .child(ghost(id, verdict.button, skin, cx));
    if let Some(frac) = verdict.drain {
        row = row.child(drain(frac, skin));
    }
    row
}

fn clip(text: String, size: f32, h: f32, color: Hsla, weight: FontWeight, ellipsis: bool) -> Div {
    let line = div()
        .h(px(h))
        .min_w(px(0.))
        .flex()
        .items_center()
        .overflow_hidden()
        .whitespace_nowrap()
        .text_size(px(size))
        .line_height(px(h))
        .text_color(color)
        .font_weight(weight)
        .child(text);
    if ellipsis { line.flex_1().text_ellipsis() } else { line.flex_shrink_0() }
}

fn ghost(id: u32, label: &str, skin: &Skin, cx: &mut Context<Gallery>) -> AnyElement {
    let h = skin.ghost_h;
    let mut button = div()
        .id(format!("pr-clear-{id}"))
        .h(px(h))
        .px(px(if skin.clean { 10. } else { 12. }))
        .flex_shrink_0()
        .flex()
        .items_center()
        .justify_center()
        .rounded(px(skin.ghost_r))
        .text_size(px(skin.ghost_font))
        .line_height(px(h))
        .font_weight(FontWeight::MEDIUM)
        .cursor_pointer()
        .on_click(cx.listener(move |g, _, _, cx| {
            g.permission_request.clear(id);
            cx.notify();
        }))
        .child(label.to_string());
    if skin.clean {
        let fill = skin.fill;
        let ink = skin.ink;
        button = button.text_color(skin.text).hover(move |el| el.bg(fill).text_color(ink));
    } else {
        let line = skin.line;
        button = button.bg(skin.chip).text_color(skin.ink).hover(move |el| el.bg(line));
    }
    button.into_any_element()
}

fn drain(frac: f32, skin: &Skin) -> AnyElement {
    let frac = frac.clamp(0., 1.);
    div()
        .absolute()
        .left(px(0.))
        .right(px(0.))
        .bottom(px(0.))
        .h(px(if skin.clean { 2. } else { 3. }))
        .flex()
        .bg(if skin.clean { skin.wash } else { skin.chip })
        .child(div().h_full().flex_grow(frac).bg(skin.ok).opacity(if skin.clean { 0.7 } else { 0.6 }))
        .child(div().h_full().flex_grow((1. - frac).max(0.)))
        .into_any_element()
}

fn pop_icon(kind: StatusMark, color: Hsla, slot: f32, clean: bool, id: String) -> AnyElement {
    div()
        .relative()
        .size(px(slot))
        .flex_shrink_0()
        .child(
            div()
                .absolute()
                .child(status_glyph(kind, color))
                .with_animation(id, Animation::new(Duration::from_millis(360)), move |el, t| {
                    let (scale, opacity) = pop_frame(ease_of(clean)(t));
                    let side = (slot * scale).max(1.);
                    let inset = (slot - side) * 0.5;
                    el.left(px(inset)).top(px(inset)).size(px(side)).opacity(opacity.max(0.001))
                }),
        )
        .into_any_element()
}

fn risk_badge(risk: Risk, skin: &Skin) -> AnyElement {
    let (bg, fg, label, badge) = match risk {
        Risk::Risky => (skin.warn_bg, skin.warn_fg, "Risky", Badge::Risky),
        Risk::Destructive => (skin.danger_bg, skin.danger_fg, "Destructive", Badge::Destructive),
    };
    let h = skin.risk_h;
    div()
        .h(px(h))
        .mt(px(1.))
        .pl(px(if skin.clean { 4. } else { 6. }))
        .pr(px(if skin.clean { 6. } else { 8. }))
        .flex_shrink_0()
        .self_start()
        .flex()
        .items_center()
        .gap(px(if skin.clean { 3. } else { 4. }))
        .rounded(px(skin.risk_r))
        .bg(bg)
        .text_size(px(skin.risk_font))
        .line_height(px(h))
        .font_weight(FontWeight::MEDIUM)
        .text_color(fg)
        .child(badge_icon(badge, fg))
        .child(label)
        .into_any_element()
}

fn rise<E: IntoElement + Styled + 'static>(el: E, id: impl Into<ElementId>, ms: u64, dy: f32, ease: fn(f32) -> f32) -> AnyElement {
    EffectTransition::new(Duration::from_millis(ms))
        .ease(ease)
        .slide_y(px(dy), px(0.))
        .fade(0., 1.)
        .apply(el.relative(), id)
        .into_any_element()
}

fn rise_later<E: IntoElement + Styled + 'static>(el: E, id: String, ms: u64, delay: u64, dy: f32, ease: fn(f32) -> f32) -> AnyElement {
    if delay == 0 {
        return rise(el, id, ms, dy, ease);
    }
    el.relative()
        .with_animations(
            id,
            vec![Animation::new(Duration::from_millis(delay)), Animation::new(Duration::from_millis(ms)).with_easing(ease)],
            move |el, ix, t| {
                let u = if ix == 0 { 0. } else { t };
                el.top(px(dy * (1. - u))).opacity(u.max(0.001))
            },
        )
        .into_any_element()
}

fn pop_frame(u: f32) -> (f32, f32) {
    if u <= 0.6 {
        let k = u / 0.6;
        (0.5 + 0.62 * k, k)
    } else {
        let k = ((u - 0.6) / 0.4).clamp(0., 1.);
        (1.12 - 0.12 * k, 1.)
    }
}

fn ease_demo(t: f32) -> f32 { cubic_bezier(0.32, 0.72, 0.24, 1.)(t) }
fn ease_clean(t: f32) -> f32 { ease_demo(t) }
fn ease_soft(t: f32) -> f32 { cubic_bezier(0.22, 1., 0.36, 1.)(t) }

fn ease_of(clean: bool) -> fn(f32) -> f32 {
    if clean { ease_clean } else { ease_soft }
}

fn hue(color: u32) -> Hsla {
    rgba(color).into()
}

fn nums() -> FontFeatures {
    FontFeatures(Arc::new(vec![("tnum".into(), 1)]))
}

fn scope_key(scope: Scope) -> &'static str {
    match scope {
        Scope::Once => "once",
        Scope::Timed => "timed",
        Scope::Always => "always",
    }
}

fn soft_shadow(clean: bool) -> Vec<BoxShadow> {
    if clean {
        vec![
            BoxShadow::new(px(0.), px(0.), hue(0x0000000f)).spread_radius(px(0.5)),
            BoxShadow::new(px(0.), px(1.), hue(0x0000001a)).blur_radius(px(1.)).spread_radius(px(-1.)),
            BoxShadow::new(px(0.), px(1.), hue(0x0000000d)).blur_radius(px(2.)),
        ]
    } else {
        vec![
            BoxShadow::new(px(0.), px(0.), hue(0xecececff)).spread_radius(px(1.)),
            BoxShadow::new(px(0.), px(1.), hue(0x0000000a)).blur_radius(px(2.)),
        ]
    }
}

fn avatar_shadow(clean: bool) -> Vec<BoxShadow> {
    if clean {
        soft_shadow(true)
    } else {
        vec![
            BoxShadow::new(px(0.), px(0.), hue(0xecececff)).spread_radius(px(1.)),
            BoxShadow::new(px(0.), px(1.), hue(0x0000000d)).blur_radius(px(2.)),
        ]
    }
}

fn scope_shadow() -> Vec<BoxShadow> {
    vec![
        BoxShadow::new(px(0.), px(1.), hue(0x00000014)).blur_radius(px(2.)),
        BoxShadow::new(px(0.), px(0.), hue(0x0000000a)).spread_radius(px(1.)),
    ]
}

struct Skin {
    clean: bool,
    width: f32,
    tray: Hsla,
    card: Hsla,
    strong: Hsla,
    ink: Hsla,
    text: Hsla,
    muted: Hsla,
    icon: Hsla,
    line: Hsla,
    chip: Hsla,
    track: Hsla,
    ok: Hsla,
    warn_bg: Hsla,
    warn_fg: Hsla,
    danger_bg: Hsla,
    danger_fg: Hsla,
    fill: Hsla,
    wash: Hsla,
    font: f32,
    bold: FontWeight,
    sub: f32,
    sub_lh: f32,
    why: f32,
    why_lh: f32,
    why_left: f32,
    item: f32,
    item_h: f32,
    item_r: f32,
    meta: f32,
    label: f32,
    label_lh: f32,
    count: f32,
    count_h: f32,
    count_r: f32,
    scope_h: f32,
    scope_font: f32,
    scope_r: f32,
    scope_track_r: f32,
    ghost_h: f32,
    ghost_font: f32,
    ghost_r: f32,
    risk_h: f32,
    risk_font: f32,
    risk_r: f32,
    note: f32,
    note_lh: f32,
    icon_slot: f32,
    avatar: f32,
    avatar_r: f32,
    logo: f32,
    head_top: f32,
    head_left: f32,
    head_right: f32,
    head_gap: f32,
    card_r: f32,
    outer_r: f32,
    btn_h: f32,
    btn_font: f32,
    btn_r: f32,
    kbd_h: f32,
    kbd_font: f32,
    kbd_r: f32,
    primary: Hsla,
    on_primary: Hsla,
    deny_hover: Hsla,
}

fn skin(look: Look) -> Skin {
    let clean = look == Look::Clean;
    if clean {
        Skin {
            clean,
            width: 400.,
            tray: hue(0xffffffff),
            card: hue(0xffffffff),
            strong: hue(0x000000ff),
            ink: hue(0x000000e0),
            text: hue(0x0000009c),
            muted: hue(0x00000073),
            icon: hue(0x00000072),
            line: hue(0x0000000f),
            chip: hue(0x0000000f),
            track: hue(0x0000000f),
            ok: hue(0x007d2ee0),
            warn_bg: hue(0xff9c0029),
            warn_fg: hue(0xb25e00ff),
            danger_bg: hue(0xf52b0018),
            danger_fg: hue(0xd72400da),
            fill: hue(0x0000000f),
            wash: hue(0x00000008),
            font: 13.,
            bold: FontWeight::MEDIUM,
            sub: 12.,
            sub_lh: 16.,
            why: 12.,
            why_lh: 18.,
            why_left: 54.,
            item: 13.,
            item_h: 30.,
            item_r: 6.,
            meta: 12.,
            label: 12.,
            label_lh: 16.,
            count: 10.,
            count_h: 16.,
            count_r: 4.,
            scope_h: 24.,
            scope_font: 12.,
            scope_r: 6.,
            scope_track_r: 0.,
            ghost_h: 28.,
            ghost_font: 12.,
            ghost_r: 6.,
            risk_h: 18.,
            risk_font: 11.,
            risk_r: 4.,
            note: 12.,
            note_lh: 16.,
            icon_slot: 16.,
            avatar: 28.,
            avatar_r: 7.,
            logo: 16.,
            head_top: 14.,
            head_left: 16.,
            head_right: 14.,
            head_gap: 10.,
            card_r: 10.,
            outer_r: 10.,
            btn_h: 28.,
            btn_font: 13.,
            btn_r: 6.,
            kbd_h: 18.,
            kbd_font: 10.,
            kbd_r: 4.,
            primary: hue(0x171717ff),
            on_primary: hue(0xffffffff),
            deny_hover: hue(0x00000008),
        }
    } else {
        Skin {
            clean,
            width: 420.,
            tray: hue(0xf0f0f0ff),
            card: hue(0xffffffff),
            strong: hue(0x171717ff),
            ink: hue(0x171717ff),
            text: hue(0x6b6b6bff),
            muted: hue(0x8a8a8aff),
            icon: hue(0x8a8a8aff),
            line: hue(0xecececff),
            chip: hue(0xf5f5f5ff),
            track: hue(0xe6e6e6ff),
            ok: hue(0x1e8a4fff),
            warn_bg: hue(0xfff1e0ff),
            warn_fg: hue(0xb25e00ff),
            danger_bg: hue(0xfdeceaff),
            danger_fg: hue(0xc4320aff),
            fill: hue(0xecececff),
            wash: hue(0xf5f5f5ff),
            font: 14.,
            bold: FontWeight::SEMIBOLD,
            sub: 12.5,
            sub_lh: 18.,
            why: 13.,
            why_lh: 19.,
            why_left: 60.,
            item: 13.5,
            item_h: 32.,
            item_r: 8.,
            meta: 12.5,
            label: 12.5,
            label_lh: 18.,
            count: 11.,
            count_h: 18.,
            count_r: 6.,
            scope_h: 30.,
            scope_font: 13.,
            scope_r: 9.,
            scope_track_r: 12.,
            ghost_h: 32.,
            ghost_font: 13.,
            ghost_r: 999.,
            risk_h: 22.,
            risk_font: 12.,
            risk_r: 999.,
            note: 12.5,
            note_lh: 18.,
            icon_slot: 18.,
            avatar: 32.,
            avatar_r: 10.,
            logo: 18.,
            head_top: 16.,
            head_left: 16.,
            head_right: 16.,
            head_gap: 12.,
            card_r: 16.,
            outer_r: 20.,
            btn_h: 40.,
            btn_font: 14.,
            btn_r: 12.,
            kbd_h: 20.,
            kbd_font: 11.,
            kbd_r: 6.,
            primary: hue(0x171717ff),
            on_primary: hue(0xffffffff),
            deny_hover: hue(0xfafafaff),
        }
    }
}
