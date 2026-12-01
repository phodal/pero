//! Tool Call Card — search, the pricing page, then the open deals.
//!
//! The demo clock matches the affectUI preview. Steps land at 0, 1.5s, 2.7s,
//! 4.3s, 5.4s, 6.7s and 8s. The group folds at 8s and the run restarts at 11.5s.
//! Gallery ticks are 50ms. A click clears `auto`.

#[path = "tool_call_card_mark.rs"]
mod mark;
#[path = "tool_call_card_view.rs"]
mod view;

pub(super) use view::tool_call_card_view;

const TICK: f32 = 50.;
const MARKS: [f32; 7] = [0., 1_500., 2_700., 4_300., 5_400., 6_700., 8_000.];
const RESTART: f32 = 11_500.;
const RETRY_AT: f32 = 4_300.;
const BODY_MS: f32 = 380.;
const FADE_MS: f32 = 240.;
const CHEVRON_MS: f32 = 360.;
const POP_MS: f32 = 420.;
const ENTER_MS: f32 = 360.;
const CODE_MS: f32 = 420.;
const COPY_FOR: f32 = 1_400.;
const CAP: f32 = 220.;
const CAP_SLACK: f32 = 24.;
const OPEN_MAX: f32 = 640.;
const WIDTH: f32 = 420.;

const USING: &str = "Using tools\u{2026}";
const WAITING: &str = "Waiting for result\u{2026}";
const ERROR_TEXT: &str = "Request timed out after 8s \u{2013} hubspot.com didn't respond.";

const SEARCH_ARGS: &str = r#"{
  "query": "CRM pricing 2026 small sales team",
  "max_results": 5
}"#;
const FETCH_ARGS: &str = r#"{
  "url": "https://www.hubspot.com/pricing/sales",
  "timeout_ms": 8000
}"#;
const DEALS_ARGS: &str = r#"{
  "stage": "negotiation",
  "owner": "me",
  "limit": 10
}"#;
const FETCH_RESULT: &str = r#"{
  "status": 200,
  "title": "Sales Hub Pricing",
  "words": 2140
}"#;
const DEALS_RESULT: &str = r#"{
  "count": 4,
  "deals": [
    {
      "name": "Northwind",
      "value": 18400
    },
    {
      "name": "Globex",
      "value": 9600
    }
  ]
}"#;
const SEARCH_RESULT: &str = r#"{
  "results": [
    {
      "title": "HubSpot Sales Hub pricing",
      "url": "https://www.hubspot.com/pricing/sales",
      "price_per_seat": 90
    },
    {
      "title": "Pipedrive plans and pricing",
      "url": "https://www.pipedrive.com/en/pricing",
      "price_per_seat": 49
    },
    {
      "title": "Attio pricing",
      "url": "https://attio.com/pricing",
      "price_per_seat": 59
    },
    {
      "title": "Salesforce Starter Suite",
      "url": "https://www.salesforce.com/sales/pricing",
      "price_per_seat": 25
    },
    {
      "title": "Close CRM pricing",
      "url": "https://www.close.com/pricing",
      "price_per_seat": 49
    }
  ],
  "total": 5,
  "cached": false
}"#;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum CallId {
    Search,
    Fetch,
    Deals,
}

