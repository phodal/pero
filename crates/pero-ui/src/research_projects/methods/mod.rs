//! Project method desk. Preflight, preview, and approval call the shared Python
//! gate off the UI thread. Opening a saved package is a pure read.
use crate::app::Workbench;
use gpui_kit::{component::Disableable, prelude::*, *};
use pero_theme::{
    ActionKind, Chrome, SPACE_8, action_button, empty_state, list_row, section_header,
    settings_rows, settings_status,
};
use serde_json::Value;
use std::sync::OnceLock;

mod desk;
pub(crate) use desk::MethodDesk;
use desk::PendingStage;

fn cards() -> &'static Value {
    static CARDS: OnceLock<Value> = OnceLock::new();
    CARDS.get_or_init(|| {
        serde_json::from_str(include_str!(
            "../../../../../scripts/science/research-method/catalog.json"
        ))
        .expect("method catalog")
    })
}

fn history() -> &'static Value {
    static HISTORY: OnceLock<Value> = OnceLock::new();
    HISTORY.get_or_init(|| {
        serde_json::from_str(include_str!(
            "../../../../../scripts/science/research-method/history.json"
        ))
        .expect("method history")
    })
}

fn declared_action(card: &Value) -> &'static str {
    if card["entrypoints"]["rerun"]["supported"].as_bool() == Some(true) {
        "new_input"
    } else {
        "reanalyse"
    }
}

fn field<'a>(value: &'a Value, key: &str) -> &'a str {
    value.get(key).and_then(Value::as_str).unwrap_or("")
}

fn gap_labels(value: &Value) -> Vec<String> {
    value["gaps"]
        .as_array()
        .map(|gaps| {
            gaps.iter()
                .map(|gap| {
                    let code = field(gap, "code");
                    let name = field(gap, "name");
                    if name.is_empty() {
                        code.to_string()
                    } else {
                        format!("{code} {name}")
                    }
                })
                .collect()
        })
        .unwrap_or_default()
}

fn receipt_text(value: &Value) -> String {
    if let Some(actual) = value.get("actual").filter(|item| item.is_number()) {
        return format!(
            "{actual} {} {} {} {}",
            field(value, "unit"),
            field(value, "result_verdict"),
            field(value, "paper_verdict"),
            field(value, "export"),
        );
    }
    let experiment = field(value, "experiment");
    let unit = field(value, "unit");
    match value.get("voltage_end_v") {
        Some(voltage) => format!(
            "{experiment} {voltage} {unit} {}",
            field(value, "termination")
        ),
        None => field(value, "experiment").to_string(),
    }
}

fn preview_rows(value: &Value) -> Vec<(String, String)> {
    let mut rows = vec![
        ("method.export".into(), field(value, "export").to_string()),
        (
            "method.files".into(),
            value["included"].as_u64().unwrap_or(0).to_string(),
        ),
    ];
    for item in value["files"].as_array().into_iter().flatten() {
        if field(item, "role") == "included" {
            rows.push(("method.included".into(), field(item, "path").into()));
        }
    }
    for path in string_list(value, "reference") {
        rows.push(("method.reference".into(), path));
    }
    for path in string_list(value, "reference_only") {
        rows.push(("method.restricted".into(), path));
    }
    for path in string_list(value, "missing") {
        rows.push(("method.blocked".into(), path));
    }
    rows
}

fn string_list(value: &Value, key: &str) -> Vec<String> {
    value[key]
        .as_array()
        .into_iter()
        .flatten()
        .filter_map(|item| item.as_str().map(str::to_string))
        .collect()
}

fn spawn_method(
    cx: &mut Context<Workbench>,
    args: Vec<String>,
    apply: impl FnOnce(&mut Workbench, Result<Value, String>) + Send + 'static,
) {
    cx.spawn(async move |this, cx| {
        let report = cx
            .background_executor()
            .spawn(async move { invoke(&args) })
            .await;
        let _ = this.update(cx, |this, cx| {
            apply(this, report);
            cx.notify();
        });
    })
    .detach();
}

#[cfg(not(target_family = "wasm"))]
fn method_cli() -> Option<std::path::PathBuf> {
    let compiled = std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("../../scripts/science/research-method");
    if compiled.join("cli.py").is_file() {
        return Some(compiled);
    }
    let mut dir = std::env::current_dir().ok()?;
    for _ in 0..8 {
        let candidate = dir.join("scripts/science/research-method");
        if candidate.join("cli.py").is_file() {
            return Some(candidate);
        }
        if !dir.pop() {
            break;
        }
    }
    None
}

