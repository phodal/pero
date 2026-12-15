//! The formatted official HTML page. A failed fetch stays visible and can be retried.
use super::{Context, PaperWorkspace};
use crate::paper_workspace::{html_page::html_original_path, html_source::official_page};

impl PaperWorkspace {
    pub(super) fn load_html_page(&mut self, document_id: String, cx: &mut Context<Self>) {
        if self.html.page_busy {
            return;
        }
        let Some(path) = html_original_path(&document_id) else { return };
        let generation = self.html.generation;
        let paper_id = self.html.paper_id.clone();
        self.html.page_busy = true;
        self.html.page_error = None;
        self.html.page_html = None;
        self.html.page_view = None;
        self.html.page_outline.clear();
        self.html.page_selection = None;
        let apps = crate::native::apps();
        cx.spawn(async move |this, cx| {
            let loaded = cx.background_executor().spawn(async move {
                let bytes = apps.app_api("paper-agent", "GET", &path, Vec::new()).map_err(|error| error.to_string())?;
                official_page(&bytes)
            }).await;
            let _ = this.update(cx, |this, cx| {
                if this.html.generation != generation || this.html.paper_id != paper_id || this.html.document_id != document_id {
                    return;
                }
                this.html.page_busy = false;
                match loaded {
                    Ok(raw) => {
                        this.html.page_error = None;
                        this.html.page_raw = Some(raw);
                        this.compose_html_page(cx);
                    }
                    Err(error) => this.html.page_error = Some(error),
                }
                cx.notify();
            });
        })
        .detach();
    }
}
