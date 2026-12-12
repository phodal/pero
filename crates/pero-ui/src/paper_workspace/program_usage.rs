//! A saved plan lists every execution allowance, including bytes and unreported runtime counts.
use super::super::model::{plan_allowance, plan_amount, PlanCount, ProgramDetail};
use super::PaperWorkspace;

impl PaperWorkspace {
    pub(super) fn allowance_text(&self, detail: &ProgramDetail) -> String {
        let started = self.programs.run_status.is_some() || detail.rounds > 0 || !detail.stop_reason.is_empty();
        plan_allowance(detail, started)
            .into_iter()
            .map(|line| {
                let label = self.t(line.label_key);
                let limit = plan_amount(line.limit, line.mebibytes);
                match line.count {
                    PlanCount::Limit => format!("{label} {limit}"),
                    PlanCount::Used(used) => format!("{label} {} / {limit}", plan_amount(used, line.mebibytes)),
                    PlanCount::Unknown => format!("{label} {} / {limit}", self.t("paper.program.usage.unknown")),
                }
            })
            .collect::<Vec<_>>()
            .join("\n")
    }
}
