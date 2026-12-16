//! Pure display choices shared by the Workbench renderer and App surface.
use crate::chat_dock::{ChatDock, ChatDockView, DockFit};
use crate::workspace::{ConversationTab, WorkbenchPage, WorkspaceItem, WorkspaceRoute};
use pero_contracts::workbench::LayoutPreferences;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum ChatPlacement {
    Hidden,
    Main,
    /// Only the bottom trigger of a closed dock.
    Minimized,
    /// One row, two rows or the popup above the content.
    Overlay,
    Dock,
    /// The dock fills the content area.
    Fullscreen,
    Slot,
}

/// Composited native children can stay visible underneath Workbench menus.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum SurfaceStacking {
    AboveWorkbench,
    Composited,
}

impl SurfaceStacking {
    // Only the macOS adapter embeds its Wry child in GPUI NativeView.
    // Linux's X11 WebView is a separate child and must yield to overlapping UI.
    pub(crate) const CURRENT: Self = if cfg!(target_os = "macos") {
        Self::Composited
    } else {
        Self::AboveWorkbench
    };
}

/// Collapsed sidebar. Wide enough for one icon, narrower than the macOS traffic lights.
pub(crate) const SIDEBAR_RAIL: f32 = 48.;

/// Clearance from the window edge to the first control after the macOS traffic lights.
pub(crate) const TRAFFIC_LIGHT_INSET: f32 = 78.;

/// Leading padding when the window has no traffic lights.
pub(crate) const WINDOW_LEADING_INSET: f32 = 8.;

/// Where Search and the sidebar toggle are painted.
///
/// The sidebar header keeps it when that column clears the leading window
/// controls. A collapsed rail is narrower than the traffic lights, so the
/// toggle moves to the main header instead of covering the close button.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) enum SidebarToggleSlot {
    Sidebar,
    /// `inset` is the main header's leading offset that finishes clearing the lights.
    Main { inset: f32 },
}

pub(crate) fn sidebar_toggle_slot(sidebar_width: f32, leading_inset: f32, button_width: f32) -> SidebarToggleSlot {
    let controls = button_width * 2. + pero_theme::SPACE_4 + pero_theme::SPACE_8;
    if sidebar_width >= leading_inset + controls {
        SidebarToggleSlot::Sidebar
    } else {
        SidebarToggleSlot::Main {
            inset: (leading_inset - sidebar_width).max(0.),
        }
    }
}

/// Effective layout for one viewport. Saved preferences remain unchanged when
/// the available space requires a smaller dock or a chat-only view.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct WorkspaceLayout {
    pub sidebar_width: f32,
    pub narrow: bool,
    pub chat: ChatPlacement,
    /// The dock form this viewport paints. It may differ from the requested form.
    pub dock: ChatDockView,
    pub chat_width: f32,
    pub content_visible: bool,
    pub embedded_surface_visible: bool,
}

impl WorkspaceLayout {
    /// Pages whose content shares the conversation dock.
    pub(crate) fn docks_chat(route: &WorkspaceRoute) -> bool {
        match route.page() {
            WorkbenchPage::Tasks | WorkbenchPage::Document | WorkbenchPage::Web => true,
            WorkbenchPage::Apps => matches!(route, WorkspaceRoute::Content(WorkspaceItem::App { .. })),
            _ => false,
        }
    }

    pub(crate) fn chat_placement(
        route: &WorkspaceRoute,
        tab: ConversationTab,
        dock: ChatDockView,
    ) -> ChatPlacement {
        if route.page() == WorkbenchPage::Conversation {
            return if tab == ConversationTab::Chat { ChatPlacement::Main } else { ChatPlacement::Hidden };
        }
        if !Self::docks_chat(route) {
            return ChatPlacement::Hidden;
        }
        match dock {
            ChatDockView::Minimized => ChatPlacement::Minimized,
            ChatDockView::SidePanel => ChatPlacement::Dock,
            ChatDockView::Fullscreen => ChatPlacement::Fullscreen,
            ChatDockView::SingleRow | ChatDockView::TwoRow | ChatDockView::Popup => ChatPlacement::Overlay,
        }
    }

    /// Whether Workbench paint can sit above the visible content. A child above
    /// the Workbench covers it unless Electron clips that child around the
    /// published overlay bounds.
    pub(crate) fn paints_above(covering: bool, stacking: SurfaceStacking) -> bool {
        match stacking {
            SurfaceStacking::Composited => true,
            SurfaceStacking::AboveWorkbench => cfg!(target_family = "wasm") && !covering,
        }
    }

