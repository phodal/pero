//! Advertised ACP model selection surface for an open session.
use agent_client_protocol::schema::v1::*;
use agent_client_protocol::UntypedMessage;
use serde_json::{json, Value};
use std::collections::HashSet;

#[derive(Clone, Default)]
pub(super) enum ModelApi {
    Config {
        id: String,
        available: HashSet<String>,
    },
    Legacy {
        available: HashSet<String>,
    },
    #[default]
    Unavailable,
}

impl ModelApi {
    pub(super) fn from_session(session: &Value) -> Self {
        if let Some(config) = session["configOptions"].as_array().and_then(|options| {
            options
                .iter()
                .find(|option| option["category"] == "model" || option["id"] == "model")
        }) {
            if let Some(id) = config["id"].as_str() {
                let mut available = HashSet::new();
                collect_model_options(&config["options"], &mut available);
                return Self::Config {
                    id: id.into(),
                    available,
                };
            }
        }
        if let Some(models) = session["models"]["availableModels"].as_array() {
            let available: HashSet<_> = models
                .iter()
                .filter_map(|model| model["modelId"].as_str().map(str::to_owned))
                .collect();
            if !available.is_empty() {
                return Self::Legacy { available };
            }
        }
        Self::Unavailable
    }

    pub(super) fn request(
        &self,
        session_id: &SessionId,
        model: &str,
    ) -> agent_client_protocol::Result<UntypedMessage> {
        let advertised = match self {
            Self::Config { available, .. } | Self::Legacy { available } => {
                available.contains(model)
            }
            Self::Unavailable => false,
        };
        if !advertised {
            return Err(agent_client_protocol::Error::new(
                -32602,
                "Model is not advertised by this Agent",
            ));
        }
        match self {
            Self::Config { id, .. } => UntypedMessage::new(
                "session/set_config_option",
                SetSessionConfigOptionRequest::new(
                    session_id.clone(),
                    SessionConfigId::new(id.clone()),
                    SessionConfigValueId::new(model.to_owned()),
                ),
            ),
            Self::Legacy { .. } => UntypedMessage::new(
                "session/set_model",
                json!({ "sessionId": session_id, "modelId": model }),
            ),
            Self::Unavailable => unreachable!(),
        }
    }

    pub(super) fn apply_response(
        &self,
        session: &mut Value,
        response: Value,
        model: &str,
    ) -> agent_client_protocol::Result<()> {
        match self {
            Self::Config { .. } => {
                let parsed: SetSessionConfigOptionResponse = serde_json::from_value(response)
                    .map_err(agent_client_protocol::Error::into_internal_error)?;
                session["configOptions"] = serde_json::to_value(parsed.config_options)
                    .map_err(agent_client_protocol::Error::into_internal_error)?;
            }
            Self::Legacy { .. } => {
                if !response.is_object() {
                    return Err(agent_client_protocol::Error::invalid_params());
                }
                session["models"]["currentModelId"] = json!(model);
            }
            Self::Unavailable => return Err(agent_client_protocol::Error::invalid_params()),
        }
        Ok(())
    }
}

fn collect_model_options(options: &Value, available: &mut HashSet<String>) {
    if let Some(options) = options.as_array() {
        for option in options {
            if let Some(value) = option["value"].as_str() {
                available.insert(value.to_owned());
            }
            collect_model_options(&option["options"], available);
        }
    }
}

