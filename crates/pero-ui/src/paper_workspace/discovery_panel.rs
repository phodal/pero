//! Open discovery batch and choice UI.
use super::super::model::{author_line, grouped_count, is_identity, DiscoveryBatchView, DiscoveryChoice, DiscoveryWork, PaperLink};
use super::PaperWorkspace;
use gpui_kit::{component::{menu::{DropdownMenu, PopupMenuItem}, Disableable}, prelude::*, *};
use pero_theme::{
    ActionKind, Chrome, SPACE_8, SPACE_12, SPACE_16, TYPE_CAPTION, action_button, empty_state, list_row, list_surface,
    segmented_option, segmented_track,
};

impl PaperWorkspace {
    pub(super) fn exploration_history(&self, current: Option<&str>, cx: &mut Context<Self>) -> Option<AnyElement> {
        if self.library.discoveries.is_empty() {
            return None;
        }
        let current_id = current.map(str::to_string);
        let label = self
            .library
            .discoveries
            .iter()
            .find(|record| Some(record.id.as_str()) == current)
            .map(|record| {
                let mut label = record.title.clone();
                let relation = self.relation_label(&record.trailing);
                if !relation.is_empty() {
                    label.push_str(" / ");
                    label.push_str(&relation);
                }
                if record.page > 0 {
                    label.push_str(" / ");
                    label.push_str(&record.page.to_string());
                }
                label
            })
            .unwrap_or_else(|| self.t("paper.discover.choose_history").to_string());
        let choices = self
            .library
            .discoveries
            .iter()
            .map(|record| {
                let mut item = record.title.clone();
                let relation = self.relation_label(&record.trailing);
                if !relation.is_empty() {
                    item.push_str(" / ");
                    item.push_str(&relation);
                }
                if record.page > 0 {
                    item.push_str(" / ");
                    item.push_str(&record.page.to_string());
                }
                (record.id.clone(), item)
            })
            .collect::<Vec<_>>();
        let workspace = cx.entity().downgrade();
        let busy = self.literature_busy;
        let chrome = Chrome::from_app(cx);
        Some(
            div()
                .flex()
                .flex_col()
                .gap(chrome.geo(SPACE_8))
                .child(div().text_size(chrome.text(TYPE_CAPTION)).text_color(chrome.palette.text_muted).child(self.t("paper.discover.history").to_string()))
                .child(
                    action_button("paper-exploration-history", label, ActionKind::Ghost, chrome, cx)
                        .disabled(busy)
                        .dropdown_menu(move |menu, _, _| {
                            choices.clone().into_iter().fold(menu, |menu, (id, item)| {
                                let workspace = workspace.clone();
                                let selected = current_id.as_deref() == Some(id.as_str());
                                menu.item(PopupMenuItem::new(item).checked(selected).on_click(move |_, _, cx| {
                                    let _ = workspace.update(cx, |this, cx| this.open_discovery(id.clone(), cx));
                                }))
                            })
                        }),
                )
                .into_any_element(),
        )
    }

