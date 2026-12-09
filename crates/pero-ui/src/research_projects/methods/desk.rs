//! Whether a method may run. Opening history never admits execution.

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum MethodEffect {
    ReadOnly,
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
}

impl MethodDesk {
    pub(crate) fn select(&mut self, id: &str) {
        if self.selected.as_deref() != Some(id) {
            self.proposal.clear();
            self.ready = false;
            self.gaps.clear();
            self.receipt = None;
        }
        self.selected = Some(id.to_string());
        self.history = None;
    }

    pub(crate) fn set_proposal(&mut self, value: &str) {
        self.proposal = value.to_string();
        self.ready = false;
        self.gaps.clear();
        self.history = None;
        self.receipt = None;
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
        MethodEffect::ReadOnly
    }

    pub(crate) fn approve(&self) -> bool {
        self.history.is_none() && self.ready && self.selected.is_some() && !self.proposal.is_empty()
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
