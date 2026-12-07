//! The titleband is the headers of the columns under it.
//!
//! `project` is the one place that decides which primary and which actions
//! belong to a column. The shell paints each segment at that column's width.

/// One workbench column the shell is about to draw.
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct WorkbenchColumns {
    pub sidebar_width: f32,
    pub main: MainColumn,
    pub resources: Option<ResourcesColumn>,
}

/// What the main column is showing, plus the facts the header is chosen from.
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct MainColumn {
    pub focus: MainFocus,
    /// Installed column-header actions and whether that app failed.
    /// Failure keeps retry and drops the declared actions.
    pub app: Option<FocusedApp>,
    pub toggle_sessions: bool,
    pub chat: ChatControls,
    pub resource_launcher: bool,
    pub run_desktop: bool,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum ChatControls {
    None,
    Open,
    /// `overlay` when the conversation can float above this content.
    Docked { overlay: bool },
    Fullscreen,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum MainFocus {
    /// Pane tabs name the column.
    Tabs,
    /// A web document: the address is the primary.
    Web,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct FocusedApp {
    pub failed: bool,
    pub actions: Vec<DeclaredAction>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct DeclaredAction {
    pub id: String,
    pub label: String,
    pub icon: Option<String>,
}

/// Project context, files, artifacts or changes in the right Workbench column.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct ResourcesColumn {
    pub width: f32,
    pub primary: ResourcePrimary,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum ResourcePrimary {
    Project,
    Launcher,
    Files,
    Artifacts,
    Changes,
    Terminal,
    Desktop,
    Run,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) enum SegmentWidth {
    Fixed(f32),
    Fill,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum ColumnKind {
    Sidebar,
    Main,
    Resources,
}

#[derive(Clone, Debug, PartialEq)]
pub(crate) enum Primary {
    /// Traffic-light inset only.
    Inset,
    Tabs,
    Address,
    Resource(ResourcePrimary),
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) enum Action {
    SidebarToggle,
    SessionsToggle,
    Search,
    RightPanel,
    RunDesktop,
    OpenChat,
    /// New, float, fullscreen and close for the docked conversation, behind one menu.
    ChatMenu { float: bool, fullscreen: bool },
    /// Collapse the dock from the resources column. The App page covers the main band.
    CloseChat,
    Retry,
    App {
        id: String,
        label: String,
        icon: Option<String>,
    },
    /// View switch, import, refresh, and the rest of today's pane toolbar.
    ResourceToolbar,
    WebRefresh,
}

#[derive(Clone, Debug, PartialEq)]
pub(crate) struct Segment {
    pub column: ColumnKind,
    pub width: SegmentWidth,
    pub primary: Primary,
    pub actions: Vec<Action>,
}

#[derive(Clone, Debug, PartialEq)]
pub(crate) struct Titleband {
    pub segments: Vec<Segment>,
}

impl Titleband {
    pub(crate) fn segment(&self, column: ColumnKind) -> Option<&Segment> {
        self.segments.iter().find(|segment| segment.column == column)
    }
}

/// Columns in, header segments out.
pub(crate) fn project(columns: &WorkbenchColumns) -> Titleband {
    let mut segments = vec![
        Segment {
            column: ColumnKind::Sidebar,
            width: SegmentWidth::Fixed(columns.sidebar_width),
            primary: Primary::Inset,
            actions: vec![Action::Search, Action::SidebarToggle],
        },
        main_segment(&columns.main),
    ];
    if let Some(resources) = columns.resources {
        segments.push(Segment {
            column: ColumnKind::Resources,
            width: SegmentWidth::Fixed(resources.width),
            primary: Primary::Resource(resources.primary),
            actions: vec![Action::ResourceToolbar],
        });
    }
    if let Some(rightmost) = segments.last_mut() {
        if columns.main.run_desktop {
            rightmost.actions.push(Action::RunDesktop);
        }
        if columns.main.resource_launcher
            && (!columns.main.run_desktop || matches!(columns.main.chat, ChatControls::Docked { .. }))
        {
            rightmost.actions.push(Action::RightPanel);
        }
        // The resources column is the visible chrome once an App page covers the
        // main band. The dock's close stays reachable there.
        if columns.resources.is_some() && matches!(columns.main.chat, ChatControls::Docked { .. }) {
            rightmost.actions.push(Action::CloseChat);
        }
    }
    Titleband { segments }
}

fn main_segment(main: &MainColumn) -> Segment {
    let (primary, mut actions) = match main.focus {
        MainFocus::Web => (Primary::Address, vec![Action::WebRefresh]),
        MainFocus::Tabs => {
            let actions = match &main.app {
                Some(app) if app.failed => vec![Action::Retry],
                Some(app) => app
                    .actions
                    .iter()
                    .map(|action| Action::App {
                        id: action.id.clone(),
                        label: action.label.clone(),
                        icon: action.icon.clone(),
                    })
                    .collect(),
                None => Vec::new(),
            };
            (Primary::Tabs, actions)
        }
    };
    if main.toggle_sessions {
        actions.push(Action::SessionsToggle);
    }
    match main.chat {
        ChatControls::None => {}
        ChatControls::Open => actions.push(Action::OpenChat),
        ChatControls::Docked { overlay } => actions.push(Action::ChatMenu { float: overlay, fullscreen: false }),
        ChatControls::Fullscreen => actions.push(Action::ChatMenu { float: false, fullscreen: true }),
    }
    Segment {
        column: ColumnKind::Main,
        width: SegmentWidth::Fill,
        primary,
        actions,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn declared(id: &str) -> DeclaredAction {
        DeclaredAction {
            id: id.into(),
            label: "Import".into(),
            icon: Some("upload".into()),
        }
    }

    fn app_action(id: &str) -> Action {
        Action::App {
            id: id.into(),
            label: "Import".into(),
            icon: Some("upload".into()),
        }
    }

    fn columns(main: MainColumn, resources: Option<ResourcesColumn>) -> WorkbenchColumns {
        WorkbenchColumns {
            sidebar_width: 240.,
            main,
            resources,
        }
    }

    fn main(focus: MainFocus, app: Option<FocusedApp>) -> MainColumn {
        MainColumn {
            focus,
            app,
            toggle_sessions: false,
            chat: ChatControls::None,
            resource_launcher: false,
            run_desktop: false,
        }
    }

    #[test]
    fn titleband_follows_the_columns() {
        let import = declared("import");
        let ready = FocusedApp {
            failed: false,
            actions: vec![import.clone()],
        };
        let failed = FocusedApp {
            failed: true,
            actions: vec![import],
        };
        let cases = [
            (
                "ordinary Native conversation",
                columns(MainColumn { resource_launcher: true, ..main(MainFocus::Tabs, None) }, None),
                None,
                vec![Action::RightPanel],
            ),
            (
                "resources closed",
                columns(main(MainFocus::Tabs, None), None),
                None,
                vec![],
            ),
            (
                "docked chat beside an app",
                columns(
                    MainColumn {
                        chat: ChatControls::Docked { overlay: true },
                        resource_launcher: true,
                        ..main(MainFocus::Tabs, None)
                    },
                    None,
                ),
                None,
                vec![Action::ChatMenu { float: true, fullscreen: false }, Action::RightPanel],
            ),
            (
                "docked chat beside content that covers overlays",
                columns(MainColumn { chat: ChatControls::Docked { overlay: false }, ..main(MainFocus::Tabs, None) }, None),
                None,
                vec![Action::ChatMenu { float: false, fullscreen: false }],
            ),
            (
                "fullscreen chat beside its resources",
                columns(
                    MainColumn { chat: ChatControls::Fullscreen, resource_launcher: true, ..main(MainFocus::Tabs, None) },
                    Some(ResourcesColumn { width: 420., primary: ResourcePrimary::Changes }),
                ),
                Some(420.),
                vec![Action::ChatMenu { float: false, fullscreen: true }],
            ),
            (
                "docked chat beside a run with its own desktop",
                columns(
                    MainColumn {
                        chat: ChatControls::Docked { overlay: true },
                        resource_launcher: true,
                        run_desktop: true,
                        ..main(MainFocus::Tabs, None)
                    },
                    None,
                ),
                None,
                vec![Action::ChatMenu { float: true, fullscreen: false }, Action::RunDesktop, Action::RightPanel],
            ),
            (
                "conversation list can be toggled",
                columns(
                    MainColumn { toggle_sessions: true, ..main(MainFocus::Tabs, None) },
                    None,
                ),
                None,
                vec![Action::SessionsToggle],
            ),
            (
                "resources open at W",
                columns(
                    MainColumn { resource_launcher: true, ..main(MainFocus::Tabs, None) },
                    Some(ResourcesColumn {
                        width: 420.,
                        primary: ResourcePrimary::Files,
                    }),
                ),
                Some(420.),
                vec![],
            ),
            (
                "focused app actions",
                columns(main(MainFocus::Tabs, Some(ready)), None),
                None,
                vec![app_action("import")],
            ),
            (
                "failed app retries",
                columns(main(MainFocus::Tabs, Some(failed)), None),
                None,
                vec![Action::Retry],
            ),
            (
                "web document",
                columns(main(MainFocus::Web, None), None),
                None,
                vec![Action::WebRefresh],
            ),
        ];
        for (name, input, resources_width, main_actions) in cases {
            let band = project(&input);
            let sidebar = band.segment(ColumnKind::Sidebar).expect(name);
            assert_eq!(sidebar.width, SegmentWidth::Fixed(240.), "{name}");
            assert_eq!(sidebar.actions, vec![Action::Search, Action::SidebarToggle], "{name}");
            let main = band.segment(ColumnKind::Main).expect(name);
            assert_eq!(main.width, SegmentWidth::Fill, "{name}");
            assert_eq!(main.actions, main_actions, "{name}");
            assert!(
                !main.actions.contains(&Action::ResourceToolbar),
                "{name}: resource actions stay off the main segment"
            );
            match resources_width {
                None => assert!(band.segment(ColumnKind::Resources).is_none(), "{name}"),
                Some(width) => {
                    let resources = band.segment(ColumnKind::Resources).expect(name);
                    assert_eq!(resources.width, SegmentWidth::Fixed(width), "{name}");
                    assert_eq!(resources.actions, vec![Action::ResourceToolbar, Action::RightPanel], "{name}");
                }
            }
        }
        let failed_band = project(&columns(
            main(
                MainFocus::Tabs,
                Some(FocusedApp {
                    failed: true,
                    actions: vec![declared("import")],
                }),
            ),
            None,
        ));
        let failed_main = failed_band.segment(ColumnKind::Main).unwrap();
        assert!(failed_main.actions.contains(&Action::Retry));
        assert!(failed_main.actions.iter().all(|action| !matches!(action, Action::App { .. })));
        let web = project(&columns(main(MainFocus::Web, None), None));
        assert_eq!(
            web.segment(ColumnKind::Main).unwrap().primary,
            Primary::Address
        );
        let docked_resources = project(&columns(
            MainColumn {
                chat: ChatControls::Docked { overlay: true },
                resource_launcher: true,
                ..main(MainFocus::Tabs, None)
            },
            Some(ResourcesColumn { width: 420., primary: ResourcePrimary::Launcher }),
        ));
        assert!(docked_resources.segment(ColumnKind::Main).unwrap().actions.contains(
            &Action::ChatMenu { float: true, fullscreen: false },
        ));
        assert_eq!(
            docked_resources.segment(ColumnKind::Resources).unwrap().actions,
            vec![Action::ResourceToolbar, Action::RightPanel, Action::CloseChat],
        );
    }
}
