//! Project Compute rows. Status labels come from the existing phase and campaign keys.
use crate::cloud::Phase;
use serde_json::Value;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ComputeView {
    pub workers: Vec<WorkerRow>,
    pub runs: Vec<RunRow>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct WorkerRow {
    pub name: String,
    pub status_key: &'static str,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RunRow {
    pub id: String,
    pub title: String,
    pub queue_key: &'static str,
    pub actual_key: &'static str,
    pub logs: Vec<String>,
    pub artifact_key: &'static str,
    pub artifact_digest: Option<String>,
    pub validation_key: &'static str,
}

pub fn project_compute(
    project_id: &str,
    workers: &[Value],
    tasks: &[Value],
    detail: &Value,
    evidence: &Value,
) -> ComputeView {
    let workers = workers
        .iter()
        .filter(|worker| belongs(worker, project_id))
        .map(|worker| WorkerRow {
            name: text(worker, "name").to_string(),
            status_key: worker_status(worker),
        })
        .collect();
    let detail_task = &detail["task"];
    let detail_id = text(detail_task, "id");
    let logs = if !detail_id.is_empty() && text(detail_task, "project_id") == project_id {
        event_lines(&detail["events"])
    } else {
        Vec::new()
    };
    let runs = tasks
        .iter()
        .filter(|task| text(task, "project_id") == project_id && !project_id.is_empty())
        .map(|task| {
            let run_id = first_nonempty(&[text(&task["run"], "id"), text(task, "current_run_id")]);
            let actual = if text(task, "id") == detail_id {
                text(&detail["run"], "status")
            } else {
                text(&task["run"], "status")
            };
            let (artifact_key, artifact_digest, validation_key) = evidence_for(evidence, &run_id);
            let row_logs = if text(task, "id") == detail_id {
                logs.clone()
            } else {
                Vec::new()
            };
            RunRow {
                id: if run_id.is_empty() {
                    text(task, "id").to_string()
                } else {
                    run_id
                },
                title: text(task, "title").to_string(),
                queue_key: phase_key(text(task, "state")),
                actual_key: phase_key(actual),
                logs: row_logs,
                artifact_key,
                artifact_digest,
                validation_key,
            }
        })
        .collect();
    ComputeView { workers, runs }
}

fn belongs(worker: &Value, project_id: &str) -> bool {
    !project_id.is_empty()
        && worker["projects"]
            .as_array()
            .is_some_and(|ids| ids.iter().any(|id| id.as_str() == Some(project_id)))
}

fn worker_status(worker: &Value) -> &'static str {
    if worker["enabled"].as_bool() == Some(false) {
        return "cloud.worker.disabled";
    }
    if text(worker, "current_run_status") == "reconcile" {
        return "cloud.worker.attention";
    }
    match text(&worker["presence"], "state") {
        "offline" => "cloud.worker.offline",
        "online" if worker["occupied"].as_bool() == Some(true) => "cloud.worker.busy",
        "online" => "cloud.worker.idle",
        _ => "cloud.worker.unknown",
    }
}

fn phase_key(status: &str) -> &'static str {
    match status {
        "queued" | "running" | "cancel_requested" | "succeeded" | "failed" | "reconcile"
        | "cancelled" => Phase::of(status, false).label_key(),
        _ => "campaign.unknown",
    }
}

fn evidence_for(evidence: &Value, run_id: &str) -> (&'static str, Option<String>, &'static str) {
    let Some(items) = evidence.as_array() else {
        return ("campaign.missing", None, "campaign.not_checked");
    };
    let found = items
        .iter()
        .find(|item| text(&item["run"], "run_id") == run_id && !run_id.is_empty());
    let Some(item) = found else {
        return ("campaign.missing", None, "campaign.not_checked");
    };
    let digest = text(item, "result_digest");
    let digest = if digest.is_empty() {
        None
    } else {
        Some(digest.to_string())
    };
    let has_digest = digest.is_some();
    let artifact_key = if has_digest {
        "artifacts.title"
    } else {
        "campaign.missing"
    };
    (
        artifact_key,
        digest,
        validation_key(text(item, "status"), has_digest),
    )
}

