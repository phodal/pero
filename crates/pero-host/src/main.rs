use pero_contracts::{HostEvent, RemoteConnectionPreference};
use std::{
    io::{self, BufRead, Write},
    sync::atomic::{AtomicBool, Ordering},
};
mod router;
mod terminal;
mod agents;
mod artifacts;
mod workspace_changes;
mod automation;
mod automation_store;
// The environment handoff is exercised by tests until production routes use it.
#[cfg(test)]
mod environment_uses;
#[cfg(test)]
mod environment_execution;
mod apps;
mod app_startup;
mod app_canvas;
mod research_assets;
#[cfg(test)]
mod capability_wire_host;
mod project_resources;
mod project_sources;
mod project_materials;
mod project_ontology;
mod project_tools;
mod notebook_projects;
mod paper_reproduction;
mod local_repo;
mod contributions;
mod documents;
mod icons;
mod insights;
mod local_worker;
mod mcp;
mod workspace;
mod workspace_files;
mod pull_requests;

// All producers serialize, write and flush under the same stdout lock.
static STDIO_SEALED: AtomicBool = AtomicBool::new(false);

fn write_frame(output: &mut impl Write, event: &HostEvent) -> io::Result<()> {
    let mut frame = serde_json::to_vec(event)?;
    frame.push(b'\n');
    output.write_all(&frame)?;
    output.flush()
}

fn emit(event: HostEvent) -> io::Result<()> {
    let mut stdout = io::stdout().lock();
    if STDIO_SEALED.load(Ordering::Relaxed) {
        return Ok(());
    }
    write_frame(&mut stdout, &event)
}

// Agent writers may still unwind after stdin closes. Let an in-flight
// frame finish, then forbid new writes before main exits.
fn finish_stdio() -> io::Result<()> {
    let mut stdout = io::stdout().lock();
    STDIO_SEALED.store(true, Ordering::Relaxed);
    stdout.flush()
}

