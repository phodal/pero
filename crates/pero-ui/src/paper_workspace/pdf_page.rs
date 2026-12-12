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
    }
}
