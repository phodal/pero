//! Modern macOS window capture; all image bytes remain in this process.
use computer_runtime::WindowText;
use std::ffi::c_void;

unsafe extern "C" {
    fn pero_modern_capture() -> bool;
    fn pero_capture_window(
        window: u32,
        max_pixels: u32,
        omit_left: f64,
        width: *mut u32,
        height: *mut u32,
        content_x: *mut u32,
        content_y: *mut u32,
        content_width: *mut u32,
        content_height: *mut u32,
    ) -> *mut c_void;
    fn pero_letterbox_jpeg(
        bytes: *const u8,
        length: usize,
        width: *mut u32,
        height: *mut u32,
        content_x: *mut u32,
        content_y: *mut u32,
        content_width: *mut u32,
        content_height: *mut u32,
    ) -> *mut c_void;
    fn pero_recognize_window_text(
        bytes: *const u8,
        length: usize,
        succeeded: *mut bool,
    ) -> *mut c_void;
}
#[link(name = "CoreFoundation", kind = "framework")]
unsafe extern "C" {
    fn CFDataGetLength(data: *mut c_void) -> isize;
    fn CFDataGetBytePtr(data: *mut c_void) -> *const u8;
    fn CFRelease(value: *mut c_void);
}
pub struct WindowImage {
    pub jpeg: Vec<u8>,
    pub width: u32,
    pub height: u32,
    pub content_x: u32,
    pub content_y: u32,
    pub content_width: u32,
    pub content_height: u32,
}
pub fn window(window: u32, omit_left: f64) -> Option<WindowImage> {
    if !unsafe { pero_modern_capture() } {
        if omit_left > 0. {
            return None;
        }
        let (jpeg, width, height) =
            point_computer_macos::ffi::capture_window_jpeg(window, 1600, 0.8);
        return letterbox(jpeg, width, height);
    }
    let (mut width, mut height) = (0, 0);
    let (mut content_x, mut content_y, mut content_width, mut content_height) = (0, 0, 0, 0);
    let data = unsafe {
        pero_capture_window(
            window,
            1600,
            omit_left,
            &mut width,
            &mut height,
            &mut content_x,
            &mut content_y,
            &mut content_width,
            &mut content_height,
        )
    };
    let jpeg = take_data(data)?;
    (width > 0 && height > 0 && content_width > 0 && content_height > 0).then_some(WindowImage {
        jpeg,
        width,
        height,
        content_x,
        content_y,
        content_width,
        content_height,
    })
}

fn letterbox(jpeg: Vec<u8>, width: u32, height: u32) -> Option<WindowImage> {
    if jpeg.is_empty() || width == 0 || height == 0 {
        return None;
    }
    let (mut canvas_w, mut canvas_h) = (0, 0);
    let (mut content_x, mut content_y, mut content_width, mut content_height) = (0, 0, 0, 0);
    let data = unsafe {
        pero_letterbox_jpeg(
            jpeg.as_ptr(),
            jpeg.len(),
            &mut canvas_w,
            &mut canvas_h,
            &mut content_x,
            &mut content_y,
            &mut content_width,
            &mut content_height,
        )
    };
    if let Some(canvas) = take_data(data)
        && canvas_w > 0
        && canvas_h > 0
        && content_width > 0
        && content_height > 0
    {
        return Some(WindowImage {
            jpeg: canvas,
            width: canvas_w,
            height: canvas_h,
            content_x,
            content_y,
            content_width,
            content_height,
        });
    }
    Some(WindowImage {
        jpeg,
        width,
        height,
        content_x: 0,
        content_y: 0,
        content_width: width,
        content_height: height,
    })
}

