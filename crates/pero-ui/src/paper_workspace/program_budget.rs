//! The plan form keeps the same execution bounds the research form can adjust.
use gpui_kit::{component::*, prelude::*, *};
use pero_theme::{ActionKind, Chrome, SPACE_8, action_button};

use super::super::model::PlanBudget;
use super::PaperWorkspace;

struct BudgetStep {
    label: &'static str,
    value: u32,
    min: u32,
    max: u32,
    apply: fn(&mut PlanBudget, u32),
}

impl PaperWorkspace {
    pub(super) fn program_budget(&self, cx: &mut Context<Self>) -> AnyElement {
        let budget = self.programs.budget;
        let busy = self.programs.saving;
        let steps = [
            BudgetStep { label: "paper.program.usage.rounds", value: budget.rounds, min: 1, max: 32, apply: |budget, value| budget.rounds = value },
            BudgetStep { label: "paper.program.usage.searches", value: budget.searches, min: 1, max: 100, apply: |budget, value| budget.searches = value },
            BudgetStep { label: "paper.program.usage.reads", value: budget.reads, min: 1, max: 500, apply: |budget, value| budget.reads = value },
            BudgetStep { label: "paper.program.budget.models", value: budget.model_requests, min: 1, max: 500, apply: |budget, value| budget.model_requests = value },
            BudgetStep { label: "paper.program.budget.idle", value: budget.idle, min: 1, max: 10, apply: |budget, value| budget.idle = value },
            BudgetStep { label: "paper.program.budget.minutes", value: budget.minutes, min: 1, max: 240, apply: |budget, value| budget.minutes = value },
        ];
        let rows = self.programs.budget_open.then(|| steps.into_iter().enumerate().map(|(index, step)| budget_row(self, index, step, busy, cx)).collect::<Vec<_>>());
        let summary = format!(
            "{} {} · {} {} · {} {} · {} {} · {} {}",
            budget.rounds,
            self.t("paper.program.usage.rounds"),
            budget.searches,
            self.t("paper.program.usage.searches"),
            budget.reads,
            self.t("paper.program.usage.reads"),
            budget.model_requests,
            self.t("paper.program.budget.models"),
            budget.minutes,
            self.t("paper.program.budget.minutes"),
        );
        let chrome = Chrome::from_app(cx);
        div()
            .flex()
            .flex_col()
            .gap(chrome.geo(SPACE_8))
            .child(div().child(self.t("paper.program.limits").to_string()))
            .child(div().whitespace_normal().child(summary))
            .child(
                action_button("paper-program-budget", self.t("paper.program.adjust"), if self.programs.budget_open { ActionKind::Primary } else { ActionKind::Ghost }, chrome, cx)
                    .on_click(cx.listener(|this, _, _, cx| {
                        this.programs.budget_open = !this.programs.budget_open;
                        cx.notify();
                    })),
            )
            .when_some(rows, |el, rows| el.children(rows))
            .child(div().whitespace_normal().text_color(chrome.palette.text_muted).child(self.t("paper.program.fixed").to_string()))
            .into_any_element()
    }
}

fn budget_row(workspace: &PaperWorkspace, index: usize, step: BudgetStep, busy: bool, cx: &mut Context<PaperWorkspace>) -> AnyElement {
    let chrome = Chrome::from_app(cx);
    let lower = step.value.saturating_sub(1).max(step.min);
    let higher = (step.value + 1).min(step.max);
    let apply_lower = step.apply;
    let apply_higher = step.apply;
    div()
        .flex()
        .items_center()
        .gap(chrome.geo(SPACE_8))
        .child(div().flex_grow(1.).child(workspace.t(step.label).to_string()))
        .child(
            action_button(("paper-program-budget-less", index), "−", ActionKind::Ghost, chrome, cx)
                .disabled(busy || step.value <= step.min)
                .on_click(cx.listener(move |this, _, _, cx| {
                    apply_lower(&mut this.programs.budget, lower);
                    cx.notify();
                })),
        )
        .child(div().child(step.value.to_string()))
        .child(
            action_button(("paper-program-budget-more", index), "+", ActionKind::Ghost, chrome, cx)
                .disabled(busy || step.value >= step.max)
                .on_click(cx.listener(move |this, _, _, cx| {
                    apply_higher(&mut this.programs.budget, higher);
                    cx.notify();
                })),
        )
        .into_any_element()
}
