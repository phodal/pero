//! Decision card above the composer, Clean and Default.
//!
//! The gallery calls `tick` every 50ms. While `auto` is set, the oldest open
//! card is answered every 3400ms. An empty queue waits 2600ms, then the three
//! cards, the status line, and a 700ms tray pulse come back. Clicks clear `auto`.
//!
//! Motion, both looks: the card fades in over 260ms (200ms when folded) on CSS
//! ease. The queue collapses and returns over 420ms on cubic-bezier(0.23, 1,
//! 0.32, 1), while opacity eases across the first 260ms. The send disc pops from
//! 19.2px to 24px over 180ms on that same curve, and fades over 140ms.

#[rustfmt::skip]
mod paint {
    use std::cell::RefCell;
    use std::sync::Arc;
    use std::time::{Duration, Instant};

    use gpui_kit::prelude::*;
    use gpui_kit::*;

    use crate::components::TextChip;
    use crate::gallery::Gallery;
    use crate::lanes::Look;

    const STEP_MS: u64 = 50;
    const ANSWER_MS: u64 = 3_400;
    const RESTART_MS: u64 = 2_600;
    const STATUS: &str = "Three tasks wait on you – everything else keeps running.";

    const PREV: &str = r#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><path d="M15 6C15 6 9 10.42 9 12C9 13.58 15 18 15 18"/></svg>"#;
    const NEXT: &str = r#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><path d="M9 6C9 6 15 10.42 15 12C15 13.58 9 18 9 18"/></svg>"#;
    const PLUS: &str = r#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 16 16" fill="currentColor"><path d="M8 2.5c.28 0 .5.22.5.5v4.5H13a.5.5 0 0 1 0 1H8.5V13a.5.5 0 0 1-1 0V8.5H3a.5.5 0 0 1 0-1h4.5V3c0-.28.22-.5.5-.5Z"/></svg>"#;
    const CHEVRON: &str = r#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.6" stroke-linecap="round" stroke-linejoin="round"><path d="M18 9.00005C18 9.00005 13.5811 15 12 15C10.4188 15 6 9 6 9"/></svg>"#;
    const MIC: &str = r#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.6" stroke-linecap="round" stroke-linejoin="round"><path d="M7 6.5C7 4.01472 9.01472 2 11.5 2C13.9853 2 16 4.01472 16 6.5V11.5C16 13.9853 13.9853 16 11.5 16C9.01472 16 7 13.9853 7 11.5V6.5Z"/><path d="M11.5 19H11.0828C7.57267 19 4.57706 16.4623 4 13M11.5 19H11.9172C15.4273 19 18.4229 16.4623 19 13M11.5 19V22"/></svg>"#;
    const UP: &str = r#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round"><path d="M12 5.5V19"/><path d="M18 11C18 11 13.5811 5.00001 12 5C10.4188 4.99999 6 11 6 11"/></svg>"#;
    const SEND: &str = r#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2.2" stroke-linecap="round" stroke-linejoin="round"><path d="M12 5.5V19"/><path d="M18 11C18 11 13.58 5 12 5C10.42 5 6 11 6 11"/></svg>"#;
    const HAND: &str = r#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 68.155 68.155" fill="none" stroke="currentColor" stroke-width="4.7" stroke-linecap="round" stroke-linejoin="round"><path d="M52.5305 32.6557V24.8463C52.5305 22.1016 54.7555 19.8766 57.5001 19.8766C60.2448 19.8766 62.4698 22.1016 62.4698 24.8463V42.027C62.4698 53.3194 53.3154 62.4735 42.0233 62.4735H34.2388M22.7127 39.7552L15.94 31.8537C14.8314 30.5602 13.2129 29.8159 11.5094 29.8159H11.1235C8.11379 29.8159 5.67395 32.2558 5.67395 35.2655C5.67395 36.3412 5.99241 37.393 6.58919 38.2881L16.4118 53.0221C20.3482 58.9269 26.9753 62.4735 34.0719 62.4735"/><path d="M52.534 24.1378V16.3284C52.534 13.5837 50.3091 11.3588 47.5644 11.3588C44.8197 11.3588 42.5948 13.5837 42.5948 16.3284V29.8174"/><path d="M42.5958 29.8198V10.6513C42.5958 7.90661 40.3708 5.68163 37.6262 5.68163C34.8815 5.68163 32.6565 7.90661 32.6565 10.6513V28.4"/><path d="M32.6576 28.3975V16.3284C32.6576 13.5837 30.4326 11.3588 27.6879 11.3588C24.9433 11.3588 22.7183 13.5837 22.7183 16.3284V39.7567"/></svg>"#;

    #[derive(Clone, Copy, PartialEq, Eq)]
    enum Kind { Choice, Pick, Approval }

    struct Block { x: f32, y: f32, w: f32, h: f32, r: f32, tone: u8 }

    const fn block(x: f32, y: f32, w: f32, h: f32, r: f32, tone: u8) -> Block {
        Block { x, y, w, h, r, tone }
    }

    const ILLUSTRATION: &[Block] = &[
        block(48., 16., 24., 20., 5., 1),
        block(34., 44., 52., 4., 2., 1),
        block(42., 52., 36., 3., 2., 0),
        block(50., 61., 20., 7., 3., 2),
    ];
    const CHECKLIST: &[Block] = &[
        block(12., 12., 44., 5., 2., 1),
        block(12., 22., 96., 3., 1.5, 0),
        block(12., 22., 32., 3., 1.5, 2),
        block(12., 34., 8., 8., 4., 2),
        block(26., 36., 54., 4., 2., 1),
        block(12., 48., 8., 8., 4., 0),
        block(26., 50., 46., 4., 2., 0),
        block(12., 62., 8., 8., 4., 0),
        block(26., 64., 38., 4., 2., 0),
    ];
    const SAMPLE: &[Block] = &[
        block(14., 46., 10., 22., 2., 0),
        block(30., 36., 10., 32., 2., 0),
        block(46., 50., 10., 18., 2., 0),
        block(62., 28., 10., 40., 2., 0),
        block(78., 40., 10., 28., 2., 0),
        block(94., 22., 10., 46., 2., 0),
        block(34., 12., 52., 12., 6., 2),
    ];

    struct Opt {
        title: &'static str,
        summary: &'static str,
        recommended: bool,
        blocks: &'static [Block],
    }

