//! Voice Session — Atlas on a billing call with Maya, Clean and Default.
//!
//! The gallery ticks every 50ms. While `auto` is set and the call is not
//! paused, the demo follows the affectUI script: 700ms of the call already
//! in progress, then four live turns. A person word is 300ms of voice plus
//! 40ms of quiet. The agent waits out Endpoint, then Thinking for the rest
//! of the latency, then speaks a word every 260ms plus 30ms of quiet. The
//! refund answer is cut halfway (`Math.round(37 * 0.5)` words) and Maya
//! barges in for 270ms. After the goodbye, 900ms of quiet, 3.2s on Ended,
//! then the history and the 01:36 clock return. The waveform keeps scrolling.
//! A click sets `auto` to false.

#[path = "voice_session_paint.rs"]
mod paint;

#[path = "voice_session_view.rs"]
mod view;

#[path = "voice_session_chrome.rs"]
mod chrome;

pub(super) use view::voice_session_view;

use paint::{ease, ease_out, Bar};

const TICK: f32 = 50.;
const SAMPLE: f32 = 90.;
const CARD: f32 = 480.;
const INNER: f32 = 440.;
const LANE: f32 = 72.;
const CALL_ORIGIN: f32 = 96_000.;

const PARTS: [&str; 5] = ["Endpoint", "Transcribe", "Model", "Voice", "Network"];
const PART_COLOR: [u32; 5] = [0x00000038, 0x5e3ee0ff, 0x0090feff, 0xdd0674ff, 0xf28fc0ff];

struct Exchange {
    person: &'static str,
    agent: &'static str,
    parts: [u32; 5],
    cut: Option<f32>,
}

const HISTORY: [Exchange; 5] = [
    Exchange { person: "Hi, I have a question about my bill.", agent: "Of course, Maya. What would you like to know?", parts: [170, 65, 230, 120, 45], cut: None },
    Exchange { person: "It shows a charge I don't recognise.", agent: "Let me look that up for you.", parts: [180, 70, 190, 110, 40], cut: None },
    Exchange { person: "It's from March, around the fifth.", agent: "I found it \u{2013} that is your annual plan renewal.", parts: [190, 75, 300, 115, 50], cut: None },
    Exchange { person: "But I switched to monthly in February.", agent: "You're right, the switch went through on February 12.", parts: [200, 80, 470, 140, 55], cut: None },
    Exchange { person: "So why was I charged for the year?", agent: "The renewal ran before the switch was applied. I'll fix that.", parts: [175, 70, 220, 115, 45], cut: None },
];

const LIVE: [Exchange; 4] = [
    Exchange { person: "Thanks. I think April was charged twice too.", agent: "I can see both April charges. The second one is a duplicate, so I'll refund it right away.", parts: [180, 70, 210, 120, 45], cut: None },
    Exchange { person: "Great. How long does the refund take?", agent: "Refunds usually land in three to five business days, depending on your bank. You'll also get an email as soon as it is on its way, and if nothing shows up by Friday just reply to it.", parts: [190, 80, 560, 170, 60], cut: Some(0.5) },
    Exchange { person: "Sorry, could you send that email to my work address instead?", agent: "Of course. I've switched it to your work address and sent the confirmation there.", parts: [170, 60, 230, 110, 40], cut: None },
    Exchange { person: "Perfect, thank you!", agent: "You're welcome. Have a great day!", parts: [160, 55, 190, 105, 40], cut: None },
];

#[derive(Clone, Copy, PartialEq, Eq)]
enum Phase {
    Lead,
    Person,
    PersonGap,
    Endpoint,
    Think,
    Agent,
    AgentGap,
    Barge,
    Tail,
    Ended,
}

struct Line {
    agent: bool,
    text: &'static str,
    shown: usize,
    spoken: usize,
    interrupted: bool,
    parts: [u32; 5],
}

struct Gap {
    id: u32,
    from: i32,
    to: i32,
    ms: u32,
    parts: [u32; 5],
}

#[derive(Clone, Copy)]
enum Act {
    Flag(u8),
    Budget(u32),
    Close,
}

