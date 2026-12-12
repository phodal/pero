//! Jump to a numbered page in the open PDF or TeX preview.
use super::super::model::pdf_jump_page;
use super::PaperWorkspace;
use gpui_kit::{component::*, prelude::*, *};
use pero_theme::{ActionKind, Chrome, SPACE_8, action_button};

impl PaperWorkspace {
    pub(super) fn jump_typed_page(&mut self, typed: &str, cx: &mut Context<Self>) {
        let count = u32::try_from(self.visible_pdf_pages()).unwrap_or(0);
        let Some(page) = pdf_jump_page(typed, count) else { return };
        self.show_pdf_page(page, cx);
    }

    pub(super) fn pdf_jump(&self, count: u32, cx: &mut Context<Self>) -> AnyElement {
        let chrome = Chrome::from_app(cx);
        let typed = self.page_input.read(cx).value().to_string();
        let ready = pdf_jump_page(&typed, count).is_some();
        div()
            .flex()
            .items_center()
            .gap(chrome.geo(SPACE_8))
            .child(div().w(px(72.)).child(gpui_kit::component::input::Input::new(&self.page_input).small()))
            .child(
                action_button("paper-pdf-jump", self.t("paper.pdf.jump"), ActionKind::Ghost, chrome, cx)
                    .disabled(!ready)
                    .on_click(cx.listener(|this, _, _, cx| {
                        let typed = this.page_input.read(cx).value().to_string();
                        this.jump_typed_page(&typed, cx);
                    })),
            )
            .into_any_element()
    }
}
