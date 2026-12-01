//! Response Stream preview, Clean and Default.
//!
//! One word lands every 90ms, the middle of the page's 70–110ms gap. The
//! gallery calls `tick` every 50ms. At 40% of the words the answer stops for
//! 1.9s, then continues. "Keep it shorter" appears, the lead bends, the
//! finance note queues, 86% fails for 2.6s, the answer finishes, and 5.2s
//! later the script starts over. A click sets `auto` to false.

use std::sync::OnceLock;

use gpui_kit::prelude::*;
use gpui_kit::*;

use super::gallery::Gallery;
use super::lanes::Look;

const TICK_MS: f32 = 50.;
const WORD_MS: f32 = 90.;
const STOP_HOLD: f32 = 1_900.;
const STEER_HOLD: f32 = 900.;
const FAIL_HOLD: f32 = 2_600.;
const DONE_HOLD: f32 = 5_200.;
pub(crate) const WORD_FADE: f32 = 180.;
const CHIP_IN: f32 = 260.;
const BEND_AT: usize = 274;
const META_MS: f32 = 6_400.;
const META_TOKENS: u32 = 182;

const SEEN_STOP: u8 = 1;
const SEEN_STEER: u8 = 2;
const SEEN_BEND: u8 = 4;
const SEEN_QUEUE: u8 = 8;
const SEEN_FAIL: u8 = 16;

const LEAD: &str = "Roll the new billing page out in three steps. First, ship it behind a flag to the internal team for a week and watch the error rate and the time to first payment. Then open it to 10 % of new sign-ups, keeping the old page as the fallback, and compare conversion day by day. ";
const SHORT: &str = "In short: flag it for the team, then 10 % of new sign-ups, then everyone once conversion holds for a full week. I'll draft the rollout checklist next.";
pub(crate) const ASK: &str = "How should we roll out the new billing page?";
pub(crate) const STEER_TEXT: &str = "Keep it shorter";
pub(crate) const QUEUE_TEXT: &str = "Then draft the email to the finance team";
pub(crate) const ERROR: &str = "Rate limit \u{2013} the model is busy. Retrying picks up from here.";
pub(crate) const BEND_LABEL: &str = "Steered \u{00b7} Keep it shorter";

pub(crate) const PIXEL_DELAY: [f32; 9] = [0., 120., 240., 120., 240., 360., 240., 360., 480.];

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Phase {
    Streaming,
    Stopped,
    Failed,
    Done,
}

pub(crate) struct ResponseStreamState {
    pub(super) auto: bool,
    pub(crate) motion: f32,
    pub(crate) pos: usize,
    pub(crate) phase: Phase,
    pub(crate) steer: bool,
    pub(crate) queue: bool,
    pub(crate) bend: bool,
    pub(crate) hidden: bool,
    pub(crate) copied: bool,
    word_acc: f32,
    steer_left: f32,
    resume_left: f32,
    retry_left: f32,
    reset_left: f32,
    seen: u8,
    pub(crate) born: Vec<f32>,
    pub(crate) steer_at: f32,
    pub(crate) queue_at: f32,
    pub(crate) stop_at: f32,
}

impl ResponseStreamState {
    pub(super) fn new() -> Self {
        Self {
            auto: true,
            motion: 0.,
            pos: 0,
            phase: Phase::Streaming,
            steer: false,
            queue: false,
            bend: false,
            hidden: false,
            copied: false,
            word_acc: 0.,
            steer_left: -1.,
            resume_left: -1.,
            retry_left: -1.,
            reset_left: -1.,
            seen: 0,
            born: Vec::new(),
            steer_at: 0.,
            queue_at: 0.,
            stop_at: 0.,
        }
    }