    pub(super) fn discovery_choices(&self, choice: DiscoveryChoice, cx: &mut Context<Self>) -> AnyElement {
        let history = self.exploration_history(None, cx);
        let chrome = Chrome::from_app(cx);
        let seed_id = choice.seed_id.clone();
        let relation = choice.relation.clone();
        div()
            .id("paper-discovery-choices")
            .flex()
            .flex_col()
            .flex_1()
            .min_h_0()
            .overflow_y_scroll()
            .px(chrome.geo(SPACE_12))
            .gap(chrome.geo(SPACE_8))
            .when_some(history, |el, history| el.child(history))
            .child(div().child(self.t("paper.discover.confirm").to_string()))
            .child(if choice.candidates.is_empty() {
                empty_state(self.t("paper.discover.no_match"), None, chrome).into_any_element()
            } else {
                list_surface(chrome)
                    .children(choice.candidates.iter().enumerate().map(|(index, work)| {
                        let work_id = work.id.clone();
                        let seed = seed_id.clone();
                        let relation = relation.clone();
                        let url = work.original().to_string();
                        let original = if url.is_empty() {
                            None
                        } else {
                            Some(
                                action_button(format!("paper-discovery-choice-original-{index}"), self.t("paper.source.url"), ActionKind::Ghost, chrome, cx)
                                    .on_click(cx.listener(move |_, _, _, cx| {
                                        cx.stop_propagation();
                                        cx.emit(PaperLink { url: url.clone() });
                                    }))
                                    .into_any_element(),
                            )
                        };
                        let year = work.year();
                        let authors = author_line(&work.authors, self.t("paper.authors.et_al"));
                        div()
                            .child(
                                list_row(("paper-discovery-choice", index), work.title.clone(), None, None, false, original, chrome)
                                    .cursor_pointer()
                                    .on_click(cx.listener(move |this, _, _, cx| this.start_discovery(seed.clone(), relation.clone(), 1, Some(work_id.clone()), cx))),
                            )
                            .when(!authors.is_empty() || !year.is_empty(), |row| {
                                let meta = if authors.is_empty() { year.clone() } else if year.is_empty() { authors.clone() } else { format!("{authors} · {year}") };
                                row.child(
                                    div()
                                        .px(chrome.geo(SPACE_12))
                                        .pb(chrome.geo(SPACE_8))
                                        .text_size(chrome.text(TYPE_CAPTION))
                                        .text_color(chrome.palette.text_muted)
                                        .child(meta),
                                )
                            })
                    }))
                    .into_any_element()
            })
            .into_any_element()
    }

    pub(super) fn discovery_works(&self, batch: DiscoveryBatchView, cx: &mut Context<Self>) -> AnyElement {
        let cards: Vec<AnyElement> = batch.works.iter().enumerate().map(|(index, work)| self.discovery_card(index, &batch, work, cx)).collect();
        let relations = self.discovery_relations(&batch.seed_id, batch.work_id.clone(), &batch.relation, cx);
        let pages = self.discovery_pages(&batch, cx);
        let history = self.exploration_history(Some(&batch.id), cx);
        let retrieval = self.discovery_retrieval(&batch, cx);
        let chrome = Chrome::from_app(cx);
        let mut actions = vec![action_button("paper-discovery-back", self.t("paper.discover.back"), ActionKind::Ghost, chrome, cx)
            .on_click(cx.listener(|this, _, _, cx| {
                this.discovery = None;
                cx.notify();
            }))
            .into_any_element()];
        if is_identity(&batch.seed_id) {
            let seed = batch.seed_id.clone();
            actions.push(
                action_button("paper-discovery-seed", self.t("paper.discover.seed"), ActionKind::Ghost, chrome, cx)
                    .disabled(self.literature_busy)
                    .on_click(cx.listener(move |this, _, _, cx| this.open_saved_paper(seed.clone(), cx)))
                    .into_any_element(),
            );
        }
        div()
            .id("paper-discovery-works")
            .flex()
            .flex_col()
            .flex_1()
            .min_h_0()
            .overflow_y_scroll()
            .px(chrome.geo(SPACE_12))
            .pb(chrome.geo(SPACE_16))
            .gap(chrome.geo(SPACE_8))
            .child(div().flex().flex_wrap().gap(chrome.geo(SPACE_8)).children(actions))
            .when(!batch.seed_title.is_empty(), |el| el.child(div().whitespace_normal().text_size(chrome.text(TYPE_CAPTION)).child(batch.seed_title.clone())))
            .child(retrieval)
            .when_some(history, |el, history| el.child(history))
            .child(relations)
            .child(if cards.is_empty() {
                empty_state(self.t("paper.discover.empty_works"), None, chrome).into_any_element()
            } else {
                list_surface(chrome).children(cards).into_any_element()
            })
            .child(pages)
            .into_any_element()
    }

