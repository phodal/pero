//! Trusted GPUI confirmation for one frozen PC-Gym run. The ticket never reaches this dialog.
use crate::paper_workspace::pcgym_run::{shared, ReproductionPrompt};
use gpui_kit::{component::{WindowExt, button::Button, dialog::DialogFooter}, prelude::*, *};
use std::cell::Cell;

thread_local! { static OPEN: Cell<Option<u64>> = const { Cell::new(None) }; }

fn answer(id: u64, allowed: bool, window: &mut Window, cx: &mut App) {
    shared().answer(id, allowed);
    dismiss(id, window, cx);
}

pub(crate) fn cancel(window: &mut Window, cx: &mut App) {
    if let Some(id) = OPEN.with(Cell::get) {
        shared().answer(id, false);
        dismiss(id, window, cx);
    }
}

pub(crate) fn dismiss(id: u64, window: &mut Window, cx: &mut App) {
    if OPEN.with(|open| open.get() == Some(id)) {
        OPEN.with(|open| open.set(None));
        window.close_dialog(cx);
    }
}

pub(crate) fn show(prompt: ReproductionPrompt, window: &mut Window, cx: &mut App) {
    if !shared().pending(prompt.id) {
        return;
    }
    if window.has_active_dialog(cx) {
        shared().answer(prompt.id, false);
        return;
    }
    let id = prompt.id;
    OPEN.with(|open| open.set(Some(id)));
    window.open_dialog(cx, move |dialog, window, _| {
        dialog
            .title("Run this frozen local computation once?")
            .w((window.viewport_size().width - px(48.)).min(px(680.)))
            .overlay_closable(false)
            .child(div().id("reproduction-confirmation-detail").max_h(px(420.)).overflow_y_scroll().child(prompt.summary.clone()))
            .child("Cancel leaves this frozen item unexecuted.")
            .on_ok(move |_, window, cx| { answer(id, false, window, cx); false })
            .on_cancel(move |_, window, cx| { answer(id, false, window, cx); false })
            .on_close(move |_, _, _| {
                OPEN.with(|open| { if open.get() == Some(id) { open.set(None); } });
                shared().answer(id, false);
            })
            .footer(DialogFooter::new().child(
                Button::new("reproduction-cancel").label("Cancel").on_click(move |_, window, cx| answer(id, false, window, cx))
            ).child(
                Button::new("reproduction-confirm").label("Run once").on_click(move |_, window, cx| answer(id, true, window, cx))
            ))
    });
}