const CALLS: [CallId; 3] = [CallId::Search, CallId::Fetch, CallId::Deals];

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Phase {
    Running,
    Success,
    Error,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Pane {
    Args,
    Result,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Tok {
    Key,
    Str,
    Num,
    Lit,
    Mark,
}

#[derive(Clone, Copy)]
struct Slide {
    from: f32,
    to: f32,
    at: f32,
}

impl Slide {
    fn settled(value: f32) -> Self {
        Self {
            from: value,
            to: value,
            at: -10_000.,
        }
    }
}

pub(super) struct ToolCallCardState {
    pub(super) auto: bool,
    clock: f32,
    motion: f32,
    group: Slide,
    group_held: bool,
    cards: [Slide; 3],
    card_held: [bool; 3],
    show_all: [bool; 3],
    show_at: [f32; 3],
    copied: [Option<(Pane, f32)>; 3],
    status_at: [f32; 3],
    last_phase: [Phase; 3],
    appear_at: [f32; 3],
    was_on: [bool; 3],
    title_at: f32,
    title_busy: bool,
}

impl ToolCallCardState {
    pub(super) fn new() -> Self {
        Self {
            auto: true,
            clock: 0.,
            motion: 0.,
            group: Slide::settled(1.),
            group_held: false,
            cards: [Slide::settled(0.); 3],
            card_held: [false; 3],
            show_all: [false; 3],
            show_at: [-10_000.; 3],
            copied: [None; 3],
            status_at: [0.; 3],
            last_phase: [Phase::Running; 3],
            appear_at: [0.; 3],
            was_on: [true, false, false],
            title_at: 0.,
            title_busy: true,
        }
    }

    pub(super) fn tick(&mut self) {
        self.motion += TICK;
        if self.auto {
            self.clock += TICK;
            if self.clock >= RESTART {
                self.restart();
            }
        }
        self.follow();
    }

    fn restart(&mut self) {
        self.clock = 0.;
        self.group = Slide {
            from: 0.,
            to: 1.,
            at: self.motion,
        };
        self.group_held = false;
        self.cards = [Slide::settled(0.); 3];
        self.card_held = [false; 3];
        self.show_all = [false; 3];
        self.show_at = [self.motion - 10_000.; 3];
        self.copied = [None; 3];
        self.was_on = [true, false, false];
        self.title_busy = false;
    }

    fn follow(&mut self) {
        let step = step_of(self.clock);
        let now = self.motion;
        if !self.group_held {
            aim_if(
                &mut self.group,
                if self.clock < MARKS[6] { 1. } else { 0. },
                now,
            );
        }
        for (i, id) in CALLS.iter().enumerate() {
            let visible = on_stage(*id, step);
            if !visible {
                self.was_on[i] = false;
                continue;
            }
            let phase = phase(*id, step);
            if !self.was_on[i] {
                self.was_on[i] = true;
                self.appear_at[i] = now;
                self.status_at[i] = now;
                self.last_phase[i] = phase;
            } else if phase != self.last_phase[i] {
                self.last_phase[i] = phase;
                self.status_at[i] = now;
            }
            if !self.card_held[i] {
                let open = *id == CallId::Fetch && phase == Phase::Error;
                aim_if(&mut self.cards[i], if open { 1. } else { 0. }, now);
            }
        }
        let live = busy(step);
        if live != self.title_busy {
            self.title_busy = live;
            self.title_at = now;
        }
    }

    fn toggle_group(&mut self) {
        self.auto = false;
        self.group_held = true;
        let next = if self.group.to < 0.5 { 1. } else { 0. };
        aim(&mut self.group, next, self.motion);
    }

    fn toggle_card(&mut self, index: usize) {
        self.auto = false;
        self.card_held[index] = true;
        let next = if self.cards[index].to < 0.5 { 1. } else { 0. };
        aim(&mut self.cards[index], next, self.motion);
    }

    fn retry(&mut self) {
        self.auto = false;
        if self.clock < RETRY_AT {
            self.clock = RETRY_AT;
        }
        self.follow();
    }

    fn copy_pane(&mut self, index: usize, pane: Pane) {
        self.auto = false;
        self.copied[index] = Some((pane, self.motion));
    }

    fn toggle_more(&mut self, index: usize) {
        self.auto = false;
        self.show_all[index] = !self.show_all[index];
        self.show_at[index] = self.motion;
    }
}

fn aim(slide: &mut Slide, target: f32, now: f32) {
    slide.from = slide_at(slide, now, BODY_MS, mark::ease);
    slide.to = target;
    slide.at = now;
}

fn aim_if(slide: &mut Slide, target: f32, now: f32) {
    if (slide.to - target).abs() > 0.5 {
        aim(slide, target, now);
    }
}

fn slide_at(slide: &Slide, now: f32, dur: f32, curve: fn(f32) -> f32) -> f32 {
    let t = if dur <= 0. {
        1.
    } else {
        ((now - slide.at) / dur).clamp(0., 1.)
    };
    slide.from + (slide.to - slide.from) * curve(t)
}

fn step_of(clock: f32) -> u8 {
    let mut step = 0u8;
    for (index, at) in MARKS.iter().enumerate().skip(1) {
        if clock >= *at {
            step = index as u8;
        }
    }
    step
}

fn on_stage(id: CallId, step: u8) -> bool {
    match id {
        CallId::Search => true,
        CallId::Fetch => step >= 1,
        CallId::Deals => step >= 4,
    }
}

fn phase(id: CallId, step: u8) -> Phase {
    match id {
        CallId::Search => {
            if step >= 1 {
                Phase::Success
            } else {
                Phase::Running
            }
        }
        CallId::Fetch => {
            if step == 2 {
                Phase::Error
            } else if step >= 4 {
                Phase::Success
            } else {
                Phase::Running
            }
        }
        CallId::Deals => {
            if step >= 5 {
                Phase::Success
            } else {
                Phase::Running
            }
        }
    }
}

fn busy(step: u8) -> bool {
    CALLS
        .iter()
        .any(|id| on_stage(*id, step) && phase(*id, step) == Phase::Running)
}

fn visible_count(step: u8) -> usize {
    CALLS.iter().filter(|id| on_stage(**id, step)).count()
}

fn tool_name(id: CallId) -> &'static str {
    match id {
        CallId::Search => "search_web",
        CallId::Fetch => "fetch_page",
        CallId::Deals => "crm.list_deals",
    }
}

fn summary_of(id: CallId, step: u8) -> &'static str {
    match id {
        CallId::Search => {
            if step >= 1 {
                "Searched the web for 'CRM pricing 2026'"
            } else {
                "Searching the web for 'CRM pricing 2026'"
            }
        }
        CallId::Fetch => {
            if step >= 4 {
                "Read hubspot.com/pricing"
            } else {
                "Reading hubspot.com/pricing"
            }
        }
        CallId::Deals => {
            if step >= 5 {
                "Found 4 open deals in negotiation"
            } else {
                "Looking up open deals"
            }
        }
    }
}