    pub(super) fn tick(&mut self) {
        if !self.auto {
            return;
        }
        self.motion += TICK_MS;
        let mut armed = false;
        if self.steer_left >= 0. {
            self.steer_left -= TICK_MS;
            if self.steer_left <= 0. {
                self.steer = false;
                self.steer_left = -1.;
            }
        }
        if self.phase == Phase::Stopped && self.resume_left >= 0. {
            self.resume_left -= TICK_MS;
            if self.resume_left <= 0. {
                self.phase = Phase::Streaming;
                self.resume_left = -1.;
                self.word_acc = 0.;
                armed = true;
            }
        }
        if self.phase == Phase::Failed && self.retry_left >= 0. {
            self.retry_left -= TICK_MS;
            if self.retry_left <= 0. {
                self.phase = Phase::Streaming;
                self.retry_left = -1.;
                self.word_acc = 0.;
                armed = true;
            }
        }
        if self.phase == Phase::Done && self.reset_left >= 0. {
            self.reset_left -= TICK_MS;
            if self.reset_left <= 0. {
                self.reset_script();
                armed = true;
            }
        }
        if self.phase != Phase::Streaming || self.hidden || armed {
            return;
        }
        self.word_acc += TICK_MS;
        if self.word_acc < WORD_MS {
            return;
        }
        self.word_acc -= WORD_MS;
        let total = words().len();
        if self.pos >= total {
            return;
        }
        self.pos += 1;
        self.born.push(self.motion);
        let lead = lead_count();
        let (stop_at, steer_at, bend_at, queue_at, fail_at) = gates(total, lead);
        if self.pos >= stop_at && self.seen & SEEN_STOP == 0 {
            self.seen |= SEEN_STOP;
            self.phase = Phase::Stopped;
            self.resume_left = STOP_HOLD;
            self.stop_at = self.motion;
        } else if self.pos >= steer_at && self.seen & SEEN_STEER == 0 {
            self.seen |= SEEN_STEER;
            self.steer = true;
            self.steer_at = self.motion;
        } else if self.pos >= bend_at && self.seen & SEEN_BEND == 0 {
            self.seen |= SEEN_BEND;
            self.bend = true;
            self.steer_left = STEER_HOLD;
        } else if self.pos >= queue_at && self.seen & SEEN_QUEUE == 0 {
            self.seen |= SEEN_QUEUE;
            self.queue = true;
            self.queue_at = self.motion;
        } else if self.pos >= fail_at && self.seen & SEEN_FAIL == 0 {
            self.seen |= SEEN_FAIL;
            self.phase = Phase::Failed;
            self.retry_left = FAIL_HOLD;
        } else if self.pos >= total {
            self.phase = Phase::Done;
            self.reset_left = DONE_HOLD;
        }
    }

    pub(crate) fn pause(&mut self) {
        self.auto = false;
    }

    pub(crate) fn stop_now(&mut self) {
        self.auto = false;
        if self.phase != Phase::Stopped {
            self.phase = Phase::Stopped;
            self.stop_at = self.motion - CHIP_IN;
        }
    }

    pub(crate) fn continue_now(&mut self) {
        self.auto = false;
        self.phase = Phase::Streaming;
    }

    pub(crate) fn retry_now(&mut self) {
        self.auto = false;
        self.phase = Phase::Streaming;
    }

    pub(crate) fn dismiss_now(&mut self) {
        self.auto = false;
        self.hidden = true;
    }

    pub(crate) fn drop_steer(&mut self) {
        self.auto = false;
        self.steer = false;
    }

    pub(crate) fn drop_queue(&mut self) {
        self.auto = false;
        self.queue = false;
    }

    pub(crate) fn regenerate(&mut self) {
        self.auto = false;
        self.reset_script();
    }

    pub(crate) fn copy_now(&mut self) {
        self.auto = false;
        self.copied = true;
    }

    fn reset_script(&mut self) {
        self.pos = 0;
        self.phase = Phase::Streaming;
        self.steer = false;
        self.queue = false;
        self.bend = false;
        self.hidden = false;
        self.copied = false;
        self.word_acc = 0.;
        self.steer_left = -1.;
        self.resume_left = -1.;
        self.retry_left = -1.;
        self.reset_left = -1.;
        self.seen = 0;
        self.born.clear();
        self.steer_at = 0.;
        self.queue_at = 0.;
        self.stop_at = 0.;
    }
}

pub(crate) fn hue(color: u32) -> Hsla {
    rgba(color).into()
}

pub(crate) fn words() -> &'static [String] {
    static WORDS: OnceLock<Vec<String>> = OnceLock::new();
    WORDS.get_or_init(|| split_words(&format!("{LEAD}{SHORT}"))).as_slice()
}

fn split_words(text: &str) -> Vec<String> {
    let bytes = text.as_bytes();
    let mut out = Vec::new();
    let mut i = 0;
    while i < bytes.len() {
        if bytes[i].is_ascii_whitespace() {
            i += 1;
            continue;
        }
        let start = i;
        while i < bytes.len() && !bytes[i].is_ascii_whitespace() {
            i += 1;
        }
        while i < bytes.len() && bytes[i].is_ascii_whitespace() {
            i += 1;
        }
        out.push(text[start..i].to_string());
    }
    out
}

