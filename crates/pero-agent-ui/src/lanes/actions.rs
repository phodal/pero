use gpui_kit::prelude::*;
use gpui_kit::*;

use super::{Gallery, LanesDemo, Paint, Task};

pub(crate) type OpenTask = fn(&mut Gallery, &Task, &mut Window, &mut Context<Gallery>);

impl LanesDemo {
    pub(super) fn task_focus(&self, id: &'static str, cx: &mut Context<Gallery>) -> FocusHandle {
        self.focus
            .borrow_mut()
            .entry(id)
            .or_insert_with(|| cx.focus_handle())
            .clone()
    }

    pub(super) fn dismiss(&mut self, window: &mut Window, cx: &mut Context<Gallery>) -> bool {
        let Some(id) = self.open.take().or_else(|| self.details.take()) else {
            return false;
        };
        self.details = None;
        self.task_focus(id, cx).focus(window, cx);
        true
    }

    pub(crate) fn show_details(
        &mut self,
        task: &Task,
        window: &mut Window,
        cx: &mut Context<Gallery>,
    ) {
        self.details = Some(task.id);
        self.open = None;
        self.task_focus(task.id, cx).focus(window, cx);
    }
}

pub(super) fn details(task: &Task, paint: &Paint, cx: &mut Context<Gallery>) -> impl IntoElement {
    div()
        .mt(px(8.))
        .p(px(12.))
        .border_1()
        .border_color(paint.line)
        .rounded(px(8.))
        .text_color(paint.ink)
        .child(
            div()
                .flex()
                .items_center()
                .child(div().font_weight(FontWeight::MEDIUM).child(task.title))
                .child(
                    div()
                        .ml_auto()
                        .id("lane-detail-close")
                        .cursor_pointer()
                        .on_click(cx.listener(|g, _, window, cx| {
                            cx.stop_propagation();
                            g.lanes.dismiss(window, cx);
                            cx.notify();
                        }))
                        .child("Close"),
                ),
        )
        .child(task.status.label())
        .children(task.summary.iter().copied().map(|line| div().child(line)))
}

pub(super) fn open_button(
    task: &Task,
    open: OpenTask,
    size: f32,
    cx: &mut Context<Gallery>,
) -> impl IntoElement {
    let clicked = task.clone();
    let keyed = task.clone();
    div()
        .id(format!("open-lane-task-{}", task.id))
        .tab_index(0)
        .mt(px(6.))
        .text_size(px(size))
        .font_weight(FontWeight::MEDIUM)
        .underline()
        .text_decoration_color(super::hue(0xffffff59))
        .text_color(super::hue(0xffffffff))
        .cursor_pointer()
        .on_click(cx.listener(move |gallery, _, window, cx| {
            cx.stop_propagation();
            open(gallery, &clicked, window, cx);
        }))
        .on_key_down(
            cx.listener(move |gallery, event: &KeyDownEvent, window, cx| {
                if matches!(event.keystroke.key.as_str(), "enter" | "space") {
                    cx.stop_propagation();
                    open(gallery, &keyed, window, cx);
                }
            }),
        )
        .child("Open")
}
