use super::*;

fn job_notes(outcome: Option<&Value>) -> (Vec<String>, Vec<String>) {
    let Some(outcome) = outcome else { return (Vec::new(), Vec::new()) };
    (job_diagnostics(outcome.get("errors"), "error"), job_diagnostics(outcome.get("warnings"), "message"))
}

fn job_diagnostics(value: Option<&Value>, field: &str) -> Vec<String> {
    value
        .and_then(Value::as_array)
        .map(|items| {
            items
                .iter()
                .take(16)
                .filter_map(|item| {
                    let detail: String = item.get(field).and_then(Value::as_str).unwrap_or("").chars().take(2000).collect();
                    if detail.is_empty() {
                        return None;
                    }
                    let source: String = item.get("source").and_then(Value::as_str).unwrap_or("").chars().take(80).collect();
                    let source = source.trim();
                    Some(if source.is_empty() { detail } else { format!("{source}: {detail}") })
                })
                .collect()
        })
        .unwrap_or_default()
}

pub(super) fn program_jobs(value: Option<&Value>) -> Vec<ProgramJob> {
    value
        .and_then(Value::as_array)
        .map(|items| {
            items
                .iter()
                .filter_map(|item| {
                    let input = item.get("input");
                    let label = input
                        .and_then(|input| input.get("query"))
                        .and_then(|query| query.get("query").or_else(|| query.get("relation")))
                        .and_then(Value::as_str)
                        .or_else(|| input.and_then(|input| input.get("operation")).and_then(Value::as_str))
                        .filter(|label| !label.is_empty())
                        .unwrap_or("")
                        .to_string();
                    let status = item
                        .get("outcome")
                        .and_then(|outcome| outcome.get("status"))
                        .and_then(Value::as_str)
                        .or_else(|| item.get("status").and_then(Value::as_str))
                        .unwrap_or("")
                        .to_string();
                    let error = item.get("error").and_then(Value::as_str).unwrap_or("").to_string();
                    let (notes, warnings) = job_notes(item.get("outcome"));
                    if label.is_empty() && status.is_empty() && error.is_empty() && notes.is_empty() && warnings.is_empty() {
                        return None;
                    }
                    Some(ProgramJob { label, status, error, notes, warnings })
                })
                .collect()
        })
        .unwrap_or_default()
}

pub(super) fn program_candidates(value: Option<&Value>) -> Vec<ProgramCandidate> {
    value
        .and_then(Value::as_array)
        .map(|items| {
            items
                .iter()
                .filter_map(|item| {
                    let title = item.get("title").and_then(Value::as_str).filter(|title| !title.is_empty())?;
                    let decision = item.get("decision").and_then(Value::as_str).unwrap_or("pending");
                    let decision = if matches!(decision, "include" | "exclude" | "pending") { decision } else { "pending" };
                    let reason = item.get("reason").and_then(Value::as_str).unwrap_or("").to_string();
                    let blocker = item.get("blocker").and_then(Value::as_str).unwrap_or("").to_string();
                    Some(ProgramCandidate { title: title.to_string(), decision: decision.to_string(), reason, blocker })
                })
                .collect()
        })
        .unwrap_or_default()
}

pub(super) fn program_rounds(value: Option<&Value>) -> Vec<ProgramRound> {
    let mut rounds: Vec<ProgramRound> = value
        .and_then(Value::as_array)
        .map(|items| {
            items
                .iter()
                .filter_map(|item| {
                    let number = item.get("number").and_then(Value::as_u64).and_then(|number| u32::try_from(number).ok())?;
                    let question = item.get("question").and_then(Value::as_str).unwrap_or("").to_string();
                    let claims: Vec<ProgramClaim> = item
                        .get("claims")
                        .and_then(Value::as_array)
                        .map(|claims| {
                            claims
                                .iter()
                                .filter_map(|claim| {
                                    let text = claim.get("text").and_then(Value::as_str).filter(|text| !text.is_empty())?;
                                    let stance = claim.get("stance").and_then(Value::as_str).unwrap_or("");
                                    let stance = if matches!(stance, "support" | "counterevidence" | "limitation") { stance } else { "" };
                                    let quote = claim.get("quote").and_then(Value::as_str).unwrap_or("").to_string();
                                    let paper_id = claim.get("paperId").and_then(Value::as_str).filter(|id| is_identity(id)).unwrap_or("").to_string();
                                    let report_id = claim.get("reportId").and_then(Value::as_str).filter(|id| is_identity(id)).unwrap_or("").to_string();
                                    let passage_id = claim.get("passageId").and_then(Value::as_str).filter(|id| is_identity(id)).unwrap_or("").to_string();
                                    let source_kind = claim.get("sourceKind").and_then(Value::as_str).filter(|kind| *kind == "html").unwrap_or("").to_string();
                                    let source_url = if source_kind == "html" { https_url(claim.get("sourceUrl")) } else { String::new() };
                                    Some(ProgramClaim { text: text.to_string(), stance: stance.to_string(), quote, paper_id, report_id, passage_id, source_url, source_kind })
                                })
                                .collect()
                        })
                        .unwrap_or_default();
                    let gaps: Vec<String> = item
                        .get("gaps")
                        .and_then(Value::as_array)
                        .map(|gaps| gaps.iter().filter_map(|gap| gap.as_str().filter(|text| !text.is_empty()).map(str::to_string)).collect())
                        .unwrap_or_default();
                    let next_action = item.get("nextAction").and_then(Value::as_str).unwrap_or("").to_string();
                    let new_evidence = item.get("newEvidence").and_then(Value::as_u64).and_then(|value| u32::try_from(value).ok()).unwrap_or(0);
                    if question.is_empty() && claims.is_empty() && gaps.is_empty() && next_action.is_empty() {
                        return None;
                    }
                    Some(ProgramRound { number, question, claims, gaps, next_action, new_evidence })
                })
                .collect()
        })
        .unwrap_or_default();
    rounds.sort_by_key(|round| round.number);
    rounds
}

pub(super) fn number(value: Option<&Value>) -> u32 {
    value.and_then(Value::as_u64).and_then(|value| u32::try_from(value).ok()).unwrap_or(0)
}
