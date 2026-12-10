use super::Impact;
use crate::app::Workbench;
use gpui_kit::{
    component::{
        Disableable,
        input::{Input, InputState},
    },
    prelude::*,
    *,
};
use pero_contracts::HostEvent;
use pero_theme::{ActionKind, Chrome, action_button, settings_input};
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};

#[derive(Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
struct FindingPage {
    entry_id: String,
    findings: Vec<Finding>,
    truncated: bool,
}

#[derive(Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
struct Finding {
    id: String,
    revision: u64,
    title: String,
    claim: String,
    limitations: String,
    source: Value,
    reviews: Vec<Review>,
    reviews_truncated: bool,
}

#[derive(Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
struct Review {
    actor: String,
    decision: String,
    reason: String,
    created_at: String,
}

#[derive(Deserialize)]
struct Book {
    id: String,
    revision: u64,
    title: String,
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Action {
    List,
    Entry,
    Save,
    Review,
}

impl Action {
    fn key(self) -> &'static str {
        match self {
            Self::List => "list",
            Self::Entry => "entry",
            Self::Save => "save",
            Self::Review => "review",
        }
    }
    fn writes(self) -> bool {
        matches!(self, Self::Save | Self::Review)
    }
}

pub(super) struct NotebookImpact {
    key: (String, String),
    page: Option<FindingPage>,
    book: Option<Book>,
    claim: Entity<InputState>,
    limitations: Entity<InputState>,
    reason: Entity<InputState>,
    reviewing: Option<(String, u64)>,
    pending: Option<(String, Action)>,
    retry: Option<(Action, Value)>,
    failed: bool,
}

impl Workbench {
    pub(super) fn toggle_impact_notebook(
        &mut self,
        key: (String, String),
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let claim_label = self.t("research.impact.finding_claim");
        let limitations_label = self.t("campaign.limitations");
        let reason_label = self.t("research.impact.review_reason");
        let view = &mut self.research.dataset_impacts;
        if view.notebook.as_ref().is_some_and(|draft| draft.key == key) {
            view.notebook = None;
            cx.notify();
            return;
        }
        view.notebook = Some(NotebookImpact {
            key,
            page: None,
            book: None,
            claim: cx.new(|cx| InputState::new(window, cx).placeholder(claim_label)),
            limitations: cx.new(|cx| InputState::new(window, cx).placeholder(limitations_label)),
            reason: cx.new(|cx| InputState::new(window, cx).placeholder(reason_label)),
            reviewing: None,
            pending: None,
            retry: None,
            failed: false,
        });
        self.load_impact_findings(cx);
    }

    fn request_impact_notebook(&mut self, op: Action, data: Value, cx: &mut Context<Self>) {
        let Some(target) = self.shared_web_source_target(cx) else {
            return;
        };
        let view = &mut self.research.dataset_impacts;
        if view.target.as_ref() != Some(&target) {
            return;
        }
        let Some(draft) = view.notebook.as_mut() else {
            return;
        };
        if draft.pending.is_some() {
            return;
        }
        let id = uuid::Uuid::new_v4().to_string();
        draft.pending = Some((id.clone(), op));
        draft.failed = false;
        if op.writes() {
            draft.retry = Some((op, data.clone()));
        }
        self.command(
            json!({"method":"shared_project_dataset_impacts","request_id":id,"request":target,
            "notebook":{"op":op.key(),"payload":data}}),
            cx,
        );
        cx.notify();
    }

    fn load_impact_findings(&mut self, cx: &mut Context<Self>) {
        if let Some(draft) = &self.research.dataset_impacts.notebook {
            self.request_impact_notebook(
                Action::List,
                json!({"dataset":draft.key.0,"version":draft.key.1}),
                cx,
            );
        }
    }

    pub(super) fn receive_impact_notebook(
        &mut self,
        event: &HostEvent,
        cx: &mut Context<Self>,
    ) -> bool {
        let target = self.shared_web_source_target(cx);
        let view = &mut self.research.dataset_impacts;
        let Some(draft) = view.notebook.as_mut() else {
            return false;
        };
        let Some((id, op)) = &draft.pending else {
            return false;
        };
        if event.request_id.as_ref() != Some(id) {
            return false;
        }
        if view.target != target || target.is_none() || view.page.is_none() {
            view.notebook = None;
            return true;
        }
        let op = *op;
        draft.pending = None;
        if event.data["ok"] != true {
            match event.data["failure"].as_str() {
                Some("denied") => {
                    view.pending = None;
                    view.clear_evidence();
                }
                Some("retryable") => draft.failed = true,
                _ => {
                    draft.page = None;
                    draft.book = None;
                    draft.reviewing = None;
                    draft.retry = None;
                    draft.failed = true;
                }
            }
            cx.notify();
            return true;
        }
        let value = &event.data["value"];
        match op {
            Action::List => {
                draft.page = serde_json::from_value(value.clone()).ok();
                draft.failed = draft.page.is_none();
            }
            Action::Entry => {
                draft.book = serde_json::from_value::<Book>(value.clone())
                    .ok()
                    .filter(|book| {
                        draft
                            .page
                            .as_ref()
                            .is_some_and(|page| page.entry_id == book.id)
                    });
                draft.failed = draft.book.is_none();
            }
            Action::Save | Action::Review => {
                draft.book = None;
                draft.reviewing = None;
                draft.retry = None;
                self.load_impact_findings(cx);
            }
        }
        cx.notify();
        true
    }