    struct Card {
        task: &'static str,
        question: &'static str,
        kind: Kind,
        options: &'static [Opt],
        facts: &'static [(&'static str, &'static str)],
    }

    const CARDS: [Card; 3] = [
        Card {
            task: "Ingest pipeline",
            question: "Which queue should the ingest service use?",
            kind: Kind::Choice,
            facts: &[],
            options: &[
                Opt { title: "Kafka", summary: "A durable log – a day of events to replay after a bad deploy", recommended: true, blocks: &[] },
                Opt { title: "SQS", summary: "Managed, nothing to run – but no replay", recommended: false, blocks: &[] },
                Opt { title: "Postgres queue", summary: "The database you already have – won't keep up with the bursts", recommended: false, blocks: &[] },
                Opt { title: "NATS JetStream", summary: "Light, with replay – a smaller community", recommended: false, blocks: &[] },
            ],
        },
        Card {
            task: "Client dashboard",
            question: "Which empty state for the dashboard?",
            kind: Kind::Pick,
            facts: &[],
            options: &[
                Opt { title: "Illustration", summary: "", recommended: false, blocks: ILLUSTRATION },
                Opt { title: "Setup checklist", summary: "", recommended: true, blocks: CHECKLIST },
                Opt { title: "Sample data", summary: "", recommended: false, blocks: SAMPLE },
            ],
        },
        Card {
            task: "Weekly update",
            question: "Send the weekly update to Northwind?",
            kind: Kind::Approval,
            options: &[],
            facts: &[
                ("To", "Dana Reyes, Northwind"),
                ("Subject", "Week 45: ingest is live, dashboard in review"),
                ("Body", "Ingest runs on staging and took Tuesday's spike without losing an event…"),
            ],
        },
    ];

    struct Skin {
        clean: bool,
        sheet: u32,
        card: u32,
        ink: u32,
        text: u32,
        muted: u32,
        line: u32,
        fill: u32,
        well: u32,
        wait_bg: u32,
        wait_fg: u32,
        wire_ink: u32,
        wire_mid: u32,
        wire_soft: u32,
        solid: u32,
        on_solid: u32,
        placeholder: u32,
        pulse: u32,
        box_r: f32,
        box_pad: f32,
        head_h: f32,
        head_pl: f32,
        head_pr: f32,
        frame_h: f32,
        scale: f32,
        inset: f32,
        span: f32,
        gap: f32,
    }

    fn skin(clean: bool) -> Skin {
        let wire_ink = 0x0000006b;
        let wire_mid = 0x00000029;
        let wire_soft = 0x00000012;
        let frame_w = if clean { 556.0_f32 / 3. } else { 548.0_f32 / 3. };
        let frame_h = frame_w * 2. / 3.;
        let content_w = frame_w - 12.;
        let content_h = frame_h - 12.;
        let span = ((content_h * 1.5) / content_w).min(1.0_f32);
        let shared = (frame_h, content_h / 80., (1. - span) * 0.5, span);
        if clean {
            Skin {
                clean, sheet: 0xffffffff, card: 0xffffffff, ink: 0x000000e0, text: 0x0000009c, muted: 0x00000073,
                line: 0x0000000f, fill: 0x0000000d, well: 0x00000006, wait_bg: 0xff9c0029, wait_fg: 0xb25e00ff,
                wire_ink, wire_mid, wire_soft, solid: 0x000000e0, on_solid: 0xfcfcfcff, placeholder: 0x0000005c,
                pulse: 0xf4f4f4ff, box_r: 14., box_pad: 6., head_h: 28., head_pl: 6., head_pr: 2.,
                frame_h: shared.0, scale: shared.1, inset: shared.2, span: shared.3, gap: 2.,
            }
        } else {
            Skin {
                clean, sheet: 0xf0f0f0ff, card: 0xffffffff, ink: 0x171717ff, text: 0x6b6b6bff, muted: 0x8a8a8aff,
                line: 0xecececff, fill: 0xf2f2f2ff, well: 0xf7f7f7ff, wait_bg: 0xfff1e0ff, wait_fg: 0xb25e00ff,
                wire_ink, wire_mid, wire_soft, solid: 0x171717ff, on_solid: 0xffffffff, placeholder: 0xa3a3a3ff,
                pulse: 0xe4e4e4ff, box_r: 18., box_pad: 4., head_h: 32., head_pl: 8., head_pr: 4.,
                frame_h: shared.0, scale: shared.1, inset: shared.2, span: shared.3, gap: 0.,
            }
        }
    }

    struct Snap {
        id: u8,
        count: usize,
        place: usize,
        folded: bool,
        hot: Option<u8>,
        cursor: u8,
        rows: bool,
        field: bool,
        chrome: Option<u8>,
        draft: String,
        play: u32,
        pulse: u32,
        pulse_at: Option<Instant>,
        pop_on: bool,
        pop_n: u8,
    }

    pub(crate) struct DecisionState {
        open: Vec<u8>,
        shown: Option<u8>,
        folded: bool,
        auto: bool,
        wait: u64,
        status: String,
        field: bool,
        hot: Option<u8>,
        cursor: u8,
        rows: bool,
        chrome: Option<u8>,
        drafts: [String; 3],
        focus: RefCell<Option<FocusHandle>>,
        play: u32,
        pulse: u32,
        pulse_at: Option<Instant>,
        shell: u32,
        leaving: bool,
        held: Option<u8>,
        pop_on: [bool; 3],
        pop_n: [u8; 3],
    }

    impl DecisionState {
        pub(crate) fn new() -> Self {
            Self {
                open: vec![0, 1, 2], shown: None, folded: false, auto: true, wait: 0, status: STATUS.to_string(),
                field: false, hot: None, cursor: 0, rows: false, chrome: None,
                drafts: [String::new(), String::new(), String::new()], focus: RefCell::new(None),
                play: 0, pulse: 0, pulse_at: None, shell: 0, leaving: false, held: None, pop_on: [false; 3], pop_n: [0; 3],
            }
        }

        pub(crate) fn tick(&mut self) {
            self.wait = self.wait.saturating_add(STEP_MS);
            if self.open.is_empty() {
                if self.wait >= RESTART_MS { self.restart(); }
                return;
            }
            if self.auto && self.wait >= ANSWER_MS { self.answer_front(); }
        }