fn validation_key(status: &str, has_digest: bool) -> &'static str {
    match status {
        "failed" => "campaign.failed",
        "cancelled" => "campaign.cancelled",
        "consistent" if has_digest => "campaign.consistent",
        "consistent" | "missing" | "" => "campaign.missing",
        _ => "campaign.not_checked",
    }
}

fn event_lines(events: &Value) -> Vec<String> {
    events
        .as_array()
        .map(|events| {
            events
                .iter()
                .map(|event| {
                    let data = &event["data"];
                    for value in [
                        text(event, "text"),
                        text(data, "text"),
                        text(&data["content"], "text"),
                        text(data, "summary"),
                    ] {
                        if !value.is_empty() {
                            return value.to_string();
                        }
                    }
                    match (text(data, "title"), text(data, "status")) {
                        ("", status) => status.to_string(),
                        (title, "") => title.to_string(),
                        (title, status) => format!("{title} · {status}"),
                    }
                })
                .filter(|line| !line.is_empty())
                .collect()
        })
        .unwrap_or_default()
}

fn text<'a>(value: &'a Value, key: &str) -> &'a str {
    value.get(key).and_then(Value::as_str).unwrap_or("")
}

fn first_nonempty(values: &[&str]) -> String {
    values
        .iter()
        .copied()
        .find(|value| !value.is_empty())
        .unwrap_or("")
        .to_string()
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn project_compute_derives_status_and_keeps_missing_evidence_missing() {
        let workers = json!([
            {"name":"bench","projects":["lab"],"enabled":true,"occupied":true,"presence":{"state":"online"},"current_run_status":"running"},
            {"name":"other","projects":["other"],"enabled":true,"presence":{"state":"online"}}
        ]);
        let tasks = json!([
            {"id":"task-1","title":"Quadrature","project_id":"lab","state":"running","run":{"id":"run-1","status":""}},
            {"id":"task-2","title":"Elsewhere","project_id":"other","state":"succeeded","run":{"id":"run-2","status":"succeeded"}}
        ]);
        let detail = json!({"task":{"id":"task-1","project_id":"lab"},"run":{"id":"run-1","status":"running"},"events":[{"text":"stdout retained"}]});
        let evidence = json!([
            {"status":"consistent","result_digest":"","run":{"run_id":"run-1"}},
            {"status":"failed","result_digest":"abc","run":{"run_id":"run-9"}}
        ]);
        let view = project_compute(
            "lab",
            workers.as_array().unwrap(),
            tasks.as_array().unwrap(),
            &detail,
            &evidence,
        );
        assert_eq!(view.workers.len(), 1);
        assert_eq!(view.workers[0].status_key, "cloud.worker.busy");
        assert_eq!(view.runs.len(), 1);
        assert_eq!(view.runs[0].queue_key, "cloud.phase.running");
        assert_eq!(view.runs[0].actual_key, "cloud.phase.running");
        assert_eq!(view.runs[0].logs, ["stdout retained"]);
        assert_eq!(view.runs[0].artifact_key, "campaign.missing");
        assert_eq!(view.runs[0].artifact_digest, None);
        assert_eq!(view.runs[0].validation_key, "campaign.missing");
        let checked =
            json!([{"status":"consistent","result_digest":"abc","run":{"run_id":"run-1"}}]);
        let present = project_compute(
            "lab",
            &[],
            tasks.as_array().unwrap(),
            &Value::Null,
            &checked,
        );
        assert_eq!(present.runs[0].actual_key, "campaign.unknown");
        assert_eq!(present.runs[0].artifact_key, "artifacts.title");
        assert_eq!(present.runs[0].artifact_digest.as_deref(), Some("abc"));
        assert_eq!(present.runs[0].validation_key, "campaign.consistent");
        assert!(present.runs[0].logs.is_empty());
        let failed = json!([{"status":"failed","result_digest":"abc","run":{"run_id":"run-1"}}]);
        let failed = project_compute("lab", &[], tasks.as_array().unwrap(), &Value::Null, &failed);
        assert_eq!(failed.runs[0].validation_key, "campaign.failed");
    }
}
