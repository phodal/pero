//! The page image is the PDF coordinate surface. A modifier click on a compiled
//! page is a SyncTeX point. A drag on a saved PDF selects the glyphs under it.
use std::{cell::RefCell, rc::Rc};

use gpui_kit::component::Disableable;
use gpui_kit::{prelude::*, *};
use pero_theme::{ActionKind, Chrome, SPACE_8, TYPE_BODY, TYPE_CAPTION, action_button};

use super::super::model::{focused_note_rects, parse_png, saved_page_marks, PdfRegion};
use super::super::pdf_page::{page_extent, pdf_page_image_path, pdf_page_text_path, png_size, tex_page_image_path};
use super::super::pdf_select::{figure_region, page_press, parse_page_glyphs, selected_page_text, selection_range, GlyphBox, PagePress};
use super::PaperWorkspace;

/// Page keys are `{pdf|tex}:{document}:{page}`. A retry of the same document keeps that prefix.
pub(super) fn page_image_document_changed(previous_key: &str, document: &str) -> bool {
    previous_key.rsplit_once(':').map(|(head, _)| head) != Some(document)
}

pub(super) struct PageImage {
    key: String,
    bytes: Option<Vec<u8>>,
    failed: bool,
    generation: u64,
    page: u32,
    glyphs: Vec<GlyphBox>,
    anchor: Option<(f64, f64)>,
    bounds: Rc<RefCell<Option<Bounds<Pixels>>>>,
    marks: Rc<RefCell<Vec<GlyphBox>>>,
    pub(super) capture: bool,
    draft: Option<PdfRegion>,
    pub(super) focus: FocusHandle,
    pub(super) scroll: ScrollHandle,
    pub(super) restore_x: Option<i32>,
    pub(super) restore_y: Option<i32>,
    pub(super) text_open: bool,
    pub(super) notes_open: bool,
    pub(super) note_focus: Option<String>,
}

impl PageImage {
    pub(super) fn empty(cx: &mut Context<PaperWorkspace>) -> Self {
        Self {
            key: String::new(),
            bytes: None,
            failed: false,
            generation: 0,
            page: 0,
            glyphs: Vec::new(),
            anchor: None,
            bounds: Rc::new(RefCell::new(None)),
            marks: Rc::new(RefCell::new(Vec::new())),
            capture: false,
            draft: None,
            focus: cx.focus_handle(),
            scroll: ScrollHandle::new(),
            restore_x: None,
            restore_y: None,
            text_open: false,
            notes_open: false,
            note_focus: None,
        }
    }

    pub(super) fn ready(&self) -> bool {
        self.bytes.is_some()
    }
}

impl PaperWorkspace {
    pub(super) fn open_matrix_cell(&mut self, id: String, page: u32, annotation: String, cx: &mut Context<Self>) {
        let page = page.max(1);
        let same = self.reading.as_ref().is_some_and(|reading| reading.id == id);
        if !same {
            self.open_saved_paper(id, cx);
        }
        if let Some(reading) = self.reading.as_mut() { reading.pdf_page = page; }
        self.page_image.notes_open = true;
        if same && self.visible_pdf_pages() > 0 {
            self.matrix_focus = None;
            self.focus_pdf_note(annotation, page, cx);
            return;
        }
        self.matrix_focus = Some(annotation);
        cx.notify();
    }

    pub(super) fn focus_pdf_note(&mut self, id: String, page: u32, cx: &mut Context<Self>) {
        let count = self.visible_pdf_pages();
        if page < 1 || usize::try_from(page).unwrap_or(0) > count {
            return;
        }
        self.page_image.note_focus = Some(id);
        self.show_pdf_page(page, cx);
    }

    pub(super) fn toggle_notes(&mut self, cx: &mut Context<Self>) {
        self.page_image.notes_open = !self.page_image.notes_open;
        cx.notify();
    }

    pub(super) fn toggle_page_text(&mut self, cx: &mut Context<Self>) {
        self.page_image.text_open = !self.page_image.text_open;
        cx.notify();
    }

