//! Models, execution nodes and the GitHub connector live in Settings.
use crate::settings_view::{SettingsPanel, SettingsSection};
use gpui_kit::{component::tree::TreeItem, prelude::*, *};

pub(crate) fn navigation_icon(key: &str) -> &'static str {
    match key {
        "settings.appearance" => "icons/sun.svg",
        "shortcuts.title" => "icons/code.svg",
        "settings.page.agents" => "icons/sparkles.svg",
        "harness.title" => "icons/terminal.svg",
        "nav.workers" => "icons/server.svg",
        "connector.title" => "icons/brand-github.svg",
        "mcp.title" => "icons/git-branch.svg",
        "engram.title" => "icons/database.svg",
        "browser_use.settings" => "icons/globe.svg",
        "computer.title" => "icons/devices.svg",
        _ => "icons/settings.svg",
    }
}

pub(crate) fn navigation_roots(panel: &SettingsPanel, cx: &App) -> Vec<TreeItem> {
    let sections = panel.matching_sections(cx);
    let mut roots = Vec::new();
    if sections.contains(&SettingsSection::General) {
        roots.push(TreeItem::new(
            SettingsSection::General.key(),
            panel.t(SettingsSection::General.key()),
        ));
    }
    if sections.iter().any(|section| section.is_appearance()) {
        roots.push(TreeItem::new(
            "settings.appearance",
            panel.t("settings.appearance"),
        ));
    }
    for section in [
        SettingsSection::Shortcuts,
        SettingsSection::Agents,
        SettingsSection::Harness,
        SettingsSection::Workers,
        SettingsSection::Connections,
        SettingsSection::Mcp,
        SettingsSection::Memory,
        #[cfg(all(feature = "native", target_os = "macos"))]
        SettingsSection::Browser,
        SettingsSection::Computer,
    ] {
        if sections.contains(&section) {
            roots.push(TreeItem::new(section.key(), panel.t(section.key())));
        }
    }
    roots
}

impl SettingsPanel {
    pub(crate) fn category_page(
        &self,
        section: SettingsSection,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let Some(workbench) = self.workbench.as_ref().and_then(|host| host.upgrade()) else {
            return div().into_any_element();
        };
        workbench.update(cx, |workbench, cx| match section {
            #[cfg(all(feature = "native", target_os = "macos"))]
            SettingsSection::Browser => workbench.chrome_settings(cx),
            SettingsSection::Agents => workbench.agent_settings(cx),
            SettingsSection::Workers => workbench.workers_view(cx).into_any_element(),
            SettingsSection::Connections => workbench.remote_connection_view(cx).into_any_element(),
            _ => div().into_any_element(),
        })
    }
}
