//! Controlled response stream with a prompt and an optional answer.

use std::rc::Rc;

use gpui_kit::prelude::*;
use gpui_kit::*;
use pero_agent_ui::{PromptBubble, PromptBubbleStyle};

use crate::look::Look;

mod answer;
mod controls;
mod skin;

use skin::{Skin, ask_shadow, hue, skin};

pub(crate) struct ResponseStreamSnapshot {
    pub(crate) prompt: SharedString,
    pub(crate) answer: ResponseContent,
}

pub(crate) enum ResponseContent {
    Visible(ResponseAnswer),
    Dismissed(SharedString),
}

pub(crate) struct ResponseAnswer {
    pub(crate) header: ResponseHeader,
    pub(crate) chips: Vec<ResponseChip>,
    pub(crate) body: ResponseBody,
    pub(crate) footer: ResponseFooter,
}

pub(crate) struct ResponseHeader {
    pub(crate) agent: SharedString,
    pub(crate) status: Option<SharedString>,
    pub(crate) pixel_opacity: [f32; 9],
}

pub(crate) struct ResponseBody {
    pub(crate) words: Vec<ResponseWord>,
    pub(crate) empty: ResponseText,
    pub(crate) continuation: Option<ResponseContinuation>,
    pub(crate) caret_opacity: Option<f32>,
    pub(crate) notice: Option<ResponseNotice>,
}

pub(crate) struct ResponseText {
    pub(crate) text: SharedString,
    pub(crate) opacity: f32,
}

pub(crate) struct ResponseWord {
    pub(crate) text: SharedString,
    pub(crate) opacity: f32,
}

pub(crate) struct ResponseContinuation {
    pub(crate) label: SharedString,
    pub(crate) mark: AnyElement,
    pub(crate) rule: AnyElement,
    pub(crate) words: Vec<ResponseWord>,
}

pub(crate) enum ResponseNotice {
    Error(SharedString),
    Stopped {
        status: ResponseText,
        rule: AnyElement,
    },
}

pub(crate) enum ResponseChipTone {
    Steer,
    Next,
}

pub(crate) struct ResponseChip {
    pub(crate) event: ResponseStreamEvent,
    pub(crate) tone: ResponseChipTone,
    pub(crate) label: SharedString,
    pub(crate) text: SharedString,
    pub(crate) opacity: f32,
    pub(crate) mark: AnyElement,
    pub(crate) close: AnyElement,
}

pub(crate) struct ResponseControl {
    pub(crate) event: ResponseStreamEvent,
    pub(crate) label: Option<SharedString>,
    pub(crate) shortcut: Option<SharedString>,
    pub(crate) mark: AnyElement,
}

pub(crate) struct ResponseFailure {
    pub(crate) label: SharedString,
    pub(crate) mark: AnyElement,
}

pub(crate) struct ResponseFooter {
    pub(crate) failure: Option<ResponseFailure>,
    pub(crate) controls: Vec<ResponseControl>,
    pub(crate) metadata: Option<SharedString>,
}

pub(crate) struct ResponseArtworkPalette {
    pub(crate) icon: Hsla,
    pub(crate) strong: Hsla,
    pub(crate) muted: Hsla,
    pub(crate) faint: Hsla,
    pub(crate) line: Hsla,
    pub(crate) failure: Hsla,
    pub(crate) ok: Hsla,
}

pub(crate) fn response_artwork_palette(look: Look) -> ResponseArtworkPalette {
    let sk = skin(look == Look::Clean);
    ResponseArtworkPalette {
        icon: sk.icon,
        strong: sk.strong,
        muted: sk.muted,
        faint: sk.faint,
        line: sk.line,
        failure: sk.red,
        ok: sk.ok,
    }
}

#[derive(Clone, Copy)]
pub(crate) enum ResponseStreamEvent {
    Pause,
    Stop,
    Continue,
    Retry,
    Dismiss,
    DropSteer,
    DropQueue,
    Regenerate,
    Copy,
}

impl ResponseStreamEvent {
    fn id(self) -> &'static str {
        match self {
            Self::Pause => "response-stream",
            Self::Stop => "rstr-stop",
            Self::Continue => "rstr-continue",
            Self::Retry => "rstr-retry",
            Self::Dismiss => "rstr-dismiss",
            Self::DropSteer => "rstr-x-steer",
            Self::DropQueue => "rstr-x-queue",
            Self::Regenerate => "rstr-regen",
            Self::Copy => "rstr-copy",
        }
    }
}

type ResponseHandler = Rc<dyn Fn(&ResponseStreamEvent, &mut Window, &mut App)>;

#[derive(gpui_kit::IntoElement)]
pub(crate) struct ResponseStream {
    snapshot: ResponseStreamSnapshot,
    look: Look,
    on_event: Option<ResponseHandler>,
}

impl ResponseStream {
    pub(crate) fn new(snapshot: ResponseStreamSnapshot, look: Look) -> Self {
        Self {
            snapshot,
            look,
            on_event: None,
        }
    }

    pub(crate) fn on_event(
        mut self,
        listener: impl Fn(&ResponseStreamEvent, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_event = Some(Rc::new(listener));
        self
    }
}

impl RenderOnce for ResponseStream {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let sk = skin(self.look == Look::Clean);
        let body = match self.snapshot.answer {
            ResponseContent::Dismissed(text) => gone_line(text),
            ResponseContent::Visible(answer) => stream(answer, &sk, &self.on_event),
        };
        div()
            .id(ResponseStreamEvent::Pause.id())
            .w(px(520.))
            .min_h(px(330.))
            .flex()
            .flex_col()
            .gap(px(16.))
            .font_family("Inter")
            .cursor_pointer()
            .on_click(click(&self.on_event, ResponseStreamEvent::Pause, false))
            .child(ask_bubble(self.snapshot.prompt, &sk))
            .child(body)
    }
}

fn click(
    on_event: &Option<ResponseHandler>,
    event: ResponseStreamEvent,
    stop: bool,
) -> impl Fn(&ClickEvent, &mut Window, &mut App) + 'static {
    let listener = on_event.clone();
    move |_, window, cx| {
        if stop {
            cx.stop_propagation();
        }
        if let Some(listener) = &listener {
            listener(&event, window, cx);
        }
    }
}

fn ask_bubble(prompt: SharedString, sk: &Skin) -> PromptBubble {
    PromptBubble::new(
        div()
            .text_size(px(13.))
            .line_height(px(20.))
            .text_color(hue(0x000000e0))
            .whitespace_normal()
            .child(prompt),
        PromptBubbleStyle {
            max_width: px(416.).into(),
            padding_x: px(12.),
            padding_y: px(8.),
            radius: px(sk.ask_r),
            lower_right_radius: px(sk.ask_br),
            background: sk.card,
            shadow: ask_shadow(),
        },
    )
}

fn gone_line(text: SharedString) -> AnyElement {
    div()
        .pl(px(24.))
        .text_size(px(12.))
        .line_height(px(20.))
        .text_color(hue(0x00000073))
        .child(text)
        .into_any_element()
}

fn stream(stream: ResponseAnswer, sk: &Skin, on_event: &Option<ResponseHandler>) -> AnyElement {
    let mut column = div().w_full().flex().flex_col();
    if !stream.chips.is_empty() {
        column = column.child(div().w_full().mb(px(12.)).child(controls::chips(
            stream.chips,
            sk,
            on_event,
        )));
    }
    column
        .child(answer::head(stream.header, sk))
        .child(answer::body(stream.body, sk))
        .child(controls::footer(stream.footer, sk, on_event))
        .into_any_element()
}