pub(super) struct VoiceSessionState {
    pub(super) auto: bool,
    paused: bool,
    menu: bool,
    menu_age: f32,
    transcript: bool,
    noise: bool,
    record: bool,
    budget: u32,
    hot_part: Option<u8>,
    hot_gap: Option<u32>,
    motion: f32,
    phase: Phase,
    turn_i: usize,
    word_i: usize,
    into: f32,
    barge_i: u8,
    lines: Vec<Line>,
    origin: i32,
    samples: Vec<Bar>,
    prev_p: f32,
    prev_a: f32,
    wave_ms: f32,
    wave_acc: f32,
    call_ms: f32,
    gaps: Vec<Gap>,
    gap_id: u32,
    think_from: i32,
    think_ms: f32,
    busy_at: f32,
    part_from: [f32; 5],
    part_to: [f32; 5],
    bar_from: [f32; 5],
    bar_to: [f32; 5],
    mark_from: f32,
    mark_to: f32,
    part_at: f32,
}

impl VoiceSessionState {
    pub(super) fn new() -> Self {
        let parts = HISTORY[4].parts.map(|v| v as f32);
        let bars = widths(parts, 800);
        let mark = marker(parts, 800);
        Self {
            auto: true,
            paused: false,
            menu: false,
            menu_age: 0.,
            transcript: true,
            noise: true,
            record: false,
            budget: 800,
            hot_part: None,
            hot_gap: None,
            motion: 0.,
            phase: Phase::Lead,
            turn_i: 0,
            word_i: 0,
            into: 0.,
            barge_i: 1,
            lines: history_lines(),
            origin: -90,
            samples: seed_bars(),
            prev_p: 0.,
            prev_a: 0.,
            wave_ms: 0.,
            wave_acc: 0.,
            call_ms: CALL_ORIGIN,
            gaps: Vec::new(),
            gap_id: 1,
            think_from: -1,
            think_ms: 0.,
            busy_at: -1.,
            part_from: parts,
            part_to: parts,
            bar_from: bars,
            bar_to: bars,
            mark_from: mark,
            mark_to: mark,
            part_at: -10_000.,
        }
    }

    pub(super) fn tick(&mut self) {
        if self.menu {
            self.menu_age = (self.menu_age + TICK).min(180.);
        }
        if self.auto && !self.paused {
            self.motion += TICK;
            self.advance(TICK);
            let origin = self.origin;
            self.gaps.retain(|gap| gap.to >= origin - 20);
        }
        self.sync_busy();
    }

    fn advance(&mut self, mut left: f32) {
        let mut guard = 0;
        while left > 0.01 && guard < 12 {
            guard += 1;
            let room = (self.limit() - self.into).max(0.);
            if room <= 0.01 {
                self.finish();
                continue;
            }
            let step = left.min(room);
            self.into += step;
            left -= step;
            if self.phase != Phase::Ended {
                self.call_ms += step;
                if self.phase == Phase::Think {
                    self.think_ms += step;
                }
                self.pump(step);
            }
            if self.into + 0.01 >= self.limit() {
                self.finish();
            }
        }
    }

    fn limit(&self) -> f32 {
        match self.phase {
            Phase::Lead => 700.,
            Phase::Person => 300.,
            Phase::PersonGap => 40.,
            Phase::Endpoint => LIVE[self.turn_i].parts[0] as f32,
            Phase::Think => {
                let parts = LIVE[self.turn_i].parts;
                (parts.iter().sum::<u32>() - parts[0]) as f32
            }
            Phase::Agent => 260.,
            Phase::AgentGap => 30.,
            Phase::Barge => 45.,
            Phase::Tail => 900.,
            Phase::Ended => 3_200.,
        }
    }

