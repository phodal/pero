//! Hugging Face thumbnails returned with a literature result.
use super::super::model::{accept_thumbnail, thumbnail_path};
use super::PaperWorkspace;
use gpui_kit::prelude::*;

impl PaperWorkspace {
    pub(super) fn load_thumbnail(&mut self, id: String, cx: &mut Context<Self>) {
        if self.literature_thumbs.contains_key(&id) || self.literature_thumb_busy.contains(&id) {
            return;
        }
        let Some(path) = thumbnail_path(&id) else {
            return;
        };
        self.literature_thumb_busy.insert(id.clone());
        let apps = crate::native::apps();
        cx.spawn(async move |this, cx| {
            let loaded = cx
                .background_executor()
                .spawn(async move {
                    let bytes = apps.app_api("paper-agent", "GET", &path, Vec::new()).ok()?;
                    accept_thumbnail(&bytes).then_some(bytes)
                })
                .await;
            let _ = this.update(cx, |this, cx| {
                this.literature_thumb_busy.remove(&id);
                this.literature_thumbs.insert(id, loaded);
                cx.notify();
            });
        })
        .detach();
    }
}
