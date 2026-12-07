//! Project materials can read reviewed sources without opening a conversation.
#[cfg(all(feature = "native-probe", target_os = "macos"))]
pub(crate) mod shared_probe;
use crate::app::Workbench;
use gpui_kit::{
    component::{button::*, *},
    prelude::*,
    *,
};
use pero_contracts::{
    HostEvent,
    project_source::{
        MaterialKind, ProjectSourceId, ProjectWebSource, ProjectWebSourceSummary, SharedWebSourceTarget,
    },
};
use serde_json::json;

#[derive(Default)]
pub(super) struct WebSourcesView {
    target: Option<WebSourceTarget>,
    pub(super) sources: Vec<ProjectWebSourceSummary>,
    pub(super) preview: Option<ProjectWebSource>,
    pub(super) pending: Option<(String, Option<ProjectSourceId>)>,
    pub(super) error: Option<String>,
}

#[derive(Clone, PartialEq, Eq)]
enum WebSourceTarget {
    Local(String),
    Shared(SharedWebSourceTarget),
}

impl WebSourceTarget {
    fn project_id(&self) -> &str {
        match self {
            Self::Local(id) => id,
            Self::Shared(target) => &target.project_id,
        }
    }
}

impl Workbench {
    pub(crate) fn shared_web_source_target(&self, cx: &App) -> Option<SharedWebSourceTarget> {
        let project_id = self.current_project(cx)?.shared_id?;
        let identity = &self.remote.data["identity"];
        if !self.remote.configured()
            || !self.remote.client()
            || !identity["projects"].as_array().is_some_and(|items| {
                items
                    .iter()
                    .any(|item| item.as_str() == Some(project_id.as_str()))
            })
        {
            return None;
        }
        let target = SharedWebSourceTarget {
            project_id,
            account_id: identity["id"].as_str()?.to_owned(),
            origin: self.remote.data["connection"]["url"].as_str()?.to_owned(),
        };
        target.route()?;
        Some(target)
    }

    fn web_source_choices(&self, cx: &App) -> [Option<WebSourceTarget>; 2] {
        let local = self
            .saved_research_project()
            .map(|project| WebSourceTarget::Local(project.id.clone()));
        let shared = self
            .shared_web_source_target(cx)
            .map(WebSourceTarget::Shared);
        [local, shared]
    }

    pub(crate) fn fail_project_web_sources(
        &mut self,
        request_id: Option<&str>,
        cx: &mut Context<Self>,
    ) {
        let mut failure = HostEvent::new(
            "project_sources_result",
            request_id.map(str::to_owned),
            String::new(),
        );
        failure.data = json!({"ok":false, "error":self.t("error.connection")});
        self.receive_project_web_sources(&failure, cx);
    }

    pub(crate) fn refresh_project_web_sources(&mut self, cx: &mut Context<Self>) {
        self.request_project_web_source(None, None, cx);
    }

    fn request_project_web_source(
        &mut self,
        source: Option<ProjectSourceId>,
        target: Option<WebSourceTarget>,
        cx: &mut Context<Self>,
    ) {
        let choices = self.web_source_choices(cx);
        let target = target.or_else(|| self.research.web_sources.target.clone());
        let target =
            target.filter(|target| choices.iter().flatten().any(|choice| choice == target));
        let target = if source.is_some() {
            target
        } else {
            target.or_else(|| choices.into_iter().flatten().next())
        };
        let Some(target) = target else {
            return;
        };
        let view = &mut self.research.web_sources;
        if view.target.as_ref() != Some(&target) {
            *view = WebSourcesView {
                target: Some(target.clone()),
                ..Default::default()
            };
        }
        self.next_request += 1;
        let id = format!("project-materials-{}", self.next_request);
        view.pending = Some((id.clone(), source.clone()));
        view.error = None;
        let verb = if source.is_some() { "read" } else { "list" };
        let (method, mut request) = match target {
            WebSourceTarget::Local(project) => {
                ("project_sources", json!({"kind":verb,"projectId":project}))
            }
            WebSourceTarget::Shared(target) => (
                "shared_project_sources",
                json!({"kind":verb,"target":target}),
            ),
        };
        if let Some(source) = source {
            request["id"] = json!(source);
        }
        self.command(
            json!({"method":method,"request_id":id,"request":request}),
            cx,
        );
    }

    pub(crate) fn receive_project_web_sources(
        &mut self,
        event: &HostEvent,
        cx: &mut Context<Self>,
    ) -> bool {
        if event.kind != "project_sources_result" {
            return false;
        }
        let view = &mut self.research.web_sources;
        let Some((id, reading)) = &view.pending else {
            return true;
        };
        if event.request_id.as_deref() != Some(id) {
            return true;
        }
        let value = &event.data["value"];
        let result = if event.data["ok"] != true {
            Err(event.data["error"]
                .as_str()
                .unwrap_or("Project sources are unavailable")
                .to_owned())
        } else if let Some(expected) = reading {
            serde_json::from_value::<ProjectWebSource>(value["source"].clone())
                .map_err(|error| error.to_string())
                .and_then(|source| {
                    if &source.source.capture().id != expected
                        || !view
                            .target
                            .as_ref()
                            .is_some_and(|target| target.project_id() == source.project_id)
                    {
                        return Err("The source did not match the selected Project".into());
                    }
                    view.preview = Some(source);
                    Ok(())
                })
        } else {
            serde_json::from_value(value["sources"].clone())
                .map(|sources| view.sources = sources)
                .map_err(|error| error.to_string())
        };
        view.error = result.err();
        view.pending = None;
        cx.notify();
        true
    }