    fn finish(&mut self) {
        self.into = 0.;
        match self.phase {
            Phase::Lead => {
                self.turn_i = 0;
                self.word_i = 0;
                self.begin_person();
            }
            Phase::Person => self.phase = Phase::PersonGap,
            Phase::PersonGap => {
                let n = tokens(LIVE[self.turn_i].person).len();
                if self.word_i + 1 < n {
                    self.word_i += 1;
                    self.begin_person();
                } else {
                    self.phase = Phase::Endpoint;
                }
            }
            Phase::Endpoint => {
                self.think_from = self.head();
                self.think_ms = 0.;
                self.phase = Phase::Think;
            }
            Phase::Think => {
                let parts = LIVE[self.turn_i].parts;
                self.lines.push(Line::agent(LIVE[self.turn_i].agent, parts));
                self.word_i = 0;
                self.reveal_agent();
                self.close_gap(parts);
                self.phase = Phase::Agent;
                self.retarget(parts);
            }
            Phase::Agent => self.phase = Phase::AgentGap,
            Phase::AgentGap => self.after_agent_word(),
            Phase::Barge => {
                if self.barge_i < 6 {
                    self.barge_i += 1;
                } else {
                    self.next_person_or_tail();
                }
            }
            Phase::Tail => self.phase = Phase::Ended,
            Phase::Ended => self.restart(),
        }
    }

    fn begin_person(&mut self) {
        let text = LIVE[self.turn_i].person;
        if self.word_i == 0 {
            self.lines.push(Line::person(text));
        }
        let end = display_end(text, self.word_i);
        if let Some(line) = self.lines.last_mut() {
            line.shown = end;
        }
        self.phase = Phase::Person;
    }

    fn reveal_agent(&mut self) {
        let end = spoken_end(LIVE[self.turn_i].agent, self.word_i);
        if let Some(line) = self.lines.last_mut() {
            line.spoken = end;
        }
    }

    fn close_gap(&mut self, parts: [u32; 5]) {
        let id = self.gap_id;
        self.gap_id += 1;
        self.gaps.push(Gap { id, from: self.think_from, to: self.head(), ms: parts.iter().sum(), parts });
    }

    fn after_agent_word(&mut self) {
        let turn = &LIVE[self.turn_i];
        let n = tokens(turn.agent).len();
        let cut = turn.cut.map(|c| (n as f32 * c).round() as usize).unwrap_or(usize::MAX);
        if self.word_i + 1 >= cut {
            if let Some(line) = self.lines.last_mut() {
                line.interrupted = true;
            }
            self.barge_i = 1;
            self.phase = Phase::Barge;
        } else if self.word_i + 1 < n {
            self.word_i += 1;
            self.reveal_agent();
            self.phase = Phase::Agent;
        } else {
            self.next_person_or_tail();
        }
    }

    fn next_person_or_tail(&mut self) {
        if self.turn_i + 1 < LIVE.len() {
            self.turn_i += 1;
            self.word_i = 0;
            self.begin_person();
        } else {
            self.phase = Phase::Tail;
        }
    }

    fn restart(&mut self) {
        self.lines = history_lines();
        self.phase = Phase::Lead;
        self.turn_i = 0;
        self.word_i = 0;
        self.into = 0.;
        self.think_ms = 0.;
        self.call_ms = CALL_ORIGIN;
        self.retarget(HISTORY[4].parts);
    }

    fn pump(&mut self, dt: f32) {
        self.wave_ms += dt;
        self.wave_acc += dt;
        let (person, agent, think) = self.levels();
        while self.wave_acc >= SAMPLE {
            self.wave_acc -= SAMPLE;
            let person = self.prev_p * 0.3 + person * 0.7;
            let agent = self.prev_a * 0.3 + agent * 0.7;
            self.prev_p = person;
            self.prev_a = agent;
            self.samples.push(Bar { person, agent, think, born: self.wave_ms });
            if self.samples.len() > 200 {
                let drop = self.samples.len() - 150;
                self.samples.drain(..drop);
                self.origin += drop as i32;
            }
        }
    }

    fn levels(&self) -> (f32, f32, bool) {
        let salt = ((self.wave_ms / 45.) as u32)
            .wrapping_mul(0x45d9f3b)
            ^ (self.word_i as u32).wrapping_mul(0x9e37)
            ^ (self.turn_i as u32).wrapping_mul(0x10001);
        match self.phase {
            Phase::Person => (voice(self.word_i as f32, self.into, salt), 0., false),
            Phase::PersonGap => (0.08, 0., false),
            Phase::Agent => (0., (voice(self.word_i as f32 + 3., self.into, salt) * 1.15).min(1.), false),
            Phase::AgentGap => (0., 0.08, false),
            Phase::Think => (0., 0., true),
            Phase::Barge => {
                let e = self.barge_i as f32;
                (0.2 + e * 0.08, (0.5 - e * 0.09).max(0.), false)
            }
            _ => (0., 0., false),
        }
    }

