//! The active project's Ontology destinations live in the native shell, not a second app rail.
use crate::app::Workbench;
use gpui_kit::{prelude::*, *};

impl Workbench {
    #[cfg(not(all(feature = "native", not(target_family = "wasm"))))]
    pub(super) fn ontology_sidebar_shortcut(&self, _: &mut Context<Self>) -> (Option<bool>, Vec<AnyElement>) {
        (None, Vec::new())
    }

    #[cfg(all(feature = "native", not(target_family = "wasm")))]
    pub(super) fn ontology_sidebar_shortcut(&self, cx: &mut Context<Self>) -> (Option<bool>, Vec<AnyElement>) {
        use crate::apps::OntologyView;
        use gpui_kit::component::Icon;
        if self.sidebar_collapsed { return (None, Vec::new()); }
        if self.apps.ontology_destinations_collapsed { return (Some(false), Vec::new()); }
        let chrome = self.ui(cx).chrome();
        let owner = cx.entity().downgrade();
        let rows = [
            (OntologyView::Object, "ontology-sidebar-object", "research.ontology.object", "icons/database.svg"),
            (OntologyView::Graph, "ontology-sidebar-graph", "research.ontology.graph", "icons/network.svg"),
            (OntologyView::Schema, "ontology-sidebar-schema", "research.ontology.schema", "icons/layout-grid.svg"),
        ].into_iter().map(|(destination, id, label, icon)| {
            let owner = owner.clone();
            let row = pero_theme::sidebar_row(id, self.t(label), None, None, self.apps.ontology_view == destination,
                pero_theme::RowLevel::Sub, Some(Icon::default().path(icon).into_any_element()), chrome, cx,
                move |_: &ClickEvent, _: &mut Window, cx: &mut App| {
                    let _ = owner.update(cx, |this, cx| this.set_native_ontology_view(destination, cx));
                });
            div().relative().flex().w_full().justify_center().child(row)
                .child(self.view_bounds.sidebar.probe(id.into())).into_any_element()
        }).collect();
        (Some(true), rows)
    }
}