fn main() -> io::Result<()> {
    let args: Vec<_> = std::env::args().collect();
    if args.get(1).map(String::as_str) == Some("--project-tools") && args.len() == 5 {
        return project_tools::serve(&args[2], &args[3], &args[4]);
    }
    if std::env::args().nth(1).as_deref() != Some("--stdio") {
        eprintln!("Usage: pero-host --stdio (bootstrap probe only)");
        std::process::exit(2);
    }
    let mut terminals = terminal::Terminals::default();
    let mut agents = agents::Manager::new(std::env::current_dir()?);
    let settings_path = std::env::var_os("PERO_SETTINGS_PATH").map(std::path::PathBuf::from);
    let apps = apps::Apps::new(settings_path.as_deref());
    let _apps_shutdown = apps.shutdown_guard();
    agents.apps = Some(apps.clone());
    let mut workspace_store = settings_path
        .as_deref()
        .map(pero_runtime::workspace_store::WorkspaceStore::new);
    let mut documents = pero_runtime::file_documents::FileDocuments::default();
    let artifacts = artifacts::Artifacts::new(settings_path.as_deref());
    let changes = workspace_changes::Changes::new(settings_path.as_deref());
    let workers = local_worker::LocalWorkers::new(settings_path.as_deref());
    let mut mcp = mcp::Mcp::new(settings_path.as_deref());
    let mut icons = icons::Icons::new(settings_path.as_deref());
    let locale = settings_path
        .as_deref()
        .and_then(pero_runtime::settings::load_locale)
        .unwrap_or_else(|| {
            pero_contracts::i18n::normalize(
                &std::env::var("PERO_LOCALE").unwrap_or_else(|_| "en".into()),
            )
            .into()
        });
    emit(HostEvent::new("settings", None, locale.clone()))?;
    emit(HostEvent::message("ready", None, "status.host_ready"))?;
    let mut computer = HostEvent::new("computer_settings", None, String::new());
    computer.data = serde_json::json!(settings_path.as_deref()
        .map(pero_runtime::settings::load_computer).unwrap_or_default());
    emit(computer)?;
    emit(icons.snapshot(None))?;
    let mut automation = automation::Automation::open(settings_path.as_deref(), &mut agents);
    let material_intakes = project_materials::Intakes::new();
    let (input_tx, input_rx) = std::sync::mpsc::sync_channel(64);
    std::thread::spawn(move || {
        for line in io::stdin().lock().lines() {
            if input_tx.send(line).is_err() { break; }
        }
    });
    loop {
        for event in mcp.poll(&mut agents) { emit(event)?; }
        agents.poll_project_tools(&material_intakes, &automation);
        material_intakes.poll(&mut automation, &agents);
        agents.reconcile_paper_runs();
        if let Ok(owner) = &mut automation {
            if let Some(event) = owner.tick(&mut agents) { emit(event)?; }
        }
        let line = match input_rx.recv_timeout(std::time::Duration::from_millis(250)) {
            Ok(line) => line?,
            Err(std::sync::mpsc::RecvTimeoutError::Timeout) => continue,
            Err(std::sync::mpsc::RecvTimeoutError::Disconnected) => break,
        };
        match router::parse_frame(&line) {
            router::HostRoute::ProjectAgent(value) => agents.dispatch_project_agent(value),
            router::HostRoute::PullRequests(value) => pull_requests::dispatch(value, &agents),
            router::HostRoute::WorkspaceFiles(value) => workspace_files::dispatch(value, &agents),
            router::HostRoute::WorkspaceChanges(value) => emit(changes.dispatch(value, &agents))?,
            router::HostRoute::Artifacts(value) => emit(artifacts.dispatch(value, &agents))?,
            router::HostRoute::Automation { request_id, value } => {
                let event = match &mut automation {
                    Ok(owner) => owner.dispatch(value, &mut agents),
                    Err(error) => HostEvent::new("automation_error", request_id, error.clone()),
                };
                emit(event)?;
            }
            router::HostRoute::Terminal(value) => terminals.dispatch(value),
            router::HostRoute::SettingsMcp(value) => agents.dispatch_mcp(value),
            router::HostRoute::McpSession(value) => agents.dispatch_mcp_session(value),
            router::HostRoute::Icons(value) => emit(icons.dispatch(value))?,
            router::HostRoute::Mcp(value) => {
                if let Some(event) = mcp.dispatch(value, &agents, &locale) {
                    emit(event)?;
                }
            }
            router::HostRoute::SettingsHarness {
                request_id,
                request,
            } => {
                let mut event = HostEvent::new("harness_settings_error", request_id, String::new());
                if let Some(request) = request
                    && settings_path
                        .as_deref()
                        .is_some_and(|path| pero_runtime::settings::save_harness(path, &request.settings).is_ok())
                {
                    agents.configure_harness(&request.settings, request.api_key);
                    event.kind = "harness_settings_saved".into();
                }
                emit(event)?;
            }
            router::HostRoute::SettingsComputer {
                request_id,
                request,
            } => {
                use pero_contracts::computer_runtime::ComputerSettingsRequest;
                use pero_runtime::settings::{load_computer, update_computer};
                let mut event = HostEvent::new("computer_settings_error", request_id, String::new());
                if let Some(request) = request {
                    let path = settings_path.as_deref();
                    let settings = match request {
                        ComputerSettingsRequest::Get {} => Some(path.map(load_computer).unwrap_or_default()),
                        ComputerSettingsRequest::Set { enabled, .. } => path
                            .and_then(|path| update_computer(path, |settings| settings.enabled = enabled).ok()),
                        ComputerSettingsRequest::SetApplication {
                            application_id,
                            allowed,
                            ..
                        } => path.and_then(|path| {
                            update_computer(path, |settings| {
                                settings.set_application_allowed(application_id, allowed);
                            })
                            .ok()
                        }),
                    };
                    if let Some(settings) = settings {
                        event.kind = "computer_settings".into();
                        event.data = serde_json::json!(settings);
                    }
                }
                emit(event)?;
            }
            router::HostRoute::SettingsEngram {
                request_id,
                request,
            } => {
                use pero_contracts::engram::{EngramSettings, EngramSettingsRequest};
                let mut event = HostEvent::new("engram_settings_error", request_id, String::new());
                if let Some(request) = request {
                    let workspace = agents.workspace().to_path_buf();
                    let outcome = match request {
                        EngramSettingsRequest::Get => Ok(()),
                        EngramSettingsRequest::Set { enabled, binary } => {
                            let settings = EngramSettings { enabled, binary };
                            match settings_path.as_deref() {
                                Some(path) => pero_runtime::settings::save_engram(path, &settings)
                                    .map_err(|_| "engram.invalid"),
                                None => Err("engram.data_home"),
                            }
                        }
                        EngramSettingsRequest::Document { scope, text } => {
                            match settings_path.as_deref().and_then(|path| path.parent()) {
                                None => Err("engram.data_home"),
                                Some(home) => match scope.as_str() {
                                    "global" => pero_runtime::memory::write(home, None, &text),
                                    "project" => workspace
                                        .canonicalize()
                                        .map_err(|_| "engram.workspace")
                                        .and_then(|path| {
                                            pero_runtime::memory::write(
                                                home,
                                                Some(&pero_runtime::engram::project_key(&path)),
                                                &text,
                                            )
                                        }),
                                    _ => Err("engram.document"),
                                },
                            }
                        }
                    };
                    match outcome {
                        Ok(()) => {
                            let settings = settings_path
                                .as_deref()
                                .map(pero_runtime::settings::load_engram)
                                .unwrap_or_default();
                            event.kind = "engram_settings".into();
                            event.data = serde_json::json!(pero_runtime::memory::page(
                                &settings,
                                settings_path.as_deref().and_then(|path| path.parent()),
                                &workspace,
                            ));
                        }
                        Err(key) => event.text = key.into(),
                    }
                }
                emit(event)?;
            }
            router::HostRoute::SettingsWorkbench(request) => {
                use pero_contracts::workbench::WorkbenchSettingsRequest;
                let result = request
                    .zip(settings_path.as_deref())
                    .and_then(|(request, path)| match request {
                        WorkbenchSettingsRequest::Get => {
                            Some(pero_runtime::settings::load_workbench(path))
                        }
                        WorkbenchSettingsRequest::Set { preferences } => {
                            pero_runtime::settings::save_workbench(path, &preferences)
                                .ok()
                                .map(|_| preferences)
                        }
                    });
                let event = if let Some(preferences) = result {
                    let mut event = HostEvent::new("workbench_settings", None, String::new());
                    event.data = serde_json::to_value(preferences)?;
                    event
                } else {
                    HostEvent::message("error", None, "error.preferences")
                };
                emit(event)?;
            }
            router::HostRoute::Workspace(value) => {
                emit(workspace::dispatch(workspace_store.as_mut(), &mut documents, value))?;
            }
            router::HostRoute::ProjectSources(value) => {
                emit(project_sources::dispatch(
                    settings_path.as_deref(),
                    value,
                    insights::now_ms().get().max(0) as u64,
                ))?;
            }
            router::HostRoute::Contribution(value) => contributions::dispatch(value),
            router::HostRoute::Documents(value) => {
                if let Some(event) =
                    documents::dispatch(&mut documents, workspace_store.as_mut(), value)
                {
                    emit(event)?;
                }
            }
            router::HostRoute::AppAutomation {
                request_id,
                request,
            } => {
                let result = request.and_then(|request| {
                    apps.require_grant(&request.name, "automation")?;
                    let owner = automation.as_mut().map_err(|error| error.clone())?;
                    let response =
                        owner.app_request(request.name.as_str(), request.request, &mut agents);
                    serde_json::to_value(response).map_err(|e| e.to_string())
                });
                let mut event = HostEvent::new("apps_result", request_id, String::new());
                event.data = match result {
                    Ok(value) => serde_json::json!({"ok": true, "value": value}),
                    Err(error) => serde_json::json!({"ok": false, "error": error}),
                };
                emit(event)?;
            }
            router::HostRoute::Apps(value) => apps.dispatch_async(value, &mut agents),
            router::HostRoute::LocalWorker(value) => {
                workers.dispatch(value, settings_path.as_deref(), agents.catalog());
            }
            router::HostRoute::AgentAction(value) => agents.dispatch(value),
            router::HostRoute::SettingsRemote {
                request_id,
                request,
            } => {
                let saved = request
                    .zip(settings_path.as_deref())
                    .is_some_and(|(request, path)| {
                        let connection = match &request.connection {
                            RemoteConnectionPreference::Configured(connection) => Some(connection),
                            RemoteConnectionPreference::Disconnected(()) => None,
                        };
                        pero_runtime::settings::save_remote_connection(path, connection).is_ok()
                    });
                emit(HostEvent::new(
                    if saved {
                        "remote_settings_saved"
                    } else {
                        "remote_settings_error"
                    },
                    request_id,
                    String::new(),
                ))?;
            }
            router::HostRoute::SettingsLocale(locale) => {
                let event = match (locale.as_deref(), settings_path.as_deref()) {
                    (Some(locale), Some(path))
                        if pero_runtime::settings::save_locale(path, locale).is_ok() =>
                    {
                        HostEvent::new("settings", None, locale.into())
                    }
                    _ => HostEvent::message("error", None, "error.settings"),
                };
                emit(event)?;
            }
            router::HostRoute::Echo(request) => emit(pero_runtime::echo(request))?,
            router::HostRoute::Invalid => {
                emit(HostEvent::message("error", None, "error.invalid_request"))?;
            }
        }
    }
    if let Ok(owner) = &mut automation { owner.shutdown(&mut agents); }
    drop(agents);
    finish_stdio()
}

