//! Script and presentation motion for the Tool Call Card demo.

use crate::components::tool_call_card::{
    ToolCall, ToolCallError, ToolCallEvent, ToolCallIcon, ToolCallLabels, ToolCallMotion,
    ToolCallPane, ToolCallSection, ToolCallSnapshot, ToolCallStatus, ease, ease_css,
};

#[cfg(test)]
mod tests;

const TICK: f32 = 50.;
const MARKS: [f32; 7] = [0., 1_500., 2_700., 4_300., 5_400., 6_700., 8_000.];
const RESTART: f32 = 11_500.;
const RETRY_AT: f32 = 4_300.;
const BODY_MS: f32 = 380.;
const FADE_MS: f32 = 240.;
const CHEVRON_MS: f32 = 360.;
const POP_MS: f32 = 420.;
const ENTER_MS: f32 = 360.;
const COPY_FOR: f32 = 1_400.;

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

impl CallId {
    fn key(self) -> &'static str {
        match self {
            Self::Search => "0",
            Self::Fetch => "1",
            Self::Deals => "2",
        }
    }

    fn icon(self) -> ToolCallIcon {
        match self {
            Self::Search => ToolCallIcon::Search,
            Self::Fetch => ToolCallIcon::Page,
            Self::Deals => ToolCallIcon::Deals,
        }
    }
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

pub(crate) struct ToolCallCardState {
    auto: bool,
    clock: f32,
    motion: f32,
    group: Slide,
    group_held: bool,
    cards: [Slide; 3],
    card_held: [bool; 3],
    show_all: [[bool; 2]; 3],
    show_at: [[f32; 2]; 3],
    copied: [Option<(ToolCallPane, f32)>; 3],
    status_at: [f32; 3],
    last_phase: [ToolCallStatus; 3],
    appear_at: [f32; 3],
    was_on: [bool; 3],
    title_at: f32,
    title_busy: bool,
}

impl ToolCallCardState {
    pub(crate) fn new() -> Self {
        Self {
            auto: true,
            clock: 0.,
            motion: 0.,
            group: Slide::settled(1.),
            group_held: false,
            cards: [Slide::settled(0.); 3],
            card_held: [false; 3],
            show_all: [[false; 2]; 3],
            show_at: [[-10_000.; 2]; 3],
            copied: [None; 3],
            status_at: [0.; 3],
            last_phase: [ToolCallStatus::Running; 3],
            appear_at: [0.; 3],
            was_on: [true, false, false],
            title_at: 0.,
            title_busy: true,
        }
    }

    pub(crate) fn snapshot(&self) -> ToolCallSnapshot {
        let step = step_of(self.clock);
        let (elapsed, live) = group_ms(self.clock);
        let failures = failed_count(step);
        ToolCallSnapshot {
            calls: CALLS
                .iter()
                .copied()
                .enumerate()
                .filter(|(_, call)| on_stage(*call, step))
                .map(|(index, call)| {
                    let status = phase(call, step);
                    ToolCall {
                        id: call.key().into(),
                        icon: call.icon(),
                        name: tool_name(call).into(),
                        summary: summary_of(call, step).into(),
                        status,
                        elapsed_ms: Some(card_ms(call, self.clock).0),
                        arguments: Some(self.section(index, ToolCallPane::Args, args_of(call))),
                        result: result_of(call, step)
                            .map(|result| self.section(index, ToolCallPane::Result, result)),
                        error: (status == ToolCallStatus::Error).then(|| ToolCallError {
                            message: ERROR_TEXT.into(),
                            can_retry: true,
                        }),
                        motion: sample_motion(&self.cards[index], self.motion),
                        appear: pop_amount(self.appear_at[index], self.motion),
                        status_enter: enter_amount(self.status_at[index], self.motion),
                        status_age_ms: self.motion - self.status_at[index],
                    }
                })
                .collect(),
            motion: sample_motion(&self.group, self.motion),
            motion_ms: self.motion,
            title_enter: enter_amount(self.title_at, self.motion),
            elapsed_ms: Some(elapsed),
            elapsed_live: live,
            labels: ToolCallLabels {
                using: USING.into(),
                used: used_label(step).into(),
                failures: (failures > 0).then(|| format!("{failures} failed").into()),
                failed: "Failed".into(),
                arguments: "Arguments".into(),
                result: "Result".into(),
                waiting: WAITING.into(),
                retry: "Retry".into(),
                show_all: "Show all".into(),
                show_less: "Show less".into(),
            },
        }
    }