fn lead_count() -> usize {
    let mut n = 0;
    let mut len = 0;
    for word in words() {
        if len >= BEND_AT {
            break;
        }
        len += word.len();
        n += 1;
    }
    n
}

fn gates(total: usize, lead: usize) -> (usize, usize, usize, usize, usize) {
    let stop = (total as f32 * 0.4).round() as usize;
    let steer = (lead as f32 * 0.78).round() as usize;
    (stop, steer, lead, lead + 6, (total as f32 * 0.86).round() as usize)
}

fn prefix(pos: usize) -> String {
    words().iter().take(pos).cloned().collect()
}

pub(crate) fn head_end(pos: usize, bend: bool) -> Option<usize> {
    if !bend {
        return None;
    }
    let mut len = 0usize;
    for (i, word) in words().iter().enumerate().take(pos) {
        if len >= BEND_AT {
            return Some(i);
        }
        len += word.len();
    }
    None
}

fn clock_label(ms: f32) -> String {
    if ms >= 60_000. {
        let mins = (ms / 60_000.).floor() as u32;
        let secs = ((ms % 60_000.) / 1_000.).round() as u32;
        format!("{mins}m {secs}s")
    } else if ms < 10_000. {
        format!("{:.1}s", ms / 1_000.)
    } else {
        format!("{:.0}s", ms / 1_000.)
    }
}

fn token_label(n: u32) -> String {
    if n < 10_000 {
        format!("{n} tokens")
    } else {
        let k = n as f32 / 1_000.;
        format!("{k:.1}K tokens")
    }
}

pub(crate) fn meta_line() -> String {
    format!("{} \u{00b7} {}", clock_label(META_MS), token_label(META_TOKENS))
}

fn bez(t: f32, x1: f32, y1: f32, x2: f32, y2: f32) -> f32 {
    let t = t.clamp(0., 1.);
    let mut u = t;
    for _ in 0..6 {
        let a = 1. - u;
        let x = 3. * a * a * u * x1 + 3. * a * u * u * x2 + u * u * u;
        let dx = 3. * a * a * x1 + 6. * a * u * (x2 - x1) + 3. * u * u * (1. - x2);
        if dx.abs() < 1e-4 {
            break;
        }
        u = (u - (x - t) / dx).clamp(0., 1.);
    }
    let a = 1. - u;
    3. * a * a * u * y1 + 3. * a * u * u * y2 + u * u * u
}

fn ease_out(t: f32) -> f32 {
    bez(t, 0., 0., 0.58, 1.)
}

fn ease_io(t: f32) -> f32 {
    bez(t, 0.42, 0., 0.58, 1.)
}

fn ease_chip(t: f32) -> f32 {
    bez(t, 0.22, 1., 0.36, 1.)
}

pub(crate) fn word_fade(age: f32) -> f32 {
    if age >= WORD_FADE {
        1.
    } else {
        ease_out((age / WORD_FADE).clamp(0., 1.)).max(0.001)
    }
}

pub(crate) fn rise(age: f32) -> f32 {
    ease_chip((age / CHIP_IN).clamp(0., 1.)).max(0.001)
}

fn wave(t: f32) -> f32 {
    let half = if t < 0.5 { t / 0.5 } else { (1. - t) / 0.5 };
    ease_io(half)
}

pub(crate) fn caret_opacity(motion: f32) -> f32 {
    let t = motion.rem_euclid(1_100.) / 1_100.;
    1. - 0.65 * wave(t)
}

pub(crate) fn pixel_opacity(delay: f32, motion: f32) -> f32 {
    let local = motion - delay;
    if local < 0. {
        return 1.;
    }
    let t = local.rem_euclid(1_200.) / 1_200.;
    1. - 0.8 * wave(t)
}

pub(crate) fn shine_opacity(motion: f32) -> f32 {
    let t = motion.rem_euclid(1_800.) / 1_800.;
    let tri = if t < 0.5 { t / 0.5 } else { (1. - t) / 0.5 };
    0.45 + 0.55 * (1. - tri)
}

