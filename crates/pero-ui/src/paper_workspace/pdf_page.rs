//! Rendered PDF page image. Coordinates are fractions of this image, in the
//! same unrotated top-left space the backend uses for SyncTeX.

pub(crate) fn pdf_page_image_path(id: &str, page: u32) -> Option<String> {
    (super::model::is_identity(id) && page >= 1).then(|| format!("/api/pdf/{id}/pages/{page}"))
}

pub(crate) fn pdf_page_text_path(id: &str, page: u32) -> Option<String> {
    (super::model::is_identity(id) && page >= 1).then(|| format!("/api/pdf/{id}/pages/{page}/text"))
}

pub(crate) fn tex_page_image_path(id: &str, page: u32) -> Option<String> {
    (super::model::is_identity(id) && page >= 1).then(|| format!("/api/tex-previews/{id}/pages/{page}"))
}

pub(crate) const PAGE_FIT: u16 = 100;
const PAGE_ZOOMS: [u16; 7] = [50, 75, 100, 125, 150, 200, 300];

/// Move one step along the reader zoom stops. An unknown scale returns to fit.
pub(crate) fn page_zoom(current: u16, toward: i8) -> u16 {
    let index = PAGE_ZOOMS.iter().position(|step| *step == current).unwrap_or(PAGE_ZOOMS.iter().position(|step| *step == PAGE_FIT).unwrap_or(0));
    let next = if toward < 0 {
        index.saturating_sub(1)
    } else if toward > 0 {
        (index + 1).min(PAGE_ZOOMS.len() - 1)
    } else {
        index
    };
    PAGE_ZOOMS[next]
}

/// A failed PDF action can be dismissed. A saved highlight, figure, or file stays.
pub(crate) fn dismisses_pdf_action(failed: bool) -> bool {
    failed
}

/// Display size of a page image. 100% is 640px wide; height keeps the PNG aspect.
pub(crate) fn page_extent(zoom: u16, png_width: u32, png_height: u32) -> Option<(f32, f32)> {
    if png_width == 0 || png_height == 0 {
        return None;
    }
    let zoom = page_zoom(zoom, 0);
    let width = 640.0 * f32::from(zoom) / 100.0;
    Some((width, width * png_height as f32 / png_width as f32))
}

pub(crate) fn png_size(bytes: &[u8]) -> Option<(u32, u32)> {
    if bytes.len() < 24 || &bytes[..8] != b"\x89PNG\r\n\x1a\n" || &bytes[12..16] != b"IHDR" {
        return None;
    }
    let width = u32::from_be_bytes(bytes[16..20].try_into().ok()?);
    let height = u32::from_be_bytes(bytes[20..24].try_into().ok()?);
    (width >= 1 && height >= 1 && width <= 4096 && height <= 4096).then_some((width, height))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn page_image_path_uses_the_pdf_page() {
        let id = "ab".repeat(32);
        assert_eq!(pdf_page_image_path(&id, 2).as_deref(), Some(format!("/api/pdf/{id}/pages/2").as_str()));
        assert_eq!(pdf_page_text_path(&id, 2).as_deref(), Some(format!("/api/pdf/{id}/pages/2/text").as_str()));
        assert!(pdf_page_text_path(&id, 0).is_none());
        assert_eq!(tex_page_image_path(&id, 2).as_deref(), Some(format!("/api/tex-previews/{id}/pages/2").as_str()));
        assert!(pdf_page_image_path(&id, 0).is_none());
        assert!(tex_page_image_path("short", 1).is_none());
        let mut bytes = b"\x89PNG\r\n\x1a\n".to_vec();
        bytes.extend_from_slice(&13u32.to_be_bytes());
        bytes.extend_from_slice(b"IHDR");
        bytes.extend_from_slice(&800u32.to_be_bytes());
        bytes.extend_from_slice(&1200u32.to_be_bytes());
        assert_eq!(png_size(&bytes), Some((800, 1200)));
        assert!(png_size(&bytes[..23]).is_none());
        bytes[16..20].copy_from_slice(&0u32.to_be_bytes());
        assert!(png_size(&bytes).is_none());
        assert_eq!(page_zoom(100, 1), 125);
        assert_eq!(page_zoom(100, -1), 75);
        assert_eq!(page_zoom(50, -1), 50);
        assert_eq!(page_zoom(300, 1), 300);
        assert_eq!(page_zoom(110, 0), PAGE_FIT);
        assert!(dismisses_pdf_action(true));
        assert!(!dismisses_pdf_action(false));
        assert_eq!(page_extent(100, 800, 1200), Some((640.0, 960.0)));
        assert_eq!(page_extent(200, 800, 1200), Some((1280.0, 1920.0)));
        assert!(page_extent(100, 0, 1200).is_none());
    }
}