    pub(crate) fn apply(&mut self, event: &ToolCallEvent) {
        let id = match event {
            ToolCallEvent::ToggleGroup => {
                self.toggle_group();
                return;
            }
            ToolCallEvent::ToggleCall(id)
            | ToolCallEvent::Retry(id)
            | ToolCallEvent::Copy { id, .. }
            | ToolCallEvent::ToggleMore { id, .. } => id,
        };
        let Some(index) = CALLS.iter().position(|call| call.key() == id.as_ref()) else {
            return;
        };
        match event {
            ToolCallEvent::ToggleGroup => {}
            ToolCallEvent::ToggleCall(_) => self.toggle_card(index),
            ToolCallEvent::Retry(_) => self.retry(),
            ToolCallEvent::Copy { pane, .. } => self.copy_pane(index, *pane),
            ToolCallEvent::ToggleMore { pane, .. } => self.toggle_more(index, *pane),
        }
    }

    fn section(&self, index: usize, pane: ToolCallPane, text: &'static str) -> ToolCallSection {
        let pane_index = pane_index(pane);
        let copied_age_ms = self.copied[index].and_then(|(copied, at)| {
            let age = self.motion - at;
            (copied == pane && age < COPY_FOR).then_some(age)
        });
        ToolCallSection {
            text: text.into(),
            expanded: self.show_all[index][pane_index],
            expansion_age_ms: self.motion - self.show_at[index][pane_index],
            copied_age_ms,
        }
    }

    pub(crate) fn tick(&mut self) {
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
        self.show_all = [[false; 2]; 3];
        self.show_at = [[self.motion - 10_000.; 2]; 3];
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
                let open = *id == CallId::Fetch && phase == ToolCallStatus::Error;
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

    fn copy_pane(&mut self, index: usize, pane: ToolCallPane) {
        self.auto = false;
        self.copied[index] = Some((pane, self.motion));
    }

    fn toggle_more(&mut self, index: usize, pane: ToolCallPane) {
        self.auto = false;
        let pane_index = pane_index(pane);
        self.show_all[index][pane_index] = !self.show_all[index][pane_index];
        self.show_at[index][pane_index] = self.motion;
    }
}

fn aim(slide: &mut Slide, target: f32, now: f32) {
    slide.from = slide_at(slide, now, BODY_MS, ease);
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

fn phase(id: CallId, step: u8) -> ToolCallStatus {
    match id {
        CallId::Search => {
            if step >= 1 {
                ToolCallStatus::Success
            } else {
                ToolCallStatus::Running
            }
        }
        CallId::Fetch => {
            if step == 2 {
                ToolCallStatus::Error
            } else if step >= 4 {
                ToolCallStatus::Success
            } else {
                ToolCallStatus::Running
            }
        }
        CallId::Deals => {
            if step >= 5 {
                ToolCallStatus::Success
            } else {
                ToolCallStatus::Running
            }
        }
    }
}

fn busy(step: u8) -> bool {
    CALLS
        .iter()
        .any(|id| on_stage(*id, step) && phase(*id, step) == ToolCallStatus::Running)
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
    if on_stage(CallId::Fetch, step) && phase(CallId::Fetch, step) == ToolCallStatus::Error {
        1
    } else {
        0
    }
}

fn open_amount(slide: &Slide, now: f32) -> f32 {
    slide_at(slide, now, BODY_MS, ease).clamp(0., 1.)
}

fn fade_amount(slide: &Slide, now: f32) -> f32 {
    slide_at(slide, now, FADE_MS, ease_css).clamp(0., 1.)
}

fn chevron_amount(slide: &Slide, now: f32) -> f32 {
    slide_at(slide, now, CHEVRON_MS, ease).clamp(0., 1.)
}

fn pop_amount(at: f32, now: f32) -> f32 {
    ease(((now - at) / POP_MS).clamp(0., 1.))
}

fn enter_amount(at: f32, now: f32) -> f32 {
    ease(((now - at) / ENTER_MS).clamp(0., 1.))
}

fn pane_index(pane: ToolCallPane) -> usize {
    match pane {
        ToolCallPane::Args => 0,
        ToolCallPane::Result => 1,
    }
}

fn sample_motion(slide: &Slide, now: f32) -> ToolCallMotion {
    ToolCallMotion {
        open: open_amount(slide, now),
        fade: fade_amount(slide, now),
        chevron: chevron_amount(slide, now),
    }
}