fn args_of(id: CallId) -> &'static str {
    match id {
        CallId::Search => SEARCH_ARGS,
        CallId::Fetch => FETCH_ARGS,
        CallId::Deals => DEALS_ARGS,
    }
}

fn result_of(id: CallId, step: u8) -> Option<&'static str> {
    match id {
        CallId::Search if step >= 1 => Some(SEARCH_RESULT),
        CallId::Fetch if step >= 4 => Some(FETCH_RESULT),
        CallId::Deals if step >= 5 => Some(DEALS_RESULT),
        _ => None,
    }
}

fn format_ms(ms: u32, live: bool) -> String {
    if !live && ms < 1_000 {
        return format!("{}ms", ms.max(1));
    }
    if ms < 60_000 {
        let tenths = ms / 100;
        return format!("{}.{}s", tenths / 10, tenths % 10);
    }
    let secs = ms / 1_000;
    if secs < 3_600 {
        return format!("{}m {:02}s", secs / 60, secs % 60);
    }
    let hours = secs / 3_600;
    if hours < 24 {
        return format!("{hours}h {:02}m", (secs / 60) % 60);
    }
    format!("{}d {}h", hours / 24, hours % 24)
}

fn card_ms(id: CallId, clock: f32) -> (u32, bool) {
    let step = step_of(clock);
    match id {
        CallId::Search => {
            if step == 0 {
                (clock.round() as u32, true)
            } else {
                (1_500, false)
            }
        }
        CallId::Fetch => {
            if step < 2 {
                ((clock - 1_500.).max(0.).round() as u32, true)
            } else if step == 2 {
                (1_200, false)
            } else if step == 3 {
                ((clock - 4_300.).max(0.).round() as u32, true)
            } else {
                (1_100, false)
            }
        }
        CallId::Deals => {
            if step < 5 {
                ((clock - 5_400.).max(0.).round() as u32, true)
            } else {
                (1_300, false)
            }
        }
    }
}

