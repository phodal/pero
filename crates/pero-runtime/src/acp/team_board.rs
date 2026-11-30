//! Read-only Team board on one admitted Host/ACP connection.
use agent_client_protocol::schema::v1::SessionId;
use agent_client_protocol::{Agent, ConnectionTo, UntypedMessage};
use pero_contracts::HostEvent;
use pero_contracts::mcp_runtime::McpRuntimeSession;
use pero_contracts::team_board::{TeamBoard, TeamTaskDetail, TeamTaskRef};
use serde::Deserialize;
use serde_json::{Value, json};
use std::sync::{Arc, Mutex, mpsc::Sender};

pub(super) const CAPABILITY: &str = "pero.teamBoard";
pub(super) const DETAIL_CAPABILITY: &str = "pero.teamTaskDetail";
pub(super) const LIVE_CAPABILITY: &str = "pero.teamBoardLive";
pub(super) const CHANGE_METHOD: &str = "_pero/team/board_changed";
const METHOD: &str = "_pero/team/board";
const READ_TIMEOUT: std::time::Duration = std::time::Duration::from_secs(8);

pub struct TeamBoardRead {
    pub request_id: String,
    pub thread_id: String,
    pub incarnation: u64,
    pub task: Option<TeamTaskRef>,
    pub reply: Sender<HostEvent>,
}

#[derive(Deserialize)]
struct Board {
    #[serde(rename = "sessionId")]
    session_id: String,
    #[serde(flatten)]
    snapshot: TeamBoard,
}

pub(super) fn invalidation(params: Value, state: &McpRuntimeSession) -> Option<Value> {
    let session = params["sessionId"].as_str()?;
    let revision = params["revision"].as_u64()?;
    if state.closed || state.session_id.as_deref() != Some(session)
        || !(1..=9_007_199_254_740_991).contains(&revision)
    {
        return None;
    }
    Some(json!({"incarnation": state.incarnation, "revision": revision}))
}

fn project(response: Value, session_id: &str) -> Result<Value, &'static str> {
    let board: Board = serde_json::from_value(response).map_err(|_| "invalid_response")?;
    if board.session_id != session_id
        || board.snapshot.tasks.len() > 256
        || (!board.snapshot.enabled && !board.snapshot.tasks.is_empty())
    {
        return Err("invalid_response");
    }
    // The shell receives only display fields, not model task descriptions or
    // internal metadata. Numeric task and board revisions belong to this root.
    Ok(json!(board.snapshot))
}

fn project_detail(response: Value, session_id: &str, task: &TeamTaskRef) -> Result<Value, &'static str> {
    if response["sessionId"].as_str() != Some(session_id) {
        return Err("invalid_response");
    }
    let detail: TeamTaskDetail = serde_json::from_value(response).map_err(|_| "invalid_response")?;
    if detail.id != task.id || detail.revision != task.revision || detail.description.len() > 16_384 {
        return Err("invalid_response");
    }
    Ok(json!(detail))
}

impl TeamBoardRead {
    fn matches(&self, state: &McpRuntimeSession, session: &str) -> bool {
        !state.closed
            && self.thread_id == state.thread_id
            && self.incarnation == state.incarnation
            && state.session_id.as_deref() == Some(session)
    }

    pub fn finish(self, result: Result<Value, &'static str>) {
        let (kind, data) = match result {
            Ok(detail) if self.task.is_some() => (
                "team_task_detail",
                json!({"incarnation":self.incarnation,"task":detail}),
            ),
            Ok(board) => (
                "team_board",
                json!({"incarnation":self.incarnation,"board":board}),
            ),
            Err(reason) => (
                "team_board_error",
                json!({"incarnation":self.incarnation,"reason":reason}),
            ),
        };
        let mut event = HostEvent::new(kind, Some(self.request_id), String::new());
        event.thread_id = Some(self.thread_id);
        event.data = data;
        let _ = self.reply.send(event);
    }
}

pub(super) fn dispatch(
    connection: &ConnectionTo<Agent>,
    session: &SessionId,
    available: bool,
    details_available: bool,
    live: Arc<Mutex<McpRuntimeSession>>,
    request: TeamBoardRead,
) {
    let session_id = session.to_string();
    if !request.matches(&live.lock().unwrap(), &session_id) {
        request.finish(Err("stale"));
        return;
    }
    if !available || (request.task.is_some() && !details_available) {
        request.finish(Err("unsupported"));
        return;
    }
    let mut params = json!({"sessionId":session});
    if let Some(task) = &request.task {
        params["task"] = json!(task);
    }
    let Ok(message) = UntypedMessage::new(METHOD, params) else {
        request.finish(Err("unavailable"));
        return;
    };
    let response = connection.send_request(message).block_task();
    tokio::spawn(async move {
        let result = tokio::time::timeout(READ_TIMEOUT, response).await;
        if !request.matches(&live.lock().unwrap(), &session_id) {
            request.finish(Err("stale"));
            return;
        }
        let result = match result {
            Ok(Ok(value)) => match &request.task {
                Some(task) => project_detail(value, &session_id, task),
                None => project(value, &session_id),
            },
            _ => Err("unavailable"),
        };
        request.finish(result);
    });
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn invalidation_cannot_cross_sessions_or_outlive_the_connection() {
        let mut state = McpRuntimeSession::new("pero".into(), "a".into(), 9, 0, vec![]);
        let hint = json!({"sessionId": "root", "revision": 4, "description": "not a projection"});
        assert_eq!(invalidation(hint.clone(), &state), None);
        state.session_id = Some("other".into());
        assert_eq!(invalidation(hint.clone(), &state), None);
        state.session_id = Some("root".into());
        assert_eq!(invalidation(hint.clone(), &state), Some(json!({"incarnation":9,"revision":4})));
        assert_eq!(invalidation(json!({"sessionId":"root","revision":0}), &state), None);
        state.closed = true;
        assert_eq!(invalidation(hint, &state), None);
    }

    #[test]
    fn expanded_detail_is_bound_to_the_expected_root_task_and_revision() {
        let value = json!({"sessionId":"root","id":"1","revision":3,"description":"Line 1\nLine 2","other":"private"});
        let target = TeamTaskRef { id: "1".into(), revision: 3 };
        assert_eq!(project_detail(value.clone(),"foreign",&target),Err("invalid_response"));
        assert_eq!(project_detail(value.clone(),"root",&TeamTaskRef { id:"2".into(), revision:3 }),Err("invalid_response"));
        assert_eq!(project_detail(value.clone(),"root",&TeamTaskRef { id:"1".into(), revision:4 }),Err("invalid_response"));
        assert_eq!(project_detail(value,"root",&target).unwrap(),json!({"id":"1","revision":3,"description":"Line 1\nLine 2"}));
    }

    #[test]
    fn board_is_validated_against_the_exact_session_and_only_exposes_display_fields() {
        let mut board = json!({"sessionId":"b","revision":5,"enabled":true,
            "tasks":[{"id":"1","subject":"Verify","description":"hidden","owner":"session-x","ownerName":"verify/checker","status":"in_progress","revision":2,"ready":false}]});
        assert_eq!(project(board.clone(), "a"), Err("invalid_response"));
        assert_eq!(
            project(board.clone(), "b").unwrap()["tasks"][0],
            json!({"id":"1","subject":"Verify","owner":"session-x","ownerName":"verify/checker","status":"in_progress","revision":2,"ready":false})
        );
        board["enabled"] = json!(false);
        assert_eq!(project(board, "b"), Err("invalid_response"));
    }
}
