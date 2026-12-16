//! A visible Paper evidence review tray owns the bottom band.
//! The floating composer yields that space; an explicitly docked chat stays.
use crate::app::Workbench;
use crate::layout::WorkspaceLayout;

impl Workbench {
    pub(super) fn yield_floating_composer_to_paper_review(&self, layout: &mut WorkspaceLayout, cx: &gpui_kit::App) {
        #[cfg(all(feature = "native", not(target_family = "wasm")))]
        {
            *layout = layout.yield_floating_composer(self.paper_review_tray_visible(cx));
        }
        #[cfg(not(all(feature = "native", not(target_family = "wasm"))))]
        {
            let _ = (layout, cx);
        }
    }

    #[cfg(all(feature = "native", not(target_family = "wasm")))]
    fn paper_review_tray_visible(&self, cx: &gpui_kit::App) -> bool {
        use crate::workspace::WorkspaceItem;
        matches!(self.navigation.current(), Some(WorkspaceItem::App { name, panel }) if name == "paper-agent" && panel == "main")
            && self
                .native_app_pages
                .get(&("paper-agent".into(), "main".into()))
                .and_then(|page| page.view.read(cx).paper_entity())
                .is_some_and(|paper| paper.read(cx).fisher_review_visible())
    }
}
