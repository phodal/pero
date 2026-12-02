//! Controlled Run Controls transcript and composer.

use std::rc::Rc;

use gpui_kit::prelude::*;
use gpui_kit::*;

use crate::look::Look;

mod composer;
mod skin;
mod transcript;

pub(crate) use skin::ease_out;
use skin::{card_shadow, skin};

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(crate) enum Phase {
    Idle,
    Running,
    Stopped,
    Done,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(crate) enum Mode {
    Chat,
    Act,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(crate) enum Perm {
    Ask,
    Edits,
    Full,
}

impl Perm {
    pub(crate) fn index(self) -> usize {
        match self {
            Self::Ask => 0,
            Self::Edits => 1,
            Self::Full => 2,
        }
    }

    pub(crate) fn at(index: usize) -> Self {
        match index {
            1 => Self::Edits,
            2 => Self::Full,
            _ => Self::Ask,
        }
    }
}

#[derive(Clone, Debug)]
pub(crate) struct Steer {
    pub(crate) at: usize,
    pub(crate) text: String,
    pub(crate) born: f32,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(crate) enum RunAction {
    Stop,
    Resume,
    Retry,
    Steer,
    Queue,
}

pub(crate) struct QueuedMessage {
    pub(crate) id: u32,
    pub(crate) text: String,
    pub(crate) born: f32,
    pub(crate) label: SharedString,
}

pub(crate) struct PermissionOption {
    pub(crate) label: SharedString,
    pub(crate) hint: SharedString,
    pub(crate) icon: SharedString,
}

pub(crate) struct RunControlsCopy {
    pub(crate) agent: SharedString,
    pub(crate) empty: SharedString,
    pub(crate) status: SharedString,
    pub(crate) outcome: String,
    pub(crate) escape: SharedString,
    pub(crate) escape_hint: SharedString,
    pub(crate) resume: SharedString,
    pub(crate) retry: SharedString,
    pub(crate) dismiss: SharedString,
    pub(crate) queue: SharedString,
    pub(crate) steer: SharedString,
    pub(crate) modes: [SharedString; 2],
    pub(crate) permissions: [PermissionOption; 3],
}

pub(crate) struct RunControlsIcons {
    pub(crate) send: SharedString,
    pub(crate) resume: SharedString,
    pub(crate) retry: SharedString,
    pub(crate) close: SharedString,
    pub(crate) steer: SharedString,
    pub(crate) queue: SharedString,
    pub(crate) disclosure: SharedString,
    pub(crate) check: SharedString,
}

pub(crate) struct RunControlsSnapshot {
    pub(crate) composer: AnyElement,
    pub(crate) has_draft: bool,
    pub(crate) motion: f32,
    pub(crate) phase: Phase,
    pub(crate) phase_at: f32,
    pub(crate) turn_at: f32,
    pub(crate) answer: String,
    pub(crate) steers: Vec<Steer>,
    pub(crate) prompt: Option<String>,
    pub(crate) queue: Vec<QueuedMessage>,
    pub(crate) mode: Mode,
    pub(crate) perm: Perm,
    pub(crate) menu: bool,
    pub(crate) menu_index: usize,
    pub(crate) menu_at: f32,
    pub(crate) scroll: ScrollHandle,
    pub(crate) control_age: f32,
    pub(crate) context: f32,
    pub(crate) ring: f32,
    pub(crate) agent_mark: [bool; 9],
    pub(crate) copy: RunControlsCopy,
    pub(crate) icons: RunControlsIcons,
}

#[derive(Clone, Copy)]
pub(crate) enum RunControlsKey {
    Up,
    Down,
    Home,
    End,
    Enter { alt: bool },
    Escape,
    Tab,
    Other,
}

#[derive(Clone, Copy)]
pub(crate) enum RunControlsEvent {
    Press,
    ClickBackground,
    Key(RunControlsKey),
    ScrollLog(f32),
    Action(RunAction),
    Dismiss,
    FocusComposer,
    RemoveQueued(u32),
    SelectMode(Mode),
    TogglePermissions,
    SelectPermission(Perm),
}

type RunControlsHandler = Rc<dyn Fn(&RunControlsEvent, &mut Window, &mut App)>;

#[derive(gpui_kit::IntoElement)]
pub(crate) struct RunControls {
    snapshot: RunControlsSnapshot,
    look: Look,
    on_event: Option<RunControlsHandler>,
}

impl RunControls {
    pub(crate) fn new(snapshot: RunControlsSnapshot, look: Look) -> Self {
        Self {
            snapshot,
            look,
            on_event: None,
        }
    }

    pub(crate) fn on_event(
        mut self,
        listener: impl Fn(&RunControlsEvent, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_event = Some(Rc::new(listener));
        self
    }

    fn event<E>(
        &self,
        event: RunControlsEvent,
        stop: bool,
    ) -> impl Fn(&E, &mut Window, &mut App) + 'static {
        let listener = self.on_event.clone();
        move |_, window, cx| {
            if stop {
                cx.stop_propagation();
            }
            if let Some(listener) = &listener {
                listener(&event, window, cx);
            }
        }
    }
}

pub(crate) fn composer_text_style(look: Look) -> (Pixels, Hsla) {
    let sk = skin(look == Look::Clean);
    (px(sk.font), sk.ink)
}

impl RenderOnce for RunControls {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let sk = skin(self.look == Look::Clean);
        let key_listener = self.on_event.clone();
        let mut root = div()
            .id("run-controls")
            .w(px(520.))
            .font_family("Inter")
            .text_size(px(sk.font))
            .line_height(px(20.))
            .text_color(sk.ink)
            .flex()
            .flex_col();
        if sk.clean {
            root = root.rounded(px(10.)).bg(sk.card).shadow(card_shadow(true));
        } else {
            root = root.gap(px(4.)).p(px(4.)).rounded(px(20.)).bg(sk.tray);
        }
        let root = root
            .on_mouse_down(
                MouseButton::Left,
                self.event(RunControlsEvent::Press, false),
            )
            .on_click(self.event(RunControlsEvent::ClickBackground, false))
            .capture_key_down(move |ev: &KeyDownEvent, window, cx| {
                let key = match ev.keystroke.key.as_str() {
                    "up" => RunControlsKey::Up,
                    "down" => RunControlsKey::Down,
                    "home" => RunControlsKey::Home,
                    "end" => RunControlsKey::End,
                    "enter" => RunControlsKey::Enter {
                        alt: ev.keystroke.modifiers.alt,
                    },
                    "escape" => RunControlsKey::Escape,
                    "tab" => RunControlsKey::Tab,
                    _ => RunControlsKey::Other,
                };
                if let Some(listener) = &key_listener {
                    listener(&RunControlsEvent::Key(key), window, cx);
                }
            })
            .child(transcript::log(&self, &sk));
        root.child(composer::composer(self, &sk))
    }
}
