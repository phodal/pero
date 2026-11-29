use pero_contracts::mcp::{McpToolDecision, McpToolPolicy};
use pero_runtime::acp::{AgentConfig, TOOL_POLICY_CAPABILITY, sdk::schema::v1::McpServer};
use rmcp::{
    RoleClient, ServiceExt,
    model::{ClientInfo, PaginatedRequestParams},
    service::Peer,
    transport::{
        StreamableHttpClientTransport, streamable_http_client::StreamableHttpClientTransportConfig,
    },
};
use serde::Serialize;
use std::{
    collections::BTreeSet,
    path::{Path, PathBuf},
    process::Stdio,
    thread::JoinHandle,
    time::{Duration, Instant},
};

#[derive(Clone, Eq, Ord, PartialEq, PartialOrd, Serialize)]
pub struct AgentBinding {
    pub workspace_key: String,
    pub agent_id: String,
}

#[derive(Eq, PartialEq)]
pub struct Candidate {
    pub binding: AgentBinding,
    workspace: PathBuf,
    servers: Vec<McpServer>,
    valid: bool,
}

impl Candidate {
    pub fn new(key: &str, workspace: &Path, agent: &AgentConfig) -> Self {
        Self {
            binding: AgentBinding {
                workspace_key: key.into(),
                agent_id: agent.id.clone(),
            },
            workspace: workspace.into(),
            servers: agent.mcp_servers.clone(),
            valid: agent.validate_mcp().is_ok(),
        }
    }
}

#[derive(Clone, Eq, PartialEq, Serialize)]
pub struct ServerInventory {
    name: String,
    // An omitted catalog means the server could not be probed. An empty
    // catalog means discovery completed and found no eligible tools.
    #[serde(skip_serializing_if = "Option::is_none")]
    tools: Option<Vec<String>>,
}

#[derive(Clone, Eq, PartialEq, Serialize)]
pub struct AgentObservation {
    #[serde(flatten)]
    pub binding: AgentBinding,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub mcp_servers: Option<Vec<ServerInventory>>,
}

type Inventory = (Vec<Candidate>, Vec<Vec<ServerInventory>>);

#[derive(Default)]
pub struct Discovery {
    pending: Option<JoinHandle<Option<Inventory>>>,
    completed: Option<(Inventory, Instant)>,
}

impl Discovery {
    pub fn observe(&mut self, candidates: Vec<Candidate>, enabled: bool) -> Vec<AgentObservation> {
        if self
            .pending
            .as_ref()
            .is_some_and(|probe| probe.is_finished())
        {
            self.completed = self
                .pending
                .take()
                .and_then(|probe| probe.join().ok().flatten())
                .map(|result| (result, Instant::now()));
        }
        let current = self
            .completed
            .as_ref()
            .filter(|((inputs, _), _)| *inputs == candidates);
        let observation = candidates
            .iter()
            .enumerate()
            .map(|(index, candidate)| {
                let mcp_servers = if !enabled {
                    None
                } else if candidate.servers.is_empty() {
                    Some(Vec::new())
                } else {
                    current.map(|((_, inventory), _)| inventory[index].clone())
                };
                AgentObservation {
                    binding: candidate.binding.clone(),
                    mcp_servers,
                }
            })
            .collect();
        if enabled
            && self.pending.is_none()
            && candidates
                .iter()
                .any(|candidate| !candidate.servers.is_empty())
            && current.is_none_or(|(_, observed)| observed.elapsed() >= Duration::from_secs(20))
        {
            // Discovery may involve subprocesses and network I/O. Claim polling
            // and Run lease renewal do not wait for a catalog.
            self.pending = Some(std::thread::spawn(move || {
                let runtime = tokio::runtime::Builder::new_current_thread()
                    .enable_all()
                    .build()
                    .ok()?;
                let inventory = runtime.block_on(async {
                    let mut inventory = Vec::with_capacity(candidates.len());
                    for candidate in &candidates {
                        let mut servers = Vec::new();
                        for server in &candidate.servers {
                            if let Some(catalog) = discover_server(server, candidate).await {
                                servers.push(catalog);
                            }
                        }
                        inventory.push(servers);
                    }
                    inventory
                });
                Some((candidates, inventory))
            }));
        }
        observation
    }
}