    fn head(&self) -> i32 {
        self.origin + self.samples.len() as i32 - 1
    }

    fn sync_busy(&mut self) {
        if self.is_busy() {
            if self.busy_at < 0. {
                self.busy_at = self.motion;
            }
        } else {
            self.busy_at = -1.;
        }
    }

    fn is_busy(&self) -> bool {
        !self.paused && matches!(self.phase, Phase::Think | Phase::Agent | Phase::AgentGap)
    }

    fn retarget(&mut self, parts: [u32; 5]) {
        let ms = parts.map(|v| v as f32);
        let part_from = self.ms_now();
        let bar_from = self.bar_now();
        let mark_from = self.mark_now();
        self.part_from = part_from;
        self.bar_from = bar_from;
        self.mark_from = mark_from;
        self.part_to = ms;
        self.bar_to = widths(ms, self.budget);
        self.mark_to = marker(ms, self.budget);
        self.part_at = self.motion;
    }

    fn set_budget(&mut self, budget: u32) {
        self.auto = false;
        self.budget = budget;
        let ms = self.part_to;
        self.part_from = ms;
        self.part_to = ms;
        self.bar_from = widths(ms, budget);
        self.bar_to = self.bar_from;
        self.mark_from = marker(ms, budget);
        self.mark_to = self.mark_from;
        self.part_at = self.motion - 10_000.;
    }

    fn ms_now(&self) -> [f32; 5] {
        let t = ease_out(((self.motion - self.part_at) / 420.).clamp(0., 1.));
        std::array::from_fn(|i| self.part_from[i] + (self.part_to[i] - self.part_from[i]) * t)
    }

    fn bar_now(&self) -> [f32; 5] {
        let t = ease(((self.motion - self.part_at) / 600.).clamp(0., 1.));
        std::array::from_fn(|i| self.bar_from[i] + (self.bar_to[i] - self.bar_from[i]) * t)
    }

    fn mark_now(&self) -> f32 {
        let t = ease_out(((self.motion - self.part_at) / 420.).clamp(0., 1.));
        self.mark_from + (self.mark_to - self.mark_from) * t
    }

    fn toggle_pause(&mut self) {
        self.auto = false;
        self.paused = !self.paused;
    }

    fn toggle_menu(&mut self) {
        self.auto = false;
        if self.menu {
            self.menu = false;
        } else {
            self.menu = true;
            self.menu_age = 0.;
        }
    }

    fn close_menu(&mut self) {
        self.auto = false;
        self.menu = false;
    }

    fn toggle_flag(&mut self, which: u8) {
        self.auto = false;
        match which {
            0 => self.transcript = !self.transcript,
            1 => self.noise = !self.noise,
            _ => self.record = !self.record,
        }
    }

    fn barge_in(&mut self) {
        self.auto = false;
        if matches!(self.phase, Phase::Agent | Phase::AgentGap) {
            if let Some(line) = self.lines.last_mut() {
                line.interrupted = true;
            }
            self.phase = Phase::Tail;
            self.into = 0.;
        }
    }

    fn checked(&self, act: Act) -> Option<bool> {
        match act {
            Act::Flag(0) => Some(self.transcript),
            Act::Flag(1) => Some(self.noise),
            Act::Flag(2) => Some(self.record),
            Act::Budget(n) => Some(self.budget == n),
            Act::Flag(_) => None,
            Act::Close => None,
        }
    }

    fn apply(&mut self, act: Act) {
        match act {
            Act::Flag(n) => self.toggle_flag(n),
            Act::Budget(n) => self.set_budget(n),
            Act::Close => self.close_menu(),
        }
    }
}

