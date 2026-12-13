//! Named pointer drawn above the target. It does not move the real cursor.
use std::ffi::c_char;

unsafe extern "C" {
    fn pero_cursor_show(x: f64, y: f64, label: *const c_char);
    fn pero_cursor_hide();
    fn pero_cursor_is_visible() -> i32;
    fn pero_cursor_pump(seconds: f64);
}

/// Keep the main thread in the AppKit run loop until `done` is true.
/// The named pointer can only be created on this thread.
pub fn drive_until(mut done: impl FnMut() -> bool) {
    while !done() {
        unsafe { pero_cursor_pump(0.05) }
    }
}

pub fn show(x: f64, y: f64) {
    unsafe { pero_cursor_show(x, y, c"Pero".as_ptr()) }
}

pub fn hide() {
    unsafe { pero_cursor_hide() }
}

/// Show the named pointer on the process main thread and report whether it
/// became visible without moving the real cursor.
pub fn probe() -> Result<(), &'static str> {
    let before = pointer();
    show(40.0, 40.0);
    let shown = unsafe { pero_cursor_is_visible() } == 1;
    let during = pointer();
    hide();
    let after = pointer();
    if !shown {
        return Err("the named pointer did not become visible");
    }
    if before != during || before != after {
        return Err("the named pointer moved the real cursor");
    }
    if unsafe { pero_cursor_is_visible() } != 0 {
        return Err("the named pointer stayed visible after hide");
    }
    Ok(())
}

fn pointer() -> (f64, f64) {
    #[repr(C)]
    struct Point {
        x: f64,
        y: f64,
    }
    unsafe extern "C" {
        fn CGEventCreate(source: *mut std::ffi::c_void) -> *mut std::ffi::c_void;
        fn CGEventGetLocation(event: *mut std::ffi::c_void) -> Point;
        fn CFRelease(value: *mut std::ffi::c_void);
    }
    unsafe {
        let event = CGEventCreate(std::ptr::null_mut());
        let point = CGEventGetLocation(event);
        CFRelease(event);
        (point.x, point.y)
    }
}