    #[cfg(target_family = "wasm")]
    pub(super) fn impact_notebook_snapshot(&self) -> Value {
        self.research.dataset_impacts.notebook.as_ref()
            .map(|draft| json!({"page":draft.page,"failed":draft.failed,"pending":draft.pending.is_some()}))
            .unwrap_or(Value::Null)
    }

    pub(super) fn impact_notebook_panel(&self, item: &Impact, cx: &Context<Self>) -> AnyElement {
        let Some(draft) = self
            .research
            .dataset_impacts
            .notebook
            .as_ref()
            .filter(|draft| draft.key.0 == item.dataset && draft.key.1 == item.to.version)
        else {
            return div().into_any_element();
        };
        let chrome = Chrome::from_app(cx);
        let busy = draft.pending.is_some();
        let mut el = div().flex().flex_col().gap(px(8.)).min_w_0();
        if draft.failed {
            el = el
                .child(self.t("research.impact.notebook_unavailable"))
                .child(
                    action_button(
                        "impact-notebook-retry",
                        self.t("research.retry"),
                        ActionKind::Ghost,
                        chrome,
                        cx,
                    )
                    .disabled(busy)
                    .on_click(cx.listener(|this, _, _, cx| {
                        if let Some((op, payload)) = this
                            .research
                            .dataset_impacts
                            .notebook
                            .as_ref()
                            .and_then(|desk| desk.retry.clone())
                        {
                            this.request_impact_notebook(op, payload, cx);
                        } else {
                            this.load_impact_findings(cx);
                        }
                    })),
                );
        }
        if busy {
            el = el.child(self.t("research.impact.notebook_loading"));
        }
        let Some(page) = &draft.page else {
            return el.into_any_element();
        };
        if page.findings.is_empty() {
            el = el.child(self.t("research.impact.notebook_empty"));
        } else if page.truncated {
            el = el.child(self.t("research.impact.notebook_truncated"));
        }
        for (index, item) in page.findings.iter().enumerate() {
            let selected = draft
                .reviewing
                .as_ref()
                .is_some_and(|(id, rev)| id == &item.id && rev == &item.revision);
            let identity = (item.id.clone(), item.revision);
            let reference = json!({"entryId":page.entry_id,"revision":item.revision,"findingId":item.id,"source":item.source,"reviews":item.reviews}).to_string();
            el = el.child(
                div()
                    .flex()
                    .flex_col()
                    .gap(px(4.))
                    .child(format!("{} · r{}", item.title, item.revision))
                    .child(div().text_sm().child(item.claim.clone()))
                    .when(!item.limitations.is_empty(), |el| {
                        el.child(div().text_sm().child(item.limitations.clone()))
                    })
                    .children(item.reviews.iter().map(|review| {
                        let label = self.t(if review.decision == "dismissed" {
                            "research.impact.dismissed"
                        } else {
                            "research.impact.reviewed"
                        });
                        let actor = review
                            .actor
                            .strip_prefix("client_")
                            .unwrap_or(&review.actor);
                        let actor: String = actor.chars().take(8).collect();
                        let date = review.created_at.get(..10).unwrap_or(&review.created_at);
                        div()
                            .flex()
                            .flex_col()
                            .gap(px(2.))
                            .text_sm()
                            .child(
                                div()
                                    .text_color(chrome.palette.text_muted)
                                    .child(format!("{label} · {actor} · {date}")),
                            )
                            .child(review.reason.clone())
                    }))
                    .child(
                        action_button(
                            ("dataset-finding-copy", index),
                            self.t("research.impact.copy_finding"),
                            ActionKind::Ghost,
                            chrome,
                            cx,
                        )
                        .on_click(move |_, _, cx| {
                            cx.write_to_clipboard(ClipboardItem::new_string(reference.clone()))
                        }),
                    )
                    .when(item.reviews_truncated, |el| {
                        el.child(self.t("research.impact.review_truncated"))
                    })
                    .child(
                        action_button(
                            ("dataset-finding-review", index),
                            self.t("research.impact.review_finding"),
                            ActionKind::Ghost,
                            chrome,
                            cx,
                        )
                        .disabled(busy || draft.retry.is_some())
                        .relative()
                        .child(
                            self.view_bounds
                                .projects
                                .probe(format!("dataset-finding:review:{index}")),
                        )
                        .on_click(cx.listener(
                            move |this, _, window, cx| {
                                if let Some(draft) = this.research.dataset_impacts.notebook.as_mut()
                                {
                                    draft.reviewing = Some(identity.clone());
                                    draft
                                        .reason
                                        .update(cx, |field, cx| field.set_value("", window, cx));
                                    cx.notify();
                                }
                            },
                        )),
                    )
                    .when(selected, |el| {
                        let controls = [
                            ("reviewed", "research.impact.record_review"),
                            ("dismissed", "research.impact.record_dismiss"),
                        ]
                        .into_iter()
                        .map(|(decision, label)| {
                            action_button(
                                format!("impact-review-{decision}"),
                                self.t(label),
                                ActionKind::Ghost,
                                chrome,
                                cx,
                            )
                            .disabled(busy || draft.retry.is_some())
                            .relative()
                            .child(
                                self.view_bounds
                                    .projects
                                    .probe(format!("dataset-finding:{decision}")),
                            )
                            .on_click(cx.listener(
                                move |this, _, _, cx| {
                                    this.record_impact_finding_review(decision, cx)
                                },
                            ))
                        });
                        el.child(
                            div()
                                .relative()
                                .child(
                                    self.view_bounds
                                        .projects
                                        .probe("dataset-finding:reason".into()),
                                )
                                .child(
                                    settings_input(Input::new(&draft.reason), chrome, cx)
                                        .aria_label(self.t("research.impact.review_reason"))
                                        .disabled(busy || draft.retry.is_some()),
                                ),
                        )
                        .child(div().flex().flex_wrap().gap(px(4.)).children(controls))
                    }),
            );
        }
        if let Some(book) = &draft.book {
            let dataset_run =
                json!({"dataset":item.dataset,"version":item.from.version,"run":item.affected_run});
            el = el
                .child(format!("{} · r{}", book.title, book.revision))
                .child(
                    div()
                        .relative()
                        .child(
                            self.view_bounds
                                .projects
                                .probe("dataset-finding:claim".into()),
                        )
                        .child(
                            settings_input(Input::new(&draft.claim), chrome, cx)
                                .aria_label(self.t("research.impact.finding_claim"))
                                .disabled(busy || draft.retry.is_some()),
                        ),
                )
                .child(
                    div()
                        .relative()
                        .child(
                            self.view_bounds
                                .projects
                                .probe("dataset-finding:limitations".into()),
                        )
                        .child(
                            settings_input(Input::new(&draft.limitations), chrome, cx)
                                .aria_label(self.t("campaign.limitations"))
                                .disabled(busy || draft.retry.is_some()),
                        ),
                )
                .child(
                    action_button(
                        "impact-save-finding",
                        self.t("research.impact.save_finding"),
                        ActionKind::Primary,
                        chrome,
                        cx,
                    )
                    .disabled(busy || draft.retry.is_some())
                    .relative()
                    .child(
                        self.view_bounds
                            .projects
                            .probe("dataset-finding:save".into()),
                    )
                    .on_click(cx.listener(move |this, _, _, cx| {
                        this.save_impact_finding(dataset_run.clone(), cx)
                    })),
                );
        } else if item.run_status == "succeeded" && !draft.failed {
            el = el.child(
                action_button(
                    "impact-prepare-finding",
                    self.t("research.impact.add_finding"),
                    ActionKind::Ghost,
                    chrome,
                    cx,
                )
                .disabled(busy || draft.retry.is_some())
                .relative()
                .child(
                    self.view_bounds
                        .projects
                        .probe("dataset-finding:add".into()),
                )
                .on_click(cx.listener(|this, _, _, cx| {
                    this.request_impact_notebook(Action::Entry, json!({}), cx)
                })),
            );
        }
        el.into_any_element()
    }

