//! A Project's conversation membership. Session execution remains with ACP.
use serde::{Deserialize, Serialize};
use crate::session_settings::{SessionSettings, SettingSelection};
use crate::user_questions::{PendingQuestions, Question};

pub mod prompt;

/// A child's initial policy is the primary's acknowledged policy, not a default.
pub struct ProjectDelegationPolicy {
    pub initial_settings: Vec<SettingSelection>,
}
impl ProjectDelegationPolicy {
    pub fn inherit(primary_agent: &str, child_agent: &str, settings: &SessionSettings) -> Result<Self, String> {
        let permissions: Vec<_> = settings.options.iter().filter(|option| option.id == "permission" || option.category == "_permission").collect();
        if !permissions.is_empty() && primary_agent != child_agent {
            return Err("This Agent's permission policy cannot be mapped to a different Agent. Delegate with the same Agent or use a separate explicit conversation.".into());
        }
        let initial_settings = permissions.into_iter().map(|permission|
            settings.select(&permission.id, &permission.current).map_err(str::to_owned)
        ).collect::<Result<_,_>>()?;
        Ok(Self {initial_settings})
    }
}

#[derive(Clone, Debug, Deserialize, Serialize, PartialEq, Eq)]
#[serde(deny_unknown_fields)]
pub struct ProjectSessionBinding {
    pub project_id: String,
    pub parent_thread: Option<String>,
    pub label: String,
}

impl ProjectSessionBinding {
    pub fn primary(project_id: String, label: String) -> Result<Self, String> {
        Self::new(project_id, None, label)
    }
    pub fn child(&self, parent_thread: String, label: String) -> Result<Self, String> {
        if self.parent_thread.is_some() {
            return Err("Only the Project's primary Agent can delegate work".into());
        }
        Self::new(self.project_id.clone(), Some(parent_thread), label)
    }
    fn new(project_id: String, parent_thread: Option<String>, label: String) -> Result<Self, String> {
        let value = Self {project_id, parent_thread, label: label.trim().into()};
        value.validate()?;
        Ok(value)
    }
    pub fn validate(&self) -> Result<(), String> {
        request_key(&self.project_id)?;
        if let Some(parent) = &self.parent_thread { request_key(parent)?; }
        if self.label.trim().is_empty() || self.label.chars().count() > 200 || self.label.contains('\0') {
            return Err("Enter a work title of at most 200 characters".into());
        }
        Ok(())
    }
    /// Membership grants no execution rights and never admits another project's thread.
    pub fn owns_child(&self, primary_thread: &str, child: &Self) -> bool {
        self.parent_thread.is_none() && self.project_id == child.project_id
            && child.parent_thread.as_deref() == Some(primary_thread)
    }
}

pub fn request_key(value: &str) -> Result<(), String> {
    if value.is_empty() || value.len() > 128
        || !value.bytes().all(|b| b.is_ascii_alphanumeric() || b"._:-".contains(&b)) {
        return Err("Project and conversation identities must contain 1–128 letters, digits or ._:-".into());
    }
    Ok(())
}

#[derive(Debug, Deserialize, Serialize)]
pub struct ProjectAgentRequest {
    pub method: String,
    pub request_id: String,
    #[serde(flatten)]
    pub command: ProjectAgentAction,
}

