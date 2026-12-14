//! Host approval for one frozen PC-Gym run. The ticket stays in this process.
use std::collections::BTreeMap;
use std::sync::{Arc, Mutex, OnceLock, mpsc};

use serde::{Deserialize, Serialize};
use serde_json::{json, Value};

use super::model::is_research_id;
use super::pcgym::{pcgym_confirm, pcgym_public, pcgym_request_id};

#[derive(Clone, Serialize, Deserialize)]
pub(crate) struct ReproductionPrompt {
    pub id: u64,
    pub summary: String,
}

struct Slot {
    item_id: String,
    spec_id: String,
    aborted: bool,
    dialog: u64,
    ticket: String,
    binding: String,
    answer: Option<mpsc::Sender<bool>>,
}

#[derive(Default)]
struct State {
    next: u64,
    slots: BTreeMap<String, Slot>,
}

#[derive(Clone, Default)]
pub(crate) struct Reproduction(Arc<Mutex<State>>);

impl Reproduction {
    pub(crate) fn approve(&self, item_id: &str, spec_id: &str, request_id: &str, host: impl Fn(Value) -> Result<Value, String>, show: impl Fn(ReproductionPrompt) -> Result<(), String>) -> Result<Value, String> {
        let (dialog, answer) = self.begin(item_id, spec_id, request_id)?;
        let result = self.prepare(dialog, item_id, spec_id, request_id, answer, host, show);
        self.finish(request_id, dialog);
        result
    }

    pub(crate) fn cancel(&self, item_id: &str, spec_id: &str, request_id: &str, host: impl Fn(Value) -> Result<Value, String>) -> Result<Value, String> {
        if !valid(item_id, spec_id, request_id) {
            return Err("Expected frozen item, specification and request identities".into());
        }
        let wake = {
            let mut state = self.0.lock().unwrap();
            match state.slots.get_mut(request_id) {
                Some(slot) if slot.item_id != item_id || slot.spec_id != spec_id => return Err("Request identity belongs to another frozen item".into()),
                Some(slot) => {
                    slot.aborted = true;
                    if let Some(answer) = slot.answer.take() {
                        let _ = answer.send(false);
                    }
                    true
                }
                None => false,
            }
        };
        if wake {
            return Ok(json!({"state": "cancelling"}));
        }
        host(json!({"operation": "cancel", "itemId": item_id, "specId": spec_id, "requestId": request_id})).map(|value| pcgym_public(&value))
    }

    pub(crate) fn answer(&self, id: u64, allowed: bool) {
        let mut state = self.0.lock().unwrap();
        if let Some(slot) = state.slots.values_mut().find(|slot| slot.dialog == id) {
            if let Some(answer) = slot.answer.take() {
                let _ = answer.send(allowed && !slot.aborted);
            }
        }
    }

    pub(crate) fn pending(&self, id: u64) -> bool {
        self.0.lock().unwrap().slots.values().any(|slot| slot.dialog == id && !slot.aborted && slot.answer.is_some())
    }

    fn begin(&self, item_id: &str, spec_id: &str, request_id: &str) -> Result<(u64, mpsc::Receiver<bool>), String> {
        if !valid(item_id, spec_id, request_id) {
            return Err("Expected frozen item, specification and request identities".into());
        }
        let mut state = self.0.lock().unwrap();
        if let Some(slot) = state.slots.get(request_id) {
            if slot.item_id != item_id || slot.spec_id != spec_id {
                return Err("Request identity belongs to another frozen item".into());
            }
            return Err("This request is already in progress".into());
        }
        state.next += 1;
        let dialog = state.next;
        let (sender, receiver) = mpsc::channel();
        state.slots.insert(request_id.to_string(), Slot {
            item_id: item_id.to_string(),
            spec_id: spec_id.to_string(),
            aborted: false,
            dialog,
            ticket: String::new(),
            binding: String::new(),
            answer: Some(sender),
        });
        Ok((dialog, receiver))
    }

    fn prepare(&self, dialog: u64, item_id: &str, spec_id: &str, request_id: &str, answer: mpsc::Receiver<bool>, host: impl Fn(Value) -> Result<Value, String>, show: impl Fn(ReproductionPrompt) -> Result<(), String>) -> Result<Value, String> {
        let prepared = host(json!({"operation": "prepare", "itemId": item_id, "specId": spec_id, "requestId": request_id}))?;
        let Some(confirm) = pcgym_confirm(&prepared)? else {
            return Ok(pcgym_public(&prepared));
        };
        {
            let mut state = self.0.lock().unwrap();
            let Some(slot) = state.slots.get_mut(request_id).filter(|slot| slot.dialog == dialog) else {
                return Ok(pcgym_public(&prepared));
            };
            slot.ticket = confirm.ticket.clone();
            slot.binding = confirm.binding.clone();
            if slot.aborted {
                drop(state);
                return self.decide(&host, item_id, spec_id, request_id, &confirm.ticket, &confirm.binding, false);
            }
        }
        if show(ReproductionPrompt { id: dialog, summary: confirm.summary }).is_err() {
            self.answer(dialog, false);
        }
        let allowed = answer.recv().unwrap_or(false);
        let aborted = self.0.lock().unwrap().slots.get(request_id).is_some_and(|slot| slot.dialog == dialog && slot.aborted);
        self.decide(&host, item_id, spec_id, request_id, &confirm.ticket, &confirm.binding, allowed && !aborted)
    }

