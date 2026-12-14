//! PDF annotation list. Adding a note to the matrix waits for a comparison field.
use super::super::model::PdfText;
use super::PaperWorkspace;
use gpui_kit::component::{Disableable, Sizable};
use gpui_kit::{prelude::*, *};
use pero_theme::{ActionKind, Chrome, SPACE_8, SPACE_12, TYPE_HEADING, action_button, list_row};

impl PaperWorkspace {
    pub(super) fn pdf_annotations(&self, pdf: &PdfText, current: u32, cx: &mut Context<Self>) -> AnyElement {
        let numeric_open = self.reading.as_ref().and_then(|reading| reading.numeric_id.clone());
        let mut numeric_panel = numeric_open.as_ref().map(|_| self.numeric_panel(cx));
        let mut pcgym_panel = self.pcgym_panel(cx);
        let chrome = Chrome::from_app(cx);
        div()
            .flex()
            .flex_col()
            .gap(chrome.geo(SPACE_8))
            .child(
                div()
                    .flex()
                    .items_center()
                    .justify_between()
                    .child(div().text_size(chrome.text(TYPE_HEADING)).child(self.t("paper.pdf.notes").to_string()))
                    .child(action_button("paper-pdf-notes-close", self.t("paper.pdf.close_notes"), ActionKind::Ghost, chrome, cx).on_click(cx.listener(|this, _, _, cx| {
                        this.page_image.notes_open = false;
                        cx.notify();
                    }))),
            )
            .when(pdf.notes.is_empty(), |el| el.child(div().text_color(chrome.palette.text_muted).child(self.t("paper.pdf.no_notes").to_string())))
            .when(pdf.notes.iter().any(|item| item.page != current), |el| {
                el.child(div().text_color(chrome.palette.text_muted).child(self.t("paper.pdf.other_notes"))).children(pdf.notes.iter().filter(|item| item.page != current).map(|item| {
                    let page = item.page;
                    let source = if item.quote.is_empty() { item.note.as_str() } else { item.quote.as_str() };
                    let preview = source.chars().take(80).collect::<String>();
                    let preview = if preview.is_empty() { self.t(if item.kind == "figure" { "paper.pdf.figure" } else { "paper.pdf.highlight" }).to_string() } else { preview };
                    let row = list_row(SharedString::from(format!("paper-note-{}", item.id)), preview, Some(SharedString::from(self.t("paper.evidence.page").replace("{n}", &page.to_string()))), None, false, None, chrome);
                    let reachable = pdf.pages.iter().any(|saved| saved.number == page);
                    let id = item.id.clone();
                    row.when(reachable, |el| el.cursor_pointer().on_click(cx.listener(move |this, _, _, cx| this.focus_pdf_note(id.clone(), page, cx))))
                }))
            })
            .children(pdf.notes.iter().filter(|item| item.page == current).map(|item| {
                let label = if item.kind == "figure" { self.t("paper.pdf.figure") } else { self.t("paper.pdf.highlight") };
                let pending = self.matrix.pending.as_deref() == Some(item.id.as_str());
                div()
                    .flex()
                    .flex_col()
                    .gap(chrome.geo(SPACE_8))
                    .pl(chrome.geo(SPACE_12))
                    .border_l_1()
                    .border_color(chrome.palette.border)
                    .child({
                        let id = item.id.clone();
                        let page = item.page;
                        action_button(SharedString::from(format!("paper-note-go-{}", item.id)), self.t("paper.notes.page").replace("{n}", &page.to_string()), ActionKind::Ghost, chrome, cx)
                            .on_click(cx.listener(move |this, _, _, cx| this.focus_pdf_note(id.clone(), page, cx)))
                    })
                    .child(div().text_color(chrome.palette.text_muted).child(label))
                    .when(item.kind == "figure", |el| {
                        let image = self.reading.as_ref().and_then(|reading| reading.figures.iter().find(|(id, _)| id == &item.id).map(|(_, bytes)| bytes.clone()));
                        let figure_id = item.id.clone();
                        let copied = self.copied_figure.as_deref() == Some(item.id.as_str());
                        let saved = self.saved_figure.as_ref().filter(|(id, _)| id == &item.id).map(|(_, name)| name.clone());
                        let page = item.page;
                        el.when_some(image, |el, bytes| {
                            let download_bytes = bytes.clone();
                            let download_id = figure_id.clone();
                            el.child(img(std::sync::Arc::new(gpui_kit::Image::from_bytes(gpui_kit::ImageFormat::Png, bytes.clone()))).max_w_full().max_h(px(220.)).object_fit(gpui_kit::ObjectFit::Contain))
                                .child(action_button(SharedString::from(format!("paper-figure-copy-{}", figure_id)), self.t("paper.pdf.copy_image"), ActionKind::Ghost, chrome, cx).on_click(cx.listener(move |this, _, _, cx| {
                                    let image = gpui_kit::Image::from_bytes(gpui_kit::ImageFormat::Png, bytes.clone());
                                    cx.write_to_clipboard(gpui_kit::ClipboardItem::new_image(&image));
                                    this.copied_figure = Some(figure_id.clone());
                                    cx.notify();
                                })))
                                .child(action_button(SharedString::from(format!("paper-figure-save-{}", download_id)), self.t("paper.pdf.download"), ActionKind::Ghost, chrome, cx).on_click(cx.listener(move |this, _, _, cx| this.save_figure(page, download_id.clone(), download_bytes.clone(), cx))))
                                .when(copied, |el| el.child(div().text_color(chrome.palette.text_muted).child(self.t("paper.pdf.copied"))))
                                .when_some(saved, |el, name| el.child(div().text_color(chrome.palette.text_muted).child(name)))
                        })
                        .child(action_button(SharedString::from(format!("paper-numeric-{}", item.id)), self.t("paper.numeric.values"), ActionKind::Ghost, chrome, cx).disabled(self.reading.as_ref().is_some_and(|reading| reading.numeric_busy)).on_click({
                            let annotation_id = item.id.clone();
                            cx.listener(move |this, _, _, cx| this.load_numeric(annotation_id.clone(), cx))
                        }))
                        .when(numeric_open.as_deref() == Some(item.id.as_str()), |el| el.child(numeric_panel.take().unwrap_or_else(|| div().into_any_element())))
                    })
                    .when(item.kind == "highlight" && super::super::pcgym::pcgym_policy(&item.quote).is_some(), |el| {
                        let annotation_id = item.id.clone();
                        let quote = item.quote.clone();
                        el.child(action_button(SharedString::from(format!("paper-pcgym-open-{}", item.id)), self.t("paper.pcgym.verify"), ActionKind::Ghost, chrome, cx).on_click(cx.listener(move |this, _, _, cx| this.open_pcgym(annotation_id.clone(), quote.clone(), cx))))
                            .when(self.pcgym.annotation.as_deref() == Some(item.id.as_str()), |el| el.child(pcgym_panel.take().unwrap_or_else(|| div().into_any_element())))
                    })
                    .when(!item.quote.is_empty(), |el| el.child(div().whitespace_normal().child(item.quote.clone())))
                    .when(!item.note.is_empty(), |el| el.child(div().whitespace_normal().text_color(chrome.palette.text_muted).child(item.note.clone())))
                    .child({
                        let annotation_id = item.id.clone();
                        action_button(SharedString::from(format!("paper-matrix-add-{}", item.id)), self.t("paper.matrix.add"), ActionKind::Ghost, chrome, cx)
                            .disabled(self.matrix.adding)
                            .on_click(cx.listener(move |this, _, _, cx| {
                                this.matrix.pending = Some(annotation_id.clone());
                                this.matrix.error = None;
                                cx.notify();
                            }))
                    })
                    .when(pending, |el| {
                        let annotation_id = item.id.clone();
                        let confirm_id = annotation_id.clone();
                        el.child(
                            div()
                                .flex()
                                .flex_col()
                                .gap(chrome.geo(SPACE_8))
                                .on_key_down(cx.listener(move |this, event: &KeyDownEvent, _, cx| {
                                    let modifiers = &event.keystroke.modifiers;
                                    let plain = !modifiers.platform && !modifiers.control && !modifiers.shift && !modifiers.alt;
                                    if !plain {
                                        return;
                                    }
                                    if event.keystroke.key == "escape" {
                                        this.matrix.pending = None;
                                        cx.stop_propagation();
                                        cx.notify();
                                    } else if event.keystroke.key == "enter" {
                                        this.add_to_matrix(annotation_id.clone(), cx);
                                        cx.stop_propagation();
                                    }
                                }))
                                .child(gpui_kit::component::input::Input::new(&self.matrix.column).small())
                                .child(
                                    action_button(SharedString::from(format!("paper-matrix-confirm-{confirm_id}")), self.t("paper.matrix.add"), ActionKind::Primary, chrome, cx)
                                        .disabled(self.matrix.adding || self.matrix.column.read(cx).value().trim().is_empty())
                                        .on_click(cx.listener(move |this, _, _, cx| this.add_to_matrix(confirm_id.clone(), cx))),
                                )
                                .when_some(self.matrix.error.clone(), |el, error| el.child(div().text_color(chrome.palette.text_muted).child(error))),
                        )
                    })
            }))
            .into_any_element()
    }
}
