//! Samples the demo's display state and supplies its copy and artwork.

use gpui_kit::Hsla;

use crate::components::response_stream::{
    ResponseAnswer, ResponseArtworkPalette, ResponseBody, ResponseChip, ResponseChipTone,
    ResponseContent, ResponseContinuation, ResponseControl, ResponseFailure, ResponseFooter,
    ResponseHeader, ResponseNotice, ResponseStreamEvent, ResponseStreamSnapshot, ResponseText,
    ResponseWord, response_artwork_palette,
};
use crate::look::Look;

use super::art::{Glyph, glyph, rule};
use super::{
    ASK, BEND_LABEL, ERROR, PIXEL_DELAY, Phase, QUEUE_TEXT, ResponseStreamState, STEER_TEXT,
    WORD_FADE, caret_opacity, head_end, mark_bits, meta_line, pixel_opacity, rise, shine_opacity,
    word_fade, words,
};

impl ResponseStreamState {
    pub(crate) fn snapshot(&self, look: Look) -> ResponseStreamSnapshot {
        let answer = if self.hidden {
            ResponseContent::Dismissed("Answer dismissed".into())
        } else {
            let palette = response_artwork_palette(look);
            ResponseContent::Visible(ResponseAnswer {
                header: header(self),
                chips: chips(self, &palette),
                body: body(self, &palette),
                footer: footer(self, &palette),
            })
        };
        ResponseStreamSnapshot {
            prompt: ASK.into(),
            answer,
        }
    }
}

fn header(state: &ResponseStreamState) -> ResponseHeader {
    let busy = state.phase == Phase::Streaming;
    let bits = mark_bits("atlas");
    let pixel_opacity = std::array::from_fn(|index| {
        if busy {
            pixel_opacity(PIXEL_DELAY[index], state.motion)
        } else if bits[index] {
            1.
        } else {
            0.
        }
    });
    ResponseHeader {
        agent: "Atlas".into(),
        status: busy.then(|| "Writing".into()),
        pixel_opacity,
    }
}

fn body(state: &ResponseStreamState, palette: &ResponseArtworkPalette) -> ResponseBody {
    let streaming = state.phase == Phase::Streaming;
    let mut displayed: Vec<_> = words()
        .iter()
        .take(state.pos)
        .enumerate()
        .map(|(index, word)| {
            let age = state
                .born
                .get(index)
                .map(|at| state.motion - *at)
                .unwrap_or(WORD_FADE);
            ResponseWord {
                text: word.replace(' ', "\u{00a0}").into(),
                opacity: word_fade(age),
            }
        })
        .collect();
    let continuation = head_end(state.pos, state.bend).map(|split| ResponseContinuation {
        label: BEND_LABEL.into(),
        mark: glyph(Glyph::Steer, palette.muted, 12.),
        rule: rule(true, palette.faint),
        words: displayed.split_off(split),
    });
    let notice = match state.phase {
        Phase::Failed => Some(ResponseNotice::Error(ERROR.into())),
        Phase::Stopped => Some(ResponseNotice::Stopped {
            status: ResponseText {
                text: "Stopped".into(),
                opacity: rise(state.motion - state.stop_at),
            },
            rule: rule(false, palette.line),
        }),
        _ => None,
    };
    ResponseBody {
        words: displayed,
        empty: if streaming {
            ResponseText {
                text: "Thinking".into(),
                opacity: shine_opacity(state.motion),
            }
        } else {
            ResponseText {
                text: "No answer yet".into(),
                opacity: 1.,
            }
        },
        continuation,
        caret_opacity: streaming.then(|| caret_opacity(state.motion)),
        notice,
    }
}

fn chips(state: &ResponseStreamState, palette: &ResponseArtworkPalette) -> Vec<ResponseChip> {
    let mut items = Vec::new();
    if state.steer {
        items.push(ResponseChip {
            event: ResponseStreamEvent::DropSteer,
            tone: ResponseChipTone::Steer,
            label: "Steer".into(),
            text: STEER_TEXT.into(),
            opacity: rise(state.motion - state.steer_at),
            mark: glyph(Glyph::Steer, palette.icon, 14.),
            close: glyph(Glyph::Close, palette.icon, 12.),
        });
    }
    if state.queue {
        items.push(ResponseChip {
            event: ResponseStreamEvent::DropQueue,
            tone: ResponseChipTone::Next,
            label: "Next".into(),
            text: QUEUE_TEXT.into(),
            opacity: rise(state.motion - state.queue_at),
            mark: glyph(Glyph::Clock, palette.icon, 14.),
            close: glyph(Glyph::Close, palette.icon, 12.),
        });
    }
    items
}

fn footer(state: &ResponseStreamState, palette: &ResponseArtworkPalette) -> ResponseFooter {
    use ResponseStreamEvent as Event;
    let strong = palette.strong;
    let mut failure = None;
    let mut metadata = None;
    let controls = match state.phase {
        Phase::Streaming => vec![control(
            Event::Stop,
            Glyph::Stop,
            Some("Stop"),
            Some("Esc"),
            strong,
        )],
        Phase::Stopped => vec![
            control(Event::Continue, Glyph::Play, Some("Continue"), None, strong),
            control(Event::Dismiss, Glyph::Close, Some("Dismiss"), None, strong),
        ],
        Phase::Failed => {
            failure = Some(ResponseFailure {
                label: "Failed".into(),
                mark: glyph(Glyph::Alert, palette.failure, 12.),
            });
            vec![control(
                Event::Retry,
                Glyph::Retry,
                Some("Retry"),
                None,
                strong,
            )]
        }
        Phase::Done => {
            metadata = Some(meta_line().into());
            let (mark, color) = if state.copied {
                (Glyph::Check, palette.ok)
            } else {
                (Glyph::Copy, palette.icon)
            };
            vec![
                control(Event::Copy, mark, None, None, color),
                control(Event::Regenerate, Glyph::Retry, None, None, palette.icon),
            ]
        }
    };
    ResponseFooter {
        failure,
        controls,
        metadata,
    }
}

fn control(
    event: ResponseStreamEvent,
    mark: Glyph,
    label: Option<&'static str>,
    shortcut: Option<&'static str>,
    color: Hsla,
) -> ResponseControl {
    ResponseControl {
        event,
        label: label.map(Into::into),
        shortcut: shortcut.map(Into::into),
        mark: glyph(mark, color, if label.is_some() { 14. } else { 16. }),
    }
}
