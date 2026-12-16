//! Native Paper's nested destinations in the existing Workbench sidebar.
use crate::app::Workbench;
use gpui_kit::{prelude::*, *};

impl Workbench {
    #[cfg(not(all(feature = "native", not(target_family = "wasm"))))]
    pub(super) fn paper_sidebar_shortcut(&self, _: &str, _: &mut Context<Self>) -> (Option<bool>, Vec<AnyElement>) {
        (None, Vec::new())
    }

    #[cfg(all(feature = "native", not(target_family = "wasm")))]
    pub(super) fn paper_sidebar_shortcut(&self, app: &str, cx: &mut Context<Self>) -> (Option<bool>, Vec<AnyElement>) {
        use crate::paper_workspace::PaperDestination;
        use gpui_kit::component::Icon;
        use pero_chat_ui::assets::UiIcon;
        if app != "paper-agent" || self.sidebar_collapsed {
            return (None, Vec::new());
        }
        let Some(paper) = self.active_native_paper(cx) else { return (None, Vec::new()); };
        if self.apps.paper_destinations_collapsed {
            return (Some(false), Vec::new());
        }
        let items = paper.read(cx).sidebar_items();
        let chrome = self.ui(cx).chrome();
        let mut rows = Vec::with_capacity(items.len() + 1);
        let mut collections_heading = false;
        for item in items {
            let (id, icon) = match &item.destination {
                PaperDestination::Library => ("paper-sidebar-library".into(), UiIcon::BookOpenText),
                PaperDestination::Discover => ("paper-sidebar-discover".into(), UiIcon::Search),
                PaperDestination::Results => ("paper-sidebar-results".into(), UiIcon::File),
                PaperDestination::Programs => ("paper-sidebar-programs".into(), UiIcon::FlaskConical),
                PaperDestination::Bundle(key) => {
                    if !collections_heading {
                        rows.push(div().px(chrome.geo(pero_theme::SPACE_16)).pt(chrome.geo(pero_theme::SPACE_8))
                            .text_size(chrome.text(pero_theme::TYPE_CAPTION)).text_color(chrome.palette.text_muted)
                            .child(self.t("paper.nav.collections")).into_any_element());
                        collections_heading = true;
                    }
                    (format!("paper-sidebar-bundle:{key}"), UiIcon::Folder)
                }
            };
            let page = paper.downgrade();
            let destination = item.destination;
            let select = move |_: &ClickEvent, _: &mut Window, cx: &mut App| {
                let _ = page.update(cx, |page, cx| {
                    page.open_sidebar_destination(destination.clone(), cx)
                });
            };
            let lead = Icon::default().path(icon.path());
            let row = pero_theme::sidebar_row(id.clone(), item.title, None, None, item.selected,
                pero_theme::RowLevel::Sub, Some(lead.into_any_element()), chrome, cx, select);
            rows.push(div().relative().flex().w_full().justify_center().child(row)
                .child(self.view_bounds.sidebar.probe(id)).into_any_element());
        }
        (Some(true), rows)
    }

}