    fn discovery_card(&self, index: usize, batch: &DiscoveryBatchView, work: &DiscoveryWork, cx: &mut Context<Self>) -> AnyElement {
        let chrome = Chrome::from_app(cx);
        let saved = self.library.favorites.iter().any(|favorite| favorite.work_id == work.id);
        let readable = work.readable();
        let busy = self.literature_busy;
        let year = work.year();
        let year_label = if year.is_empty() { self.t("paper.discover.date_unavailable").to_string() } else { year };
        let citations = match work.citations {
            Some(count) => self.t("paper.discover.citations").replace("{count}", &grouped_count(count)),
            None => self.t("paper.discover.citations_unavailable").to_string(),
        };
        let authors = work.authors.join(", ");
        let read_batch = batch.id.clone();
        let read_work = work.id.clone();
        let title = if readable {
            list_row(("paper-discovery-work", index), work.title.clone(), None, None, false, None, chrome)
                .cursor_pointer()
                .on_click(cx.listener(move |this, _, _, cx| this.read_discovery(read_batch.clone(), read_work.clone(), cx)))
                .into_any_element()
        } else {
            list_row(("paper-discovery-work", index), work.title.clone(), None, None, false, None, chrome).into_any_element()
        };
        let mut actions = Vec::new();
        let save_batch = batch.id.clone();
        let save_work = work.id.clone();
        let save_label = if saved { self.t("paper.favorite.saved") } else { self.t("paper.favorite.save") };
        actions.push(
            action_button(format!("paper-favorite-save-{index}"), save_label, ActionKind::Ghost, chrome, cx)
                .disabled(busy || saved)
                .on_click(cx.listener(move |this, _, _, cx| {
                    cx.stop_propagation();
                    this.save_favorite(save_batch.clone(), save_work.clone(), cx);
                }))
                .into_any_element(),
        );
        if readable && is_identity(&batch.seed_id) {
            let library_id = self
                .library
                .papers
                .iter()
                .find(|paper| paper.source == "openalex" && paper.source_id == work.id)
                .map(|paper| paper.id.clone());
            let included = library_id.as_ref().is_some_and(|id| self.selected.iter().any(|seed| seed == id));
            let mut scope: std::collections::BTreeSet<String> = self.selected.iter().cloned().collect();
            scope.insert(batch.seed_id.clone());
            scope.insert(library_id.clone().unwrap_or_else(|| work.id.clone()));
            let over_cap = scope.len() > 5;
            let compare_batch = batch.id.clone();
            let compare_work = work.id.clone();
            let compare_seed = batch.seed_id.clone();
            let compare_label = self.t(if included { "paper.discover.in_comparison" } else { "paper.discover.compare" });
            actions.push(
                action_button(format!("paper-discovery-compare-{index}"), compare_label, ActionKind::Ghost, chrome, cx)
                    .disabled(busy || included || over_cap)
                    .on_click(cx.listener(move |this, _, _, cx| {
                        cx.stop_propagation();
                        this.compare_favorite(compare_batch.clone(), compare_work.clone(), compare_seed.clone(), cx);
                    }))
                    .into_any_element(),
            );
        }
        let url = work.original().to_string();
        if !url.is_empty() {
            actions.push(
                action_button(format!("paper-discovery-original-{index}"), self.t("paper.source.url"), ActionKind::Ghost, chrome, cx)
                    .on_click(cx.listener(move |_, _, _, cx| {
                        cx.stop_propagation();
                        cx.emit(PaperLink { url: url.clone() });
                    }))
                    .into_any_element(),
            );
        }
        let abstract_text = if readable { work.abstract_text.clone() } else { self.t("paper.discover.no_abstract").to_string() };
        div()
            .flex()
            .flex_col()
            .gap(chrome.geo(SPACE_8))
            .pb(chrome.geo(SPACE_8))
            .child(title)
            .child(
                div()
                    .px(chrome.geo(SPACE_12))
                    .text_size(chrome.text(TYPE_CAPTION))
                    .text_color(chrome.palette.text_muted)
                    .child(format!("{year_label} · {citations}")),
            )
            .when(!authors.is_empty(), |card| {
                card.child(
                    div()
                        .px(chrome.geo(SPACE_12))
                        .text_size(chrome.text(TYPE_CAPTION))
                        .text_color(chrome.palette.text_muted)
                        .whitespace_normal()
                        .child(authors),
                )
            })
            .child(
                div()
                    .px(chrome.geo(SPACE_12))
                    .whitespace_normal()
                    .when(!readable, |text| text.text_color(chrome.palette.text_muted))
                    .child(abstract_text),
            )
            .child(div().flex().flex_wrap().gap(chrome.geo(SPACE_8)).px(chrome.geo(SPACE_12)).children(actions))
            .into_any_element()
    }

