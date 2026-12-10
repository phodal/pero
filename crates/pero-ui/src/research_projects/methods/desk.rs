//! Whether a method may run. Opening history never admits execution.

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum MethodEffect {
    ReadOnly,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum PendingStage {
    Preflight,
    Execution,
}

impl PendingStage {
    pub(crate) fn label(self) -> &'static str {
        match self {
            Self::Preflight => "method.checking",
            Self::Execution => "method.running",
        }
    }
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub(crate) struct MethodDesk {
    pub selected: Option<String>,
    pub proposal: String,
    pub ready: bool,
    pub gaps: Vec<String>,
    pub history: Option<String>,
    pub executions: u32,
    pub receipt: Option<String>,
    pub pending: Option<PendingStage>,
    pub preview: Vec<(String, String)>,
    pub preview_failed: bool,
    inflight: Option<(u32, String, String)>,
    completed: Option<(String, String, String)>,
    run_generation: u32,
    preview_generation: u32,
}

impl MethodDesk {
    pub(crate) fn select(&mut self, id: &str) {
        let changed = self.selected.as_deref() != Some(id);
        if !changed && self.history.is_none() {
            return;
        }
        if changed {
            self.proposal.clear();
            self.ready = false;
            self.gaps.clear();
            self.receipt = None;
        }
        self.selected = Some(id.to_string());
        self.history = None;
        self.preview.clear();
        self.preview_failed = false;
        self.preview_generation = self.preview_generation.wrapping_add(1);
        self.invalidate_run();
        self.restore_completed();
    }

    pub(crate) fn set_proposal(&mut self, value: &str) {
        if self.proposal == value && self.history.is_none() {
            return;
        }
        self.proposal = value.to_string();
        self.ready = false;
        self.gaps.clear();
        self.history = None;
        self.receipt = None;
        self.invalidate_run();
        self.restore_completed();
    }

    fn restore_completed(&mut self) {
        self.receipt = self
            .completed
            .as_ref()
            .filter(|(method, proposal, _)| {
                self.selected.as_deref() == Some(method) && self.proposal == *proposal
            })
            .map(|(_, _, receipt)| receipt.clone());
    }

    pub(crate) fn apply_preflight(&mut self, ready: bool, gaps: Vec<String>) {
        self.ready = ready;
        self.gaps = gaps;
        self.history = None;
    }

    /// Saved receipts only. This does not admit or execute a method.
    pub(crate) fn open_history(&mut self, id: &str) -> MethodEffect {
        self.history = Some(id.to_string());
        self.ready = false;
        self.receipt = None;
        self.invalidate_run();
        MethodEffect::ReadOnly
    }

    pub(crate) fn begin_preview(&mut self) -> u32 {
        self.preview_failed = false;
        self.preview_generation = self.preview_generation.wrapping_add(1);
        self.preview_generation
    }

    pub(crate) fn fail_preview(&mut self, token: u32) {
        if token != 0 && token == self.preview_generation {
            self.preview_failed = true;
        }
    }

    pub(crate) fn accept_preview(&mut self, token: u32, rows: Vec<(String, String)>) -> bool {
        if token == 0 || token != self.preview_generation {
            return false;
        }
        self.preview = rows;
        true
    }

    pub(crate) fn begin_run(&mut self, stage: PendingStage) -> u32 {
        self.pending = Some(stage);
        self.run_generation = self.run_generation.wrapping_add(1);
        self.inflight = Some((
            self.run_generation,
            self.selected.clone().unwrap_or_default(),
            self.proposal.clone(),
        ));
        self.run_generation
    }

    pub(crate) fn accept_preflight(&mut self, token: u32, ready: bool, gaps: Vec<String>) -> bool {
        if self.finish(token).is_none() || !self.current_run(token) {
            return false;
        }
        self.ready = ready;
        self.gaps = gaps;
        true
    }

    pub(crate) fn accept_run(&mut self, token: u32, receipt: String) -> bool {
        let Some((method, proposal)) = self.finish(token) else {
            return false;
        };
        if !self.current_run(token) {
            return false;
        }
        self.completed = Some((method, proposal, receipt.clone()));
        self.executions += 1;
        self.receipt = Some(receipt);
        self.ready = false;
        true
    }

    fn finish(&mut self, token: u32) -> Option<(String, String)> {
        if self.inflight.as_ref().is_none_or(|(id, _, _)| *id != token) {
            return None;
        }
        let (_, method, proposal) = self.inflight.take()?;
        self.pending = None;
        Some((method, proposal))
    }

    fn invalidate_run(&mut self) {
        self.run_generation = self.run_generation.wrapping_add(1);
    }

    fn current_run(&self, token: u32) -> bool {
        token != 0 && token == self.run_generation && self.history.is_none()
    }

    pub(crate) fn approve(&self) -> bool {
        self.history.is_none()
            && self.pending.is_none()
            && self.ready
            && self.selected.is_some()
            && !self.proposal.is_empty()
    }

    pub(crate) fn note_execution(&mut self, receipt: String) {
        if !self.approve() {
            return;
        }
        self.executions += 1;
        self.receipt = Some(receipt);
        self.ready = false;
    }
}

#[cfg(test)]
mod tests {
    use super::super::{cards, declared_action, history};
    use super::*;

    #[test]
    fn opening_history_blocks_execution() {
        let mut desk = MethodDesk::default();
        desk.select("pybamm-dfn-chen2020-v1");
        desk.set_proposal("c10-t298");
        desk.apply_preflight(true, Vec::new());
        assert!(desk.approve());
        assert_eq!(desk.open_history("pybamm-c05-c10"), MethodEffect::ReadOnly);
        assert!(!desk.approve());
        desk.note_execution("3.82371717328527 V".into());
        assert_eq!(desk.executions, 0);
        assert!(desk.receipt.is_none());
    }

    #[test]
    fn a_blocked_preflight_cannot_run() {
        let mut desk = MethodDesk::default();
        desk.select("pybamm-dfn-chen2020-v1");
        desk.set_proposal("c99-t999");
        desk.apply_preflight(false, vec!["input_rejected".into()]);
        assert!(!desk.approve());
        desk.note_execution("no".into());
        assert_eq!(desk.executions, 0);
    }

    #[test]
    fn approval_records_one_execution_until_the_next_preflight() {
        let mut desk = MethodDesk::default();
        desk.select("fisher-1936-table3-sepal-length-v1");
        desk.set_proposal("table");
        desk.apply_preflight(true, Vec::new());
        desk.note_execution("19.1434 cm^2".into());
        assert_eq!(desk.executions, 1);
        desk.note_execution("again".into());
        assert_eq!(desk.executions, 1);
        assert_eq!(desk.receipt.as_deref(), Some("19.1434 cm^2"));
        desk.apply_preflight(true, Vec::new());
        desk.note_execution("19.1434 cm^2".into());
        assert_eq!(desk.executions, 2);
    }

    #[test]
    fn a_new_input_clears_the_previous_approval() {
        let mut desk = MethodDesk::default();
        desk.select("pybamm-dfn-chen2020-v1");
        desk.set_proposal("c05-t298");
        desk.apply_preflight(true, Vec::new());
        desk.set_proposal("c10-t298");
        assert!(!desk.approve());
        desk.select("fisher-1936-table3-sepal-length-v1");
        assert!(desk.proposal.is_empty());
        assert!(desk.history.is_none());
    }

    #[test]
    fn a_late_run_after_history_does_not_execute() {
        let mut desk = MethodDesk::default();
        desk.select("pybamm-dfn-chen2020-v1");
        desk.set_proposal("c10-t298");
        desk.apply_preflight(true, Vec::new());
        let token = desk.begin_run(PendingStage::Execution);
        assert_eq!(desk.pending, Some(PendingStage::Execution));
        assert!(!desk.approve());
        assert_eq!(desk.open_history("pybamm-c05-c10"), MethodEffect::ReadOnly);
        assert_eq!(desk.pending, Some(PendingStage::Execution));
        assert!(!desk.accept_run(token, "3.8 V".into()));
        assert!(desk.pending.is_none());
        assert_eq!(desk.executions, 0);
        assert!(desk.receipt.is_none());
        desk.select("pybamm-dfn-chen2020-v1");
        assert!(desk.receipt.is_none());
    }

    #[test]
    fn reselecting_does_not_unlock_or_discard_an_active_run() {
        let mut desk = MethodDesk::default();
        desk.select("pybamm-dfn-chen2020-v1");
        desk.set_proposal("c10-t298");
        desk.apply_preflight(true, Vec::new());
        let token = desk.begin_run(PendingStage::Execution);
        desk.select("pybamm-dfn-chen2020-v1");
        assert!(desk.pending.is_some() && !desk.approve());
        assert!(desk.accept_run(token, "3.8 V".into()));
        assert_eq!(desk.executions, 1);
        assert_eq!(desk.receipt.as_deref(), Some("3.8 V"));
    }

    #[test]
    fn choosing_the_same_proposal_preserves_preflight_and_completed_receipt() {
        let mut desk = MethodDesk::default();
        desk.select("pybamm-dfn-chen2020-v1");
        desk.set_proposal("c10-t298");
        let token = desk.begin_run(PendingStage::Preflight);
        desk.set_proposal("c10-t298");
        assert_eq!(desk.pending, Some(PendingStage::Preflight));
        assert!(desk.accept_preflight(token, true, Vec::new()));
        assert!(desk.approve());

        let token = desk.begin_run(PendingStage::Execution);
        assert!(desk.accept_run(token, "first accepted receipt".into()));
        desk.apply_preflight(true, Vec::new());
        let token = desk.begin_run(PendingStage::Execution);
        desk.open_history("pybamm-c05-c10");
        desk.select("pybamm-dfn-chen2020-v1");
        assert!(!desk.accept_run(token, "stale receipt".into()));
        assert_eq!(desk.receipt.as_deref(), Some("first accepted receipt"));
        assert_eq!(desk.executions, 1);
    }

    #[test]
    fn preview_follows_the_current_method_only() {
        let mut desk = MethodDesk::default();
        desk.select("pybamm-dfn-chen2020-v1");
        let first = desk.begin_preview();
        desk.select("fisher-1936-table3-sepal-length-v1");
        desk.fail_preview(first);
        assert!(!desk.preview_failed);
        assert!(!desk.accept_preview(first, vec![("method.license".into(), "unknown".into())]));
        assert!(desk.preview.is_empty());
        let second = desk.begin_preview();
        assert!(desk.accept_preview(second, vec![("method.export".into(), "FAIL".into())]));
        assert_eq!(desk.preview.len(), 1);
    }

    #[test]
    fn catalog_keeps_both_methods_and_history_has_no_private_path() {
        let methods = cards()["methods"].as_array().expect("methods");
        let pybamm = methods
            .iter()
            .find(|card| card["id"] == "pybamm-dfn-chen2020-v1")
            .expect("pybamm");
        let fisher = methods
            .iter()
            .find(|card| card["id"] == "fisher-1936-table3-sepal-length-v1")
            .expect("fisher");
        assert_eq!(declared_action(pybamm), "new_input");
        assert_eq!(declared_action(fisher), "reanalyse");
        assert_eq!(pybamm["license"], "unknown");
        assert_eq!(fisher["license"], "unknown");
        assert!(
            fisher["applicability"]
                .as_array()
                .unwrap()
                .iter()
                .any(|item| item.as_str().unwrap().contains("Not a rerun"))
        );
        let text = history().to_string();
        for needle in [
            "/Users/",
            "/private/",
            "/home/",
            "/Volumes/",
            "elapsed_s",
            "hostname",
        ] {
            assert!(!text.contains(needle), "{needle}");
        }
        assert_eq!(history()["items"].as_array().map(Vec::len), Some(2));
    }
}