fn group_ms(clock: f32) -> (u32, bool) {
    if clock < 2_700. {
        (clock.round() as u32, true)
    } else if clock < 4_300. {
        (2_700, false)
    } else if clock < 6_700. {
        ((2_700. + (clock - 4_300.)).round() as u32, true)
    } else {
        (5_100, false)
    }
}

fn used_label(step: u8) -> String {
    let count = visible_count(step);
    let word = if count == 1 { "tool" } else { "tools" };
    format!("Used {count} {word}")
}

fn failed_count(step: u8) -> u8 {
    if on_stage(CallId::Fetch, step) && phase(CallId::Fetch, step) == Phase::Error {
        1
    } else {
        0
    }
}

fn code_cols(clean: bool) -> usize {
    let inner = if clean {
        WIDTH - 28. - 24.
    } else {
        WIDTH - 24. - 24.
    };
    (inner / 7.2).floor().max(8.) as usize
}

fn wrapped_lines(text: &str, cols: usize) -> f32 {
    let mut lines = 0.;
    for line in text.split('\n') {
        let len = line.chars().count().max(1);
        lines += ((len + cols - 1) / cols).max(1) as f32;
    }
    lines
}

fn code_natural(text: &str, clean: bool) -> f32 {
    let line = if clean { 20. } else { 19.2 };
    wrapped_lines(text, code_cols(clean)) * line + 20.
}

struct CodeBox {
    height: f32,
    capped: bool,
    fade: f32,
    scroll: bool,
}

fn code_box(text: &str, clean: bool, show: bool, at: f32, now: f32) -> CodeBox {
    let natural = code_natural(text, clean);
    let capped = natural > CAP + CAP_SLACK;
    if !capped {
        return CodeBox {
            height: natural,
            capped: false,
            fade: 0.,
            scroll: false,
        };
    }
    let full = natural.min(OPEN_MAX);
    let t = mark::ease(((now - at) / CODE_MS).clamp(0., 1.));
    let height = if show {
        CAP + (full - CAP) * t
    } else {
        full + (CAP - full) * t
    };
    let span = (full - CAP).max(1.);
    let opened = ((height - CAP) / span).clamp(0., 1.);
    CodeBox {
        height,
        capped: true,
        fade: 1. - opened,
        scroll: show && t > 0.98 && natural > OPEN_MAX,
    }
}

fn section_height(text: &str, clean: bool, show: bool, at: f32, now: f32) -> f32 {
    let head = if clean { 28. } else { 24. };
    let more = if clean { 20. } else { 21.5 };
    let box_h = code_box(text, clean, show, at, now);
    let mut height = head + 6. + box_h.height;
    if box_h.capped {
        height += 6. + more;
    }
    height
}

fn error_line(clean: bool) -> f32 {
    if clean { 20. } else { 18.85 }
}

fn error_panel(clean: bool) -> f32 {
    let pad = if clean { 16. } else { 18. };
    // The demo sentence wraps to two lines in the 420px card.
    pad + error_line(clean) * 2.
}

fn body_height(id: CallId, step: u8, show: bool, at: f32, now: f32, clean: bool) -> f32 {
    let gap = if clean { 14. } else { 12. };
    let mut parts = Vec::new();
    if phase(id, step) == Phase::Error {
        parts.push(error_panel(clean));
    }
    parts.push(section_height(args_of(id), clean, false, -10_000., now));
    if let Some(result) = result_of(id, step) {
        parts.push(section_height(result, clean, show, at, now));
    } else if phase(id, step) == Phase::Running {
        let pending = if clean { 16. } else { 17.5 };
        let head = if clean { 28. } else { 24. };
        parts.push(head + 6. + pending);
    }
    let mut height = 12. + if clean { 14.5 } else { 13. };
    for (index, part) in parts.iter().enumerate() {
        if index > 0 {
            height += gap;
        }
        height += part;
    }
    height
}

