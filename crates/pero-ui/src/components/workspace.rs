use super::{ActionHandler, Ui, click};
use crate::settings_controls::setting_row;
use gpui_kit::{
    prelude::*,
    *,
};

pub(crate) struct AgentRow {
    pub name: String,
    pub available: bool,
}
pub(crate) enum WorkspaceAction {
    NewSession(usize),
}
pub(crate) fn environments(
    ui: Ui<'_>,
    agents: &[AgentRow],
    on_action: ActionHandler<WorkspaceAction>,
    cx: &App,
) -> Div {
    let chrome = ui.chrome();
    let installed = agents.iter().filter(|agent| agent.available).count();
    let summary = ui.t("agents.summary").replace("{installed}", &installed.to_string())
        .replace("{total}", &agents.len().to_string());
    let rows = agents.iter().enumerate().map(|(index, agent)| {
        let status = ui.t(if agent.available { "agents.installed" } else { "agents.missing" });
        let action = div().flex().items_center().gap(px(8.))
            .child(ui.badge(status, if agent.available { "success" } else { "muted" }))
            .when(agent.available, |row| row.child(
                pero_theme::action_button(("connect-agent", index), ui.t("chat.new"), pero_theme::ActionKind::Ghost, chrome, cx)
                    .accessibility_label(format!("{} · {}", ui.t("chat.new"), agent.name))
                    .on_click(click(&on_action, WorkspaceAction::NewSession(index)))
            ));
        setting_row(&agent.name, "", None, action.into_any_element(), cx).into_any_element()
    });
    div().flex().flex_col().gap(px(8.))
        .child(pero_theme::settings_row(
            summary, None, None,
            crate::settings_controls::settings_help(
                "agents-settings-help", ui.t("settings.about"), [ui.t("agents.description").into()],
                ui.t("settings.dismiss"), cx,
            ).into_any_element(),
            chrome,
        ))
        .child(pero_theme::settings_rows(rows, chrome))
}