    pub(super) fn page_text_block(&self, text: &str, can_discuss: bool, cx: &mut Context<Self>) -> AnyElement {
        let chrome = Chrome::from_app(cx);
        let lines = text.replace("\r\n", "\n").replace('\r', "\n");
        div()
            .flex()
            .flex_col()
            .gap(chrome.geo(SPACE_8))
            .child(
                div()
                    .flex()
                    .flex_wrap()
                    .items_center()
                    .gap(chrome.geo(SPACE_8))
                    .child(div().text_size(chrome.text(TYPE_CAPTION)).child(self.t("paper.pdf.page_text").to_string()))
                    .when(can_discuss, |row| {
                        row.child(
                            action_button("paper-pdf-page-text-discuss", self.t("paper.pdf.discuss_page"), ActionKind::Ghost, chrome, cx)
                                .disabled(self.highlight_busy)
                                .on_click(cx.listener(|this, _, _, cx| {
                                    this.page_image.text_open = false;
                                    this.discuss_page(cx);
                                    cx.notify();
                                })),
                        )
                    })
                    .child(
                        action_button("paper-pdf-page-text-close", self.t("paper.evidence.close"), ActionKind::Ghost, chrome, cx)
                            .on_click(cx.listener(|this, _, _, cx| {
                                this.page_image.text_open = false;
                                cx.notify();
                            })),
                    ),
            )
            .children(lines.lines().map(|line| {
                div().whitespace_normal().text_size(chrome.text(TYPE_BODY)).child(if line.is_empty() { " ".to_string() } else { line.to_string() })
            }))
            .into_any_element()
    }

    pub(super) fn clear_page_marks(&mut self) {
        self.page_image.anchor = None;
        self.page_image.marks.borrow_mut().clear();
    }

    pub(super) fn ensure_page_image(&mut self, cx: &mut Context<Self>) {
        self.load_page_image(false, cx);
    }

    fn load_page_image(&mut self, reload: bool, cx: &mut Context<Self>) {
        let displayed = self.reading.as_ref().and_then(|reading| {
            let pdf = if reading.tex_preview { reading.tex.as_ref().and_then(|tex| tex.preview.as_ref()) } else { reading.pdf.as_ref() };
            pdf.filter(|pdf| !pdf.pages.is_empty()).map(|pdf| (reading.tex_preview, pdf.id.clone(), reading.pdf_page))
        });
        let Some((preview, id, page)) = displayed else { return };
        let key = format!("{}:{id}:{page}", if preview { "tex" } else { "pdf" });
        if !reload && self.page_image.key == key {
            return;
        }
        let document = format!("{}:{id}", if preview { "tex" } else { "pdf" });
        if !reload && page_image_document_changed(&self.page_image.key, &document) {
            self.matrix.pending = None;
            if let Some(annotation) = self.matrix_focus.take() {
                self.page_image.notes_open = true;
                self.page_image.note_focus = Some(annotation);
            } else {
                self.page_image.notes_open = false;
                self.page_image.note_focus = None;
            }
        }
        let path = if preview { tex_page_image_path(&id, page) } else { pdf_page_image_path(&id, page) };
        let Some(path) = path else { return };
        let text_path = if preview { None } else { pdf_page_text_path(&id, page) };
        self.page_image.key = key;
        self.page_image.bytes = None;
        self.page_image.failed = false;
        self.page_image.page = page;
        self.page_image.glyphs.clear();
        self.page_image.anchor = None;
        self.page_image.draft = None;
        self.page_image.marks.borrow_mut().clear();
        self.page_image.generation = self.page_image.generation.wrapping_add(1);
        *self.page_image.bounds.borrow_mut() = None;
        let generation = self.page_image.generation;
        let apps = crate::native::apps();
        cx.spawn(async move |this, cx| {
            let loaded = cx.background_executor().spawn(async move {
                let bytes = apps.app_api("paper-agent", "GET", &path, Vec::new()).map_err(|error| error.to_string())?;
                let png = parse_png(&bytes)?;
                let glyphs = text_path.and_then(|path| apps.app_api("paper-agent", "GET", &path, Vec::new()).ok()).and_then(|body| parse_page_glyphs(&body).ok()).unwrap_or_default();
                Ok::<_, String>((png, glyphs))
            }).await;
            let _ = this.update(cx, |this, cx| {
                if this.page_image.generation != generation {
                    return;
                }
                match loaded {
                    Ok((png, glyphs)) => {
                        this.page_image.bytes = Some(png);
                        this.page_image.glyphs = glyphs;
                        this.sync_selection_marks();
                    }
                    Err(_) => {
                        this.page_image.bytes = None;
                        this.page_image.failed = true;
                        this.page_image.glyphs.clear();
                    }
                }
                cx.notify();
            });
        }).detach();
    }

    pub(super) fn citation_page_failed(&self, reading: &super::OpenPaper) -> bool {
        reading.ontology_citation.is_some() && self.page_image.failed
            && reading.pdf.as_ref().is_some_and(|pdf| self.page_image.key == format!("pdf:{}:{}", pdf.id, reading.pdf_page))
    }