#[derive(Debug, Deserialize, Serialize)]
#[serde(tag = "action", rename_all = "snake_case", deny_unknown_fields)]
pub enum ProjectAgentAction {
    Start {project_id: String, agent_id: String, #[serde(default)] prompt: Option<String>},
    Snapshot {project_id: String},
    Delegate {thread_id: String, agent_id: String, title: String, prompt: String},
    Followup {thread_id: String, prompt: String},
    Cancel {thread_id: String},
    Summarize {thread_id: String},
}

#[derive(Clone, Debug, Deserialize, Serialize)]
pub struct ProjectAgentEvidence {
    pub tool_call_id: String,
    pub title: String,
    pub status: String,
    pub output: String,
    pub truncated: bool,
}

/// A partial receipt observed at the ACP boundary, never a task transition.
pub struct ProjectAgentEvidenceUpdate {
    pub tool_call_id: String,
    pub title: Option<String>,
    pub status: Option<String>,
    pub output: Option<String>,
}
impl ProjectAgentEvidence {
    pub fn observe(receipts: &mut Vec<Self>, update: ProjectAgentEvidenceUpdate) {
        if update.tool_call_id.is_empty() {return;}
        let index = receipts.iter().position(|receipt| receipt.tool_call_id == update.tool_call_id)
            .unwrap_or_else(|| {
                receipts.push(Self {tool_call_id: update.tool_call_id.clone(), title: String::new(),
                    status: String::new(), output: String::new(), truncated: false});
                receipts.len() - 1
            });
        let receipt = &mut receipts[index];
        if let Some(title) = update.title {receipt.title = title;}
        if let Some(status) = update.status {receipt.status = status;}
        if let Some(output) = update.output {
            receipt.truncated = output.chars().count() > 1_000;
            receipt.output = output.chars().take(1_000).collect();
        }
        if receipts.len() > 8 {receipts.remove(0);}
    }
}

#[derive(Clone, Debug, Deserialize, Serialize)]
pub struct ProjectQuestion {
    pub request_id: String,
    pub tool_call_id: String,
    pub questions: Vec<Question>,
}

impl ProjectQuestion {
    pub fn observe(pending: &mut Vec<Self>, kind: &str, data: &serde_json::Value) {
        match kind {
            "user_questions_resolved" => {
                let Some(id) = data.get("request_id").and_then(serde_json::Value::as_str) else { return };
                if !id.is_empty() { pending.retain(|item| item.request_id != id); }
            }
            "turn_started" => pending.clear(),
            "user_questions" => {
                let Ok(batch) = serde_json::from_value::<PendingQuestions>(data.clone()) else { return };
                if batch.request_id.is_empty() || batch.request.tool_call_id.is_empty() { return; }
                let mut questions = batch.request.questions;
                questions.truncate(4);
                if questions.is_empty() { return; }
                for question in &mut questions {
                    for option in &mut question.options { option.preview.clear(); }
                }
                let next = Self { request_id: batch.request_id, tool_call_id: batch.request.tool_call_id, questions };
                if let Some(existing) = pending.iter_mut().find(|item| item.request_id == next.request_id) {
                    *existing = next;
                } else {
                    pending.push(next);
                }
            }
            _ => {}
        }
    }
}

#[derive(Clone, Debug, Deserialize, Serialize)]
pub struct ProjectAgentSession {
    pub thread_id: String,
    pub binding: ProjectSessionBinding,
    pub agent_id: String,
    pub workspace: String,
    pub active: bool,
    pub status: String,
    pub result: String,
    pub error: Option<String>,
    #[serde(default)]
    pub evidence: Vec<ProjectAgentEvidence>,
    #[serde(default)]
    pub questions: Vec<ProjectQuestion>,
}

#[derive(Clone, Debug, Deserialize, Serialize)]
pub struct ProjectAgentSnapshot {
    pub project_id: String,
    pub sessions: Vec<ProjectAgentSession>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub selected_thread: Option<String>,
}
/// The actual serialized model context has a byte budget, including metadata.
#[derive(Debug, Serialize)]
pub struct ProjectAgentEvidenceBatch {
    pub sessions: Vec<ProjectAgentSession>,
    pub omitted_sessions: usize,
}
impl ProjectAgentSnapshot {
    /// Pending questions the selected primary can answer without opening a child transcript.
    /// A child transcript keeps its own card; this surface never lists the primary's questions.
    pub fn coordinator_questions<'a>(&'a self, selected_thread: &str) -> Vec<(&'a str, &'a ProjectQuestion)> {
        let Some(primary) = self.sessions.iter().find(|session| {
            session.thread_id == selected_thread && session.binding.parent_thread.is_none()
        }) else {
            return Vec::new();
        };
        let mut pending = Vec::new();
        for session in &self.sessions {
            if session.binding.parent_thread.as_deref() != Some(primary.thread_id.as_str()) {
                continue;
            }
            for question in &session.questions {
                pending.push((session.thread_id.as_str(), question));
            }
        }
        pending
    }