pub fn recognize_text(jpeg: &[u8]) -> WindowText {
    let mut succeeded = false;
    let data = unsafe { pero_recognize_window_text(jpeg.as_ptr(), jpeg.len(), &mut succeeded) };
    match take_data(data) {
        Some(bytes) => String::from_utf8(bytes).map_or(WindowText::Failed, |text| {
            WindowText::Recognized(text.chars().take(6000).collect())
        }),
        None if succeeded => WindowText::NoText,
        None => WindowText::Failed,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn letterbox_fits_a_square_image_on_the_model_canvas() {
        let png = [
            137, 80, 78, 71, 13, 10, 26, 10, 0, 0, 0, 13, 73, 72, 68, 82, 0, 0, 0, 1, 0, 0, 0, 1,
            8, 4, 0, 0, 0, 181, 28, 12, 2, 0, 0, 0, 11, 73, 68, 65, 84, 120, 218, 99, 252, 255, 31,
            0, 3, 3, 2, 0, 239, 154, 247, 25, 0, 0, 0, 0, 73, 69, 78, 68, 174, 66, 96, 130,
        ];
        let image = letterbox(png.to_vec(), 1, 1).unwrap();
        assert_eq!((image.width, image.height), (1280, 800));
        assert_eq!(
            (
                image.content_x,
                image.content_y,
                image.content_width,
                image.content_height
            ),
            (240, 0, 800, 800)
        );
        assert!(image.jpeg.len() > png.len());
    }
}

fn take_data(data: *mut c_void) -> Option<Vec<u8>> {
    if data.is_null() {
        return None;
    }
    // C returns retained CFData. Copy before releasing it; its byte pointer is
    // borrowed only for this synchronous copy.
    let length = unsafe { CFDataGetLength(data) };
    let bytes = unsafe { CFDataGetBytePtr(data) };
    let copy = (length > 0 && !bytes.is_null())
        .then(|| unsafe { std::slice::from_raw_parts(bytes, length as usize) }.to_vec());
    unsafe { CFRelease(data) };
    copy
}

// Pixel bounds use the same letterboxed content as Snapshot::canvas_point.
#[repr(C)]
struct Badge {
    x: f64,
    y: f64,
    width: f64,
    height: f64,
    id: u64,
}

pub fn numbered(
    snapshot: &crate::observation::Snapshot,
    elements: &[pero_contracts::computer_use::ComputerElement],
    jpeg: &[u8],
) -> Option<Vec<u8>> {
    unsafe extern "C" {
        fn pero_numbered_jpeg(
            bytes: *const u8,
            len: usize,
            marks: *const Badge,
            count: usize,
        ) -> *mut c_void;
    }
    let window = snapshot.bounds.as_ref()?;
    let sx = f64::from(snapshot.content_width) / window.w;
    let sy = f64::from(snapshot.content_height) / window.h;
    let ids = elements
        .iter()
        .map(|e| e.id.as_str())
        .collect::<std::collections::HashSet<_>>();
    let marks: Vec<_> = snapshot
        .controls
        .iter()
        .filter_map(|control| {
            let node = &control.public;
            let f = control.frame.as_ref()?;
            if !ids.contains(node.id.as_str())
                || node.actions.is_empty()
                || matches!(
                    node.role.as_str(),
                    "AXWindow"
                        | "AXToolbar"
                        | "AXScrollArea"
                        | "AXScrollBar"
                        | "AXSplitter"
                        | "AXOutline"
                        | "AXTabGroup"
                        | "AXRadioGroup"
                        | "AXImage"
                )
                || (node.semantic_actions.is_empty()
                    && node.label.is_empty()
                    && node.value.as_deref().unwrap_or_default().is_empty()
                    && !node.state.as_ref().is_some_and(|s| s.value_settable))
            {
                return None;
            }
            let left = (f.x - window.x).max(0.);
            let top = (f.y - window.y).max(0.);
            let width = ((f.x - window.x + f.w).min(window.w) - left) * sx;
            let height = ((f.y - window.y + f.h).min(window.h) - top) * sy;
            // Avoid hiding a dense grid of tiny text (e.g. a miniature month).
            if (node.role == "AXStaticText" && width < 54.)
                || width < 12.
                || height < 10.
                || width * height > 0.35 * window.w * window.h * sx * sy
            {
                return None;
            }
            Some(Badge {
                x: f64::from(snapshot.content_x) + left * sx,
                y: f64::from(snapshot.content_y) + top * sy,
                width,
                height,
                id: node.id.as_str().parse().ok()?,
            })
        })
        .collect();
    take_data(unsafe { pero_numbered_jpeg(jpeg.as_ptr(), jpeg.len(), marks.as_ptr(), marks.len()) })
}