    pub(super) fn retry_citation_page(&mut self, cx: &mut Context<Self>) {
        // Reload the pinned page bytes in place. Clearing the key would look like a
        // document switch and drop pending matrix / notes panel state.
        self.load_page_image(true, cx);
        self.locate_pinned_quote(cx);
        cx.notify();
    }

    fn sync_selection_marks(&mut self) {
        let marks = self.reading.as_ref().and_then(|reading| {
            let span = reading.focus_span.filter(|span| span.0 == reading.pdf_page && span.2 > span.1 && !reading.tex_preview)?;
            Some(self.page_image.glyphs.iter().copied().filter(|glyph| glyph.end > span.1 && glyph.start < span.2).collect())
        }).unwrap_or_default();
        *self.page_image.marks.borrow_mut() = marks;
    }

    fn page_fraction(&self, position: Point<Pixels>) -> Option<(f64, f64)> {
        let hit = (*self.page_image.bounds.borrow())?;
        let width = f32::from(hit.size.width);
        let height = f32::from(hit.size.height);
        if width <= 0.0 || height <= 0.0 {
            return None;
        }
        let x = (f32::from(position.x) - f32::from(hit.origin.x)) / width;
        let y = (f32::from(position.y) - f32::from(hit.origin.y)) / height;
        Some((f64::from(x), f64::from(y)))
    }

    fn paint_drag(&mut self, from: (f64, f64), to: (f64, f64)) {
        let marks = selection_range(&self.page_image.glyphs, from, to)
            .map(|(start, end)| self.page_image.glyphs.iter().copied().filter(|glyph| glyph.end > start && glyph.start < end).collect())
            .unwrap_or_default();
        *self.page_image.marks.borrow_mut() = marks;
    }

    fn begin_page_drag(&mut self, position: Point<Pixels>, cx: &mut Context<Self>) {
        let Some(point) = self.page_fraction(position) else { return };
        self.page_image.anchor = Some(point);
        cx.stop_propagation();
    }

    fn extend_page_drag(&mut self, position: Point<Pixels>, cx: &mut Context<Self>) {
        let Some(from) = self.page_image.anchor else { return };
        let Some(point) = self.page_fraction(position) else { return };
        if self.page_image.capture {
            self.page_image.draft = figure_region(from, point);
        } else {
            self.paint_drag(from, point);
        }
        cx.notify();
    }

    fn finish_page_drag(&mut self, position: Point<Pixels>, cx: &mut Context<Self>) {
        let Some(from) = self.page_image.anchor.take() else { return };
        let page = self.page_image.page;
        if self.page_image.capture {
            self.page_image.draft = None;
            if let Some(point) = self.page_fraction(position) {
                if let Some(region) = figure_region(from, point) {
                    self.save_captured_figure(page, region, cx);
                    return;
                }
            }
            cx.notify();
            return;
        }
        if let Some(point) = self.page_fraction(position) {
            match page_press(&self.page_image.glyphs, from, point) {
                PagePress::Select(start, end) => {
                    if let Some(reading) = self.reading.as_mut() {
                        if !reading.tex_preview && reading.pdf_page == page {
                            reading.focus_span = Some((page, start, end));
                            reading.focus_regions.clear();
                        }
                    }
                }
                PagePress::Clear => {
                    if let Some(reading) = self.reading.as_mut() {
                        if !reading.tex_preview && reading.pdf_page == page {
                            reading.focus_span = None;
                            reading.focus_regions.clear();
                        }
                    }
                }
                PagePress::Keep => {}
            }
        }
        self.sync_selection_marks();
        self.remember_place();
        cx.notify();
    }

    fn copy_pdf_selection(&self, cx: &mut Context<Self>) {
        let Some(reading) = self.reading.as_ref() else { return };
        if reading.tex_preview || self.page_image.capture {
            return;
        }
        let Some((page, start, end)) = reading.focus_span else { return };
        if page != reading.pdf_page || end <= start {
            return;
        }
        let Some(text) = reading.pdf.as_ref().and_then(|pdf| pdf.pages.iter().find(|item| item.number == page)).and_then(|item| selected_page_text(&item.text, start, end)) else { return };
        cx.write_to_clipboard(gpui_kit::ClipboardItem::new_string(text));
        cx.stop_propagation();
    }

    pub(super) fn toggle_figure_capture(&mut self, cx: &mut Context<Self>) {
        self.page_image.capture = !self.page_image.capture;
        self.page_image.anchor = None;
        self.page_image.draft = None;
        cx.notify();
    }