impl Line {
    fn person(text: &'static str) -> Self {
        Self { agent: false, text, shown: 0, spoken: 0, interrupted: false, parts: [0; 5] }
    }

    fn agent(text: &'static str, parts: [u32; 5]) -> Self {
        Self { agent: true, text, shown: text.len(), spoken: 0, interrupted: false, parts }
    }

    fn person_done(text: &'static str) -> Self {
        let mut line = Self::person(text);
        line.shown = text.len();
        line
    }

    fn agent_done(text: &'static str, parts: [u32; 5]) -> Self {
        let mut line = Self::agent(text, parts);
        line.spoken = text.len();
        line
    }
}

fn history_lines() -> Vec<Line> {
    let mut lines = Vec::with_capacity(HISTORY.len() * 2);
    for turn in HISTORY {
        lines.push(Line::person_done(turn.person));
        lines.push(Line::agent_done(turn.agent, turn.parts));
    }
    lines
}

fn seed_bars() -> Vec<Bar> {
    (0..90)
        .map(|i| {
            let quiet = i % 4 == 3;
            let n = |e: f32| 0.3 + 0.55 * (e * 0.9).sin().abs() * (0.7 + 0.3 * (e * 2.3).sin().abs());
            let (person, agent) = if i < 34 {
                (if quiet { 0.08 } else { n(i as f32) }, 0.)
            } else if i < 42 {
                (0., 0.)
            } else if i < 80 {
                (0., if quiet { 0.1 } else { n((i + 5) as f32) })
            } else {
                (0., 0.)
            };
            Bar { person, agent, think: false, born: -1.0e9 }
        })
        .collect()
}

fn voice(word: f32, t: f32, salt: u32) -> f32 {
    let wobble = (t / 95. + word * 1.7).sin().abs();
    let noise = 0.6 + 0.4 * unit(salt);
    0.3 + 0.62 * wobble * noise
}

fn unit(n: u32) -> f32 {
    let x = n.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
    ((x >> 8) & 0xff_ffff) as f32 / 16_777_215.
}

fn widths(parts: [f32; 5], budget: u32) -> [f32; 5] {
    let total = parts.iter().sum::<f32>();
    let scale = (budget as f32 * 1.25).max(total).max(1.);
    let share = 8. / 5.;
    std::array::from_fn(|i| ((parts[i] / scale) * INNER - share).max(0.))
}

fn marker(parts: [f32; 5], budget: u32) -> f32 {
    let total = parts.iter().sum::<f32>();
    let scale = (budget as f32 * 1.25).max(total).max(1.);
    (budget as f32 / scale * INNER).min(INNER)
}

fn tokens(text: &str) -> Vec<(usize, usize)> {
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
        out.push((start, i));
    }
    out
}

fn display_end(text: &str, word: usize) -> usize {
    tokens(text).get(word).map(|(_, end)| text[..*end].trim_end().len()).unwrap_or(0)
}

fn spoken_end(text: &str, word: usize) -> usize {
    tokens(text).get(word).map(|(_, end)| *end).unwrap_or(0)
}

fn cut_at(text: &str, at: usize) -> &str {
    if at >= text.len() {
        return text;
    }
    let head = &text[..at];
    if let Some(rel) = head.rfind(char::is_whitespace) {
        let rest = head[rel..].trim_start();
        if !rest.chars().any(char::is_whitespace) {
            return &head[..rel];
        }
    }
    if text[at..].chars().next().is_some_and(char::is_whitespace) {
        head
    } else {
        ""
    }
}

fn commas(n: i64) -> String {
    let body = n.abs().to_string();
    let mut out = String::new();
    for (i, ch) in body.chars().enumerate() {
        if i > 0 && (body.len() - i) % 3 == 0 {
            out.push(',');
        }
        out.push(ch);
    }
    if n < 0 { format!("-{out}") } else { out }
}

fn split_ms(ms: f32) -> (String, &'static str) {
    let t = ms.max(0.);
    if t >= 100_000. {
        (commas((t / 1000.).round() as i64), "s")
    } else if t >= 10_000. {
        (format!("{:.1}", t / 1000.), "s")
    } else {
        (commas(t.round() as i64), "ms")
    }
}