        fn restart(&mut self) {
            self.open = vec![0, 1, 2];
            self.shown = None;
            self.folded = false;
            self.auto = true;
            self.wait = 0;
            self.status = STATUS.to_string();
            self.field = false;
            self.hot = None;
            self.cursor = 0;
            self.rows = true;
            self.chrome = None;
            self.drafts = [String::new(), String::new(), String::new()];
            self.pop_on = [false; 3];
            self.pop_n = [0; 3];
            self.leaving = false;
            self.held = None;
            self.play = self.play.wrapping_add(1);
            self.pulse = self.pulse.wrapping_add(1);
            self.pulse_at = Some(Instant::now());
            self.shell = self.shell.wrapping_add(1);
        }

        fn current(&self) -> Option<u8> {
            if self.open.is_empty() { return None; }
            if let Some(id) = self.shown {
                if self.open.contains(&id) { return Some(id); }
            }
            Some(self.open[0])
        }

        fn land(&mut self, rows: bool) {
            self.cursor = self.current().map(recommended).unwrap_or(0);
            self.rows = rows;
            self.field = false;
            self.hot = None;
            self.chrome = None;
            self.play = self.play.wrapping_add(1);
        }

        fn page(&mut self, dir: i32) {
            let Some(cur) = self.current() else { return };
            let n = self.open.len() as i32;
            if n < 2 { return; }
            self.auto = false;
            let i = self.open.iter().position(|id| *id == cur).unwrap_or(0) as i32;
            self.shown = Some(self.open[(i + dir).rem_euclid(n) as usize]);
            self.land(false);
            self.chrome = Some(if dir < 0 { 0 } else { 1 });
        }

        fn later(&mut self) {
            if self.open.is_empty() { return; }
            self.auto = false;
            self.folded = true;
            self.field = false;
            self.hot = None;
            self.rows = false;
            self.chrome = None;
            self.play = self.play.wrapping_add(1);
        }

        fn show(&mut self) {
            self.auto = false;
            self.folded = false;
            self.land(true);
        }

        fn arm_field(&mut self, stop: bool) {
            if self.current().is_none() { return; }
            if stop { self.auto = false; }
            self.field = true;
            self.rows = false;
        }

        fn pick(&mut self, id: u8, index: usize) {
            let line = if id == 2 {
                if index == 0 { "Approved – on it." } else { "Declined – on it." }
            } else {
                return self.decide(id, format!("{} – on it.", CARDS[id as usize].options[index].title));
            };
            self.decide(id, line.to_string());
        }

        fn send_draft(&mut self) {
            let Some(id) = self.current() else { return };
            let text = self.drafts[id as usize].trim().to_string();
            if text.is_empty() { return; }
            self.decide(id, format!("“{text}” – on it."));
        }

        fn decide(&mut self, id: u8, line: String) {
            let Some(pos) = self.open.iter().position(|item| *item == id) else { return };
            let before = self.current();
            let next = if pos + 1 < self.open.len() { Some(self.open[pos + 1]) } else if pos > 0 { Some(self.open[pos - 1]) } else { None };
            self.open.remove(pos);
            self.shown = next;
            self.status = line;
            self.auto = false;
            self.wait = 0;
            self.field = false;
            self.hot = None;
            self.drafts[id as usize].clear();
            self.sync_pop(id);
            if self.open.is_empty() { self.begin_leave(id); }
            else if self.current() != before { self.land(false); }
        }

        fn answer_front(&mut self) {
            let Some(&id) = self.open.first() else { return };
            let before = self.current();
            self.open.remove(0);
            if before == Some(id) { self.shown = self.open.first().copied(); }
            self.status = script_line(id).to_string();
            self.wait = 0;
            self.drafts[id as usize].clear();
            self.sync_pop(id);
            if self.open.is_empty() { self.begin_leave(id); }
            else if self.current() != before { self.land(false); }
            else { self.field = false; self.hot = None; }
        }

        fn begin_leave(&mut self, id: u8) {
            self.held = Some(id);
            self.leaving = true;
            self.field = false;
            self.hot = None;
            self.rows = false;
            self.chrome = None;
            self.shell = self.shell.wrapping_add(1);
        }

        fn sync_pop(&mut self, id: u8) {
            let shown = !self.drafts[id as usize].trim().is_empty();
            if self.pop_on[id as usize] != shown {
                self.pop_on[id as usize] = shown;
                self.pop_n[id as usize] = self.pop_n[id as usize].wrapping_add(1);
            }
        }

        fn on_key(&mut self, key: &str, ch: Option<&str>, mods: bool) -> bool {
            if self.open.is_empty() || mods || self.folded { return false; }
            if key == "escape" { self.later(); return true; }
            let Some(id) = self.current() else { return false };
            let len = choice_len(id);
            let pick = CARDS[id as usize].kind == Kind::Pick;
            if self.field {
                if key == "enter" { self.send_draft(); return true; }
                if matches!(key, "up" | "arrowup") && self.drafts[id as usize].is_empty() {
                    self.field = false;
                    self.rows = true;
                    self.cursor = len.saturating_sub(1) as u8;
                    return true;
                }
                if key == "space" {
                    self.drafts[id as usize].push(' ');
                    self.sync_pop(id);
                    return true;
                }
                if key == "backspace" {
                    pop_char(&mut self.drafts[id as usize]);
                    self.sync_pop(id);
                    return true;
                }
                if let Some(ch) = ch.filter(|ch| !ch.chars().any(|c| c.is_control())) {
                    self.drafts[id as usize].push_str(ch);
                    self.sync_pop(id);
                    return true;
                }
                return false;
            }
            if let Some(n) = key.parse::<usize>().ok().or_else(|| ch.and_then(|value| value.parse().ok())) {
                if (1..=len).contains(&n) { self.pick(id, n - 1); return true; }
                if n == len + 1 { self.arm_field(false); return true; }
            }
            let dir = match key {
                "down" | "arrowdown" => 1,
                "up" | "arrowup" => -1,
                "right" | "arrowright" => 2,
                "left" | "arrowleft" => -2,
                _ => 0,
            };
            if dir == 1 && self.cursor as usize + 1 == len { self.arm_field(false); return true; }
            if dir == 1 || (dir == 2 && pick) {
                self.cursor = (self.cursor as usize + 1).min(len - 1) as u8;
                self.rows = true;
                return true;
            }
            if dir == -1 || (dir == -2 && pick) {
                self.cursor = self.cursor.saturating_sub(1);
                self.rows = true;
                return true;
            }
            if key == "home" { self.cursor = 0; self.rows = true; return true; }
            if key == "end" { self.cursor = len.saturating_sub(1) as u8; self.rows = true; return true; }
            if matches!(key, "enter" | "space" | " ") { self.pick(id, self.cursor as usize); return true; }
            false
        }