#[cfg(test)]
mod stdio_tests {
    use super::*;

    #[test]
    fn host_records_stay_newline_delimited_through_short_writes_and_eof() {
        #[derive(Default)]
        struct ShortWriter {
            bytes: Vec<u8>,
            flushes: usize,
        }
        impl Write for ShortWriter {
            fn write(&mut self, bytes: &[u8]) -> io::Result<usize> {
                let length = bytes.len().min(3);
                self.bytes.extend_from_slice(&bytes[..length]);
                Ok(length)
            }
            fn flush(&mut self) -> io::Result<()> {
                self.flushes += 1;
                Ok(())
            }
        }
        let mut output = ShortWriter::default();
        for event in [
            HostEvent::new("reply", Some("one".into()), "line one\r\n行二".into()),
            HostEvent::new("reply", Some("two".into()), "last".into()),
        ] {
            write_frame(&mut output, &event).unwrap();
        }
        assert_eq!(output.flushes, 2);
        assert_eq!(output.bytes.last(), Some(&b'\n'));
        let decoded = output.bytes[..output.bytes.len() - 1].split(|byte| *byte == b'\n')
            .map(|line| serde_json::from_slice::<serde_json::Value>(line).unwrap())
            .collect::<Vec<_>>();
        assert_eq!(decoded.len(), 2);
        assert_eq!(decoded[0]["text"], "line one\r\n行二");
        assert_eq!(decoded[1]["request_id"], "two");
    }
}