    #[allow(clippy::too_many_arguments)]
    pub(crate) fn resolve(
        viewport_width: f32,
        route: &WorkspaceRoute,
        tab: ConversationTab,
        preferences: &LayoutPreferences,
        dock: ChatDock,
        covered: bool,
        panes: Option<&pero_contracts::workspace_panes::PaneLayout>,
        stacking: SurfaceStacking,
    ) -> Self {
        let sidebar_width = Self::sidebar_span(viewport_width, preferences.sidebar_width());
        let narrow = viewport_width < 1050.;
        let available = (viewport_width - sidebar_width).max(0.);
        let panes = panes.filter(|layout| layout.is_active(route));
        let chat_in_pane = panes.is_some_and(|layout| layout.conversation().is_some());
        let leaf_routes = panes.map(|layout| layout.leaves()).unwrap_or_default();
        let shows = |embedded: fn(&WorkspaceItem) -> bool| {
            matches!(route, WorkspaceRoute::Content(item) if embedded(item))
                || leaf_routes.iter().any(|leaf| matches!(leaf.route(), Some(WorkspaceRoute::Content(item)) if embedded(item)))
        };
        let web_visible = shows(|item| matches!(item, WorkspaceItem::Web(_)));
        let embedded = shows(|item| matches!(item, WorkspaceItem::App { .. } | WorkspaceItem::Web(_)));
        // Electron clips App frames around an open overlay. A clipped App
        // cannot be captured, so a closed dock leaves it whole.
        let dock = dock.effective(DockFit {
            side_panel: !narrow,
            overlay: Self::paints_above(web_visible, stacking),
        });
        // A narrow review or page stays primary instead of giving the dock its width.
        let review = matches!(route, WorkspaceRoute::Content(WorkspaceItem::PullRequest(_) | WorkspaceItem::Web(_)));
        let chat = match Self::chat_placement(route, tab, dock) {
            _ if chat_in_pane || (narrow && review && dock == ChatDockView::SidePanel) => ChatPlacement::Hidden,
            ChatPlacement::Minimized if !Self::paints_above(embedded, stacking) => ChatPlacement::Hidden,
            chat => chat,
        };
        let chat_width = if chat == ChatPlacement::Dock {
            Self::dock_width(available, narrow, preferences)
        } else {
            0.
        };
        let content_visible = !(chat == ChatPlacement::Dock && narrow) && chat != ChatPlacement::Fullscreen;
        let embedded_surface_visible = embedded
            && content_visible
            && !covered;
        Self {
            sidebar_width,
            narrow,
            chat,
            dock,
            chat_width,
            content_visible,
            embedded_surface_visible,
        }
    }

    /// A placement that paints the shared conversation outside the Conversation page.
    pub(crate) fn chat_docked(self) -> bool {
        matches!(self.chat, ChatPlacement::Overlay | ChatPlacement::Dock | ChatPlacement::Fullscreen)
    }

    /// Saved sidebar width, narrowed when the viewport cannot keep 480px of content.
    pub(crate) fn sidebar_span(viewport_width: f32, preferred: f32) -> f32 {
        let min = pero_contracts::workbench::LayoutPreferences::MIN_SIDEBAR_WIDTH as f32;
        let max = pero_contracts::workbench::LayoutPreferences::MAX_SIDEBAR_WIDTH as f32;
        let max = (viewport_width - 480.).clamp(min, max);
        preferred.clamp(min, max)
    }

    pub(crate) fn dock_width(available: f32, narrow: bool, preferences: &LayoutPreferences) -> f32 {
        if narrow {
            available
        } else {
            preferences.chat_width().min(available * 0.55)
        }
    }

    /// A project-agent thread belongs on the project. It does not become the
    /// companion dock beside a pull request. The saved dock preference stays.
    pub(crate) fn without_project_companion(mut self, project_conversation: bool) -> Self {
        if project_conversation && (self.chat_docked() || self.chat == ChatPlacement::Minimized) {
            self.chat = ChatPlacement::Hidden;
            self.chat_width = 0.;
            self.content_visible = true;
        }
        self
    }