fn fmt_ms(ms: f32) -> String {
    let (n, unit) = split_ms(ms);
    format!("{n} {unit}")
}

fn fmt_clock(ms: f32) -> String {
    let total = (ms.max(0.) / 1000.).floor() as u32;
    let h = total / 3600;
    let m = (total % 3600) / 60;
    let s = total % 60;
    if h > 0 { format!("{h}:{m:02}:{s:02}") } else { format!("{m:02}:{s:02}") }
}

fn p50(values: &[u32]) -> Option<u32> {
    if values.is_empty() {
        return None;
    }
    let mut sorted = values.to_vec();
    sorted.sort_unstable();
    let index = ((0.5 * sorted.len() as f32).ceil() as usize).saturating_sub(1);
    Some(sorted[index.min(sorted.len() - 1)])
}

fn percents(parts: [u32; 5]) -> [u32; 5] {
    let total = parts.iter().sum::<u32>();
    if total == 0 {
        return [0; 5];
    }
    let raw: [f32; 5] = std::array::from_fn(|i| parts[i] as f32 / total as f32 * 100.);
    let mut floors = raw.map(|v| v.floor() as u32);
    let mut left = 100 - floors.iter().sum::<u32>();
    let mut order = [0, 1, 2, 3, 4];
    order.sort_by(|&a, &b| (raw[b] - raw[b].floor()).partial_cmp(&(raw[a] - raw[a].floor())).unwrap_or(std::cmp::Ordering::Equal));
    for i in order {
        if left == 0 {
            break;
        }
        floors[i] += 1;
        left -= 1;
    }
    floors
}

#[derive(Clone, Copy)]
struct Tone {
    clean: bool,
    strong: u32,
    ink: u32,
    text: u32,
    muted: u32,
    faint: u32,
    icon: u32,
    line: u32,
    fill: u32,
    wash: u32,
    tag: u32,
    person: u32,
    agent: u32,
    dot: u32,
    blue: u32,
    blue_bg: u32,
    green: u32,
    green_bg: u32,
    red: u32,
    red_bg: u32,
    chip: u32,
    chip_ink: u32,
    chip_line: u32,
    main: u32,
    main_ink: u32,
}

fn tone(clean: bool) -> Tone {
    if clean {
        Tone {
            clean,
            strong: 0x000000ff,
            ink: 0x000000e0,
            text: 0x0000009c,
            muted: 0x00000073,
            faint: 0x00000045,
            icon: 0x00000072,
            line: 0x0000000f,
            fill: 0x0000000f,
            wash: 0x00000006,
            tag: 0x0000000a,
            person: 0x000000cc,
            agent: 0x0060e2c7,
            dot: 0x00000017,
            blue: 0x0080e6ff,
            blue_bg: 0x0090fe1f,
            green: 0x0f9a4aff,
            green_bg: 0x16b35a26,
            red: 0xc4320aff,
            red_bg: 0xf0443817,
            chip: 0x000000e0,
            chip_ink: 0xfcfcfcff,
            chip_line: 0xffffff29,
            main: 0x000000e0,
            main_ink: 0xfcfcfcff,
        }
    } else {
        Tone {
            clean,
            strong: 0x171717ff,
            ink: 0x171717ff,
            text: 0x6b6b6bff,
            muted: 0x8f8f8fff,
            faint: 0xb5b5b5ff,
            icon: 0x8f8f8fff,
            line: 0xebebebff,
            fill: 0xf0f0f0ff,
            wash: 0xf6f6f7ff,
            tag: 0xf4f4f5ff,
            person: 0x171717ff,
            agent: 0x0060e2c7,
            dot: 0xe3e3e6ff,
            blue: 0x0080e6ff,
            blue_bg: 0x0090fe1f,
            green: 0x0f9a4aff,
            green_bg: 0x16b35a26,
            red: 0xc4320aff,
            red_bg: 0xf0443817,
            chip: 0x000000e0,
            chip_ink: 0xfcfcfcff,
            chip_line: 0xffffff29,
            main: 0x000000e0,
            main_ink: 0xfcfcfcff,
        }
    }
}
