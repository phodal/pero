//! Fetch the bounded native article, retaining the previous window on failure.
use super::{Context, PaperWorkspace};
use crate::paper_workspace::{html_article::parse_html_layout, model::html_document_path};

impl PaperWorkspace {
    pub(super) fn load_html_article(&mut self, document_id: String, skip: usize, cx: &mut Context<Self>) {
        if self.html.article_busy { return; }
        let Some(path) = html_document_path(&document_id) else { return };
        let generation = self.html.generation;
        let paper_id = self.html.paper_id.clone();
        self.html.article_busy = true;
        self.html.article_error = None;
        if skip == 0 {
            self.html.article.clear();
            self.html.article_truncated = false;
        }
        let apps = crate::native::apps();
        cx.spawn(async move |this, cx| {
            let loaded = cx.background_executor().spawn(async move {
                let bytes = apps.app_api("paper-agent", "GET", &path, Vec::new()).map_err(|error| error.to_string())?;
                parse_html_layout(&bytes, skip)
            }).await;
            let _ = this.update(cx, |this, cx| {
                if this.html.generation != generation || this.html.paper_id != paper_id || this.html.document_id != document_id { return; }
                this.html.article_busy = false;
                match loaded {
                    Ok(article) => {
                        if skip == 0 {
                            this.html.article = article.blocks;
                        } else if this.html.article.len() == skip {
                            this.html.article.extend(article.blocks);
                        }
                        this.html.article_truncated = article.truncated;
                        this.html.source_url = article.source_url;
                        this.html.partial = article.partial;
                        this.remember_anchors();
                        this.compose_html_page(cx);
                    }
                    Err(error) => this.html.article_error = Some((skip, error)),
                }
                cx.notify();
            });
        }).detach();
        cx.notify();
    }
}