        fn hover(&mut self, row: u8, on: bool) {
            self.hot = if on { Some(row) } else if self.hot == Some(row) { None } else { self.hot };
        }

        fn hover_chrome(&mut self, id: u8, on: bool) {
            self.chrome = if on { Some(id) } else if self.chrome == Some(id) { None } else { self.chrome };
        }
    }

    fn script_line(id: u8) -> &'static str {
        match id { 0 => "Kafka – on it.", 1 => "Setup checklist – on it.", _ => "Approved – on it." }
    }

    fn recommended(id: u8) -> u8 {
        CARDS[id as usize].options.iter().position(|opt| opt.recommended).unwrap_or(0) as u8
    }

    fn choice_len(id: u8) -> usize {
        if CARDS[id as usize].kind == Kind::Approval { 2 } else { CARDS[id as usize].options.len() }
    }

    fn choice_title(id: u8, index: usize) -> &'static str {
        if CARDS[id as usize].kind == Kind::Approval { if index == 0 { "Approve" } else { "Decline" } } else { CARDS[id as usize].options[index].title }
    }

    fn tall(id: u8, folded: bool, clean: bool) -> f32 {
        if folded { return 40.; }
        match CARDS[id as usize].kind {
            Kind::Choice => if clean { 288. } else { 298. },
            Kind::Pick => if clean { 272.6 } else { 280.8 },
            Kind::Approval => if clean { 258. } else { 268. },
        }
    }

    fn css_ease(t: f32) -> f32 { curve(t, 0.25, 0.1, 0.25, 1.) }
    fn pop_ease(t: f32) -> f32 { curve(t, 0.23, 1., 0.32, 1.) }

    fn curve(x: f32, x1: f32, y1: f32, x2: f32, y2: f32) -> f32 {
        let x = x.clamp(0., 1.);
        let mut lo = 0.;
        let mut hi = 1.;
        for _ in 0..16 {
            let mid = (lo + hi) * 0.5;
            if spline(mid, x1, x2) < x { lo = mid; } else { hi = mid; }
        }
        spline((lo + hi) * 0.5, y1, y2)
    }

    fn spline(u: f32, a: f32, b: f32) -> f32 {
        let v = 1. - u;
        3. * v * v * u * a + 3. * v * u * u * b + u * u * u
    }

    fn pulse_amt(ms: f32) -> f32 {
        if ms < 400. { css_ease(ms / 400.) }
        else if ms < 700. { 1. }
        else if ms < 1_100. { 1. - css_ease(((ms - 700.) / 400.).min(1.)) }
        else { 0. }
    }

    fn hue(color: u32) -> Hsla { rgba(color).into() }

    fn mix(a: u32, b: u32, t: f32) -> Hsla {
        let t = t.clamp(0., 1.);
        let ch = |shift: u32| {
            let av = ((a >> shift) & 0xff) as f32;
            let bv = ((b >> shift) & 0xff) as f32;
            (av + (bv - av) * t).round() as u32
        };
        hue((ch(24) << 24) | (ch(16) << 16) | (ch(8) << 8) | ch(0))
    }

    fn nums() -> FontFeatures { FontFeatures(Arc::new(vec![("tnum".into(), 1)])) }

    fn shade(x: f32, y: f32, blur: f32, spread: f32, color: u32) -> BoxShadow {
        BoxShadow::new(px(x), px(y), hue(color)).blur_radius(px(blur)).spread_radius(px(spread))
    }

    fn inset(spread: f32, color: u32) -> BoxShadow {
        BoxShadow::new(px(0.), px(0.), hue(color)).spread_radius(px(spread)).inset()
    }

    fn lift_shadow(clean: bool) -> Vec<BoxShadow> {
        if clean {
            vec![shade(0., 0., 0., 0.5, 0x0000000f), shade(0., 1., 1., -1., 0x0000001a), shade(0., 1., 2., 0., 0x0000000d)]
        } else {
            vec![shade(0., 0., 0., 1., 0xecececff), shade(0., 1., 2., 0., 0x0000000a)]
        }
    }

    fn float_shadow() -> Vec<BoxShadow> {
        vec![shade(0., 0., 0., 0.5, 0x00000012), shade(0., 1., 2., 0., 0x0000000d), shade(0., 10., 28., -12., 0x00000029)]
    }

    fn focus_of(cell: &RefCell<Option<FocusHandle>>, cx: &mut Context<Gallery>) -> FocusHandle {
        if cell.borrow().is_none() { *cell.borrow_mut() = Some(cx.focus_handle()); }
        cell.borrow().clone().expect("focus")
    }

    fn pop_char(text: &mut String) {
        if let Some((index, _)) = text.char_indices().next_back() { text.truncate(index); }
    }

    fn glyph(data: &str, size: f32, color: u32) -> AnyElement {
        svg().data(data.as_bytes()).size(px(size)).flex_shrink_0().text_color(hue(color)).into_any_element()
    }

    fn lit(snap: &Snap, index: usize) -> bool {
        snap.hot == Some(index as u8) || (snap.rows && snap.cursor == index as u8)
    }

    pub(crate) fn decision_view(gallery: &Gallery, cx: &mut Context<Gallery>) -> AnyElement {
        let sk = skin(gallery.look == Look::Clean);
        let leaving = gallery.decision.leaving;
        let shown = if leaving { gallery.decision.held } else { gallery.decision.current() };
        let status = gallery.decision.status.clone();
        let shell = gallery.decision.shell;
        let folded = gallery.decision.folded;
        let focus = focus_of(&gallery.decision.focus, cx);
        let mut column = div()
            .id("decision-card").track_focus(&focus).tab_index(-1).w(px(600.)).flex().flex_col().gap(px(8.))
            .font_family("Inter").text_size(px(13.)).line_height(px(20.)).text_color(hue(sk.text))
            .on_mouse_down(MouseButton::Left, cx.listener(|g, _: &MouseDownEvent, window, cx| {
                if let Some(handle) = g.decision.focus.borrow().clone() { handle.focus(window, cx); }
            }))
            .on_key_down(cx.listener(|g, ev: &KeyDownEvent, _, cx| {
                let mods = &ev.keystroke.modifiers;
                let typed = ev.keystroke.key_char.clone();
                let chord = mods.platform || mods.control || mods.alt;
                if g.decision.on_key(ev.keystroke.key.as_str(), typed.as_deref(), chord) { cx.notify(); }
            }))
            .child(status_line(&status, sk.muted));
        if let Some(id) = shown {
            let count = if leaving { 1 } else { gallery.decision.open.len() };
            let place = gallery.decision.current()
                .and_then(|cur| gallery.decision.open.iter().position(|item| *item == cur))
                .map(|index| index + 1).unwrap_or(1);
            let snap = Snap {
                id, count, place, folded, hot: gallery.decision.hot, cursor: gallery.decision.cursor,
                rows: gallery.decision.rows, field: gallery.decision.field, chrome: gallery.decision.chrome,
                draft: gallery.decision.drafts[id as usize].clone(), play: gallery.decision.play, pulse: gallery.decision.pulse,
                pulse_at: gallery.decision.pulse_at,
                pop_on: gallery.decision.pop_on[id as usize], pop_n: gallery.decision.pop_n[id as usize],
            };
            let h = tall(id, folded, sk.clean);
            column = column.child(clip(card(&snap, &sk, cx), h, shell, leaving));
        }
        column.child(composer()).into_any_element()
    }

    fn clip(card: AnyElement, h: f32, shell: u32, leaving: bool) -> AnyElement {
        if shell == 0 { return card; }
        div().w_full().with_animation(format!("dc-shell-{shell}"), Animation::new(Duration::from_millis(420)), move |el, t| {
            if t >= 1. {
                return if leaving { el.h(px(0.)).min_h(px(0.)).opacity(0.001).overflow_hidden() } else { el.opacity(1.) };
            }
            let travel = pop_ease(t);
            let fade = css_ease((t * (420. / 260.)).min(1.));
            let (height, op) = if leaving { (h * (1. - travel), 1. - fade) } else { (h * travel, fade) };
            el.h(px(height.max(0.))).min_h(px(0.)).opacity(op.max(0.001)).overflow_hidden()
        }).child(card).into_any_element()
    }

    fn arrive(child: AnyElement, play: u32, folded: bool) -> AnyElement {
        let ms = if folded { 200 } else { 260 };
        div().w_full().with_animation(format!("dc-in-{play}"), Animation::new(Duration::from_millis(ms)), |el, t| {
            el.opacity(css_ease(t).max(0.001))
        }).child(child).into_any_element()
    }

    fn pulsed(el: Div, pulse: u32, at: Option<Instant>, base: u32, hot: u32) -> AnyElement {
        let Some(at) = at.filter(|at| at.elapsed().as_secs_f32() < 1.1) else {
            return el.bg(hue(base)).into_any_element();
        };
        el.with_animation(format!("dc-pulse-{pulse}"), Animation::new(Duration::from_millis(1_100)), move |el, _t| {
            el.bg(mix(base, hot, pulse_amt(at.elapsed().as_secs_f32() * 1_000.)))
        }).into_any_element()
    }

    fn status_line(text: &str, muted: u32) -> AnyElement {
        div().mb(px(8.)).px(px(12.)).flex().items_center().gap(px(8.)).min_w_0().text_size(px(13.)).line_height(px(20.))
            .text_color(hue(muted)).child(mark())
            .child(div().flex_1().min_w_0().overflow_hidden().whitespace_nowrap().text_ellipsis().child(text.to_string()))
            .into_any_element()
    }

    fn mark() -> AnyElement {
        let mut grid = div().size(px(20.)).rounded(px(6.)).bg(hue(0xffffffff)).relative().flex_shrink_0()
            .shadow(vec![shade(0., 0., 0., 0.5, 0x00000014), shade(0., 1., 2., 0., 0x0000000d)]);
        for index in 0..9 {
            let col = (index % 3) as f32;
            let row = (index / 3) as f32;
            grid = grid.child(div().absolute().left(px(2.5 + col * 5.5)).top(px(2.5 + row * 5.5)).size(px(4.)).rounded(px(1.))
                .bg(hue(0xa651f0ff)).opacity(if index % 2 == 0 { 1. } else { 0.25 }));
        }
        grid.into_any_element()
    }

    fn card(snap: &Snap, sk: &Skin, cx: &mut Context<Gallery>) -> AnyElement {
        let mut sheet = div().w_full().min_w_0().p(px(sk.box_pad)).rounded(px(sk.box_r)).flex().flex_col().gap(px(sk.gap))
            .child(head(snap, sk, cx));
        if sk.clean { sheet = sheet.shadow(float_shadow()); }
        if !snap.folded { sheet = sheet.child(body(snap, sk, cx)); }
        let sheet = pulsed(sheet, snap.pulse, snap.pulse_at, sk.sheet, sk.pulse);
        arrive(sheet, snap.play, snap.folded)
    }

    fn head(snap: &Snap, sk: &Skin, cx: &mut Context<Gallery>) -> AnyElement {
        let task = if snap.folded { waiting(snap.count) } else { CARDS[snap.id as usize].task.to_string() };
        let mut row = div().h(px(sk.head_h)).pl(px(sk.head_pl)).pr(px(sk.head_pr)).flex().items_center().gap(px(8.))
            .child(TextChip::new("Needs you", hue(sk.wait_bg), hue(sk.wait_fg), px(18.), px(5.)))
            .child(div().flex_1().min_w_0().overflow_hidden().whitespace_nowrap().text_ellipsis().text_size(px(12.)).line_height(px(20.))
                .text_color(hue(sk.muted)).when(snap.folded, |el| el.font_features(nums())).child(task));
        if snap.folded { row = row.child(link("dc-show", "Show", 3, snap.chrome == Some(3), sk, cx, show_click)); }
        else { row = row.child(tools(snap, sk, cx)); }
        row.into_any_element()
    }

    fn waiting(count: usize) -> String {
        if count == 1 { "1 decision waiting".to_string() } else { format!("{count} decisions waiting") }
    }

    fn tools(snap: &Snap, sk: &Skin, cx: &mut Context<Gallery>) -> AnyElement {
        let mut row = div().flex().items_center().gap(px(4.)).flex_shrink_0();
        if snap.count > 1 {
            let min = format!("{} of {}", snap.count, snap.count).len() as f32 * 7.2;
            row = row.child(div().flex().items_center().gap(px(2.))
                .child(page_btn(false, snap.chrome == Some(0), sk, cx))
                .child(div().min_w(px(min)).h(px(22.)).flex().items_center().justify_center().text_size(px(12.)).line_height(px(22.))
                    .text_color(hue(sk.muted)).font_features(nums()).child(format!("{} of {}", snap.place, snap.count)))
                .child(page_btn(true, snap.chrome == Some(1), sk, cx)));
        }
        row.child(link("dc-later", "Later", 2, snap.chrome == Some(2), sk, cx, later_click)).into_any_element()
    }

    fn page_btn(next: bool, on: bool, sk: &Skin, cx: &mut Context<Gallery>) -> AnyElement {
        let mark = if next { 1 } else { 0 };
        let color = if on { sk.ink } else { sk.muted };
        let hover_bg = if sk.clean { sk.fill } else { sk.card };
        let mut btn = div().id(if next { "dc-next" } else { "dc-prev" }).size(px(22.)).rounded(px(6.)).flex().items_center().justify_center()
            .cursor_pointer().text_color(hue(color))
            .on_hover(cx.listener(move |g, hot: &bool, _, cx| {
                let before = g.decision.chrome;
                g.decision.hover_chrome(mark, *hot);
                if g.decision.chrome != before { cx.notify(); }
            }))
            .on_click(cx.listener(move |g, _, _, cx| { g.decision.page(if next { 1 } else { -1 }); cx.notify(); }));
        if on { btn = btn.bg(hue(hover_bg)); }
        btn.child(glyph(if next { NEXT } else { PREV }, 12., color)).into_any_element()
    }

    fn link(id: &'static str, label: &'static str, mark: u8, on: bool, sk: &Skin, cx: &mut Context<Gallery>, hit: fn(&mut DecisionState)) -> AnyElement {
        let color = if on { sk.ink } else { sk.text };
        let hover_bg = if sk.clean { sk.fill } else { sk.card };
        let mut btn = div().id(id).h(px(24.)).px(px(8.)).rounded(px(6.)).flex().items_center().justify_center().cursor_pointer()
            .text_size(px(12.)).line_height(px(24.)).font_weight(FontWeight::MEDIUM).text_color(hue(color)).whitespace_nowrap()
            .on_hover(cx.listener(move |g, hot: &bool, _, cx| {
                let before = g.decision.chrome;
                g.decision.hover_chrome(mark, *hot);
                if g.decision.chrome != before { cx.notify(); }
            }))
            .on_click(cx.listener(move |g, _, _, cx| { hit(&mut g.decision); cx.notify(); }));
        if on { btn = btn.bg(hue(hover_bg)); }
        btn.child(label).into_any_element()
    }

    fn later_click(state: &mut DecisionState) { state.later(); }
    fn show_click(state: &mut DecisionState) { state.show(); }

    fn body(snap: &Snap, sk: &Skin, cx: &mut Context<Gallery>) -> AnyElement {
        let card = &CARDS[snap.id as usize];
        let mut column = div().flex().flex_col().gap(px(4.)).min_w_0().w_full();
        if !sk.clean { column = column.p(px(6.)).rounded(px(14.)).bg(hue(sk.card)).shadow(lift_shadow(false)); }
        column = column.child(div().px(px(6.)).pt(px(4.)).pb(px(2.)).text_size(px(14.)).line_height(px(20.)).font_weight(FontWeight::MEDIUM)
            .text_color(hue(sk.ink)).whitespace_normal().child(card.question));
        if !card.facts.is_empty() { column = column.child(facts(card.facts, sk)); }
        if card.kind == Kind::Pick { column = column.child(tiles(snap, sk, cx)); }
        else { column = column.child(rows(snap, sk, cx)); }
        column.child(own_row(snap, sk, cx)).into_any_element()
    }

    fn facts(rows: &[(&'static str, &'static str)], sk: &Skin) -> AnyElement {
        let mut column = div().flex().flex_col().gap(px(2.)).px(px(6.)).pt(px(2.)).pb(px(4.));
        for (label, value) in rows {
            column = column.child(div().flex().gap(px(12.)).items_start()
                .child(div().w(px(56.)).flex_shrink_0().overflow_hidden().whitespace_nowrap().text_ellipsis().text_size(px(13.)).line_height(px(20.)).text_color(hue(sk.muted)).child(*label))
                .child(div().flex_1().min_w_0().text_size(px(13.)).line_height(px(20.)).text_color(hue(sk.ink)).whitespace_normal().line_clamp(2).overflow_hidden().child(*value)));
        }
        column.into_any_element()
    }

    fn rows(snap: &Snap, sk: &Skin, cx: &mut Context<Gallery>) -> AnyElement {
        let mut column = div().flex().flex_col().w_full();
        for index in 0..choice_len(snap.id) { column = column.child(option_row(snap, index, sk, cx)); }
        column.into_any_element()
    }

    fn option_row(snap: &Snap, index: usize, sk: &Skin, cx: &mut Context<Gallery>) -> AnyElement {
        let id = snap.id;
        let on = lit(snap, index);
        let summary = if CARDS[id as usize].kind == Kind::Approval { "" } else { CARDS[id as usize].options[index].summary };
        let recommended = CARDS[id as usize].kind != Kind::Approval && CARDS[id as usize].options[index].recommended;
        let mut row = div().id(format!("dc-opt-{id}-{index}")).min_h(px(36.)).py(px(4.)).pl(px(6.)).pr(px(8.)).rounded(px(8.))
            .flex().items_center().gap(px(10.)).cursor_pointer()
            .on_hover(cx.listener(move |g, hot: &bool, _, cx| {
                let before = g.decision.hot;
                g.decision.hover(index as u8, *hot);
                if g.decision.hot != before { cx.notify(); }
            }))
            .on_click(cx.listener(move |g, _, _, cx| { g.decision.pick(id, index); cx.notify(); }));
        if on { row = row.bg(hue(sk.fill)); }
        row.child(key_cap(index + 1, 22., 12., on, sk))
            .child(div().flex_1().min_w_0().flex().flex_col()
                .child(div().text_size(px(13.)).line_height(px(20.)).font_weight(FontWeight::MEDIUM).text_color(hue(sk.ink)).whitespace_normal().line_clamp(2).overflow_hidden().child(choice_title(id, index)))
                .when(!summary.is_empty(), |el| el.child(div().overflow_hidden().whitespace_nowrap().text_ellipsis().text_size(px(12.)).line_height(px(16.)).text_color(hue(sk.muted)).child(summary))))
            .when(recommended, |el| el.child(tag(on, false, sk))).into_any_element()
    }

    fn tiles(snap: &Snap, sk: &Skin, cx: &mut Context<Gallery>) -> AnyElement {
        let mut row = div().flex().gap(px(4.)).w_full();
        for index in 0..CARDS[snap.id as usize].options.len() { row = row.child(tile(snap, index, sk, cx)); }
        row.into_any_element()
    }

    fn tile(snap: &Snap, index: usize, sk: &Skin, cx: &mut Context<Gallery>) -> AnyElement {
        let id = snap.id;
        let on = lit(snap, index);
        let opt = &CARDS[id as usize].options[index];
        let mut tile = div().id(format!("dc-tile-{id}-{index}")).flex_1().min_w_0().relative().p(px(4.)).rounded(px(10.)).flex().flex_col().gap(px(6.)).cursor_pointer()
            .on_hover(cx.listener(move |g, hot: &bool, _, cx| {
                let before = g.decision.hot;
                g.decision.hover(index as u8, *hot);
                if g.decision.hot != before { cx.notify(); }
            }))
            .on_click(cx.listener(move |g, _, _, cx| { g.decision.pick(id, index); cx.notify(); }));
        if on { tile = tile.bg(hue(sk.fill)); }
        tile = tile.child(frame(opt.blocks, sk))
            .child(div().flex().items_start().gap(px(8.)).px(px(2.)).pb(px(2.))
                .child(key_cap(index + 1, 20., 11., on, sk))
                .child(div().flex_1().min_w_0().pt(px(1.)).text_size(px(13.)).line_height(px(20.)).font_weight(FontWeight::MEDIUM).text_color(hue(sk.ink)).whitespace_normal().line_clamp(2).overflow_hidden().child(opt.title)));
        if opt.recommended { tile = tile.child(div().absolute().top(px(10.)).right(px(10.)).child(tag(true, true, sk))); }
        tile.into_any_element()
    }

    fn frame(blocks: &[Block], sk: &Skin) -> AnyElement {
        div().w_full().h(px(sk.frame_h)).rounded(px(7.)).bg(hue(sk.well)).shadow(vec![inset(1., sk.line)]).p(px(6.)).overflow_hidden()
            .child(wire(blocks, sk)).into_any_element()
    }

    fn wire(blocks: &[Block], sk: &Skin) -> AnyElement {
        let mut page = div().absolute().top_0().bottom_0().left(relative(sk.inset)).w(relative(sk.span)).rounded(px((6. * sk.scale).max(1.)))
            .bg(hue(sk.card)).overflow_hidden();
        for block in blocks {
            let color = match block.tone { 2 => sk.wire_ink, 1 => sk.wire_mid, _ => sk.wire_soft };
            page = page.child(div().absolute().left(relative(block.x / 120.)).top(relative(block.y / 80.)).w(relative(block.w / 120.)).h(relative(block.h / 80.))
                .rounded(px((block.r * sk.scale).max(1.))).bg(hue(color)));
        }
        div().relative().w_full().h(px(sk.frame_h - 12.)).child(page).into_any_element()
    }

    fn key_cap(n: usize, size: f32, font: f32, lifted: bool, sk: &Skin) -> AnyElement {
        let mut cap = div().size(px(size)).rounded(px(6.)).flex().items_center().justify_center().flex_shrink_0()
            .bg(hue(if lifted { sk.card } else { sk.fill })).text_size(px(font)).line_height(px(size)).font_weight(FontWeight::MEDIUM)
            .text_color(hue(sk.muted)).font_features(nums()).child(n.to_string());
        if lifted { cap = cap.shadow(lift_shadow(sk.clean)); }
        cap.into_any_element()
    }

    fn tag(lifted: bool, floating: bool, sk: &Skin) -> AnyElement {
        let raised = lifted || floating;
        let mut chip = div().h(px(18.)).px(px(6.)).rounded(px(5.)).flex().items_center().justify_center().flex_shrink_0()
            .bg(hue(if raised { sk.card } else { sk.fill })).text_size(px(11.)).line_height(px(18.)).font_weight(FontWeight::MEDIUM)
            .text_color(hue(sk.muted)).whitespace_nowrap().child("Recommended");
        if raised { chip = chip.shadow(lift_shadow(sk.clean)); }
        chip.into_any_element()
    }

    fn own_row(snap: &Snap, sk: &Skin, cx: &mut Context<Gallery>) -> AnyElement {
        let id = snap.id;
        let empty = snap.draft.trim().is_empty();
        let mut row = div().min_h(px(36.)).py(px(4.)).px(px(6.)).rounded(px(8.)).flex().items_center().gap(px(10.))
            .child(key_cap(choice_len(id) + 1, 22., 12., false, sk))
            .child(div().id(format!("dc-own-{id}")).flex_1().min_w_0().h(px(28.)).flex().items_center().gap(px(1.)).cursor_pointer()
                .on_click(cx.listener(|g, _, window, cx| {
                    if let Some(handle) = g.decision.focus.borrow().clone() { handle.focus(window, cx); }
                    g.decision.arm_field(true);
                    cx.notify();
                }))
                .child(div().overflow_hidden().whitespace_nowrap().text_ellipsis().text_size(px(13.)).line_height(px(28.))
                    .text_color(hue(if empty { sk.placeholder } else { sk.ink }))
                    .child(if empty { "Something else…".to_string() } else { snap.draft.clone() }))
                .when(snap.field, |el| el.child(div().w(px(1.)).h(px(14.)).flex_shrink_0().bg(hue(sk.ink)))));
        let well = sk.well;
        let line = sk.line;
        if snap.field { row = row.bg(hue(well)).shadow(vec![inset(1., line)]); }
        else { row = row.hover(move |el| el.bg(hue(well))); }
        row.child(send_btn(snap, sk, cx)).into_any_element()
    }

    fn send_btn(snap: &Snap, sk: &Skin, cx: &mut Context<Gallery>) -> AnyElement {
        let id = snap.id;
        let solid = sk.solid;
        let ink = sk.on_solid;
        let mut slot = div().id(format!("dc-send-{id}")).size(px(24.)).flex().items_center().justify_center().flex_shrink_0();
        if snap.pop_on {
            slot = slot.cursor_pointer().on_click(cx.listener(|g, _, _, cx| { g.decision.send_draft(); cx.notify(); }));
        }
        slot.child(bubble(id, snap.pop_on, snap.pop_n, solid, ink)).into_any_element()
    }

    fn bubble(id: u8, shown: bool, n: u8, solid: u32, ink: u32) -> AnyElement {
        let circle = div().rounded_full().flex().items_center().justify_center().bg(hue(solid)).child(glyph(SEND, 14., ink));
        if n == 0 { return circle.size(px(19.2)).opacity(0.001).into_any_element(); }
        circle.with_animation(format!("dc-pop-{id}-{n}"), Animation::new(Duration::from_millis(180)), move |el, t| {
            let grow = if shown { pop_ease(t) } else { 1. - pop_ease(t) };
            let fade = css_ease((t * (180. / 140.)).min(1.));
            let op = if shown { fade } else { 1. - fade };
            el.size(px(19.2 + 4.8 * grow)).opacity(op.max(0.001))
        }).into_any_element()
    }

    fn composer() -> AnyElement {
        let icon = 0x00000072;
        let ink = 0x000000e0;
        let muted = 0x00000073;
        div().rounded(px(16.)).bg(hue(0xffffffff)).shadow(lift_shadow(true)).pt(px(14.)).px(px(10.)).pb(px(10.))
            .child(div().h(px(40.)).px(px(4.)).text_size(px(13.)).line_height(px(20.)).text_color(hue(0x0000005c)).child("Ask for anything…"))
            .child(div().mt(px(14.)).flex().items_center().justify_between().gap(px(8.))
                .child(div().flex().items_center().gap(px(4.)).child(icon_btn(PLUS, icon))
                    .child(div().h(px(28.)).pl(px(8.)).pr(px(10.)).rounded(px(8.)).flex().items_center().gap(px(6.)).text_size(px(13.)).line_height(px(28.))
                        .text_color(hue(muted)).child(glyph(HAND, 16., icon)).child("Request approval")))
                .child(div().flex().items_center().gap(px(4.))
                    .child(div().h(px(28.)).pl(px(8.)).pr(px(6.)).rounded(px(8.)).flex().items_center().gap(px(4.)).text_size(px(13.)).line_height(px(28.))
                        .text_color(hue(ink)).child("Auto").child(glyph(CHEVRON, 14., icon)))
                    .child(icon_btn(MIC, icon))
                    .child(div().ml(px(2.)).size(px(28.)).rounded(px(8.)).flex().items_center().justify_center().bg(hue(0x0000000f)).child(glyph(UP, 16., 0x00000045)))))
            .into_any_element()
    }

    fn icon_btn(data: &str, color: u32) -> AnyElement {
        div().size(px(28.)).rounded(px(8.)).flex().items_center().justify_center().text_color(hue(color))
            .hover(|el| el.bg(hue(0x00000008))).child(glyph(data, 16., color)).into_any_element()
    }

    #[cfg(test)]
    mod tests {
        use super::*;

        fn advance(state: &mut DecisionState, steps: u64) {
            for _ in 0..steps { state.tick(); }
        }

        #[test]
        fn clock_answers_then_restarts() {
            let mut state = DecisionState::new();
            advance(&mut state, 67);
            assert_eq!(state.open, vec![0, 1, 2]);
            state.tick();
            assert_eq!(state.open, vec![1, 2]);
            assert_eq!(state.status, "Kafka – on it.");
            assert_eq!(state.current(), Some(1));
            assert!(state.auto);
            advance(&mut state, 68);
            assert_eq!(state.open, vec![2]);
            assert_eq!(state.status, "Setup checklist – on it.");
            advance(&mut state, 68);
            assert!(state.open.is_empty());
            assert_eq!(state.status, "Approved – on it.");
            assert!(state.leaving);
            assert_eq!(state.held, Some(2));
            advance(&mut state, 51);
            assert!(state.open.is_empty());
            state.tick();
            assert_eq!(state.open, vec![0, 1, 2]);
            assert_eq!(state.status, STATUS);
            assert!(state.auto);
            assert!(!state.folded);
            assert!(!state.leaving);
            assert_eq!(state.pulse, 1);
        }

        #[test]
        fn clicks_stop_the_clock_until_the_queue_restarts() {
            let mut state = DecisionState::new();
            state.page(-1);
            assert!(!state.auto);
            assert_eq!(state.current(), Some(2));
            advance(&mut state, 80);
            assert_eq!(state.open, vec![0, 1, 2]);
            state.pick(0, 1);
            assert_eq!(state.status, "SQS – on it.");
            assert_eq!(state.open, vec![1, 2]);
            state.later();
            assert!(state.folded);
            state.show();
            assert!(!state.folded);
            state.pick(1, 0);
            state.pick(2, 1);
            assert!(state.open.is_empty());
            assert_eq!(state.status, "Declined – on it.");
            advance(&mut state, 52);
            assert!(state.auto);
            assert_eq!(state.open, vec![0, 1, 2]);
            assert_eq!(state.status, STATUS);
        }

        #[test]
        fn keys_follow_the_rows_and_the_field() {
            let mut state = DecisionState::new();
            assert!(!state.on_key("down", None, true));
            assert!(state.on_key("down", None, false));
            assert_eq!(state.cursor, 1);
            assert!(state.auto);
            assert!(state.on_key("enter", None, false));
            assert_eq!(state.status, "SQS – on it.");
            assert_eq!(state.open, vec![1, 2]);
            assert!(!state.auto);
            let mut fresh = DecisionState::new();
            assert!(fresh.on_key("5", None, false));
            assert!(fresh.field);
            assert!(fresh.auto);
            assert!(fresh.on_key("a", Some("a"), false));
            assert!(fresh.auto);
            assert!(fresh.on_key("enter", None, false));
            assert!(!fresh.auto);
            assert_eq!(fresh.status, "“a” – on it.");
            assert_eq!(fresh.current(), Some(1));
        }
    }
}

pub(super) use paint::{DecisionState, decision_view};