    fn decide(&self, host: &impl Fn(Value) -> Result<Value, String>, item_id: &str, spec_id: &str, request_id: &str, ticket: &str, binding: &str, allowed: bool) -> Result<Value, String> {
        let value = host(json!({
            "operation": "decide",
            "itemId": item_id,
            "specId": spec_id,
            "requestId": request_id,
            "ticket": ticket,
            "bindingDigest": binding,
            "decision": if allowed { "allow" } else { "deny" },
        }))?;
        Ok(pcgym_public(&value))
    }

    fn finish(&self, request_id: &str, dialog: u64) {
        let mut state = self.0.lock().unwrap();
        if state.slots.get(request_id).is_some_and(|slot| slot.dialog == dialog) {
            state.slots.remove(request_id);
        }
    }
}

fn valid(item_id: &str, spec_id: &str, request_id: &str) -> bool {
    is_research_id(item_id) && is_research_id(spec_id) && pcgym_request_id(request_id)
}

pub(crate) fn shared() -> Reproduction {
    static MACHINE: OnceLock<Reproduction> = OnceLock::new();
    MACHINE.get_or_init(Reproduction::default).clone()
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::Mutex;

    fn ids() -> (String, String, String) {
        ("a".repeat(64), "b".repeat(64), "fixture-request".into())
    }

    #[test]
    fn approval_shows_the_summary_and_keeps_the_ticket_for_the_host() {
        let machine = Reproduction::default();
        let calls = Arc::new(Mutex::new(Vec::new()));
        let recorded = calls.clone();
        let ticket = "c".repeat(64);
        let binding = "d".repeat(64);
        let (item, spec, request) = ids();
        let answering = machine.clone();
        let result = machine.approve(&item, &spec, &request, move |body| {
            recorded.lock().unwrap().push(body.clone());
            Ok(match body["operation"].as_str() {
                Some("prepare") => json!({"state":"requires-approval","ticket":ticket,"bindingDigest":binding,"summary":"fixed fixture","secret":"hidden"}),
                Some("decide") => json!({"state":"allowed","status":"starting","ticket":ticket,"attemptId":"attempt-1","paperVerdict":"INCONCLUSIVE"}),
                _ => json!({"state":"unexpected"}),
            })
        }, |prompt| {
            assert_eq!(prompt.summary, "fixed fixture");
            answering.answer(prompt.id, true);
            Ok(())
        }).unwrap();
        let calls = calls.lock().unwrap();
        assert_eq!(calls.len(), 2);
        assert_eq!(calls[1]["decision"], "allow");
        assert_eq!(calls[1]["ticket"], "c".repeat(64));
        assert_eq!(result["status"], "starting");
        assert!(!result.to_string().contains(&"c".repeat(64)));
        assert!(result.get("ticket").is_none());
        assert!(result.get("secret").is_none());
    }

    #[test]
    fn denying_the_summary_sends_deny_once() {
        let machine = Reproduction::default();
        let calls = Arc::new(Mutex::new(Vec::new()));
        let recorded = calls.clone();
        let (item, spec, request) = ids();
        let answering = machine.clone();
        machine.approve(&item, &spec, &request, move |body| {
            recorded.lock().unwrap().push(body["operation"].as_str().unwrap_or("").to_string());
            recorded.lock().unwrap().push(body["decision"].as_str().unwrap_or("").to_string());
            Ok(json!({"state":"requires-approval","ticket":"c".repeat(64),"bindingDigest":"d".repeat(64),"summary":"fixed fixture"}))
        }, |prompt| {
            answering.answer(prompt.id, false);
            Ok(())
        }).unwrap();
        let calls = calls.lock().unwrap();
        assert_eq!(calls.as_slice(), ["prepare", "", "decide", "deny"]);
    }

    #[test]
    fn a_malformed_ticket_never_reaches_decide() {
        let machine = Reproduction::default();
        let calls = Arc::new(Mutex::new(0u32));
        let recorded = calls.clone();
        let (item, spec, request) = ids();
        let error = machine.approve(&item, &spec, &request, move |body| {
            *recorded.lock().unwrap() += 1;
            let _ = body;
            Ok(json!({"state":"requires-approval","ticket":"short","bindingDigest":"d".repeat(64),"summary":"fixed fixture"}))
        }, |_| panic!("summary must stay hidden")).unwrap_err();
        assert_eq!(error, "Invalid Host reproduction approval");
        assert_eq!(*calls.lock().unwrap(), 1);
    }

    #[test]
    fn cancel_during_confirmation_denies_the_same_request() {
        let machine = Reproduction::default();
        let calls = Arc::new(Mutex::new(Vec::new()));
        let recorded = calls.clone();
        let (item, spec, request) = ids();
        let waiting = machine.clone();
        let (cancel_item, cancel_spec, cancel_request) = (item.clone(), spec.clone(), request.clone());
        let result = machine.approve(&item, &spec, &request, move |body| {
            recorded.lock().unwrap().push(body["operation"].as_str().unwrap_or("").to_string());
            recorded.lock().unwrap().push(body["decision"].as_str().unwrap_or("").to_string());
            Ok(if body["operation"] == "prepare" {
                json!({"state":"requires-approval","ticket":"c".repeat(64),"bindingDigest":"d".repeat(64),"summary":"fixed fixture"})
            } else {
                json!({"state":"denied","status":"denied"})
            })
        }, |_| {
            let status = waiting.cancel(&cancel_item, &cancel_spec, &cancel_request, |_| panic!("the open confirmation owns the decision")).unwrap();
            assert_eq!(status["state"], "cancelling");
            Ok(())
        }).unwrap();
        assert_eq!(result["status"], "denied");
        assert_eq!(calls.lock().unwrap().as_slice(), ["prepare", "", "decide", "deny"]);
    }
}