    pub(super) fn page_canvas(&self, previewing: bool, navigable: bool, page_id: String, page: u32, zoom: u16, cx: &mut Context<Self>) -> Option<AnyElement> {
        let key = format!("{}:{page_id}:{page}", if previewing { "tex" } else { "pdf" });
        if self.page_image.key != key {
            return None;
        }
        let bytes = self.page_image.bytes.clone()?;
        let (width, height) = png_size(&bytes)?;
        let (mut shown, mut shown_height) = page_extent(zoom, width, height)?;
        let chrome = Chrome::from_app(cx);
        let citation = self.reading.as_ref().and_then(|reading| reading.ontology_citation.as_ref());
        let desk_width = self.library_panel_width;
        let notes_width = if self.page_image.notes_open && desk_width >= 760. { 320. } else { 0. };
        let available_width = (desk_width - notes_width).min(chrome.geo(pero_theme::READER_MAX_WIDTH).into())
            - 2. * f32::from(chrome.geo(pero_theme::SPACE_24));
        if let Some(citation) = citation.filter(|source| source.fit && !previewing && available_width > 0. && self.reading_panel_height > 0.) {
            let reserved = if citation.tray_open { 138. } else { 78. };
            let available_height = (self.reading_panel_height - reserved).max(160.);
            let ratio = width as f32 / height as f32;
            shown = available_width.min(available_height * ratio);
            shown_height = shown / ratio;
        }
        let centered = citation.is_some() && shown <= available_width;
        let fisher = if previewing { None } else { self.fisher_page_marker(&page_id, page, shown, shown_height, cx) };
        let chrome = Chrome::from_app(cx);
        let bounds = self.page_image.bounds.clone();
        let marks = self.page_image.marks.clone();
        let saved = if previewing {
            Vec::new()
        } else {
            self.reading.as_ref().and_then(|reading| reading.pdf.as_ref()).map(|pdf| saved_page_marks(&pdf.notes, page)).unwrap_or_default()
        };
        let draft = self.page_image.draft.filter(|_| !previewing);
        let mut citation = if previewing { self.figure_mark(page) } else { self.reading.as_ref().filter(|reading| reading.focus_span.is_some_and(|span| span.0 == page)).map(|reading| reading.focus_regions.clone()).unwrap_or_default() };
        if !previewing {
            if let Some(source) = self.reading.as_ref().and_then(|reading| reading.ontology_citation.as_ref()).filter(|source| source.pin.page == page) {
                citation.extend_from_slice(&source.regions);
            }
            if let Some(mark) = self.values.layout_mark.clone() {
                let same = self.reading.as_ref().and_then(|reading| reading.pdf.as_ref()).is_some_and(|pdf| pdf.id == mark.document_id && pdf.file_digest == mark.file_digest && mark.page == page);
                if same { citation.extend(mark.rects); }
            }
        }
        let focused = if previewing {
            Vec::new()
        } else {
            self.page_image.note_focus.as_deref().and_then(|id| self.reading.as_ref().and_then(|reading| reading.pdf.as_ref()).map(|pdf| focused_note_rects(&pdf.notes, page, id))).unwrap_or_default()
        };
        let probe = canvas(
            move |hit, _, _| { *bounds.borrow_mut() = Some(hit); },
            move |hit, _, window, _| {
                for (figure, region) in &saved {
                    let origin = point(hit.origin.x + hit.size.width * (region.x as f32), hit.origin.y + hit.size.height * (region.y as f32));
                    let paint_size = size(hit.size.width * (region.width as f32), hit.size.height * (region.height as f32));
                    let area = Bounds { origin, size: paint_size };
                    if *figure {
                        window.paint_quad(gpui::outline(area, hsla(0.58, 0.55, 0.42, 0.9), gpui::BorderStyle::default()));
                    } else {
                        window.paint_quad(fill(area, hsla(0.13, 0.75, 0.62, 0.32)));
                    }
                }
                for region in &focused {
                    let origin = point(hit.origin.x + hit.size.width * (region.x as f32), hit.origin.y + hit.size.height * (region.y as f32));
                    let paint_size = size(hit.size.width * (region.width as f32), hit.size.height * (region.height as f32));
                    let area = Bounds { origin, size: paint_size };
                    window.paint_quad(fill(area, hsla(0.13, 0.75, 0.62, 0.45)));
                    window.paint_quad(gpui::outline(area, hsla(0.58, 0.55, 0.42, 0.95), gpui::BorderStyle::default()));
                }
                for region in &citation {
                    let origin = point(hit.origin.x + hit.size.width * (region.x as f32), hit.origin.y + hit.size.height * (region.y as f32));
                    let paint_size = size(hit.size.width * (region.width as f32), hit.size.height * (region.height as f32));
                    let area = Bounds { origin, size: paint_size };
                    window.paint_quad(fill(area, hsla(0.13, 0.75, 0.62, 0.32)));
                    window.paint_quad(gpui::outline(area, hsla(0.58, 0.55, 0.42, 0.9), gpui::BorderStyle::default()));
                }
                if let Some(region) = draft {
                    let origin = point(hit.origin.x + hit.size.width * (region.x as f32), hit.origin.y + hit.size.height * (region.y as f32));
                    let paint_size = size(hit.size.width * (region.width as f32), hit.size.height * (region.height as f32));
                    window.paint_quad(gpui::outline(Bounds { origin, size: paint_size }, hsla(0.58, 0.55, 0.42, 0.9), gpui::BorderStyle::default()));
                }
                for glyph in marks.borrow().iter() {
                    let origin = point(hit.origin.x + hit.size.width * (glyph.x as f32), hit.origin.y + hit.size.height * (glyph.y as f32));
                    let paint_size = size(hit.size.width * (glyph.width as f32), hit.size.height * (glyph.height as f32));
                    window.paint_quad(fill(Bounds { origin, size: paint_size }, hsla(0.14, 0.85, 0.55, 0.4)));
                }
            },
        ).absolute().top_0().left_0().size_full();
        let capturing = !previewing && self.page_image.capture;
        let selectable = capturing || (!previewing && !self.page_image.glyphs.is_empty());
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
        if selectable {
            image = image.cursor(if capturing { gpui::CursorStyle::Crosshair } else { gpui::CursorStyle::IBeam })
                .track_focus(&self.page_image.focus)
                .on_key_down(cx.listener(|this, event: &KeyDownEvent, _, cx| {
                    let modifiers = &event.keystroke.modifiers;
                    if event.keystroke.key == "c" && (modifiers.platform || modifiers.control) && !modifiers.shift && !modifiers.alt {
                        this.copy_pdf_selection(cx);
                    }
                    if event.keystroke.key == "escape" && !modifiers.platform && !modifiers.control && !modifiers.shift && !modifiers.alt && !this.page_image.capture {
                        let selected = this.reading.as_ref().is_some_and(|reading| !reading.tex_preview && reading.focus_span.is_some());
                        if selected {
                            this.clear_pdf_selection(cx);
                            cx.stop_propagation();
                        }
                    }
                }))
                .on_mouse_down(gpui::MouseButton::Left, cx.listener(|this, event: &gpui::MouseDownEvent, window, cx| {
                    this.page_image.focus.focus(window, cx);
                    this.begin_page_drag(event.position, cx);
                }))
                .on_mouse_move(cx.listener(|this, event: &gpui::MouseMoveEvent, _, cx| {
                    if event.dragging() {
                        this.extend_page_drag(event.position, cx);
                    }
                }))
                .on_mouse_up(gpui::MouseButton::Left, cx.listener(|this, event: &gpui::MouseUpEvent, _, cx| this.finish_page_drag(event.position, cx)))
                .on_mouse_up_out(gpui::MouseButton::Left, cx.listener(|this, event: &gpui::MouseUpEvent, _, cx| this.finish_page_drag(event.position, cx)));
        }
        Some(
            div()
                .id(("paper-pdf-frame", page as usize))
                .flex()
                .flex_col()
                .when(centered, |el| el.items_center())
                .gap(chrome.geo(SPACE_8))
                .w_full()
                .overflow_x_scroll()
                .track_scroll(&self.page_image.scroll)
                .on_scroll(cx.listener(|this, _, _, _| this.note_pdf_scroll()))
                .child(
                    div()
                        .id(("paper-pdf-hit", page as usize))
                        .relative()
                        .w(px(shown))
                        .h(px(shown_height))
                        .child(image)
                        .child(probe)
                        .children(fisher),
                )
                .when(navigable, |el| el.child(div().whitespace_normal().text_color(chrome.palette.text_muted).text_size(chrome.text(TYPE_CAPTION)).child(self.t("paper.tex.click"))))
                .into_any_element(),
        )
    }
}

#[cfg(test)]
mod tests {
    use super::page_image_document_changed;

    #[test]
    fn retrying_a_failed_pinned_page_keeps_the_same_document() {
        let document = "pdf:archive-a";
        let pinned = "pdf:archive-a:4";
        assert!(!page_image_document_changed(pinned, document));
        assert!(page_image_document_changed("", document));
        assert!(page_image_document_changed("pdf:archive-b:4", document));
        assert!(!page_image_document_changed("pdf:archive-a:5", document));
    }
}
