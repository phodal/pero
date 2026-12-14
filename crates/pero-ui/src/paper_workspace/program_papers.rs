//! Starting papers on a new plan. More than five saved papers can be filtered by title.
use gpui_kit::{component::{input::Input, Sizable}, prelude::*, *};
use pero_theme::{action_button, empty_state, list_row, list_surface, search_field, ActionKind, Chrome, SPACE_8};

use super::super::model::{program_paper_matches, toggle_selection, WorkspaceTab};
use super::PaperWorkspace;

impl PaperWorkspace {
    pub(super) fn program_paper_picker(&self, cx: &mut Context<Self>) -> AnyElement {
        if self.library.papers.is_empty() {
            let chrome = Chrome::from_app(cx);
            return empty_state(self.t("paper.program.no_papers"), Some(self.t("paper.program.no_papers_hint").into()), chrome)
                .child(action_button("paper-program-library", self.t("paper.program.library"), ActionKind::Ghost, chrome, cx).on_click(cx.listener(|this, _, _, cx| this.select_tab(WorkspaceTab::Library, cx))))
                .into_any_element();
        }
        let query = self.programs.paper_query.read(cx).value().to_string();
        let filter = self.library.papers.len() > 5;
        let chrome = Chrome::from_app(cx);
        let mut rows = Vec::new();
        for (index, paper) in self.library.papers.iter().enumerate() {
            if filter && !program_paper_matches(&paper.title, &query) {
                continue;
            }
            let id = paper.id.clone();
            let selected = self.programs.seeds.iter().any(|seed| seed == &paper.id);
            rows.push(
                list_row(("paper-program-seed", index), paper.title.clone(), None, None, selected, None, chrome)
                    .cursor_pointer()
                    .on_click(cx.listener(move |this, _, _, cx| {
                        if this.programs.saving { return; }
                        this.programs.seeds = toggle_selection(&this.programs.seeds, &id);
                        cx.notify();
                    }))
                    .into_any_element(),
            );
        }
        let unmatched = filter && rows.is_empty();
        div()
            .flex()
            .flex_col()
            .gap(chrome.geo(SPACE_8))
            .when(filter, |el| el.child(search_field(Input::new(&self.programs.paper_query).small().cleanable(true).disabled(self.programs.saving), chrome).w_full()))
            .when(unmatched, |el| el.child(div().text_color(chrome.palette.text_muted).child(self.t("paper.program.no_match").to_string())))
            .when(!rows.is_empty(), |el| el.child(list_surface(chrome).children(rows)))
            .into_any_element()
    }
}