fn list_height(state: &ToolCallCardState, clean: bool) -> f32 {
    let step = step_of(state.clock);
    let mut height = if clean { 8. } else { 8. };
    let mut seen = 0;
    for (index, id) in CALLS.iter().enumerate() {
        if !on_stage(*id, step) {
            continue;
        }
        if seen > 0 {
            height += 8.;
        }
        let open = slide_at(&state.cards[index], state.motion, BODY_MS, mark::ease).clamp(0., 1.);
        let full = body_height(
            *id,
            step,
            state.show_all[index],
            state.show_at[index],
            state.motion,
            clean,
        );
        height += 44. + full * open;
        seen += 1;
    }
    height
}

fn tokens(text: &str) -> Vec<(Tok, String)> {
    let bytes = text.as_bytes();
    let mut i = 0;
    let mut out = Vec::new();
    while i < bytes.len() {
        if let Some(end) = take_string(bytes, i) {
            let kind = if colon_after(bytes, end) {
                Tok::Key
            } else {
                Tok::Str
            };
            out.push((kind, text[i..end].to_string()));
            i = end;
            continue;
        }
        if word_edge(bytes, i) {
            if let Some(end) = take_lit(bytes, i) {
                out.push((Tok::Lit, text[i..end].to_string()));
                i = end;
                continue;
            }
            if let Some(end) = take_num(bytes, i) {
                out.push((Tok::Num, text[i..end].to_string()));
                i = end;
                continue;
            }
        }
        let start = i;
        i += 1;
        while i < bytes.len() && take_string(bytes, i).is_none() && !token_here(bytes, i) {
            i += 1;
        }
        out.push((Tok::Mark, text[start..i].to_string()));
    }
    out
}

fn token_here(bytes: &[u8], i: usize) -> bool {
    word_edge(bytes, i) && (take_lit(bytes, i).is_some() || take_num(bytes, i).is_some())
}

fn word_edge(bytes: &[u8], i: usize) -> bool {
    i == 0 || !is_word(bytes[i - 1])
}

fn is_word(byte: u8) -> bool {
    byte.is_ascii_alphanumeric() || byte == b'_'
}

fn take_string(bytes: &[u8], i: usize) -> Option<usize> {
    if i >= bytes.len() || bytes[i] != b'"' {
        return None;
    }
    let mut j = i + 1;
    while j < bytes.len() {
        if bytes[j] == b'\\' {
            j = j.saturating_add(2);
            continue;
        }
        if bytes[j] == b'"' {
            return Some(j + 1);
        }
        j += 1;
    }
    None
}

fn colon_after(bytes: &[u8], mut i: usize) -> bool {
    while i < bytes.len() && (bytes[i] == b' ' || bytes[i] == b'\t') {
        i += 1;
    }
    i < bytes.len() && bytes[i] == b':'
}

fn take_lit(bytes: &[u8], i: usize) -> Option<usize> {
    for word in [b"true".as_slice(), b"false".as_slice(), b"null".as_slice()] {
        if bytes[i..].starts_with(word) {
            let end = i + word.len();
            if end == bytes.len() || !is_word(bytes[end]) {
                return Some(end);
            }
        }
    }
    None
}

fn take_num(bytes: &[u8], i: usize) -> Option<usize> {
    let mut j = i;
    if bytes.get(j) == Some(&b'-') {
        j += 1;
    }
    let digits = j;
    while j < bytes.len() && bytes[j].is_ascii_digit() {
        j += 1;
    }
    if j == digits {
        return None;
    }
    if j < bytes.len() && bytes[j] == b'.' {
        j += 1;
        let frac = j;
        while j < bytes.len() && bytes[j].is_ascii_digit() {
            j += 1;
        }
        if j == frac {
            return None;
        }
    }
    if j < bytes.len() && (bytes[j] == b'e' || bytes[j] == b'E') {
        let mark = j;
        j += 1;
        if j < bytes.len() && (bytes[j] == b'+' || bytes[j] == b'-') {
            j += 1;
        }
        let exp = j;
        while j < bytes.len() && bytes[j].is_ascii_digit() {
            j += 1;
        }
        if j == exp {
            j = mark;
        }
    }
    Some(j)
}