    /// Shared evidence budget for model tool results and explicit summaries.
    /// The primary already owns its transcript; embedding it would recursively
    /// grow later summaries. All excerpts keep the original thread/tool IDs.
    pub fn child_evidence(&self) -> ProjectAgentEvidenceBatch {
        let mut budget = 24_000;
        let children = self.sessions.iter().filter(|session| session.binding.parent_thread.is_some());
        let mut batch = ProjectAgentEvidenceBatch {sessions: Vec::new(), omitted_sessions: children.clone().count()};
        for mut session in children.cloned() {
            let limit = budget.min(6_000);
            let truncated = session.result.chars().count() > limit;
            session.result = session.result.chars().take(limit).collect();
            budget -= session.result.chars().count();
            if truncated {session.result.push_str("\n[Excerpt truncated. Open the original conversation for the complete evidence.]");}
            for receipt in &mut session.evidence {
                let limit = budget.min(1_000);
                receipt.truncated |= receipt.output.chars().count() > limit;
                receipt.output = receipt.output.chars().take(limit).collect();
                budget -= receipt.output.chars().count();
            }
            batch.sessions.push(session);
            batch.omitted_sessions -= 1;
            if serde_json::to_vec_pretty(&batch).expect("Project evidence").len() > 120_000 {
                batch.sessions.pop();
                batch.omitted_sessions += 1;
                break;
            }
        }
        batch
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn project_membership_keeps_delegation_with_the_original_primary() {
        let primary = ProjectSessionBinding::primary("question".into(), "Project Agent".into()).unwrap();
        let child = primary.child("primary".into(), " Compare evidence ".into()).unwrap();
        for (parent, candidate, expected) in [
            ("primary", child.clone(), true),
            ("other", child.clone(), false),
            ("primary", ProjectSessionBinding {project_id:"another".into(), ..child.clone()}, false),
            ("primary", primary.clone(), false),
        ] { assert_eq!(primary.owns_child(parent, &candidate), expected); }
        assert!(child.child("child".into(), "nested".into()).is_err());
        assert_eq!(child.label, "Compare evidence");
        for (id, label) in [("", "work"), ("../outside", "work"), ("project", " "), ("project", "bad\0title")] {
            assert!(ProjectSessionBinding::primary(id.into(), label.into()).is_err());
        }
    }
    #[test]
    fn flat_host_requests_deserialize_at_the_entry_boundary() {
        for input in [
            serde_json::json!({"method":"project_agent","request_id":"a","action":"start","project_id":"p","agent_id":"pero"}),
            serde_json::json!({"method":"project_agent","request_id":"b","action":"snapshot","project_id":"p"}),
            serde_json::json!({"method":"project_agent","request_id":"c","action":"delegate","thread_id":"primary","agent_id":"pero","title":"Review","prompt":"Read the evidence"}),
        ] { assert!(serde_json::from_value::<ProjectAgentRequest>(input).is_ok()); }
        assert!(serde_json::from_value::<ProjectAgentRequest>(serde_json::json!({"method":"project_agent","request_id":"a","action":"snapshot","project_id":"p","grant":true})).is_err());
    }
    #[test]
    fn observed_evidence_retains_partial_fields_and_bounds_excerpts() {
        let mut receipts = Vec::new();
        for (title, status, output) in [
            (Some("Read evidence".into()), Some("in_progress".into()), None),
            (None, Some("completed".into()), Some("observed file contents".into())),
            (None, None, Some("x".repeat(1_001))),
        ] {
            ProjectAgentEvidence::observe(&mut receipts, ProjectAgentEvidenceUpdate {
                tool_call_id: "original-call".into(), title, status, output,
            });
        }
        assert_eq!(receipts[0].title, "Read evidence");
        assert_eq!(receipts[0].status, "completed");
        assert_eq!(receipts[0].output.chars().count(), 1_000);
        assert!(receipts[0].truncated);
        for number in 0..9 {
            ProjectAgentEvidence::observe(&mut receipts, ProjectAgentEvidenceUpdate {
                tool_call_id: number.to_string(), title: None, status: Some("failed".into()), output: None,
            });
        }
        assert_eq!(receipts.len(), 8);
        assert_eq!(receipts[0].tool_call_id, "1");
        assert!(receipts.iter().all(|receipt| receipt.status == "failed"));
    }
    #[test]
    fn pending_questions_follow_session_events() {
        let asked = |id: &str, tool: &str, text: &str, preview: &str| serde_json::json!({
            "request_id": id, "sessionId": "s", "toolCallId": tool,
            "questions": [{"question": text, "header": "Ask", "options": [
                {"label": "Yes", "description": "Accept", "preview": preview},
                {"label": "No", "description": "Decline"},
            ]}],
        });
        let wide = serde_json::json!({
            "request_id": "wide", "sessionId": "s", "toolCallId": "call",
            "questions": (0..5).map(|n| serde_json::json!({
                "question": format!("Question {n}"), "header": "Ask",
                "options": [
                    {"label": format!("A{n}"), "description": "one", "preview": "secret"},
                    {"label": format!("B{n}"), "description": "two"},
                ],
            })).collect::<Vec<_>>(),
        });
        for (name, events, want) in [
            ("insert", vec![("user_questions", asked("q1", "call", "Which?", "draft"))], vec!["q1"]),
            ("replace by request id", vec![
                ("user_questions", asked("q1", "call", "Which?", "draft")),
                ("user_questions", asked("q1", "call", "Updated?", "later")),
            ], vec!["q1"]),
            ("resolve one", vec![
                ("user_questions", asked("q1", "a", "One?", "")),
                ("user_questions", asked("q2", "b", "Two?", "")),
                ("user_questions_resolved", serde_json::json!({"request_id": "q1", "toolCallId": "a"})),
            ], vec!["q2"]),
            ("new turn drops open questions", vec![
                ("user_questions", asked("q1", "call", "Which?", "")),
                ("turn_started", serde_json::Value::Null),
            ], vec![]),
            ("question after the turn stays", vec![
                ("turn_started", serde_json::Value::Null),
                ("user_questions", asked("q1", "call", "Which?", "")),
            ], vec!["q1"]),
            ("a later message is not an answer", vec![
                ("user_questions", asked("q1", "call", "Which?", "")),
                ("user_message", serde_json::json!({"text": "continue"})),
            ], vec!["q1"]),
            ("cap questions and drop option preview", vec![("user_questions", wide)], vec!["wide"]),
        ] {
            let mut pending = Vec::new();
            for (kind, data) in events {
                ProjectQuestion::observe(&mut pending, kind, &data);
            }
            let ids: Vec<_> = pending.iter().map(|item| item.request_id.as_str()).collect();
            assert_eq!(ids, want, "{name}");
            assert!(pending.iter().all(|item| item.questions.len() <= 4
                && item.questions.iter().all(|question| question.options.iter().all(|option| option.preview.is_empty()))), "{name}");
            if name == "replace by request id" {
                assert_eq!(pending[0].questions[0].question, "Updated?");
                assert_eq!(pending[0].tool_call_id, "call");
            }
            if name == "cap questions and drop option preview" {
                assert_eq!(pending[0].questions.len(), 4);
                assert_eq!(pending[0].questions[3].question, "Question 3");
                assert!(pending[0].questions.iter().all(|question| question.options.iter().all(|option| option.preview.is_empty())));
                let stored = serde_json::to_value(&pending[0]).unwrap();
                assert!(stored.to_string().contains("Question 0"));
                assert!(!stored.to_string().contains("preview"));
            }
        }
    }
    #[test]
    fn coordinator_surface_answers_on_the_child_thread() {
        fn asked(id: &str) -> ProjectQuestion {
            use crate::user_questions::{Question, QuestionOption};
            ProjectQuestion {
                request_id: id.into(),
                tool_call_id: format!("call-{id}"),
                questions: vec![Question {
                    question: format!("Question {id}"),
                    header: "Ask".into(),
                    multi_select: false,
                    options: vec![
                        QuestionOption { label: "Yes".into(), description: "Accept".into(), preview: String::new() },
                        QuestionOption { label: "No".into(), description: "Decline".into(), preview: String::new() },
                    ],
                }],
            }
        }
        fn session(thread: &str, parent: Option<&str>, questions: Vec<ProjectQuestion>) -> ProjectAgentSession {
            let primary = ProjectSessionBinding::primary("p".into(), "Primary".into()).unwrap();
            ProjectAgentSession {
                thread_id: thread.into(),
                binding: match parent {
                    Some(parent) => primary.child(parent.into(), "Work".into()).unwrap(),
                    None => primary,
                },
                agent_id: "pero".into(),
                workspace: "/workspace".into(),
                active: true,
                status: "running".into(),
                result: String::new(),
                error: None,
                evidence: vec![],
                questions,
            }
        }
        let snapshot = ProjectAgentSnapshot {
            project_id: "p".into(),
            selected_thread: None,
            sessions: vec![
                session("primary", None, vec![asked("own")]),
                session("child-a", Some("primary"), vec![asked("q1")]),
                session("quiet", Some("primary"), vec![]),
                session("child-b", Some("primary"), vec![asked("q2"), asked("q3")]),
            ],
        };
        for (name, selected, want) in [
            ("primary lists every child question", "primary", vec![("child-a", "q1"), ("child-b", "q2"), ("child-b", "q3")]),
            ("the child transcript keeps its own card", "child-a", vec![]),
            ("another child is not the coordinator", "child-b", vec![]),
            ("an unknown thread sees nothing", "other", vec![]),
        ] {
            let got: Vec<_> = snapshot.coordinator_questions(selected).into_iter()
                .map(|(thread, question)| (thread, question.request_id.as_str())).collect();
            assert_eq!(got, want, "{name}");
        }
        let (thread, question) = snapshot.coordinator_questions("primary")[0];
        let command = crate::HostCommand::AnswerUserQuestions {
            thread_id: thread.to_owned(),
            request_id: question.request_id.clone(),
            reply: crate::user_questions::QuestionReply::Cancelled {},
        };
        let value = serde_json::to_value(&command).unwrap();
        assert_eq!(value["action"], "answer_user_questions");
        assert_eq!(value["thread_id"], "child-a");
        assert_eq!(value["request_id"], "q1");
        assert_eq!(value["reply"]["outcome"], "cancelled");
    }
    #[test]
    fn serialized_child_evidence_is_bounded_and_reports_omissions() {
        use crate::user_questions::{Question, QuestionOption};
        let question_text = "完整问题".repeat(800);
        let question = ProjectQuestion {
            request_id: "q".into(), tool_call_id: "call".into(),
            questions: vec![Question {
                question: question_text.clone(), header: "Ask".into(), multi_select: false,
                options: vec![
                    QuestionOption { label: "Yes".into(), description: "Accept".into(), preview: String::new() },
                    QuestionOption { label: "No".into(), description: "Decline".into(), preview: String::new() },
                ],
            }],
        };
        for (count, output) in [(2, "observed evidence".to_owned()), (100, "证据\n\"".repeat(6_000))] {
            let primary = ProjectSessionBinding::primary("p".into(), "Primary".into()).unwrap();
            let snapshot = ProjectAgentSnapshot {project_id:"p".into(), selected_thread:None,
                sessions:(0..count).map(|i| ProjectAgentSession {thread_id:format!("child-{i}"),
                    binding:primary.child("primary".into(), "Check".into()).unwrap(), agent_id:"pero".into(),
                    workspace:"/workspace".repeat(100), active:false, status:"completed".into(),
                    result:output.clone(), error:None, evidence:vec![],
                    questions: if count == 2 && i == 0 { vec![question.clone()] } else { vec![] }}).collect()};
            let evidence = snapshot.child_evidence();
            assert!(serde_json::to_vec_pretty(&evidence).unwrap().len() <= 120_000);
            assert_eq!(evidence.sessions.len()+evidence.omitted_sessions, count);
            assert_eq!(evidence.omitted_sessions>0, count==100);
            if count==100 {assert!(evidence.sessions[0].result.contains("Excerpt truncated"));}
            if count==2 {
                let child = evidence.sessions.iter().find(|session| session.thread_id == "child-0").unwrap();
                assert_eq!(child.questions[0].questions[0].question, question_text);
            }
        }
    }
    #[test]
    fn delegation_carries_acknowledged_permissions_without_cross_agent_guessing() {
        use crate::session_settings::{SessionSetting, SettingChoice};
        for (parent, child, permission, expected) in [
            ("pero", "pero", Some("read-only"), Some("read-only")),
            ("pero", "pero", Some("auto-review"), Some("auto-review")),
            ("pero", "codex", Some("read-only"), None),
            ("codex", "codex", None, Some("")),
        ] {
            let settings = SessionSettings::new(permission.map(|value| SessionSetting {
                id: "permission".into(), name: "Permission".into(), category: "mode".into(), current: value.into(),
                confirm_team_disable: false,
                choices: vec![SettingChoice {value: value.into(), label: value.into(), description: String::new()}],
            }).into_iter().collect()).unwrap();
            let actual = ProjectDelegationPolicy::inherit(parent, child, &settings);
            match expected {
                None => assert!(actual.is_err()),
                Some("") => assert!(actual.unwrap().initial_settings.is_empty()),
                Some(value) => assert_eq!(actual.unwrap().initial_settings[0].value, value),
            }
        }
    }
}
