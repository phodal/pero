//! Native source links and the retained Ontology return path.
use crate::{app::Workbench, paper_workspace::OntologyCitation, workspace::WorkspaceItem};
use gpui_kit::Context;
use pero_contracts::app_chat::{AppChatScope, AppLocation};
use serde_json::{Value, json};

/// The destination and its evidence context enter and leave the cold-open slot together.
pub(crate) struct NativeAppNavigation {
    pub(crate) address: AppLocation,
    pub(crate) citation: Option<OntologyCitation>,
}

impl NativeAppNavigation {
    fn research_source(scope: &AppChatScope, input: &Value) -> anyhow::Result<Self> {
        anyhow::ensure!(
            scope.panel == "main",
            "This panel cannot open research evidence"
        );
        anyhow::ensure!(
            input.as_object().is_some_and(|value| value
                .keys()
                .all(|key| matches!(key.as_str(), "href" | "citation"))),
            "Invalid research source request"
        );
        let href = input["href"]
            .as_str()
            .ok_or_else(|| anyhow::anyhow!("Research source location is required"))?;
        let address = match scope.app.as_str() {
            "notebook" => AppLocation::notebook_source(href),
            "research-ontology" => AppLocation::project_source(href),
            _ => None,
        }
        .ok_or_else(|| anyhow::anyhow!("Invalid research source location"))?;
        let citation = if let Some(context) = input.get("citation") {
            anyhow::ensure!(
                scope.app == "research-ontology" && address.scope.app == "paper-agent",
                "Invalid citation owner"
            );
            Some(
                OntologyCitation::from_input(context)
                    .ok_or_else(|| anyhow::anyhow!("Invalid citation context"))?,
            )
        } else {
            None
        };
        Ok(Self { address, citation })
    }

    pub(crate) fn take_for(pending: &mut Option<Self>, scope: &AppChatScope) -> Option<Self> {
        if pending
            .as_ref()
            .is_some_and(|request| request.address.scope == *scope)
        {
            pending.take()
        } else {
            None
        }
    }
}

impl Workbench {
    pub(crate) fn open_app_location(&mut self, address: AppLocation, cx: &mut Context<Self>) {
        self.open_native_location(
            NativeAppNavigation {
                address,
                citation: None,
            },
            cx,
        );
    }

    fn open_native_location(&mut self, request: NativeAppNavigation, cx: &mut Context<Self>) {
        let key = (
            request.address.scope.app.clone(),
            request.address.scope.panel.clone(),
        );
        if !self.apps.contains_panel(&key.0, &key.1) {
            return;
        }
        self.open_app(key.0.clone(), key.1.clone(), cx);
        if let Some(page) = self.native_app_pages.get(&key) {
            // A newer navigation to this panel supersedes any undelivered location.
            NativeAppNavigation::take_for(&mut self.pending_app_location, &request.address.scope);
            page.view.update(cx, |page, cx| {
                page.navigate_with_citation(request.address.location, request.citation, cx)
            });
        } else {
            self.pending_app_location = Some(request);
        }
        cx.notify();
    }

    pub(crate) fn open_research_source(
        &mut self,
        scope: &AppChatScope,
        input: &Value,
        cx: &mut Context<Self>,
    ) -> anyhow::Result<()> {
        let request = NativeAppNavigation::research_source(scope, input)?;
        anyhow::ensure!(
            self.apps
                .contains_panel(&request.address.scope.app, &request.address.scope.panel),
            "Research source App is unavailable"
        );
        self.open_native_location(request, cx);
        Ok(())
    }

    pub(crate) fn receive_ontology_view(
        &mut self,
        scope: &AppChatScope,
        input: &Value,
    ) -> anyhow::Result<()> {
        anyhow::ensure!(
            scope.app == "research-ontology" && scope.panel == "main",
            "Only Ontology owns its sidebar selection"
        );
        self.apps.ontology_view = serde_json::from_value(input["view"].clone())?;
        Ok(())
    }

    pub(crate) fn return_to_ontology(
        &mut self,
        scope: &AppChatScope,
        item: &WorkspaceItem,
        cx: &mut Context<Self>,
    ) {
        if scope.app == "paper-agent"
            && scope.panel == "main"
            && self.native_app_presented(item, cx)
        {
            // Select the existing WebView, without sending a location that resets its graph.
            self.open_app("research-ontology".into(), "main".into(), cx);
            cx.notify();
        }
    }

    pub(crate) fn set_native_ontology_view(
        &mut self,
        destination: crate::apps::OntologyView,
        cx: &mut Context<Self>,
    ) {
        let key = ("research-ontology".to_owned(), "main".to_owned());
        if let Some(page) = self.native_app_pages.get(&key) {
            page.view.read(cx).send(
                json!({"type":"pero:app:ontology-view","view":destination}),
                cx,
            );
            self.apps.ontology_view = destination;
            cx.notify();
        }
    }
}

#[cfg(test)]
mod tests {
    use super::NativeAppNavigation;
    use pero_contracts::app_chat::{AppChatScope, AppLocation};
    use serde_json::json;

    fn scope(app: &str, panel: &str) -> AppChatScope {
        AppChatScope {
            app: app.into(),
            panel: panel.into(),
        }
    }

    #[test]
    fn pinned_citation_context_is_delivered_only_to_its_paper_panel() {
        let href = format!(
            "pero-app-location://paper-agent/main/paper/{}/pdf/{}/{}/page/4",
            "a".repeat(64),
            "b".repeat(64),
            "c".repeat(64)
        );
        let input =
            json!({"href":href,"citation":{"relation":"A compares B","quote":"Archived quote"}});
        let mut pending = Some(
            NativeAppNavigation::research_source(&scope("research-ontology", "main"), &input)
                .unwrap(),
        );
        assert!(NativeAppNavigation::take_for(&mut pending, &scope("data", "main")).is_none());
        let delivered =
            NativeAppNavigation::take_for(&mut pending, &scope("paper-agent", "main")).unwrap();
        assert_eq!(
            delivered.address,
            AppLocation::project_source(&href).unwrap()
        );
        assert!(delivered.citation.is_some());
        assert!(
            NativeAppNavigation::take_for(&mut pending, &scope("paper-agent", "main")).is_none()
        );

        let report = format!(
            "pero-app-location://paper-agent/main/report/{}/citation/0",
            "d".repeat(64)
        );
        let report_input = json!({"href":report});
        let plain = NativeAppNavigation::research_source(&scope("notebook", "main"), &report_input)
            .unwrap();
        assert!(plain.citation.is_none());
        assert!(
            NativeAppNavigation::research_source(
                &scope("notebook", "main"),
                &json!({"href":report,"citation":input["citation"]})
            )
            .is_err()
        );
        assert!(
            NativeAppNavigation::research_source(&scope("research-ontology", "preview"), &input)
                .is_err()
        );
    }
}
