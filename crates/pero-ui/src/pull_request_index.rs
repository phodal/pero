//! A repository's pull requests open the existing pull request page.
use crate::{app::Workbench, cloud::Tone, remote::string, remote_view::phase_tag};
use gpui_kit::{
    component::{button::*, *},
    prelude::*,
    *,
};
use pero_contracts::pull_request::{
    PullRequestList, PullRequestListState, PullRequestRef, PullRequestStatus, PullRequestSummary,
    RepositoryName, opened_ago, opened_day, present_statuses,
};
use pero_theme::{Chrome, SettingMessage, empty_state_icon, section_header, settings_message, settings_rows};
use serde_json::json;

#[derive(Default)]
pub(crate) struct PullRequestIndex {
    pub repository: String,
    pub state: PullRequestListState,
    pub items: Vec<PullRequestSummary>,
    pub pending: Option<String>,
    pub error: Option<String>,
}

impl Workbench {
    pub(crate) fn request_pull_request_list(
        &mut self,
        repository: &str,
        state: PullRequestListState,
        cx: &mut Context<Self>,
    ) {
        let Some(repository) = RepositoryName::parse(repository) else {
            return;
        };
        self.next_request += 1;
        let request_id = format!("pr-list-{}", self.next_request);
        self.pull_request_index.repository = repository.slug().to_owned();
        self.pull_request_index.state = state;
        self.pull_request_index.pending = Some(request_id.clone());
        self.pull_request_index.error = None;
        self.command(
            json!({
                "method": "pull_requests",
                "action": "list",
                "request_id": request_id,
                "repository": repository.slug(),
                "state": state,
            }),
            cx,
        );
    }

    pub(crate) fn receive_pull_request_list(&mut self, event: &pero_contracts::HostEvent, cx: &mut Context<Self>) -> bool {
        if event.kind == "pull_request_error"
            && self.pull_request_index.pending.as_deref() == event.request_id.as_deref()
        {
            self.pull_request_index.pending = None;
            self.pull_request_index.error = Some(event.text.clone());
            cx.notify();
            return true;
        }
        if event.kind != "pull_request_listed"
            || self.pull_request_index.pending.as_deref() != event.request_id.as_deref()
        {
            return false;
        }
        match serde_json::from_value::<PullRequestList>(event.data.clone()) {
            Ok(list) => {
                self.pull_request_index.repository = list.repository.slug().to_owned();
                self.pull_request_index.state = list.state;
                self.pull_request_index.items = list.items.clone();
                self.pull_request_index.pending = None;
                self.pull_request_index.error = None;
                for item in list.items {
                    self.chat
                        .update(cx, |chat, _| chat.note_pull_request(item));
                }
            }
            Err(error) => {
                self.pull_request_index.pending = None;
                self.pull_request_index.error = Some(error.to_string());
            }
        }
        cx.notify();
        true
    }

    pub(crate) fn listed_repositories(&self, cx: &App) -> Vec<String> {
        let mut names = Vec::new();
        for repo in &self.workspace_repositories {
            if repo.workspace == self.workspace && repo.repository.host == "github.com" {
                let name = format!("{}/{}", repo.repository.owner, repo.repository.name);
                if let Some(parsed) = RepositoryName::parse(&name) {
                    let slug = parsed.slug().to_owned();
                    if !names.contains(&slug) {
                        names.push(slug);
                    }
                }
            }
        }
        let project = self.current_project(cx);
        for repo in self.remote.repositories() {
            if project
                .as_ref()
                .is_some_and(|project| !project.contains_task(string(repo, "project_id")))
            {
                continue;
            }
            let owner = string(repo, "owner");
            let name = string(repo, "repo");
            if owner.is_empty() || name.is_empty() {
                continue;
            }
            if let Some(parsed) = RepositoryName::parse(&format!("{owner}/{name}")) {
                let slug = parsed.slug().to_owned();
                if !names.contains(&slug) {
                    names.push(slug);
                }
            }
        }
        names
    }