    /// Uncomposited children step aside for popups that can overlap them.
    /// Dock menus stay in the dock; composited children remain visible during
    /// layout drags and underneath popup menus.
    pub(crate) fn embedded_surface_covered(
        window_overlay: bool,
        deferred_popover: bool,
        chat_dock_menu: bool,
        resizing: bool,
        stacking: SurfaceStacking,
    ) -> bool {
        window_overlay
            || (stacking == SurfaceStacking::AboveWorkbench
                && (resizing || (deferred_popover && !chat_dock_menu)))
    }

    /// Fold the sidebar down to an icon rail. Saved dock width and the narrow breakpoint stay.
    pub(crate) fn hide_sidebar(
        mut self,
        viewport_width: f32,
        preferences: &LayoutPreferences,
    ) -> Self {
        self.sidebar_width = SIDEBAR_RAIL;
        if self.chat == ChatPlacement::Dock {
            let available = (viewport_width - SIDEBAR_RAIL).max(0.);
            self.chat_width = Self::dock_width(available, self.narrow, preferences);
        }
        self
    }

    /// A visible Paper review tray owns the bottom band. Only the floating composer yields.
    pub(crate) fn yield_floating_composer(mut self, review_tray_visible: bool) -> Self {
        if review_tray_visible && self.chat == ChatPlacement::Overlay {
            self.chat = ChatPlacement::Hidden;
            self.chat_width = 0.;
        }
        self
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    use crate::chat_dock::ChatDockEvent;

    fn dock(open: bool) -> ChatDock {
        let dock = ChatDock::new(open);
        if open { dock.apply(ChatDockEvent::ShowSidePanel) } else { dock }
    }

    fn resolve(
        viewport: f32,
        route: &WorkspaceRoute,
        tab: ConversationTab,
        preferences: &LayoutPreferences,
        dock: ChatDock,
        covered: bool,
    ) -> WorkspaceLayout {
        WorkspaceLayout::resolve(viewport, route, tab, preferences, dock, covered, None, SurfaceStacking::Composited)
    }

    #[test]
    fn shared_chat_mount_disables_the_dock_and_keeps_other_pane_surfaces_visible() {
        use pero_contracts::workspace_panes::{PaneLayout, SplitDirection};
        let app = WorkspaceRoute::Content(WorkspaceItem::App {
            name: "fixture".into(),
            panel: "main".into(),
        });
        let mut panes = PaneLayout::new(app.clone(), None);
        let first = panes.focused.unwrap();
        let chat = WorkspaceRoute::Content(WorkspaceItem::Conversation("thread".into()));
        panes
            .split(first, SplitDirection::Right, chat, None)
            .unwrap();
        panes.focus(first);
        let preferences = LayoutPreferences::default();
        for (width, covered, visible) in [
            (800., false, true),
            (1488., false, true),
            (1488., true, false),
        ] {
            let layout = WorkspaceLayout::resolve(
                width,
                &app,
                ConversationTab::Chat,
                &preferences,
                dock(true),
                covered,
                Some(&panes),
                SurfaceStacking::Composited,
            );
            assert_eq!(layout.chat, ChatPlacement::Hidden);
            assert!(layout.content_visible);
            assert_eq!(layout.embedded_surface_visible, visible);
        }
    }

    #[test]
    fn workspace_layout_follows_content_and_available_space_without_changing_preferences() {
        use ChatPlacement::{Dock, Fullscreen, Hidden, Main, Minimized, Overlay};
        use ConversationTab::{Chat, Logs};
        use WorkbenchPage::{Apps, Connections, Conversation, Tasks};
        use WorkspaceRoute::{Content, Page};
        let app = Content(WorkspaceItem::App {
            name: "paper-agent".into(),
            panel: "main".into(),
        });
        let document = Content(WorkspaceItem::Document {
            origin: pero_contracts::content_origin::ContentOrigin::Conversation {
                thread_id: "conversation".into(),
            },
            source: "code".into(),
        });
        let web = Content(WorkspaceItem::Web("https://example.com/".into()));
        let side = dock(true);
        let closed = dock(false);
        let popup = ChatDock::new(true);
        let fullscreen = popup.apply(ChatDockEvent::ToggleFullscreen);

        // Expected columns: sidebar, narrow, chat placement, dock width,
        // center content visible, embedded surface visible.
        for (name, viewport, route, tab, dock, preferred_width, covered, expected) in [
            ("documents share the content dock without an App surface", 1488., document.clone(), Chat, side, 420., false, (260., false, Dock, 420., true, false)),
            ("a narrow document floats the dock above its content", 1000., document.clone(), Chat, side, 420., false, (260., true, Overlay, 0., true, false)),
            ("Web and dock share the available viewport", 1488., web.clone(), Chat, side, 420., false, (260., false, Dock, 420., true, true)),
            ("a narrow Web view keeps the page under a floating dock", 1000., web.clone(), Chat, side, 420., false, (260., true, Overlay, 0., true, true)),
            ("a closed narrow dock leaves its trigger over the retained Web engine", 1000., web.clone(), Chat, closed, 420., false, (260., true, Minimized, 0., true, true)),
            ("an overlay hides the native Web child without hiding the dock", 1488., web.clone(), Chat, side, 420., true, (260., false, Dock, 420., true, false)),
            ("conversation chat stays in the main content area", 1488., Page(Conversation), Chat, closed, 420., false, (260., false, Main, 0., true, false)),
            ("conversation logs do not show the shared chat", 1488., Page(Conversation), Logs, side, 420., false, (260., false, Hidden, 0., true, false)),
            ("task page opens the preferred dock", 1488., Page(Tasks), Chat, side, 420., false, (260., false, Dock, 420., true, false)),
            ("task content keeps only the trigger of a closed dock", 1488., Content(WorkspaceItem::Task("task".into())), Chat, closed, 512., false, (260., false, Minimized, 0., true, false)),
            ("project content shares the task dock policy", 1488., Content(WorkspaceItem::Project("project".into())), Logs, side, 512., false, (260., false, Dock, 512., true, false)),
            ("App and chat remain visible together in a wide viewport", 1488., app.clone(), Chat, side, 640., false, (260., false, Dock, 640., true, true)),
            ("a popup floats above the App", 1488., app.clone(), Chat, popup, 640., false, (260., false, Overlay, 0., true, true)),
            ("fullscreen chat replaces the App and keeps the saved width", 1488., app.clone(), Chat, fullscreen, 640., false, (260., false, Fullscreen, 0., false, false)),
            ("fullscreen chat fills a narrow document", 1000., document.clone(), Chat, fullscreen, 420., false, (260., true, Fullscreen, 0., false, false)),
            ("closing the App dock reveals the App at narrow widths", 1000., app.clone(), Chat, closed, 512., false, (260., true, Minimized, 0., true, true)),
            ("narrow App chat floats above the App without resizing its preference", 1049., app.clone(), Chat, side, 512., false, (260., true, Overlay, 0., true, true)),
            ("the dock fits the available proportion at the narrow breakpoint", 1050., app.clone(), Chat, side, 640., false, (260., false, Dock, 434.5, true, true)),
            ("the sidebar uses its full width at the compact breakpoint", 1150., app.clone(), Chat, side, 640., false, (260., false, Dock, 489.5, true, true)),
            ("an overlay hides the iframe while retaining the GPUI content and dock", 1488., app.clone(), Chat, side, 420., true, (260., false, Dock, 420., true, false)),
            ("the App catalog has no active App surface or dock", 1488., Page(Apps), Chat, side, 420., false, (260., false, Hidden, 0., true, false)),
            ("other pages do not inherit an open dock", 1488., Page(Connections), Chat, side, 420., false, (260., false, Hidden, 0., true, false)),
        ] {
            let mut preferences = LayoutPreferences::default();
            preferences.resize_chat(preferred_width);
            let layout = resolve(viewport, &route, tab, &preferences, dock, covered);
            assert_eq!(
                (
                    layout.sidebar_width,
                    layout.narrow,
                    layout.chat,
                    layout.chat_width,
                    layout.content_visible,
                    layout.embedded_surface_visible,
                ),
                expected,
                "{name}",
            );
            assert_eq!(preferences.chat_width(), preferred_width, "{name}");
        }
    }

    #[test]
    fn a_child_above_the_workbench_keeps_the_dock_beside_it() {
        let app = WorkspaceRoute::Content(WorkspaceItem::App { name: "fixture".into(), panel: "main".into() });
        let popup = ChatDock::new(true);
        let layout = WorkspaceLayout::resolve(
            1488., &app, ConversationTab::Chat, &LayoutPreferences::default(), popup, false, None, SurfaceStacking::AboveWorkbench,
        );
        assert_eq!((layout.chat, layout.dock, layout.chat_width), (ChatPlacement::Dock, ChatDockView::SidePanel, 420.));
        assert_eq!(popup.view(), ChatDockView::Popup);
        let closed = WorkspaceLayout::resolve(
            1488., &app, ConversationTab::Chat, &LayoutPreferences::default(), dock(false), false, None, SurfaceStacking::AboveWorkbench,
        );
        assert_eq!(closed.chat, ChatPlacement::Hidden, "a closed dock leaves a covering App whole");
        for (covering, stacking, fits) in [
            (false, SurfaceStacking::Composited, true),
            (true, SurfaceStacking::Composited, true),
            (false, SurfaceStacking::AboveWorkbench, cfg!(target_family = "wasm")),
            (true, SurfaceStacking::AboveWorkbench, false),
        ] {
            assert_eq!(WorkspaceLayout::paints_above(covering, stacking), fits, "{covering} {stacking:?}");
        }
    }

    #[test]
    fn embedded_surface_coverage() {
        use SurfaceStacking::{AboveWorkbench, Composited};
        for (overlay, menu, chat_menu, resizing, stacking, covered) in [
            (false, true, true, false, AboveWorkbench, false),
            (false, true, false, false, AboveWorkbench, true),
            (true, false, true, false, AboveWorkbench, true),
            (false, false, false, false, AboveWorkbench, false),
            (false, true, false, false, Composited, false),
            (false, true, true, false, Composited, false),
            (true, true, false, false, Composited, true),
            (false, false, false, true, Composited, false),
            (false, false, false, true, AboveWorkbench, true),
            (true, false, false, true, Composited, true),
        ] {
            assert_eq!(
                WorkspaceLayout::embedded_surface_covered(overlay, menu, chat_menu, resizing, stacking),
                covered,
            );
        }
    }

    #[test]
    fn platform_embedded_surface_yields_when_it_cannot_composite() {
        let should_yield = !cfg!(target_os = "macos");
        for (global_popover, dock_menu, resizing, expected) in [
            (true, false, false, should_yield),
            (true, true, false, false),
            (false, false, true, should_yield),
            (false, false, false, false),
        ] {
            assert_eq!(
                WorkspaceLayout::embedded_surface_covered(
                    false, global_popover, dock_menu, resizing, SurfaceStacking::CURRENT,
                ),
                expected,
            );
        }
    }

    #[test]
    fn collapsing_the_sidebar_releases_its_width_and_keeps_the_saved_dock_width() {
        use ChatPlacement::{Dock, Main};
        use ConversationTab::Chat;
        use WorkbenchPage::Conversation;
        use WorkspaceRoute::{Content, Page};
        let app = Content(WorkspaceItem::App {
            name: "paper-agent".into(),
            panel: "main".into(),
        });
        let mut preferences = LayoutPreferences::default();
        preferences.resize_chat(420.);
        let open = resolve(1488., &app, Chat, &preferences, dock(true), false);
        let hidden = open.hide_sidebar(1488., &preferences);
        assert_eq!(open.sidebar_width, 260.);
        assert_eq!(hidden.sidebar_width, SIDEBAR_RAIL);
        assert_eq!(hidden.chat, Dock);
        assert_eq!(hidden.chat_width, 420.);
        assert!(hidden.content_visible);
        assert_eq!(preferences.chat_width(), 420.);

        // Without overlays, a narrow dock takes the content width instead of floating.
        let narrow = WorkspaceLayout::resolve(1000., &app, Chat, &preferences, dock(true), false, None, SurfaceStacking::AboveWorkbench);
        let narrow_hidden = narrow.hide_sidebar(1000., &preferences);
        assert_eq!(narrow.chat_width, 740.);
        assert_eq!(narrow_hidden.sidebar_width, SIDEBAR_RAIL);
        assert_eq!(narrow_hidden.chat_width, 1000. - SIDEBAR_RAIL);
        assert!(narrow_hidden.narrow);
        assert!(!narrow_hidden.content_visible);

        let conversation = resolve(1488., &Page(Conversation), Chat, &LayoutPreferences::default(), dock(false), false);
        let conversation_hidden = conversation.hide_sidebar(1488., &LayoutPreferences::default());
        assert_eq!(conversation.chat, Main);
        assert_eq!(conversation_hidden.sidebar_width, SIDEBAR_RAIL);
        assert_eq!(conversation_hidden.chat, Main);
        assert_eq!(conversation_hidden.chat_width, 0.);
    }
    #[test]
    fn narrow_pull_request_keeps_the_review_visible_without_changing_saved_chat_preferences() {
        let route=WorkspaceRoute::Content(WorkspaceItem::PullRequest("https://github.com/phodal/pero/pull/164".to_owned().try_into().unwrap()));
        let preferences=LayoutPreferences::default();
        for (width,stacking,chat) in [(920.,SurfaceStacking::Composited,ChatPlacement::Overlay),(920.,SurfaceStacking::AboveWorkbench,ChatPlacement::Hidden),(1488.,SurfaceStacking::Composited,ChatPlacement::Dock)] {
            let layout=WorkspaceLayout::resolve(width,&route,ConversationTab::Chat,&preferences,dock(true),false,None,stacking);
            assert!(layout.content_visible);assert_eq!(layout.chat,chat);
        }
    }

    #[test]
    fn a_project_conversation_is_not_the_pull_request_dock() {
        let route = WorkspaceRoute::Content(WorkspaceItem::PullRequest(
            "https://github.com/phodal/pero/pull/164"
                .to_owned()
                .try_into()
                .unwrap(),
        ));
        let preferences = LayoutPreferences::default();
        for open in [dock(true), dock(false), ChatDock::new(true)] {
            let project = resolve(1488., &route, ConversationTab::Chat, &preferences, open, false)
                .without_project_companion(true);
            assert_eq!(project.chat, ChatPlacement::Hidden);
            assert_eq!(project.chat_width, 0.);
            assert!(project.content_visible);
        }
        let ordinary = resolve(1488., &route, ConversationTab::Chat, &preferences, dock(true), false)
            .without_project_companion(false);
        assert_eq!(ordinary.chat, ChatPlacement::Dock);
        assert!(ordinary.content_visible);
    }

    #[test]
    fn sidebar_toggle_moves_off_a_rail_that_covers_the_traffic_lights() {
        let controls = pero_theme::GHOST_ICON_BUTTON * 2. + pero_theme::SPACE_4 + pero_theme::SPACE_8;
        let cases = [
            (
                "open sidebar",
                260.,
                TRAFFIC_LIGHT_INSET,
                SidebarToggleSlot::Sidebar,
            ),
            (
                "minimum sidebar",
                200.,
                TRAFFIC_LIGHT_INSET,
                SidebarToggleSlot::Sidebar,
            ),
            (
                "collapsed rail",
                SIDEBAR_RAIL,
                TRAFFIC_LIGHT_INSET,
                SidebarToggleSlot::Main {
                    inset: TRAFFIC_LIGHT_INSET - SIDEBAR_RAIL,
                },
            ),
            (
                "collapsed rail without traffic lights",
                SIDEBAR_RAIL,
                WINDOW_LEADING_INSET,
                SidebarToggleSlot::Main { inset: 0. },
            ),
            (
                "fits exactly",
                TRAFFIC_LIGHT_INSET + controls,
                TRAFFIC_LIGHT_INSET,
                SidebarToggleSlot::Sidebar,
            ),
            (
                "one pixel short of the sidebar header",
                TRAFFIC_LIGHT_INSET + controls - 1.,
                TRAFFIC_LIGHT_INSET,
                SidebarToggleSlot::Main { inset: 0. },
            ),
        ];
        for (name, width, inset, expected) in cases {
            assert_eq!(sidebar_toggle_slot(width, inset, pero_theme::GHOST_ICON_BUTTON), expected, "{name}");
        }
    }

    fn placed(chat: ChatPlacement, chat_width: f32) -> WorkspaceLayout {
        WorkspaceLayout {
            sidebar_width: 240.,
            narrow: false,
            chat,
            dock: ChatDockView::Popup,
            chat_width,
            content_visible: true,
            embedded_surface_visible: true,
        }
    }

    #[test]
    fn paper_review_tray_yields_only_the_floating_composer() {
        let yielded = placed(ChatPlacement::Overlay, 0.).yield_floating_composer(true);
        assert_eq!(yielded.chat, ChatPlacement::Hidden);
        assert_eq!(yielded.chat_width, 0.);
        let dock = placed(ChatPlacement::Dock, 420.).yield_floating_composer(true);
        assert_eq!((dock.chat, dock.chat_width), (ChatPlacement::Dock, 420.));
        let closed = placed(ChatPlacement::Overlay, 0.).yield_floating_composer(false);
        assert_eq!(closed.chat, ChatPlacement::Overlay);
        let minimized = placed(ChatPlacement::Minimized, 0.).yield_floating_composer(true);
        assert_eq!(minimized.chat, ChatPlacement::Minimized);
    }

}
