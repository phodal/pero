//! Compact presentation of runtime MCP session observations.
use crate::settings_view::SettingsPanel;
use gpui_kit::{prelude::*, *};
use pero_contracts::mcp_runtime::{McpRuntimeStatus, McpSessionPresentation};

impl SettingsPanel {
    pub(super) fn mcp_runtime_sessions(&self, cx: &mut Context<Self>) -> AnyElement {
        let chrome = pero_theme::Chrome::from_app(cx);
        if self.mcp.sessions.is_empty() {
            let empty = pero_theme::settings_status(
                self.t("mcp.runtime.title"),
                self.t("mcp.runtime.empty"),
                chrome,
            );
            return pero_theme::settings_panel(empty.into_any_element(), chrome)
                .id("mcp-runtime-sessions")
                .into_any_element();
        }
        let heading = pero_theme::settings_row(
            self.t("mcp.runtime.title"),
            None,
            None,
            div().into_any_element(),
            chrome,
        )
        .into_any_element();
        let sessions = self
            .mcp
            .sessions
            .iter()
            .enumerate()
            .map(|(index, session)| {
                let presentation = session.presentation();
                let state = match presentation {
                    McpSessionPresentation::Closed => Some("mcp.runtime.closed"),
                    McpSessionPresentation::Unobservable => Some("mcp.runtime.unobservable"),
                    McpSessionPresentation::Starting => Some("mcp.runtime.connecting"),
                    McpSessionPresentation::Ready if session.servers.is_empty() => {
                        Some("mcp.runtime.no_servers")
                    }
                    McpSessionPresentation::Ready => None,
                };
                let earlier = self
                    .mcp
                    .config
                    .as_ref()
                    .is_some_and(|c| c.revision != session.revision);
                let revision = format!("{} {}", self.t("mcp.runtime.revision"), session.revision);
                let row = pero_theme::settings_row(
                    format!("{} {}", self.t("mcp.runtime.session"), session.thread_id),
                    Some(revision.into()),
                    earlier.then(|| {
                        pero_theme::badge(self.t("mcp.runtime.previous_config"), chrome)
                            .into_any_element()
                    }),
                    div()
                        .children(state.map(|key| pero_theme::badge(self.t(key), chrome)))
                        .into_any_element(),
                    chrome,
                );
                let servers = session
                    .servers
                    .iter()
                    .filter(|_| {
                        !matches!(
                            presentation,
                            McpSessionPresentation::Closed | McpSessionPresentation::Unobservable
                        )
                    })
                    .map(|server| {
                        let key = match server.status {
                            McpRuntimeStatus::Connecting => "mcp.runtime.connecting",
                            McpRuntimeStatus::Connected => "mcp.runtime.connected",
                            McpRuntimeStatus::Disconnected => "mcp.runtime.disconnected",
                            McpRuntimeStatus::Error => "mcp.runtime.error",
                            McpRuntimeStatus::Closed => "mcp.runtime.closed",
                        };
                        let tools = (server.status == McpRuntimeStatus::Connected).then(|| {
                            if server.tools.is_empty() {
                                self.t("mcp.runtime.no_tools").into()
                            } else {
                                server.tools.join(", ").into()
                            }
                        });
                        pero_theme::settings_row(
                            server.server.clone(),
                            tools,
                            Some(pero_theme::badge(self.t(key), chrome).into_any_element()),
                            div().into_any_element(),
                            chrome,
                        )
                    });
                div()
                    .id(("mcp-runtime-session", index))
                    .child(row)
                    .children(servers)
                    .into_any_element()
            });
        pero_theme::settings_rows(std::iter::once(heading).chain(sessions), chrome)
            .id("mcp-runtime-sessions")
            .into_any_element()
    }
}