    pub(crate) fn pull_request_index(&self, cx: &mut Context<Self>) -> AnyElement {
        let chrome = Chrome::from_app(cx);
        let p = chrome.palette;
        let repositories = self.listed_repositories(cx);
        let selected = if repositories.iter().any(|name| name == &self.pull_request_index.repository)
        {
            self.pull_request_index.repository.clone()
        } else {
            repositories.first().cloned().unwrap_or_default()
        };
        let state = self.pull_request_index.state;
        let mut column = div().id("project-pull-requests").flex().flex_col()
            .gap(chrome.geo(pero_theme::SPACE_8))
            .child(section_header("project-pull-requests-heading", self.t("pr.list"), [], chrome));
        if repositories.is_empty() {
            return column.child(empty_state_icon("icons/brand-github.svg", self.t("pr.list_empty"), None, chrome)).into_any_element();
        }
        if repositories.len() > 1 {
            column = column.child(div().flex().flex_wrap().gap(px(4.)).children(
                repositories.iter().enumerate().map(|(index, name)| {
                    let name = name.clone();
                    let chosen = name.clone();
                    Button::new(("pr-repo", index))
                        .ghost()
                        .small()
                        .label(name)
                        .selected(chosen == selected)
                        .on_click(cx.listener(move |this, _, _, cx| {
                            this.request_pull_request_list(&chosen, this.pull_request_index.state, cx);
                        }))
                }),
            ));
        }
        column = column.child(div().flex().flex_wrap().gap(px(4.)).children(
            [PullRequestListState::Open, PullRequestListState::Closed, PullRequestListState::All]
                .into_iter()
                .enumerate()
                .map(|(index, filter)| {
                    let repository = selected.clone();
                    Button::new(("pr-filter", index))
                        .ghost()
                        .small()
                        .label(self.t(filter.key()))
                        .selected(state == filter)
                        .on_click(cx.listener(move |this, _, _, cx| {
                            this.request_pull_request_list(&repository, filter, cx);
                        }))
                }),
        ));
        if self.pull_request_index.pending.is_some() {
            column = column.child(settings_message(self.t("pr.loading"), SettingMessage::Status, chrome)
                .id("project-pull-requests-loading").role(Role::Status));
        }
        if self.pull_request_index.error.is_some() {
            column = column.child(settings_message(self.t("pr.list_failed"), SettingMessage::Error, chrome)
                .id("project-pull-requests-error").role(Role::Alert));
        }
        if self.pull_request_index.pending.is_none()
            && self.pull_request_index.error.is_none()
            && self.pull_request_index.items.is_empty()
            && self
                .pull_request_index
                .repository
                .eq_ignore_ascii_case(&selected)
            && !selected.is_empty()
        {
            column = column.child(empty_state_icon("icons/brand-github.svg", self.t("pr.list_empty"), None, chrome));
        }
        let rows: Vec<ListedRow> = self
            .pull_request_index
            .items
            .iter()
            .enumerate()
            .filter(|(_, item)| item.reference.repository().eq_ignore_ascii_case(&selected))
            .map(|(index, item)| ListedRow {
                index,
                reference: item.reference.clone(),
                status: item.status,
                title: item.title.clone(),
                number: item.label(),
                author: item.author.clone(),
                additions: item.additions,
                deletions: item.deletions,
                opened_at: item.opened_at.clone(),
                review: item.review,
                blocked: item.blocked,
            })
            .collect();
        let groups = present_statuses(rows.iter().map(|row| row.status));
        let headed = groups.len() > 1;
        for status in groups {
            if headed {
                column = column.child(div().text_color(p.text_muted).child(self.t(status.key())));
            }
            column = column.child(settings_rows(rows.iter().filter(|row| row.status == status).map(|row| {
                let reference = row.reference.clone();
                let status_label = self.t(row.status.key()).to_owned();
                let opened = opened_phrase(&row.opened_at, |key| self.t(key));
                let review = row.review.key().map(|key| self.t(key).to_owned());
                let blocked = row.blocked.then(|| self.t("pr.blocked").to_owned());
                let tooltip = [
                    row.title.clone(),
                    row.number.clone(),
                    status_label.clone(),
                    row.author.clone(),
                ]
                .into_iter()
                .chain(opened.clone())
                .chain(review)
                .chain(blocked.clone())
                .collect::<Vec<_>>()
                .join("\n");
                let title = format!("{} {}", row.number, row.title);
                let meta = [format!("+{} −{}", row.additions, row.deletions)]
                    .into_iter().chain(opened).chain(blocked).collect::<Vec<_>>().join(" · ");
                let tone = status_tone(row.status);
                Button::new(("pr-row", row.index))
                    .ghost()
                    .w_full()
                    .h(px(pero_theme::ROW_NAV))
                    .justify_start()
                    .tooltip(tooltip)
                    .accessibility_label(format!("{title} · {status_label}"))
                    .on_click(cx.listener(move |this, _, window, cx| {
                        this.open_pull_request(reference.clone(), window, cx);
                    }))
                    .children(author_face(&row.author))
                    .child(div().flex_1().min_w_0().w_full().flex().items_center().gap(px(8.))
                        .child(div().flex_1().min_w_0().text_ellipsis()
                            .text_size(chrome.text(pero_theme::TYPE_BODY)).child(title))
                        .child(phase_tag(p, &status_label, tone))
                        .child(div().min_w_0().max_w(relative(0.46)).flex_shrink_0().text_ellipsis()
                            .text_size(chrome.text(pero_theme::TYPE_CAPTION))
                            .text_color(p.text_muted).child(meta)))
                    .into_any_element()
            }), chrome));
        }
        column.into_any_element()
    }
}

struct ListedRow {
    index: usize,
    reference: PullRequestRef,
    status: PullRequestStatus,
    title: String,
    number: String,
    author: String,
    additions: u64,
    deletions: u64,
    opened_at: String,
    review: pero_contracts::pull_request::ReviewDecision,
    blocked: bool,
}

fn author_face(login: &str) -> Option<gpui_kit::AnyElement> {
    if login.is_empty() {
        return None;
    }
    use gpui_kit::component::{Sizable, avatar::Avatar};
    use pero_contracts::pull_request::avatar_url;
    let mut face = Avatar::new().xsmall().name(login.to_owned());
    if let Some(url) = avatar_url(login) {
        face = face.src(url);
    }
    Some(face.into_any_element())
}

fn opened_phrase(opened_at: &str, label: impl Fn(&str) -> &'static str) -> Option<String> {
    let now = pero_chat_ui::clock::unix_seconds()?;
    if let Some(age) = opened_ago(opened_at, now) {
        if age.count == 0 {
            return Some(label("pr.just_now").to_owned());
        }
        return Some(format!(
            "{} {} {}",
            label("pr.opened"),
            age.count,
            label(age.unit.key())
        ));
    }
    opened_day(opened_at).map(|day| format!("{} {day}", label("pr.opened")))
}

fn status_tone(status: PullRequestStatus) -> Tone {
    match status {
        PullRequestStatus::Open => Tone::Info,
        PullRequestStatus::Merged => Tone::Success,
        PullRequestStatus::Closed => Tone::Danger,
        PullRequestStatus::Draft => Tone::Muted,
    }
}