#[cfg(not(target_family = "wasm"))]
fn invoke(args: &[String]) -> Result<Value, String> {
    let root = method_cli().ok_or_else(|| "unavailable".to_string())?;
    let python = std::env::var("PERO_RESEARCH_METHOD_PYTHON").unwrap_or_else(|_| "python3".into());
    let mut command = std::process::Command::new(&python);
    command.arg(root.join("cli.py")).args(args);
    if matches!(args.first().map(String::as_str), Some("run" | "preflight")) {
        command.arg("--python").arg(&python);
    }
    let output = command.output().map_err(|_| "unavailable".to_string())?;
    serde_json::from_slice(&output.stdout).map_err(|_| "unavailable".to_string())
}

#[cfg(target_family = "wasm")]
fn invoke(_args: &[String]) -> Result<Value, String> {
    Err("unavailable".into())
}

fn proposals(card: &Value) -> Vec<(String, String)> {
    let mut items = Vec::new();
    for input in card["inputs"].as_array().into_iter().flatten() {
        if field(input, "kind") == "enum" {
            for value in input["values"].as_array().into_iter().flatten() {
                if let Some(value) = value.as_str() {
                    items.push((value.to_string(), value.to_string()));
                }
            }
        } else if field(input, "kind") == "sha256" {
            items.push(("method.table".into(), "table".into()));
            items.push(("method.other".into(), "other".into()));
        }
    }
    items
}

impl Workbench {
    pub(crate) fn research_methods(&self, cx: &mut Context<Self>) -> AnyElement {
        let desk = self.research.methods.clone();
        let preflight = self.method_preflight_button(&desk, cx);
        let approve = self.method_approve_button(&desk, cx);
        let list = self.method_list(&desk, cx);
        let facts = self.method_facts(&desk, cx);
        let inputs = self.method_inputs(&desk, cx);
        let saved = self.method_history(&desk, cx);
        let chrome = Chrome::from_app(cx);
        div()
            .id("method-desk")
            .flex()
            .flex_col()
            .flex_shrink_0()
            .gap(chrome.geo(SPACE_8))
            .child(section_header(
                "method-heading",
                self.t("method.title"),
                [preflight, approve],
                chrome,
            ))
            .child(list)
            .children(facts)
            .children(inputs)
            .child(section_header(
                "method-history-heading",
                self.t("method.history"),
                [],
                chrome,
            ))
            .child(saved)
            .into_any_element()
    }

    fn method_preflight_button(&self, desk: &MethodDesk, cx: &mut Context<Self>) -> AnyElement {
        let chrome = Chrome::from_app(cx);
        let enabled = desk.selected.is_some()
            && !desk.proposal.is_empty()
            && desk.history.is_none()
            && desk.pending.is_none();
        action_button(
            "method-preflight",
            self.t("method.preflight"),
            ActionKind::Ghost,
            chrome,
            cx,
        )
        .disabled(!enabled)
        .relative()
        .child(self.view_bounds.projects.probe("method-preflight".into()))
        .on_click(cx.listener(|this, _, _, cx| {
            if this.research.methods.history.is_some() || this.research.methods.pending.is_some() {
                return;
            }
            let Some(id) = this.research.methods.selected.clone() else {
                return;
            };
            let input = this.research.methods.proposal.clone();
            if input.is_empty() {
                return;
            }
            let action = methods_action(&id);
            let token = this.research.methods.begin_run(PendingStage::Preflight);
            spawn_method(
                cx,
                vec![
                    "preflight".into(),
                    "--method".into(),
                    id,
                    "--action".into(),
                    action,
                    "--input".into(),
                    input,
                ],
                move |this, report| match report {
                    Ok(value) => {
                        this.research.methods.accept_preflight(
                            token,
                            value["ready"].as_bool().unwrap_or(false),
                            gap_labels(&value),
                        );
                    }
                    Err(_) => {
                        this.research.methods.accept_preflight(
                            token,
                            false,
                            vec!["unavailable".into()],
                        );
                    }
                },
            );
            cx.notify();
        }))
        .into_any_element()
    }