    pub(super) fn current_web_sources(&self, cx: &App) -> Option<&WebSourcesView> {
        let view = &self.research.web_sources;
        let target = view.target.as_ref()?;
        self.web_source_choices(cx)
            .iter()
            .flatten()
            .any(|choice| choice == target)
            .then_some(view)
    }

    pub(super) fn can_read_web_sources(&self, cx: &App) -> bool {
        self.web_source_choices(cx).iter().any(Option::is_some)
    }

    pub(super) fn web_source_scope(&self, cx: &Context<Self>) -> Option<impl IntoElement> {
        let [Some(local), Some(shared)] = self.web_source_choices(cx) else {
            return None;
        };
        let selected = self.research.web_sources.target.as_ref();
        Some(
            div().flex().flex_wrap().gap(px(4.)).children(
                [
                    (local, "research.web_sources_local"),
                    (shared, "research.web_sources_shared"),
                ]
                .into_iter()
                .enumerate()
                .map(|(index, (target, label))| {
                    Button::new(("web-source-scope", index))
                        .ghost()
                        .small()
                        .label(self.t(label))
                        .selected(selected == Some(&target))
                        .on_click(cx.listener(move |this, _, _, cx| {
                            this.request_project_web_source(None, Some(target.clone()), cx);
                        }))
                }),
            ),
        )
    }

    pub(super) fn web_source_help(&self, cx: &Context<Self>) -> impl IntoElement {
        crate::settings_controls::settings_help(
            "project-web-sources-help",
            self.t("research.web_sources_add"),
            [self.t("research.web_sources_empty").into()],
            self.t("settings.dismiss"),
            cx,
        )
    }

    pub(super) fn web_source_row(
        &self,
        index: usize,
        source: &ProjectWebSourceSummary,
        view: &WebSourcesView,
        cx: &Context<Self>,
    ) -> AnyElement {
        let chrome = pero_theme::Chrome::from_app(cx);
        let id = source.id.clone();
        let selected = view
            .preview
            .as_ref()
            .is_some_and(|source| source.source.capture().id == id);
        let domain = source
            .url
            .split_once("://")
            .map(|(_, authority)| authority.split(['/', '?', '#']).next().unwrap_or(authority));
        let label = match source.material_kind {
            Some(MaterialKind::Github) => "GitHub",
            Some(MaterialKind::Paper) => self.t("research.paper"),
            _ => self.t("research.web_sources"),
        };
        let detail = domain.map_or_else(|| label.to_owned(), |host| format!("{label} · {host}"));
        let open_name = format!("{} {}", self.t("project.open"), source.title);
        Button::new(("project-web-source", index))
            .ghost()
            .w_full()
            .p_0()
            .h(chrome.geo(pero_theme::ROW_NAV))
            .accessibility_label(open_name)
            .tooltip(format!("{} · {}", source.title, source.url))
            .disabled(view.pending.is_some())
            .child(pero_theme::list_row(
                ("web-source-title", index),
                source.title.clone(),
                Some(detail.into()),
                None,
                selected,
                None,
                chrome,
            ))
            .on_click(cx.listener(move |this, _, _, cx| {
                this.request_project_web_source(Some(id.clone()), None, cx)
            }))
            .into_any_element()
    }

    pub(super) fn web_source_preview(
        &self,
        source: &ProjectWebSource,
        cx: &Context<Self>,
    ) -> impl IntoElement {
        let palette = pero_theme::Chrome::from_app(cx).palette;
        let capture = source.source.capture();
        let url = capture.url.clone();
        let sections: [(&str, &str); 2] = [
            ("research.web_sources_reason", capture.reason.as_str()),
            ("research.web_sources_question", capture.question.as_str()),
        ];
        div()
            .id("project-web-source-preview")
            .min_w_0()
            .flex()
            .flex_col()
            .p(px(12.))
            .gap(px(8.))
            .bg(palette.surface_muted)
            .rounded_md()
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap(px(8.))
                    .child(
                        div()
                            .flex_1()
                            .font_weight(FontWeight::SEMIBOLD)
                            .whitespace_normal()
                            .child(capture.title.clone()),
                    )
                    .child(
                        Button::new("project-web-source-close")
                            .ghost()
                            .small()
                            .icon(Icon::default().path("icons/x.svg"))
                            .accessibility_label(self.t("research.web_sources_close"))
                            .on_click(cx.listener(|this, _, _, cx| {
                                this.research.web_sources.preview = None;
                                cx.notify();
                            })),
                    ),
            )
            .children(capture.material.iter().flat_map(|material| material.related.iter()).enumerate().map(|(index, related)| {
                let id = related.id.clone();
                Button::new(("related-material", index)).ghost().small().label(related.title.clone())
                    .tooltip(related.link.clone()).on_click(cx.listener(move |this, _, _, cx| {
                        this.request_project_web_source(Some(id.clone()), None, cx);
                    }))
            }))
            .child(
                Button::new("project-web-source-open")
                    .ghost()
                    .small()
                    .label(self.t("research.web_sources_open"))
                    .tooltip(url.clone())
                    .on_click(move |_, _, cx| cx.open_url(&url)),
            )
            .when(!capture.content.is_empty(), |preview| {
                preview.child(div().whitespace_normal().child(capture.content.clone()))
            })
            .children(
                sections
                    .into_iter()
                    .filter(|(_, value)| !value.is_empty())
                    .map(|(key, value)| {
                        div()
                            .flex()
                            .flex_col()
                            .gap(px(4.))
                            .child(div().font_weight(FontWeight::SEMIBOLD).child(self.t(key)))
                            .child(div().whitespace_normal().child(value.to_owned()))
                    }),
            )
    }
}