fn copied_pane(state: &ToolCallCardState, index: usize) -> Option<Pane> {
    let (pane, at) = state.copied[index]?;
    if state.motion - at < COPY_FOR {
        Some(pane)
    } else {
        None
    }
}

fn open_amount(slide: &Slide, now: f32) -> f32 {
    slide_at(slide, now, BODY_MS, mark::ease).clamp(0., 1.)
}

fn fade_amount(slide: &Slide, now: f32) -> f32 {
    slide_at(slide, now, FADE_MS, mark::ease_css).clamp(0., 1.)
}

fn chevron_amount(slide: &Slide, now: f32) -> f32 {
    slide_at(slide, now, CHEVRON_MS, mark::ease).clamp(0., 1.)
}

fn pop_amount(at: f32, now: f32) -> f32 {
    mark::ease(((now - at) / POP_MS).clamp(0., 1.))
}

fn enter_amount(at: f32, now: f32) -> f32 {
    mark::ease(((now - at) / ENTER_MS).clamp(0., 1.))
}

#[cfg(test)]
mod checks {
    use super::{
        args_of, busy, card_ms, code_box, failed_count, format_ms, group_ms, phase, result_of,
        step_of, summary_of, tokens, used_label, CallId, Phase, Tok, ToolCallCardState,
    };

    fn at(ms: f32) -> ToolCallCardState {
        let mut state = ToolCallCardState::new();
        let steps = (ms / 50.) as i32;
        for _ in 0..steps {
            state.tick();
        }
        state
    }

    #[test]
    fn steps_land_on_the_demo_marks() {
        assert_eq!(step_of(0.), 0);
        assert_eq!(step_of(1_499.), 0);
        assert_eq!(step_of(1_500.), 1);
        assert_eq!(step_of(2_699.), 1);
        assert_eq!(step_of(2_700.), 2);
        assert_eq!(step_of(4_299.), 2);
        assert_eq!(step_of(4_300.), 3);
        assert_eq!(step_of(5_399.), 3);
        assert_eq!(step_of(5_400.), 4);
        assert_eq!(step_of(6_699.), 4);
        assert_eq!(step_of(6_700.), 5);
        assert_eq!(step_of(7_999.), 5);
        assert_eq!(step_of(8_000.), 6);
    }

    #[test]
    fn statuses_and_copy_follow_the_script() {
        assert_eq!(phase(CallId::Search, 0), Phase::Running);
        assert_eq!(
            summary_of(CallId::Search, 0),
            "Searching the web for 'CRM pricing 2026'"
        );
        assert_eq!(phase(CallId::Search, 1), Phase::Success);
        assert_eq!(
            summary_of(CallId::Search, 1),
            "Searched the web for 'CRM pricing 2026'"
        );
        assert_eq!(phase(CallId::Fetch, 1), Phase::Running);
        assert_eq!(summary_of(CallId::Fetch, 2), "Reading hubspot.com/pricing");
        assert_eq!(phase(CallId::Fetch, 2), Phase::Error);
        assert_eq!(phase(CallId::Fetch, 3), Phase::Running);
        assert_eq!(phase(CallId::Fetch, 4), Phase::Success);
        assert_eq!(summary_of(CallId::Fetch, 4), "Read hubspot.com/pricing");
        assert_eq!(phase(CallId::Deals, 4), Phase::Running);
        assert_eq!(summary_of(CallId::Deals, 4), "Looking up open deals");
        assert_eq!(phase(CallId::Deals, 5), Phase::Success);
        assert_eq!(
            summary_of(CallId::Deals, 5),
            "Found 4 open deals in negotiation"
        );
        assert!(busy(0) && busy(1) && !busy(2) && busy(3) && busy(4) && !busy(5));
        assert_eq!(failed_count(2), 1);
        assert_eq!(failed_count(5), 0);
        assert_eq!(used_label(2), "Used 2 tools");
        assert_eq!(used_label(5), "Used 3 tools");
        assert!(result_of(CallId::Search, 0).is_none());
        assert!(result_of(CallId::Search, 1)
            .unwrap()
            .contains("HubSpot Sales Hub pricing"));
        assert!(args_of(CallId::Fetch).contains("timeout_ms"));
    }

