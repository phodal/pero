//! The presentations of the shared conversation dock and the one fold that
//! moves between them. Every form shows the same `ChatPanel`, so its draft,
//! transcript and running turn survive each change.

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum ChatDockView {
    /// Only the bottom trigger is painted.
    Minimized,
    /// One composer bar; the transcript stays folded.
    SingleRow,
    /// A title bar with the conversation name and status above the composer.
    TwoRow,
    /// A bottom-centered window with the transcript. The workbench stays operable.
    Popup,
    /// A resizable column beside the workbench.
    SidePanel,
    /// The conversation fills the content area, beside its resources when open.
    Fullscreen,
}

impl ChatDockView {
    pub(crate) fn is_open(self) -> bool {
        self != Self::Minimized
    }

    pub(crate) fn composer_only(self) -> bool {
        matches!(self, Self::SingleRow | Self::TwoRow)
    }

    pub(crate) fn overlay(self) -> bool {
        matches!(self, Self::SingleRow | Self::TwoRow | Self::Popup)
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum ChatDockEvent {
    /// The trigger, the toggle shortcut, or a feature that needs the conversation.
    Open { started: bool },
    /// A sent prompt, a larger draft, a picker, an attention request, or the expand control.
    Expand,
    Shrink { started: bool },
    /// Dock beside the workbench from any open form, fullscreen included.
    ShowSidePanel,
    /// Float as the popup from any open form, fullscreen included.
    ShowPopup,
    ToggleFullscreen,
    /// The selected conversation's resources opened or closed.
    Resources { open: bool },
    /// The user asked for the resources from a floating form, which has no room for them.
    ShowResources,
    Escape,
    Minimize,
}

/// What still fits around the dock in the current viewport and route.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct DockFit {
    pub side_panel: bool,
    pub overlay: bool,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum FullscreenEntry {
    Requested,
    /// Closing the resources that opened it returns to the earlier form.
    ForResources,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct ChatDock {
    /// The form outside fullscreen. Leaving fullscreen returns here.
    base: ChatDockView,
    fullscreen: Option<FullscreenEntry>,
    /// The last reported resources state. Only a change moves the dock.
    resources: bool,
}

impl ChatDock {
    /// The bottom button always opens a floating form; the side panel is chosen from it.
    pub(crate) fn new(open: bool) -> Self {
        let base = if open { ChatDockView::Popup } else { ChatDockView::Minimized };
        Self { base, fullscreen: None, resources: false }
    }

    pub(crate) fn view(self) -> ChatDockView {
        self.fullscreen.map_or(self.base, |_| ChatDockView::Fullscreen)
    }

    /// The form this viewport can paint. The requested form stays for a wider window.
    pub(crate) fn effective(self, fit: DockFit) -> ChatDockView {
        match self.view() {
            ChatDockView::SidePanel if !fit.side_panel && fit.overlay => ChatDockView::Popup,
            view if view.overlay() && !fit.overlay => ChatDockView::SidePanel,
            view => view,
        }
    }

    pub(crate) fn apply(mut self, event: ChatDockEvent) -> Self {
        use ChatDockView::*;
        let view = self.view();
        match event {
            ChatDockEvent::Open { started } => {
                if view == Minimized {
                    self.base = if started { Popup } else { SingleRow };
                } else if view.composer_only() {
                    self.base = Popup;
                }
            }
            ChatDockEvent::Expand if view.composer_only() => self.base = Popup,
            ChatDockEvent::Shrink { started } if view == Popup => {
                self.base = if started { TwoRow } else { SingleRow };
            }
            ChatDockEvent::ShowSidePanel if view.is_open() => {
                self.base = SidePanel;
                self.fullscreen = None;
            }
            ChatDockEvent::ShowPopup if view.is_open() => {
                self.base = Popup;
                self.fullscreen = None;
            }
            ChatDockEvent::ToggleFullscreen if self.fullscreen.is_some() => self.fullscreen = None,
            ChatDockEvent::ToggleFullscreen if view.is_open() => {
                self.fullscreen = Some(FullscreenEntry::Requested);
            }
            ChatDockEvent::Resources { open } if open != self.resources => {
                self.resources = open;
                if open && view.overlay() {
                    self.fullscreen = Some(FullscreenEntry::ForResources);
                } else if !open && self.fullscreen == Some(FullscreenEntry::ForResources) {
                    self.fullscreen = None;
                }
            }
            ChatDockEvent::ShowResources if view.overlay() => {
                self.fullscreen = Some(FullscreenEntry::ForResources);
            }
            ChatDockEvent::Escape => self.fullscreen = None,
            ChatDockEvent::Minimize if view.is_open() => {
                self.fullscreen = None;
                self.base = Minimized;
            }
            _ => {}
        }
        self
    }
}

#[cfg(test)]
mod tests {
    use super::{ChatDockEvent::*, ChatDockView::*, *};

    #[test]
    fn the_dock_moves_between_its_forms() {
        let side = Open { started: true };
        let cases: &[(&str, &[ChatDockEvent], ChatDockView)] = &[
            ("a closed dock is minimized", &[], Minimized),
            ("a new conversation opens on one row", &[Open { started: false }], SingleRow),
            ("the first prompt shows the transcript", &[Open { started: false }, Expand], Popup),
            ("a started conversation reopens as a popup", &[Open { started: true }], Popup),
            ("a feature asking for the composer shows the transcript", &[Open { started: false }, Open { started: false }], Popup),
            ("opening an open popup keeps it", &[Open { started: true }, Open { started: true }], Popup),
            ("a new conversation shrinks to one row", &[Open { started: true }, Shrink { started: false }], SingleRow),
            ("a started conversation shrinks to two rows", &[Open { started: true }, Shrink { started: true }], TwoRow),
            ("two rows expand back to the popup", &[Open { started: true }, Shrink { started: true }, Expand], Popup),
            ("only a popup shrinks", &[side, ShowSidePanel, Shrink { started: true }], SidePanel),
            ("expanding a popup changes nothing", &[Open { started: true }, Expand], Popup),
            ("a popup docks to the side", &[Open { started: true }, ShowSidePanel], SidePanel),
            ("a composer docks to the side", &[Open { started: false }, ShowSidePanel], SidePanel),
            ("the side panel floats again", &[side, ShowSidePanel, ShowPopup], Popup),
            ("fullscreen docks to the side", &[Open { started: true }, ToggleFullscreen, ShowSidePanel], SidePanel),
            ("fullscreen floats as the popup", &[side, ShowSidePanel, ToggleFullscreen, ShowPopup], Popup),
            ("a minimized dock stays minimized", &[ShowSidePanel, ShowPopup], Minimized),
            ("a minimized side panel reopens floating", &[Open { started: true }, ShowSidePanel, Minimize, Open { started: true }], Popup),
            ("a minimized side panel reopens a new conversation on one row", &[Open { started: true }, ShowSidePanel, Minimize, Open { started: false }], SingleRow),
            ("a popup enters fullscreen", &[Open { started: true }, ToggleFullscreen], Fullscreen),
            ("fullscreen returns to the popup", &[Open { started: true }, ToggleFullscreen, ToggleFullscreen], Popup),
            ("fullscreen returns to the side panel", &[side, ShowSidePanel, ToggleFullscreen, Escape], SidePanel),
            ("escape outside fullscreen keeps the form", &[Open { started: true }, Escape], Popup),
            ("a minimized dock does not enter fullscreen", &[ToggleFullscreen], Minimized),
            ("minimizing fullscreen reopens floating", &[side, ShowSidePanel, ToggleFullscreen, Minimize, Open { started: true }], Popup),
            ("resources from a popup enter fullscreen", &[Open { started: true }, Resources { open: true }], Fullscreen),
            ("resources from one row enter fullscreen", &[Open { started: false }, Resources { open: true }], Fullscreen),
            ("closing those resources returns to the row", &[Open { started: false }, Resources { open: true }, Resources { open: false }], SingleRow),
            ("resources stay in the side panel", &[side, ShowSidePanel, Resources { open: true }], SidePanel),
            ("closing resources keeps a requested fullscreen", &[Open { started: true }, ToggleFullscreen, Resources { open: true }, Resources { open: false }], Fullscreen),
            ("resources do not open a minimized dock", &[Resources { open: true }], Minimized),
            ("resources still open after leaving fullscreen keep the popup", &[Open { started: true }, Resources { open: true }, ToggleFullscreen, Resources { open: true }], Popup),
            ("resources already open before the popup do not enter fullscreen", &[Resources { open: true }, Open { started: true }, Resources { open: true }], Popup),
            ("asking for resources already open enters fullscreen", &[Resources { open: true }, Open { started: true }, ShowResources], Fullscreen),
            ("closing resources asked for returns to the popup", &[Resources { open: true }, Open { started: true }, ShowResources, Resources { open: false }], Popup),
            ("asking for resources from one row enters fullscreen", &[Open { started: false }, ShowResources], Fullscreen),
            ("the side panel shows resources in place", &[side, ShowSidePanel, ShowResources], SidePanel),
            ("asking for resources does not open a minimized dock", &[ShowResources], Minimized),
            ("minimizing twice stays minimized", &[Open { started: true }, Minimize, Minimize], Minimized),
        ];
        for (name, events, expected) in cases {
            let dock = events.iter().fold(ChatDock::new(false), |dock, event| dock.apply(*event));
            assert_eq!(dock.view(), *expected, "{name}");
        }
    }

    #[test]
    fn a_saved_open_dock_restores_floating() {
        assert_eq!(ChatDock::new(true).view(), Popup);
        assert_eq!(ChatDock::new(false).view(), Minimized);
    }

    #[test]
    fn the_viewport_paints_the_nearest_form_without_forgetting_the_request() {
        let both = DockFit { side_panel: true, overlay: true };
        let narrow = DockFit { side_panel: false, overlay: true };
        let covered = DockFit { side_panel: true, overlay: false };
        let neither = DockFit { side_panel: false, overlay: false };
        let popup = ChatDock::new(true);
        let side = popup.apply(ShowSidePanel);
        let row = ChatDock::new(false).apply(Open { started: false });
        let full = popup.apply(ToggleFullscreen);
        for (name, dock, fit, expected) in [
            ("a side panel fits", side, both, SidePanel),
            ("a narrow side panel floats", side, narrow, Popup),
            ("a side panel without overlays stays docked", side, neither, SidePanel),
            ("a popup fits", popup, both, Popup),
            ("a covered popup docks", popup, covered, SidePanel),
            ("a covered row docks", row, covered, SidePanel),
            ("a narrow row stays a row", row, narrow, SingleRow),
            ("fullscreen fits anywhere", full, neither, Fullscreen),
            ("a minimized dock stays minimized", ChatDock::new(false), neither, Minimized),
        ] {
            assert_eq!(dock.effective(fit), expected, "{name}");
        }
    }
}
