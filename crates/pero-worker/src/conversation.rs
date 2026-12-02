//! A review point belongs to one live, owner-selected ACP conversation.
use crate::approval::OwnerDecision;
use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, Default, Deserialize, PartialEq, Serialize)]
pub struct Review {
    pub session_id: String,
    pub turn: u64,
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub previous_id: String,
}

#[derive(Debug, Deserialize, Serialize)]
pub struct Message {
    pub request_id: String,
    pub kind: Kind,
    pub text: String,
}

#[derive(Debug, Deserialize, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Kind {
    Reply,
    Finish,
}

#[derive(Deserialize, Serialize)]
pub struct Delivery {
    #[serde(flatten)]
    pub review: Review,
    pub action: Option<Message>,
}

#[derive(Deserialize, Serialize)]
#[serde(tag = "type", content = "value", rename_all = "snake_case")]
pub enum OwnerInput {
    Permission(OwnerDecision),
    Conversation(Delivery),
}
