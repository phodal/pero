//! The page image is the PDF coordinate surface. A modifier click on it is a
//! point on that page, not a point in the extracted text block.
use std::{cell::RefCell, rc::Rc};

use gpui_kit::{prelude::*, *};
use pero_theme::{Chrome, SPACE_8, TYPE_CAPTION};

use super::super::model::parse_png;
use super::super::pdf_page::{pdf_page_image_path, png_size, tex_page_image_path};
use super::PaperWorkspace;

pub(super) struct PageImage {
    key: String,
    bytes: Option<Vec<u8>>,
    generation: u64,
    bounds: Rc<RefCell<Option<Bounds<Pixels>>>>,
}

impl PageImage {
    pub(super) fn empty() -> Self {
        Self { key: String::new(), bytes: None, generation: 0, bounds: Rc::new(RefCell::new(None)) }
    }
}

impl PaperWorkspace {
    pub(super) fn ensure_page_image(&mut self, cx: &mut Context<Self>) {
        let displayed = self.reading.as_ref().and_then(|reading| {
            let pdf = if reading.tex_preview { reading.tex.as_ref().and_then(|tex| tex.preview.as_ref()) } else { reading.pdf.as_ref() };
            pdf.filter(|pdf| !pdf.pages.is_empty()).map(|pdf| (reading.tex_preview, pdf.id.clone(), reading.pdf_page))
        });
        let Some((preview, id, page)) = displayed else { return };
        let key = format!("{}:{id}:{page}", if preview { "tex" } else { "pdf" });
        if self.page_image.key == key {
            return;
        }
        let path = if preview { tex_page_image_path(&id, page) } else { pdf_page_image_path(&id, page) };
        let Some(path) = path else { return };
        self.page_image.key = key;
        self.page_image.bytes = None;
        self.page_image.generation = self.page_image.generation.wrapping_add(1);
        *self.page_image.bounds.borrow_mut() = None;
        let generation = self.page_image.generation;
        let apps = crate::native::apps();
        cx.spawn(async move |this, cx| {
            let loaded = cx.background_executor().spawn(async move {
                let bytes = apps.app_api("paper-agent", "GET", &path, Vec::new()).map_err(|error| error.to_string())?;
                parse_png(&bytes)
            }).await;
            let _ = this.update(cx, |this, cx| {
                if this.page_image.generation != generation {
                    return;
                }
                this.page_image.bytes = loaded.ok();
                cx.notify();
            });
        }).detach();
    }

    pub(super) fn page_canvas(&self, previewing: bool, navigable: bool, page_id: String, page: u32, cx: &mut Context<Self>) -> Option<AnyElement> {
        let key = format!("{}:{page_id}:{page}", if previewing { "tex" } else { "pdf" });
        if self.page_image.key != key {
            return None;
        }
        let bytes = self.page_image.bytes.clone()?;
        let (width, height) = png_size(&bytes)?;
        let shown = 640.0_f32;
        let shown_height = shown * (height as f32) / (width as f32);
        let bounds = self.page_image.bounds.clone();
        let probe = canvas(move |hit, _, _| { *bounds.borrow_mut() = Some(hit); }, |_, _, _, _| {}).absolute().top_0().left_0().size_full();
        let chrome = Chrome::from_app(cx);
        let mut image = img(std::sync::Arc::new(gpui_kit::Image::from_bytes(gpui_kit::ImageFormat::Png, bytes)))
            .id(("paper-pdf-page", page as usize))
            .w(px(shown))
            .h(px(shown_height))
            .object_fit(gpui_kit::ObjectFit::Fill);
        if navigable {
            image = image.cursor_pointer().on_click(cx.listener(move |this, event: &gpui::ClickEvent, _, cx| {
                let modifiers = event.modifiers();
                if !modifiers.platform && !modifiers.control {
                    return;
                }
                let Some(hit) = *this.page_image.bounds.borrow() else { return };
                let width = f32::from(hit.size.width);
                let height = f32::from(hit.size.height);
                if width <= 0.0 || height <= 0.0 {
                    return;
                }
                let x = ((f32::from(event.position().x) - f32::from(hit.origin.x)) / width).clamp(0.0, 1.0) as f64;
                let y = ((f32::from(event.position().y) - f32::from(hit.origin.y)) / height).clamp(0.0, 1.0) as f64;
                cx.stop_propagation();
                this.locate_tex_point(page_id.clone(), page, x, y, cx);
            }));
        }
        Some(
            div()
                .flex()
                .flex_col()
                .gap(chrome.geo(SPACE_8))
                .child(
                    div()
                        .id(("paper-pdf-hit", page as usize))
                        .relative()
                        .w(px(shown))
                        .h(px(shown_height))
                        .child(image)
                        .child(probe),
                )
                .when(navigable, |el| el.child(div().whitespace_normal().text_color(chrome.palette.text_muted).text_size(chrome.text(TYPE_CAPTION)).child(self.t("paper.tex.click"))))
                .into_any_element(),
        )
    }
}