async fn discover_server(server: &McpServer, candidate: &Candidate) -> Option<ServerInventory> {
    let (name, meta) = match server {
        McpServer::Stdio(server) => (&server.name, &server.meta),
        McpServer::Http(server) => (&server.name, &server.meta),
        McpServer::Sse(server) => (&server.name, &server.meta),
        _ => return None,
    };
    if !valid_name(name) {
        return None;
    }
    let mut catalog = ServerInventory {
        name: name.clone(),
        tools: None,
    };
    if candidate.valid {
        let policy = meta
            .as_ref()
            .and_then(|meta| meta.get(TOOL_POLICY_CAPABILITY))
            .map(|value| serde_json::from_value::<McpToolPolicy>(value.clone()))
            .transpose();
        if let Ok(policy) = policy {
            catalog.tools = tokio::time::timeout(
                Duration::from_secs(4),
                probe(server, &candidate.workspace, policy.as_ref()),
            )
            .await
            .ok()
            .flatten();
        }
    }
    Some(catalog)
}

fn valid_name(name: &str) -> bool {
    !name.trim().is_empty() && name.len() <= 128 && !name.chars().any(char::is_control)
}

async fn probe(
    server: &McpServer,
    workspace: &Path,
    policy: Option<&McpToolPolicy>,
) -> Option<Vec<String>> {
    let client = ClientInfo::default();
    match server {
        McpServer::Stdio(server) => {
            let mut child = tokio::process::Command::new(&server.command)
                .args(&server.args)
                .current_dir(workspace)
                .env_clear()
                .envs(std::env::vars_os().filter(|(name, _)| {
                    matches!(
                        name.to_str(),
                        Some("PATH" | "HOME" | "TMPDIR" | "LANG" | "USER")
                    )
                }))
                .envs(
                    server
                        .env
                        .iter()
                        .filter(|entry| !entry.name.starts_with("PERO_"))
                        .map(|entry| (&entry.name, &entry.value)),
                )
                .stdin(Stdio::piped())
                .stdout(Stdio::piped())
                .stderr(Stdio::null())
                .kill_on_drop(true)
                .spawn()
                .ok()?;
            let peer = client
                .serve((child.stdout.take()?, child.stdin.take()?))
                .await
                .ok()?;
            let tools = list(&peer, policy).await;
            drop(peer);
            let _ = child.kill().await;
            tools
        }
        McpServer::Http(server) => {
            let headers = server
                .headers
                .iter()
                .map(|header| Some((header.name.parse().ok()?, header.value.parse().ok()?)))
                .collect::<Option<mcp_http::header::HeaderMap>>()?;
            let http = mcp_http::Client::builder()
                .default_headers(headers)
                .redirect(mcp_http::redirect::Policy::none())
                .build()
                .ok()?;
            let config = StreamableHttpClientTransportConfig::with_uri(server.url.clone())
                .max_sse_event_size(1_048_576)
                .reinit_on_expired_session(false);
            let peer = client
                .serve(StreamableHttpClientTransport::with_client(http, config))
                .await
                .ok()?;
            let tools = list(&peer, policy).await;
            let _ = peer.cancel().await;
            tools
        }
        _ => None,
    }
}

async fn list(peer: &Peer<RoleClient>, policy: Option<&McpToolPolicy>) -> Option<Vec<String>> {
    if peer.peer_info()?.capabilities.tools.is_none() {
        return Some(Vec::new());
    }
    let mut cursor = None;
    let mut tools = BTreeSet::new();
    for _ in 0..8 {
        let page = peer
            .list_tools(
                cursor.map(|cursor| PaginatedRequestParams::default().with_cursor(Some(cursor))),
            )
            .await
            .ok()?;
        for tool in page.tools {
            if valid_name(&tool.name)
                && policy.is_none_or(|p| {
                    *p.tools.get(tool.name.as_ref()).unwrap_or(&p.default) != McpToolDecision::Deny
                })
            {
                tools.insert(tool.name.into_owned());
            }
            if tools.len() > 512 {
                return None;
            }
        }
        cursor = page.next_cursor;
        if cursor.is_none() {
            return Some(tools.into_iter().collect());
        }
    }
    None
}
