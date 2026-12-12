//! Named pointer drawn above the target. It does not move the real cursor.
use std::ffi::c_char;

unsafe extern "C" {
    fn pero_cursor_show(x: f64, y: f64, label: *const c_char);
    fn pero_cursor_hide();
}

pub fn show(x: f64, y: f64) {
    unsafe { pero_cursor_show(x, y, c"Pero".as_ptr()) }
}

pub fn hide() {
    unsafe { pero_cursor_hide() }
}

#[cfg(test)]
mod tests {
    use std::ffi::c_void;

    #[repr(C)]
    struct Point {
        x: f64,
        y: f64,
    }
    unsafe extern "C" {
        fn CGEventCreate(source: *mut c_void) -> *mut c_void;
        fn CGEventGetLocation(event: *mut c_void) -> Point;
        fn CFRelease(value: *mut c_void);
    }

    fn pointer() -> (f64, f64) {
        unsafe {
            let event = CGEventCreate(std::ptr::null_mut());
            let point = CGEventGetLocation(event);
            CFRelease(event);
            (point.x, point.y)
        }
    }

    #[test]
    fn named_cursor_shows_without_moving_the_pointer() {
        let before = pointer();
        super::show(40.0, 40.0);
        super::hide();
        assert_eq!(pointer(), before);
    }
}