pub(crate) fn mark_bits(id: &str) -> [bool; 9] {
    let mut hash: u32 = 0;
    for ch in id.chars() {
        hash = hash.wrapping_mul(31).wrapping_add(ch as u32);
    }
    for step in 0..64u32 {
        let n = (hash >> (step % 26)) & 63;
        let mut bits = [false; 9];
        let mut on = 0u32;
        for row in 0..3u32 {
            let a = ((n >> (row * 2)) & 1) == 1;
            let b = ((n >> (row * 2 + 1)) & 1) == 1;
            let i = (row * 3) as usize;
            bits[i] = a;
            bits[i + 1] = b;
            bits[i + 2] = a;
            on += u32::from(a) * 2 + u32::from(b);
        }
        if on >= 5 {
            return bits;
        }
        hash = hash.wrapping_mul(1_103_515_245).wrapping_add(12_345);
    }
    [true, false, true, false, true, false, true, false, true]
}


pub(super) fn response_stream_view(
    state: &ResponseStreamState,
    look: Look,
    cx: &mut Context<Gallery>,
) -> AnyElement {
    crate::response_stream_draw::view(state, look, cx)
}

#[cfg(test)]
mod clock {
    use super::{
        gates, head_end, lead_count, mark_bits, meta_line, prefix, words, Phase, ResponseStreamState,
        BEND_AT, LEAD,
    };

    fn at(ms: f32) -> ResponseStreamState {
        let mut state = ResponseStreamState::new();
        let steps = (ms / 50.).round() as i32;
        for _ in 0..steps {
            state.tick();
        }
        state
    }

    #[test]
    fn demo_clock_matches_the_web_script() {
        assert_eq!(LEAD.len(), BEND_AT);
        assert_eq!(words().len(), 83);
        assert_eq!(lead_count(), 55);
        assert_eq!(gates(83, 55), (33, 43, 55, 61, 71));
        assert_eq!(
            mark_bits("atlas"),
            [false, false, false, true, false, true, true, true, true]
        );
        assert_eq!(meta_line(), "6.4s \u{00b7} 182 tokens");

        let thinking = at(50.);
        assert_eq!(thinking.pos, 0);
        assert_eq!(thinking.phase, Phase::Streaming);

        let first = at(100.);
        assert_eq!(first.pos, 1);
        assert!(prefix(first.pos).starts_with("Roll "));

        let stopped = at(3_000.);
        assert_eq!(stopped.phase, Phase::Stopped);
        assert_eq!(stopped.pos, 33);
        assert!(prefix(stopped.pos).ends_with("payment. "));
        assert!(!stopped.steer);

        let resumed = at(4_900.);
        assert_eq!(resumed.phase, Phase::Streaming);
        assert_eq!(resumed.pos, 33);

        let steered = at(5_800.);
        assert!(steered.steer);
        assert!(!steered.queue);
        assert!(prefix(steered.pos).ends_with("keeping "));

        let bent = at(6_900.);
        assert!(bent.bend);
        assert!(bent.steer);
        assert_eq!(prefix(bent.pos).len(), BEND_AT);
        assert!(head_end(bent.pos, bent.bend).is_none());

        let queued = at(7_450.);
        assert!(queued.steer && queued.queue);
        assert!(head_end(queued.pos, queued.bend).is_some());

        let steered_off = at(7_800.);
        assert!(!steered_off.steer);
        assert!(steered_off.queue);
        assert_eq!(steered_off.pos, 65);

        let failed = at(8_350.);
        assert_eq!(failed.phase, Phase::Failed);
        assert_eq!(failed.pos, 71);
        assert!(failed.queue);

        let retried = at(10_950.);
        assert_eq!(retried.phase, Phase::Streaming);
        assert_eq!(retried.pos, 71);

        let done = at(12_050.);
        assert_eq!(done.phase, Phase::Done);
        assert_eq!(done.pos, 83);
        assert!(prefix(done.pos).ends_with("next."));
        assert!(done.queue);
        assert!(done.bend);

        let reset = at(17_250.);
        assert_eq!(reset.pos, 0);
        assert_eq!(reset.phase, Phase::Streaming);
        assert!(!reset.steer && !reset.queue && !reset.bend);

        let mut paused = at(1_000.);
        let pos = paused.pos;
        let motion = paused.motion;
        paused.auto = false;
        paused.tick();
        assert_eq!(paused.pos, pos);
        assert_eq!(paused.motion, motion);
    }
}