    fn save_impact_finding(&mut self, dataset_run: Value, cx: &mut Context<Self>) {
        let Some(draft) = &mut self.research.dataset_impacts.notebook else {
            return;
        };
        let Some(book) = &draft.book else { return };
        let claim = draft.claim.read(cx).value().trim().to_owned();
        let limitations = draft.limitations.read(cx).value().trim().to_owned();
        if claim.is_empty() || claim.chars().count() > 4000 || limitations.chars().count() > 4000 {
            draft.failed = true;
            cx.notify();
            return;
        }
        let payload = json!({"expectedEntry":book.id,"baseRevision":book.revision,"claim":claim,"limitations":limitations,
            "requestId":uuid::Uuid::new_v4().to_string(),"datasetRun":dataset_run});
        self.request_impact_notebook(Action::Save, payload, cx);
    }

    fn record_impact_finding_review(&mut self, decision: &str, cx: &mut Context<Self>) {
        let Some(draft) = &mut self.research.dataset_impacts.notebook else {
            return;
        };
        let Some(page) = &draft.page else { return };
        let Some((id, revision)) = &draft.reviewing else {
            return;
        };
        let reason = draft.reason.read(cx).value().trim().to_owned();
        if reason.is_empty() || reason.chars().count() > 1000 {
            draft.failed = true;
            cx.notify();
            return;
        }
        let payload = json!({"dataset":draft.key.0,"version":draft.key.1,"review":{
            "expectedEntry":page.entry_id,"id":id,"revision":revision,"decision":decision,"reason":reason,"requestId":uuid::Uuid::new_v4().to_string()
        }});
        self.request_impact_notebook(Action::Review, payload, cx);
    }
}
