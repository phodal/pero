use gpui_kit::prelude::*;
use gpui_kit::*;

use super::skin::{Skin, shade};
use super::{
    ResponseBody, ResponseContinuation, ResponseHeader, ResponseNotice, ResponseText, ResponseWord,
};

pub(super) fn head(header: ResponseHeader, sk: &Skin) -> AnyElement {
    let mut row = div()
        .h(px(sk.head))
        .w_full()
        .flex()
        .items_center()
        .gap(px(8.))
        .child(pixels(header.pixel_opacity, sk.mark))
        .child(
            div()
                .min_w(px(0.))
                .overflow_hidden()
                .text_ellipsis()
                .whitespace_nowrap()
                .text_size(px(sk.font))
                .line_height(px(sk.head))
                .font_weight(FontWeight::MEDIUM)
                .text_color(sk.strong)
                .child(header.agent),
        );
    if let Some(status) = header.status {
        row = row.child(
            div()
                .flex_shrink_0()
                .text_size(px(12.))
                .line_height(px(sk.head))
                .text_color(sk.muted)
                .child(status),
        );
    }
    row.into_any_element()
}

fn pixels(opacity: [f32; 9], color: Hsla) -> AnyElement {
    let mut mark = div().size(px(16.)).flex_shrink_0().relative();
    for (i, op) in opacity.into_iter().enumerate() {
        let col = (i % 3) as f32;
        let row = (i / 3) as f32;
        mark = mark.child(
            div()
                .absolute()
                .left(px(2. + col * 4.5))
                .top(px(2. + row * 4.5))
                .size(px(3.))
                .rounded(px(0.75))
                .bg(color)
                .opacity(op),
        );
    }
    mark.into_any_element()
}

pub(super) fn body(body: ResponseBody, sk: &Skin) -> AnyElement {
    let mut column = div()
        .mt(px(8.))
        .pl(px(24.))
        .w_full()
        .min_w(px(0.))
        .flex()
        .flex_col()
        .gap(px(sk.body_gap));
    if body.words.is_empty() {
        column = column.child(empty_line(body.empty, body.caret_opacity, sk));
    } else if let Some(continuation) = body.continuation {
        let ResponseContinuation {
            label,
            mark,
            rule,
            words,
        } = continuation;
        column = column.child(paragraph(body.words, None, sk));
        column = column.child(bend_row(label, mark, rule, sk));
        column = column.child(paragraph(words, body.caret_opacity, sk));
    } else {
        column = column.child(paragraph(body.words, body.caret_opacity, sk));
    }
    match body.notice {
        Some(ResponseNotice::Error(error)) => {
            column = column.child(
                div()
                    .mt(px(-2.))
                    .text_size(px(12.))
                    .line_height(px(18.))
                    .text_color(sk.text)
                    .whitespace_normal()
                    .child(error),
            );
        }
        Some(ResponseNotice::Stopped { status, rule }) => {
            let u = status.opacity;
            column = column.child(
                div()
                    .mt(px(-2.))
                    .h(px(16.))
                    .w_full()
                    .flex()
                    .items_center()
                    .gap(px(8.))
                    .opacity(u)
                    .top(px((1. - u) * 4.))
                    .child(
                        div()
                            .text_size(px(11.))
                            .line_height(px(16.))
                            .text_color(sk.muted)
                            .child(status.text),
                    )
                    .child(rule),
            );
        }
        None => {}
    }
    column.into_any_element()
}

fn empty_line(label: ResponseText, caret: Option<f32>, sk: &Skin) -> AnyElement {
    let mut line = div().w_full().flex().flex_wrap().items_center().child(
        div()
            .text_size(px(sk.font))
            .line_height(px(sk.leading))
            .text_color(sk.muted)
            .opacity(label.opacity)
            .child(label.text),
    );
    if let Some(opacity) = caret {
        line = line.child(caret_el(sk, opacity));
    }
    line.into_any_element()
}

fn paragraph(words: Vec<ResponseWord>, caret: Option<f32>, sk: &Skin) -> AnyElement {
    let mut row = div()
        .w_full()
        .min_w(px(0.))
        .flex()
        .flex_wrap()
        .items_center();
    for word in words {
        row = row.child(
            div()
                .flex_grow_0()
                .flex_shrink_0()
                .text_size(px(sk.font))
                .line_height(px(sk.leading))
                .text_color(sk.ink)
                .opacity(word.opacity)
                .child(word.text),
        );
    }
    if let Some(opacity) = caret {
        row = row.child(caret_el(sk, opacity));
    }
    row.into_any_element()
}

fn bend_row(label: SharedString, mark: AnyElement, rule: AnyElement, sk: &Skin) -> AnyElement {
    div()
        .h(px(16.))
        .w_full()
        .min_w(px(0.))
        .flex()
        .items_center()
        .gap(px(6.))
        .child(mark)
        .child(
            div()
                .min_w(px(0.))
                .overflow_hidden()
                .text_ellipsis()
                .whitespace_nowrap()
                .text_size(px(11.))
                .line_height(px(16.))
                .text_color(sk.muted)
                .child(label),
        )
        .child(rule)
        .into_any_element()
}

fn caret_el(sk: &Skin, opacity: f32) -> AnyElement {
    div()
        .flex_shrink_0()
        .ml(px(2.))
        .w(px(2.))
        .h(px(sk.caret_h))
        .rounded(px(1.))
        .bg(sk.mark)
        .opacity(opacity)
        .shadow(vec![shade(0., 0., 6., 1., 0x0060e25a)])
        .into_any_element()
}
