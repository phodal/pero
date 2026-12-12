//! Modern macOS window capture; all image bytes remain in this process.
use computer_runtime::WindowText;
use std::ffi::c_void;

unsafe extern "C" {
    fn pero_modern_capture() -> bool;
    fn pero_capture_window(
        window: u32,
        max_pixels: u32,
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
pub fn window(window: u32) -> Option<WindowImage> {
    if !unsafe { pero_modern_capture() } {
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