    fn method_approve_button(&self, desk: &MethodDesk, cx: &mut Context<Self>) -> AnyElement {
        let chrome = Chrome::from_app(cx);
        let enabled = desk.approve();
        action_button(
            "method-approve",
            self.t("method.approve"),
            ActionKind::Primary,
            chrome,
            cx,
        )
        .disabled(!enabled)
        .on_click(cx.listener(|this, _, _, cx| {
            if !this.research.methods.approve() {
                return;
            }
            let Some(id) = this.research.methods.selected.clone() else {
                return;
            };
            let input = this.research.methods.proposal.clone();
            let action = methods_action(&id);
            let token = this.research.methods.begin_run(PendingStage::Execution);
            spawn_method(
                cx,
                vec![
                    "run".into(),
                    "--method".into(),
                    id,
                    "--action".into(),
                    action,
                    "--input".into(),
                    input,
                ],
                move |this, report| match report {
                    Ok(value) if value["execute"].as_bool() == Some(true) => {
                        this.research
                            .methods
                            .accept_run(token, receipt_text(&value));
                    }
                    Ok(value) => {
                        this.research
                            .methods
                            .accept_preflight(token, false, gap_labels(&value));
                    }
                    Err(_) => {
                        this.research.methods.accept_preflight(
                            token,
                            false,
                            vec!["unavailable".into()],
                        );
                    }
                },
            );
            cx.notify();
        }))
        .into_any_element()
    }

    fn method_list(&self, desk: &MethodDesk, cx: &mut Context<Self>) -> AnyElement {
        let chrome = Chrome::from_app(cx);
        let selected = desk.selected.clone();
        let rows = method_cards().iter().enumerate().map(|(index, card)| {
            let id = field(card, "id");
            let mut row = list_row(
                format!("method-row-{id}"),
                field(card, "name"),
                None,
                Some(field(card, "version").to_string().into()),
                selected.as_deref() == Some(id),
                None,
                chrome,
            )
            .on_click(cx.listener(move |this, _, _, cx| {
                this.research.methods.select(id);
                let token = this.research.methods.begin_preview();
                let method_id = id.to_string();
                spawn_method(
                    cx,
                    vec!["preview".into(), "--method".into(), method_id],
                    move |this, report| match report {
                        Ok(value) if value["files"].is_array() => {
                            this.research
                                .methods
                                .accept_preview(token, preview_rows(&value));
                        }
                        _ => this.research.methods.fail_preview(token),
                    },
                );
                cx.notify();
            }));
            if index == 0 {
                row = row
                    .relative()
                    .child(self.view_bounds.projects.probe("method-row".into()));
            }
            row.into_any_element()
        });
        settings_rows(rows, chrome).into_any_element()
    }

    fn method_facts(&self, desk: &MethodDesk, cx: &mut Context<Self>) -> Option<AnyElement> {
        let chrome = Chrome::from_app(cx);
        let card = method_cards()
            .iter()
            .find(|card| desk.selected.as_deref() == Some(field(card, "id")))?;
        let mut facts = vec![
            settings_status(self.t("method.version"), field(card, "version"), chrome)
                .into_any_element(),
            settings_status(self.t("method.license"), field(card, "license"), chrome)
                .into_any_element(),
            settings_status(
                self.t("method.checker"),
                format!(
                    "{} {}",
                    field(&card["checker"], "id"),
                    field(&card["checker"], "version")
                ),
                chrome,
            )
            .into_any_element(),
            settings_status(
                self.t("method.budget"),
                field(&card["resources"], "budget"),
                chrome,
            )
            .into_any_element(),
            settings_status(self.t("method.action"), declared_action(card), chrome)
                .into_any_element(),
        ];
        if desk.history.is_none() {
            if desk.preview_failed {
                facts.push(
                    settings_status(
                        self.t("method.files"),
                        self.t("method.preview_retry"),
                        chrome,
                    )
                    .into_any_element(),
                );
            }
            for (key, value) in &desk.preview {
                facts.push(settings_status(self.t(key), value.clone(), chrome).into_any_element());
            }
        }
        for item in card["applicability"]
            .as_array()
            .into_iter()
            .flatten()
            .filter_map(Value::as_str)
        {
            facts.push(
                settings_status(self.t("method.applicability"), item, chrome).into_any_element(),
            );
        }
        if let Some(stage) = desk.pending {
            facts.push(
                settings_status(self.t("method.activity"), self.t(stage.label()), chrome)
                    .into_any_element(),
            );
        } else if desk.ready {
            facts.push(
                settings_status(self.t("method.preflight"), self.t("method.ready"), chrome)
                    .into_any_element(),
            );
        }
        for gap in &desk.gaps {
            let shown = if gap == "unavailable" {
                self.t("method.unavailable")
            } else {
                gap.as_str()
            };
            facts.push(settings_status(self.t("method.blocked"), shown, chrome).into_any_element());
        }
        if let Some(receipt) = desk.receipt.as_deref() {
            facts.push(
                settings_status(self.t("method.scientific"), receipt, chrome).into_any_element(),
            );
        }
        Some(settings_rows(facts, chrome).into_any_element())
    }

