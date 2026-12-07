//! The primary Agent's MCP adapter into the existing Host conversation owner.
use pero_contracts::project_agent::ProjectAgentAction;
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use std::{
    hash::BuildHasher,
    io::{self, BufRead, BufReader, Read, Write},
    net::{TcpListener, TcpStream},
    sync::{mpsc, Arc, Mutex},
    time::Duration,
};

pub(crate) struct ToolCall {
    pub thread_id: String,
    pub request_id: String,
    pub action: Action,
    pub reply: mpsc::SyncSender<Result<Value, String>>,
}
pub(crate) struct Broker {
    address: String,
    credentials: Arc<Mutex<std::collections::HashMap<String, String>>>,
    receiver: mpsc::Receiver<ToolCall>,
}
#[derive(Debug, Deserialize, Serialize)]
#[serde(tag = "action", rename_all = "snake_case", deny_unknown_fields)]
pub(crate) enum Action {
    List {},
    Ontology { request: pero_contracts::project_ontology::AgentRequest },
    IngestMaterials { url: String },
    ListMaterials {},
    ReadMaterial { id: pero_contracts::project_source::ProjectSourceId },
    SaveNote { #[serde(rename = "sourceQuote")] source_quote: String, draft: crate::project_materials::note::NoteDraft },
    MaterialRun { id: String },
    Delegate {#[serde(default)] agent_id: Option<String>, title: String, prompt: String},
    Followup {thread_id: String, prompt: String},
    Cancel {thread_id: String},
}
impl Action {
    pub fn command(self, primary: &str, default_agent: &str) -> Option<ProjectAgentAction> {
        match self {
            Self::List {} | Self::Ontology { .. } | Self::IngestMaterials { .. } | Self::ListMaterials {}
            | Self::ReadMaterial { .. } | Self::MaterialRun { .. } | Self::SaveNote { .. } => None,
            Self::Delegate {agent_id, title, prompt} => Some(ProjectAgentAction::Delegate {
                thread_id: primary.into(), agent_id: agent_id.unwrap_or_else(|| default_agent.into()), title, prompt,
            }),
            Self::Followup {thread_id, prompt} => Some(ProjectAgentAction::Followup {thread_id, prompt}),
            Self::Cancel {thread_id} => Some(ProjectAgentAction::Cancel {thread_id}),
        }
    }
    pub fn target(&self) -> Option<&str> {
        match self {Self::Followup {thread_id,..} | Self::Cancel {thread_id} => Some(thread_id), _ => None}
    }
}
#[derive(Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
struct Envelope {
    token: String,
    request_id: String,
    action: Action,
}

impl Broker {
    pub fn start() -> io::Result<Self> {
        let listener = TcpListener::bind((std::net::Ipv4Addr::LOCALHOST, 0))?;
        let address = listener.local_addr()?.to_string();
        let credentials = Arc::new(Mutex::new(std::collections::HashMap::<String, String>::new()));
        let expected = credentials.clone();
        let (sender, receiver) = mpsc::sync_channel::<ToolCall>(16);
        std::thread::spawn(move || {
            for connection in listener.incoming() {
                let Ok(mut stream) = connection else { break };
                let _ = stream.set_read_timeout(Some(Duration::from_secs(15)));
                let _ = stream.set_write_timeout(Some(Duration::from_secs(15)));
                let result = (|| -> Result<Value, String> {
                    let mut line = String::new();
                    BufReader::new((&mut stream).take(1_048_577)).read_line(&mut line).map_err(|e| e.to_string())?;
                    if line.len() > 1_048_576 { return Err("Project tool input exceeds 1 MiB".into()); }
                    let input: Envelope = serde_json::from_str(&line).map_err(|e| e.to_string())?;
                    let thread_id = expected.lock().unwrap().get(&input.token).cloned()
                        .ok_or("Project tool connection expired")?;
                    let (reply, receive) = mpsc::sync_channel(1);
                    sender.send(ToolCall {thread_id, request_id: input.request_id, action: input.action, reply})
                        .map_err(|_| "Project Host is unavailable")?;
                    receive.recv_timeout(Duration::from_secs(45)).map_err(|_| "Project Host request timed out; inspect the same request before retrying")?
                })();
                let response = match result {Ok(value) => json!({"ok":true,"value":value}), Err(error) => json!({"ok":false,"error":error})};
                if serde_json::to_writer(&mut stream, &response).is_ok() { let _ = writeln!(stream); }
            }
        });
        Ok(Self {address, credentials, receiver})
    }
    pub fn drain(&self) -> Vec<ToolCall> { self.receiver.try_iter().collect() }
    pub fn server(&self, thread: &str) -> Result<pero_runtime::acp::sdk::schema::v1::McpServer, String> {
        use pero_runtime::acp::sdk::schema::v1::{McpServer, McpServerStdio};
        let executable = std::env::current_exe().map_err(|e| e.to_string())?;
        let seed = std::collections::hash_map::RandomState::new();
        let token = format!("{:016x}{:016x}", seed.hash_one("project-tools-a"), seed.hash_one("project-tools-b"));
        let mut credentials = self.credentials.lock().unwrap();
        credentials.retain(|_, primary| primary != thread);
        credentials.insert(token.clone(), thread.into());
        Ok(McpServer::Stdio(McpServerStdio::new("pero-project", executable).args(vec![
            "--project-tools".into(), self.address.clone(), token, thread.into(),
        ])))
    }
}

/// A small MCP stdio process. It owns no sessions, task state, files or credentials.
pub(crate) fn serve(address: &str, token: &str, thread: &str) -> io::Result<()> {
    for line in io::stdin().lock().lines() {
        let input: Value = match serde_json::from_str(&line?) {Ok(value) => value, Err(_) => continue};
        let Some(id) = input.get("id").cloned() else { continue };
        let result = match input["method"].as_str() {
            Some("initialize") => Ok(json!({"protocolVersion": input["params"]["protocolVersion"].as_str().unwrap_or("2024-11-05"),
                "capabilities":{"tools":{}},"serverInfo":{"name":"pero-project","version":"1"}})),
            Some("ping") => Ok(json!({})),
            Some("tools/list") => {
                let save_note = json!({
                "name":"project_materials_save_note",
                "description":"Organize pasted text or selected text attachments into a Notebook in the current Project Materials. Use after the user asks to organize or save the material. Host retains the matched original verbatim. Return the pinned Notebook link and report whether the Project association succeeded. If association_pending, reuse the same request_id and draft to retry the link.",
                "annotations":{"readOnlyHint":false,"destructiveHint":false,"idempotentHint":true,"openWorldHint":false},
                "inputSchema":{"type":"object","additionalProperties":false,"required":["request_id","sourceQuote","draft"],"properties":{
                    "request_id":{"type":"string","minLength":1,"maxLength":128,"description":"Stable request identity for this draft. Retry it with the same parameters."},
                    "sourceQuote":{"type":"string","minLength":1,"maxLength":200,"description":"A distinctive exact phrase from the user message or selected text attachment to preserve. Can match an earlier message when the user confirms."},
                    "draft":{"type":"object","additionalProperties":false,"required":["title","sections","sourceHeading"],"properties":{
                        "title":{"type":"string","minLength":1,"maxLength":200},
                        "sourceHeading":{"type":"string","minLength":1,"maxLength":200,"description":"Heading for the verbatim original, in the user's language."},
                        "sections":{"type":"array","minItems":1,"maxItems":24,"items":{
                            "type":"object","additionalProperties":false,"required":["heading","paragraphs"],"properties":{
                                "heading":{"type":"string","minLength":1,"maxLength":200},
                                "paragraphs":{"type":"array","minItems":1,"maxItems":32,"items":{"type":"string","minLength":1,"maxLength":32768}}
                            }
                        }}
                    }}
                }}
                });
                Ok(json!({"tools":[{
                "name":"project_work",
                "description":"Delegate bounded work to a separate Agent conversation in this Project; list original session states and evidence, append instructions to a child, or request cancellation. Only the Project's primary Agent has this tool. Delegated work runs asynchronously in a retained isolated workspace. A completed turn is execution evidence, not verification. Use list to inspect results and cite the exact thread_id in your summary. Do not repeatedly poll or claim success before terminal evidence. Child changes remain in their workspace; no automatic merge.",
                "inputSchema":{"type":"object","additionalProperties":false,"required":["action"],"properties":{
                    "action":{"type":"string","enum":["list","delegate","followup","cancel"]},
                    "request_id":{"type":"string","description":"Stable identity for delegate retries. Use a new ID for new work."},
                    "thread_id":{"type":"string"},"agent_id":{"type":"string"},"title":{"type":"string"},"prompt":{"type":"string"}
                }}
            }, {
                "name":"project_ontology",
                "description":include_str!("../../../agent/skills/project-ontology/SKILL.md").split_once("\n---\n").map(|(_, body)| body.trim()).unwrap_or("Propose assertions in the current Research Project."),
                "inputSchema":{"type":"object","additionalProperties":false,"required":["operation"],"properties":{
                    "operation":{"enum":["list","page","propose"]},
                    "paperId":{"type":"string"},"documentId":{"type":"string"},"fileDigest":{"type":"string"},
                    "page":{"type":"integer","minimum":1},"startLine":{"type":"integer","minimum":1},"endLine":{"type":"integer","minimum":1},
                    "triple":{"type":"object","additionalProperties":false,"required":["subject","subjectType","predicate","object","objectType"],"properties":{
                        "subject":{"type":"string"},"subjectType":{"type":"string"},"predicate":{"type":"string"},"object":{"type":"string"},"objectType":{"type":"string"}
                    }}
                }}
            }, {
                "name":"project_materials",
                "description":"Use only in the current Project. Ingest a user-selected public GitHub repository and its documented paper and webpage, save and link exact source snapshots, and queue ontology analysis. List or read saved materials, or check the analysis by its Automation request ID.",
                "inputSchema":{"type":"object","additionalProperties":false,"required":["operation"],"properties":{
                    "operation":{"enum":["ingest","list","read","status"]},
                    "url":{"type":"string","description":"A user-selected public https://github.com/OWNER/REPO URL for ingest"},
                    "id":{"type":"string","description":"A saved material ID for read, or the Automation request ID for status"}
                }}
            }, save_note]}))
            },
            Some("tools/call") if matches!(input["params"]["name"].as_str(), Some("project_work" | "project_ontology" | "project_materials" | "project_materials_save_note")) => {
                let mut args = input["params"]["arguments"].clone();
                let outcome = match input["params"]["name"].as_str() {
                    Some("project_ontology") => forward(address, token, thread, json!({"action":"ontology","request":args})),
                    Some("project_materials_save_note") => match args.as_object_mut() {
                        Some(fields) if fields.get("request_id").is_some_and(Value::is_string) => {
                            fields.insert("action".into(), json!("save_note"));
                            forward(address, token, thread, args)
                        }
                        _ => Err("A stable request_id is required to save the project note".into()),
                    },
                    Some("project_materials") => {
                        #[derive(Deserialize)]
                        #[serde(tag="operation", rename_all="snake_case", deny_unknown_fields)]
                        enum Materials {
                            Ingest { url: String }, List {},
                            Read { id: pero_contracts::project_source::ProjectSourceId },
                            Status { id: String },
                        }
                        match serde_json::from_value(args) {
                            Ok(Materials::Ingest { url }) => forward(address, token, thread, json!({"action":"ingest_materials","url":url})),
                            Ok(Materials::List {}) => forward(address, token, thread, json!({"action":"list_materials"})),
                            Ok(Materials::Read { id }) => forward(address, token, thread, json!({"action":"read_material","id":id})),
                            Ok(Materials::Status { id }) => {
                                // The envelope's request_id is transport correlation, not the Automation ID.
                                forward(address, token, thread, json!({"action":"material_run","id":id}))
                            }
                            Err(error) => Err(error.to_string()),
                        }
                    }
                    _ => forward(address, token, thread, args),
                };
                Ok(match outcome {
                    Ok(value) => json!({"content":[{"type":"text","text":serde_json::to_string_pretty(&value)?}]}),
                    Err(error) => json!({"isError":true,"content":[{"type":"text","text":error}]}),
                })
            }
            _ => Err("Unknown Project MCP method".to_string()),
        };
        let response = match result {
            Ok(result) => json!({"jsonrpc":"2.0","id":id,"result":result}),
            Err(message) => json!({"jsonrpc":"2.0","id":id,"error":{"code":-32601,"message":message}}),
        };
        let mut stdout = io::stdout().lock();
        serde_json::to_writer(&mut stdout, &response)?;
        writeln!(stdout)?;
        stdout.flush()?;
    }
    Ok(())
}
fn forward(address: &str, token: &str, thread: &str, mut args: Value) -> Result<Value, String> {
    let request_id = args.as_object_mut().and_then(|args| args.remove("request_id"))
        .map(|value| value.as_str().map(str::to_owned).ok_or("request_id must be a string"))
        .transpose()?.unwrap_or_else(|| format!("tool-{:x}", std::collections::hash_map::RandomState::new().hash_one(thread)));
    let action: Action = serde_json::from_value(args).map_err(|error| error.to_string())?;
    let mut stream = TcpStream::connect(address).map_err(|e| e.to_string())?;
    stream.set_read_timeout(Some(Duration::from_secs(50))).map_err(|e| e.to_string())?;
    serde_json::to_writer(&mut stream, &Envelope {token: token.into(), request_id, action}).map_err(|e| e.to_string())?;
    writeln!(stream).map_err(|e| e.to_string())?;
    let mut line = String::new();
    BufReader::new(stream.take(2_097_153)).read_line(&mut line).map_err(|e| e.to_string())?;
    let response: Value = serde_json::from_str(&line).map_err(|e| e.to_string())?;
    if response["ok"] == true {Ok(response["value"].clone())} else {Err(response["error"].as_str().unwrap_or("Project Host unavailable").into())}
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn broker_credentials_bind_the_original_primary_and_expire_on_rebind() {
        let broker = Broker::start().unwrap();
        let credential = |thread| {
            let value = serde_json::to_value(broker.server(thread).unwrap()).unwrap();
            value["args"][2].as_str().unwrap().to_owned()
        };
        let first = credential("primary-a");
        let second = credential("primary-b");
        assert_ne!(first, second);
        for (token, expected, claimed) in [(first.clone(), "primary-a", "primary-b"), (second, "primary-b", "primary-a")] {
            let address = broker.address.clone();
            let client = std::thread::spawn(move || forward(&address, &token, claimed, json!({"action":"list"})));
            let call = broker.receiver.recv_timeout(Duration::from_secs(5)).unwrap();
            assert_eq!(call.thread_id, expected);
            call.reply.send(Ok(json!({"checked":true}))).unwrap();
            assert_eq!(client.join().unwrap().unwrap(), json!({"checked":true}));
        }
        credential("primary-a");
        assert!(forward(&broker.address, &first, "primary-a", json!({"action":"list"})).unwrap_err().contains("expired"));
    }
}