    fn discovery_retrieval(&self, batch: &DiscoveryBatchView, cx: &mut Context<Self>) -> AnyElement {
        let open = self.literature_retrieval_open;
        let mut summary = String::from("OpenAlex / ");
        summary.push_str(&self.relation_label(&batch.relation));
        summary.push_str(" / ");
        summary.push_str(&batch.page.to_string());
        let chrome = Chrome::from_app(cx);
        div()
            .flex()
            .flex_col()
            .gap(chrome.geo(SPACE_8))
            .child(
                action_button(
                    "paper-discovery-retrieval",
                    self.t("paper.discover.retrieval_details"),
                    if open { ActionKind::Primary } else { ActionKind::Ghost },
                    chrome,
                    cx,
                )
                .on_click(cx.listener(|this, _, _, cx| {
                    this.literature_retrieval_open = !this.literature_retrieval_open;
                    cx.notify();
                })),
            )
            .when(open, |el| {
                el.child(div().whitespace_normal().text_size(chrome.text(TYPE_CAPTION)).text_color(chrome.palette.text_muted).child(summary))
                    .when(!batch.work_title.is_empty(), |el| {
                        el.child(div().whitespace_normal().text_size(chrome.text(TYPE_CAPTION)).child(batch.work_title.clone()))
                    })
                    .when(!batch.fetched_at.is_empty(), |el| {
                        el.child(div().whitespace_normal().text_size(chrome.text(TYPE_CAPTION)).text_color(chrome.palette.text_muted).child(batch.fetched_at.clone()))
                    })
            })
            .into_any_element()
    }

    fn discovery_relations(&self, seed_id: &str, work_id: String, current: &str, cx: &mut Context<Self>) -> AnyElement {
        let chrome = Chrome::from_app(cx);
        let seed_id = seed_id.to_string();
        let work = (!work_id.is_empty()).then_some(work_id);
        segmented_track(chrome).children(["related", "references", "citing"].into_iter().enumerate().map(|(index, relation)| {
            let seed = seed_id.clone();
            let matched = work.clone();
            segmented_option(("paper-discovery-relation", index), self.relation_label(relation), current == relation, chrome, cx).on_click(cx.listener(move |this, _, _, cx| {
                this.start_discovery(seed.clone(), relation.to_string(), 1, matched.clone(), cx);
            }))
        })).into_any_element()
    }

    fn discovery_pages(&self, batch: &DiscoveryBatchView, cx: &mut Context<Self>) -> AnyElement {
        let chrome = Chrome::from_app(cx);
        let previous_seed = batch.seed_id.clone();
        let next_seed = batch.seed_id.clone();
        let previous_relation = batch.relation.clone();
        let next_relation = batch.relation.clone();
        let previous_work = (!batch.work_id.is_empty()).then(|| batch.work_id.clone());
        let next_work = previous_work.clone();
        let previous = batch.page.saturating_sub(1).max(1);
        let next = batch.page.saturating_add(1);
        let missing_seed = batch.seed_id.is_empty();
        div()
            .flex()
            .flex_row()
            .gap(chrome.geo(SPACE_8))
            .child(
                action_button("paper-discovery-previous", self.t("paper.program.previous"), ActionKind::Ghost, chrome, cx)
                    .disabled(self.literature_busy || batch.page <= 1 || missing_seed)
                    .on_click(cx.listener(move |this, _, _, cx| this.start_discovery(previous_seed.clone(), previous_relation.clone(), previous, previous_work.clone(), cx))),
            )
            .child(
                action_button("paper-discovery-next", self.t("paper.program.later"), ActionKind::Ghost, chrome, cx)
                    .disabled(self.literature_busy || !batch.has_more || missing_seed)
                    .on_click(cx.listener(move |this, _, _, cx| this.start_discovery(next_seed.clone(), next_relation.clone(), next, next_work.clone(), cx))),
            )
            .into_any_element()
    }

}