    fn method_inputs(&self, desk: &MethodDesk, cx: &mut Context<Self>) -> Option<AnyElement> {
        let chrome = Chrome::from_app(cx);
        let card = method_cards()
            .iter()
            .find(|card| desk.selected.as_deref() == Some(field(card, "id")))?;
        let proposal = desk.proposal.clone();
        let locked = desk.history.is_some();
        let buttons = proposals(card).into_iter().map(|(label, value)| {
            let text = if label.starts_with("method.") {
                self.t(&label).to_string()
            } else {
                label
            };
            action_button(
                format!("method-input-{value}"),
                text,
                if proposal == value {
                    ActionKind::Primary
                } else {
                    ActionKind::Ghost
                },
                chrome,
                cx,
            )
            .disabled(locked)
            .on_click(cx.listener(move |this, _, _, cx| {
                this.research.methods.set_proposal(&value);
                cx.notify();
            }))
            .into_any_element()
        });
        Some(
            div()
                .flex()
                .flex_wrap()
                .gap(chrome.geo(SPACE_8))
                .children(buttons)
                .into_any_element(),
        )
    }

    fn method_history(&self, desk: &MethodDesk, cx: &mut Context<Self>) -> AnyElement {
        let chrome = Chrome::from_app(cx);
        let saved = history_items();
        if saved.is_empty() {
            return empty_state(self.t("method.empty_history"), None, chrome).into_any_element();
        }
        let open = desk.history.clone();
        let rows = saved.iter().enumerate().map(|(index, item)| {
            let id = field(item, "id");
            let mut row = list_row(
                format!("method-history-{id}"),
                field(item, "method"),
                None,
                Some(field(item, "scientific").to_string().into()),
                open.as_deref() == Some(id),
                None,
                chrome,
            )
            .on_click(cx.listener(move |this, _, _, cx| {
                let _effect = this.research.methods.open_history(id);
                cx.notify();
            }));
            if index == 0 {
                row = row
                    .relative()
                    .child(self.view_bounds.projects.probe("method-history".into()));
            }
            row.into_any_element()
        });
        let mut page = settings_rows(rows, chrome).into_any_element();
        if let Some(item) = saved
            .iter()
            .find(|item| open.as_deref() == Some(field(item, "id")))
        {
            page = self.method_opened(item, page, chrome);
        }
        page
    }

    fn method_opened(&self, item: &Value, list: AnyElement, chrome: Chrome) -> AnyElement {
        let mut rows = vec![
            settings_status(self.t("method.action"), field(item, "action"), chrome)
                .into_any_element(),
            settings_status(
                self.t("method.scientific"),
                field(item, "scientific"),
                chrome,
            )
            .into_any_element(),
            settings_status(self.t("method.export"), field(item, "export"), chrome)
                .into_any_element(),
            settings_status(self.t("method.license"), field(item, "license"), chrome)
                .into_any_element(),
        ];
        for part in field(item, "detail")
            .split(';')
            .map(str::trim)
            .filter(|part| !part.is_empty())
        {
            rows.push(settings_status(self.t("method.opened"), part, chrome).into_any_element());
        }
        div()
            .flex()
            .flex_col()
            .gap(chrome.geo(SPACE_8))
            .child(list)
            .child(settings_rows(rows, chrome))
            .into_any_element()
    }
}

fn method_cards() -> &'static [Value] {
    cards()["methods"]
        .as_array()
        .map(Vec::as_slice)
        .unwrap_or(&[])
}

fn history_items() -> &'static [Value] {
    history()["items"]
        .as_array()
        .map(Vec::as_slice)
        .unwrap_or(&[])
}

fn methods_action(id: &str) -> String {
    cards()["methods"]
        .as_array()
        .and_then(|methods| methods.iter().find(|card| field(card, "id") == id))
        .map(declared_action)
        .unwrap_or("new_input")
        .to_string()
}

#[cfg(all(test, not(target_family = "wasm")))]
mod preview_integration {
    use super::{invoke, preview_rows};

    #[test]
    fn desktop_preview_invokes_both_methods_and_lists_exact_package_paths() {
        for (method, file) in [
            ("pybamm-dfn-chen2020-v1", "run.py"),
            (
                "fisher-1936-table3-sepal-length-v1",
                "evidence/comparison.json",
            ),
        ] {
            let value = invoke(&["preview".into(), "--method".into(), method.into()])
                .expect("desktop interpreter must produce a preview document");
            assert_eq!(value["execute"], false);
            assert!(
                preview_rows(&value).contains(&("method.included".into(), file.into())),
                "{value}"
            );
        }
    }
}
