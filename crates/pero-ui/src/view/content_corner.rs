//! Where the page meets the window, so a surface rounds only when it sits in that cutout.
use std::cell::Cell;

use gpui_kit::{Pixels, Point};

thread_local! {
    static CONTENT_CORNER: Cell<(f32, f32)> = const { Cell::new((f32::NAN, f32::NAN)) };
}

pub(crate) fn note_content_corner(origin: Point<Pixels>) {
    CONTENT_CORNER.with(|corner| corner.set((origin.x.into(), origin.y.into())));
}

pub(crate) fn clear_content_corner() {
    CONTENT_CORNER.with(|corner| corner.set((f32::NAN, f32::NAN)));
}

pub(crate) fn at_content_corner(origin: Point<Pixels>) -> bool {
    CONTENT_CORNER.with(|corner| {
        let (x, y) = corner.get();
        (x - f32::from(origin.x)).abs() < 1. && (y - f32::from(origin.y)).abs() < 1.
    })
}