    #[test]
    fn stopwatch_matches_the_running_stretches() {
        assert_eq!(format_ms(0, true), "0.0s");
        assert_eq!(format_ms(1_490, true), "1.4s");
        assert_eq!(format_ms(1_500, false), "1.5s");
        assert_eq!(format_ms(380, false), "380ms");
        assert_eq!(format_ms(125_000, false), "2m 05s");
        assert_eq!(card_ms(CallId::Search, 1_450.), (1_450, true));
        assert_eq!(card_ms(CallId::Search, 1_500.), (1_500, false));
        assert_eq!(card_ms(CallId::Fetch, 2_700.), (1_200, false));
        assert_eq!(card_ms(CallId::Fetch, 4_300.), (0, true));
        assert_eq!(card_ms(CallId::Fetch, 5_400.), (1_100, false));
        assert_eq!(card_ms(CallId::Deals, 6_700.), (1_300, false));
        assert_eq!(group_ms(0.), (0, true));
        assert_eq!(group_ms(2_700.), (2_700, false));
        assert_eq!(group_ms(4_300.), (2_700, true));
        assert_eq!(group_ms(6_700.), (5_100, false));
        assert_eq!(format_ms(group_ms(6_700.).0, false), "5.1s");
        assert_eq!(format_ms(group_ms(2_700.).0, false), "2.7s");
    }

    #[test]
    fn error_opens_then_retry_closes_and_a_click_freezes() {
        let mut state = at(2_700.);
        assert_eq!(state.clock, 2_700.);
        assert!(state.cards[1].to > 0.5);
        assert!(state.group.to > 0.5);
        state.retry();
        assert!(!state.auto);
        assert_eq!(state.clock, 4_300.);
        assert_eq!(phase(CallId::Fetch, step_of(state.clock)), Phase::Running);
        assert!(state.cards[1].to < 0.5);
        let clock = state.clock;
        let motion = state.motion;
        state.tick();
        assert_eq!(state.clock, clock);
        assert_eq!(state.motion, motion + 50.);
    }

    #[test]
    fn the_group_folds_at_eight_seconds_and_the_run_restarts() {
        let mut state = at(8_000.);
        assert!(state.group.to < 0.5);
        assert!(state.auto);
        let state = at(11_500.);
        assert_eq!(state.clock, 0.);
        assert!(state.group.to > 0.5);
        assert_eq!(step_of(state.clock), 0);
        let mut state = at(1_000.);
        state.toggle_group();
        assert!(!state.auto);
        let clock = state.clock;
        state.tick();
        assert_eq!(state.clock, clock);
        assert!(state.group.to < 0.5);
    }

    #[test]
    fn search_result_is_capped_and_keys_are_highlighted() {
        let result = result_of(CallId::Search, 1).unwrap();
        let collapsed = code_box(result, false, false, -10_000., 0.);
        assert!(collapsed.capped);
        assert!((collapsed.height - 220.).abs() < 0.1);
        let deals = result_of(CallId::Deals, 5).unwrap();
        assert!(code_box(deals, true, false, -10_000., 0.).capped);
        assert!(!code_box(args_of(CallId::Search), false, false, -10_000., 0.).capped);
        let painted: Vec<_> = tokens("{\n  \"query\": \"CRM\",\n  \"n\": 5,\n  \"ok\": true\n}")
            .into_iter()
            .filter(|(kind, _)| *kind != Tok::Mark)
            .collect();
        assert_eq!(painted[0], (Tok::Key, "\"query\"".to_string()));
        assert_eq!(painted[1], (Tok::Str, "\"CRM\"".to_string()));
        assert_eq!(painted[2], (Tok::Key, "\"n\"".to_string()));
        assert_eq!(painted[3], (Tok::Num, "5".to_string()));
        assert_eq!(painted[4], (Tok::Key, "\"ok\"".to_string()));
        assert_eq!(painted[5], (Tok::Lit, "true".to_string()));
    }
}
