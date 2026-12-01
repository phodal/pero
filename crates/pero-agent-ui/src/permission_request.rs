//! Permission Request preview.
//!
//! The demo clock matches the affectUI script. Each ask lives 4.7s: at 1.5s
//! the scope moves to the scripted choice when that choice is not "once", at
//! 2.9s the scripted decision lands, and at 4.7s the next ask appears under
//! the previous one. A timed allow runs the shown clock at 600× until it
//! expires, including after a click stops the script.

#[path = "permission_request_mark.rs"]
mod mark;
#[path = "permission_request_view.rs"]
mod view;

pub(super) use view::permission_request_view;

use std::time::{SystemTime, UNIX_EPOCH};

use mark::{Logo, RowIcon, Tool};

const STEP: i64 = 50;
const SPEED: i64 = 600;
const MINUTE: i64 = 60_000;
const HOUR: i64 = 60 * MINUTE;
const DAY_MIN: i64 = 1440;
const GRANT_MINUTES: i64 = 60;
const SCOPE_AT: u32 = 1_500;
const DECIDE_AT: u32 = 2_900;
const NEXT_AT: u32 = 4_700;
const PREVIEW_LIMIT: usize = 3;

pub(crate) const DESTRUCTIVE_HINT: &str = "Destructive actions can't be allowed for always";

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Scope {
    Once,
    Timed,
    Always,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Risk {
    Risky,
    Destructive,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct Decision {
    pub allow: bool,
    pub scope: Scope,
    pub at: i64,
    pub until: Option<i64>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Meta {
    None,
    Text(&'static str),
    Diff { add: u16, del: u16 },
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct Row {
    pub label: &'static str,
    pub meta: Meta,
    pub icon: RowIcon,
}

pub(crate) struct Ask {
    pub name: &'static str,
    pub model: &'static str,
    pub action: &'static str,
    pub target: &'static str,
    pub risk: Risk,
    pub reason: &'static str,
    pub title: &'static str,
    pub avatar: Logo,
    pub tool: Tool,
    pub rows: &'static [Row],
    pub extra: u16,
    pub play_scope: Scope,
    pub play_allow: bool,
}

const CODER_ROWS: [Row; 3] = [
    Row { label: "src/checkout/cart.ts", meta: Meta::Diff { add: 12, del: 4 }, icon: RowIcon::File },
    Row { label: "tests/checkout.spec.ts", meta: Meta::Diff { add: 31, del: 2 }, icon: RowIcon::File },
    Row { label: "Deploys to production after the merge", meta: Meta::None, icon: RowIcon::Rocket },
];

const SALES_ROWS: [Row; 3] = [
    Row { label: "anna.berg@northwind.com", meta: Meta::Text("Trial ends Fri"), icon: RowIcon::Person },
    Row { label: "j.chen@lumen.io", meta: Meta::Text("Trial ends Sat"), icon: RowIcon::Person },
    Row { label: "maria@acme-retail.co", meta: Meta::Text("Trial ends Sat"), icon: RowIcon::Person },
];

const OPS_ROWS: [Row; 2] = [
    Row { label: "Order #4821 · Lena Fischer", meta: Meta::Text("$120.00"), icon: RowIcon::Receipt },
    Row { label: "Order #4822 · Tom Okafor", meta: Meta::Text("$120.00"), icon: RowIcon::Receipt },
];

const ASKS: [Ask; 3] = [
    Ask {
        name: "Coder",
        model: "GPT-6 Sol",
        action: "push to main",
        target: "acme/web",
        risk: Risk::Risky,
        reason: "The fix for the flaky checkout test passed review and all 214 checks.",
        title: "What will happen",
        avatar: Logo::OpenAi,
        tool: Tool::GitHub,
        rows: &CODER_ROWS,
        extra: 0,
        play_scope: Scope::Timed,
        play_allow: true,
    },
    Ask {
        name: "Sales agent",
        model: "Sonnet 5.5",
        action: "send 40 emails",
        target: "Gmail · to customers",
        risk: Risk::Risky,
        reason: "Follow-ups for everyone who started a trial last week and hasn't logged in since.",
        title: "Recipients",
        avatar: Logo::Claude,
        tool: Tool::Gmail,
        rows: &SALES_ROWS,
        extra: 37,
        play_scope: Scope::Once,
        play_allow: false,
    },
    Ask {
        name: "Ops agent",
        model: "Gemini 3.8 Flash",
        action: "refund $240",
        target: "Stripe · live mode",
        risk: Risk::Destructive,
        reason: "Two orders were charged twice after the checkout outage this morning.",
        title: "Refunds",
        avatar: Logo::Gemini,
        tool: Tool::Stripe,
        rows: &OPS_ROWS,
        extra: 0,
        play_scope: Scope::Once,
        play_allow: true,
    },
];

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct Run {
    pub id: u32,
    pub req: usize,
    pub scope: Scope,
    pub decision: Option<Decision>,
    pub open: bool,
    pub stamp: u32,
}

impl Run {
    fn fresh(id: u32, req: usize) -> Self {
        Self { id, req, scope: Scope::Once, decision: None, open: false, stamp: 0 }
    }
}

pub(super) struct PermissionRequestState {
    auto: bool,
    real: i64,
    shown: i64,
    runs: Vec<Run>,
    script_ms: u32,
    fired: u8,
}

impl PermissionRequestState {
    pub(super) fn new() -> Self {
        Self::at(wall_ms())
    }

    fn at(now: i64) -> Self {
        Self {
            auto: true,
            real: now,
            shown: now,
            runs: vec![Run::fresh(0, 0)],
            script_ms: 0,
            fired: 0,
        }
    }

    pub(super) fn tick(&mut self) {
        let speeding = self.runs.iter().any(|run| speeding(run, self.shown));
        self.real += STEP;
        self.shown += STEP * if speeding { SPEED } else { 1 };
        if !self.auto {
            return;
        }
        let Some(current) = self.runs.last() else { return };
        let id = current.id;
        let req = current.req;
        self.script_ms += STEP as u32;
        let ms = self.script_ms;
        let shown = self.shown;
        let ask = &ASKS[req];
        let play_scope = ask.play_scope;
        let play_allow = ask.play_allow;
        if ms >= SCOPE_AT && self.fired & 1 == 0 {
            self.fired |= 1;
            if play_scope != Scope::Once {
                if let Some(run) = self.runs.iter_mut().find(|run| run.id == id) {
                    run.scope = play_scope;
                }
            }
        }
        if ms >= DECIDE_AT && self.fired & 2 == 0 {
            self.fired |= 2;
            if let Some(run) = self.runs.iter_mut().find(|run| run.id == id) {
                run.scope = play_scope;
                run.decision = Some(Decision {
                    allow: play_allow,
                    scope: play_scope,
                    at: shown,
                    until: (play_scope == Scope::Timed).then_some(shown + HOUR),
                });
                run.stamp = run.stamp.wrapping_add(1);
            }
        }
        if ms >= NEXT_AT {
            let next = (req + 1) % ASKS.len();
            let next_id = id.wrapping_add(1);
            if next == 0 {
                self.shown = self.real;
                self.runs.clear();
            } else if let Some(last) = self.runs.pop() {
                self.runs.clear();
                self.runs.push(last);
            }
            self.runs.push(Run::fresh(next_id, next));
            self.script_ms = 0;
            self.fired = 0;
        }
    }

    pub(crate) fn halt(&mut self) {
        self.auto = false;
    }

    pub(crate) fn choose(&mut self, id: u32, scope: Scope) {
        self.auto = false;
        if let Some(run) = self.runs.iter_mut().find(|run| run.id == id) {
            let choices = choices(ASKS[run.req].risk);
            if choices.contains(&scope) {
                run.scope = scope;
            }
        }
    }

    pub(crate) fn allow(&mut self, id: u32) {
        self.decide(id, true);
    }

    pub(crate) fn deny(&mut self, id: u32) {
        self.decide(id, false);
    }

    fn decide(&mut self, id: u32, allow: bool) {
        self.auto = false;
        let shown = self.shown;
        let Some(index) = self.runs.iter().position(|run| run.id == id) else { return };
        let scope = shown_scope(self.runs[index].scope, ASKS[self.runs[index].req].risk);
        let run = &mut self.runs[index];
        run.scope = scope;
        run.decision = Some(Decision {
            allow,
            scope,
            at: shown,
            until: (allow && scope == Scope::Timed).then_some(shown + GRANT_MINUTES * MINUTE),
        });
        run.stamp = run.stamp.wrapping_add(1);
    }

    pub(crate) fn clear(&mut self, id: u32) {
        self.auto = false;
        if let Some(run) = self.runs.iter_mut().find(|run| run.id == id) {
            run.decision = None;
            run.stamp = run.stamp.wrapping_add(1);
        }
    }

    pub(crate) fn toggle_open(&mut self, id: u32) {
        self.auto = false;
        if let Some(run) = self.runs.iter_mut().find(|run| run.id == id) {
            run.open = !run.open;
        }
    }

    pub(crate) fn runs(&self) -> &[Run] {
        &self.runs
    }

    pub(crate) fn shown(&self) -> i64 {
        self.shown
    }
}

fn speeding(run: &Run, shown: i64) -> bool {
    matches!(
        run.decision,
        Some(Decision { allow: true, scope: Scope::Timed, until: Some(until), .. }) if until > shown
    )
}

pub(crate) fn ask(index: usize) -> &'static Ask {
    &ASKS[index]
}

pub(crate) fn choices(risk: Risk) -> &'static [Scope] {
    match risk {
        Risk::Destructive => &[Scope::Once, Scope::Timed],
        Risk::Risky => &[Scope::Once, Scope::Timed, Scope::Always],
    }
}

pub(crate) fn shown_scope(scope: Scope, risk: Risk) -> Scope {
    let choices = choices(risk);
    if choices.contains(&scope) { scope } else { choices[0] }
}

pub(crate) fn preview_total(ask: &Ask) -> usize {
    ask.rows.len() + ask.extra as usize
}

pub(crate) fn preview_limit() -> usize {
    PREVIEW_LIMIT
}

/// `p(minutes)` from the web script.
pub(crate) fn duration_text(minutes: i64) -> String {
    if minutes >= DAY_MIN && minutes % DAY_MIN == 0 {
        let days = minutes / DAY_MIN;
        format!("{days} day{}", if days == 1 { "" } else { "s" })
    } else if minutes % 60 == 0 {
        let hours = minutes / 60;
        format!("{hours} hour{}", if hours == 1 { "" } else { "s" })
    } else {
        format!("{minutes} min")
    }
}

pub(crate) fn scope_text(scope: Scope) -> String {
    match scope {
        Scope::Once => "Just once".to_string(),
        Scope::Timed => duration_text(GRANT_MINUTES),
        Scope::Always => "Always".to_string(),
    }
}

pub(crate) fn allow_text(scope: Scope) -> String {
    match scope {
        Scope::Once => "Allow once".to_string(),
        Scope::Timed => format!("Allow for {}", duration_text(GRANT_MINUTES)),
        Scope::Always => "Always allow".to_string(),
    }
}

/// `ee(ms)` from the web script. `ms` is the time still left.
pub(crate) fn remaining_text(ms: i64) -> String {
    let t = if ms <= 0 { 0 } else { (ms + MINUTE - 1) / MINUTE };
    if t >= DAY_MIN {
        let days = t / DAY_MIN;
        let hours = (t % DAY_MIN) / 60;
        if hours == 0 {
            format!("{days} d left")
        } else {
            format!("{days} d {hours} h left")
        }
    } else if t >= 60 {
        let hours = t / 60;
        let mins = t % 60;
        if mins == 0 {
            format!("{hours} h left")
        } else {
            format!("{hours} h {mins} min left")
        }
    } else {
        format!("{t} min left")
    }
}

#[derive(Clone, Copy, Debug)]
pub(crate) struct Civil {
    pub year: i32,
    pub month: u32,
    pub day: u32,
    pub hour: u32,
    pub min: u32,
    pub wday: u32,
}

const WEEKDAYS: [&str; 7] = ["Sun", "Mon", "Tue", "Wed", "Thu", "Fri", "Sat"];
const MONTHS: [&str; 12] = ["Jan", "Feb", "Mar", "Apr", "May", "Jun", "Jul", "Aug", "Sep", "Oct", "Nov", "Dec"];

pub(crate) fn clock_text(time: Civil) -> String {
    let (hour, suffix) = match time.hour {
        0 => (12, "AM"),
        1..=11 => (time.hour, "AM"),
        12 => (12, "PM"),
        hour => (hour - 12, "PM"),
    };
    format!("{hour:02}:{:02} {suffix}", time.min)
}

/// `f(timestamp, now)` from the web script, in the local civil time already resolved.
pub(crate) fn when_text(stamp: Civil, now: Civil, stamp_ms: i64, now_ms: i64) -> String {
    let time = clock_text(stamp);
    if stamp.year == now.year && stamp.month == now.month && stamp.day == now.day {
        return time;
    }
    let within = (stamp_ms - now_ms).abs() < 6 * DAY_MIN * MINUTE;
    if within {
        let day = WEEKDAYS.get(stamp.wday as usize).copied().unwrap_or("Day");
        format!("{day} {time}")
    } else {
        let month = MONTHS.get(stamp.month.saturating_sub(1) as usize).copied().unwrap_or("Jan");
        format!("{month} {} {time}", stamp.day)
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum VerdictKind {
    Allowed,
    Denied,
    Expired,
}

pub(crate) struct Verdict {
    pub kind: VerdictKind,
    pub head: String,
    pub note: String,
    pub button: &'static str,
    pub drain: Option<f32>,
}

pub(crate) fn describe(ask: &Ask, decision: Decision, now: i64, at: Civil, until_at: Option<Civil>, now_at: Civil) -> Verdict {
    let expired = decision.allow && decision.until.is_some_and(|until| now >= until);
    let kind = if expired {
        VerdictKind::Expired
    } else if decision.allow {
        VerdictKind::Allowed
    } else {
        VerdictKind::Denied
    };
    let window = decision.until.map(|until| until - decision.at).unwrap_or(0);
    let head = if expired {
        "Access expired".to_string()
    } else if decision.allow {
        match decision.scope {
            Scope::Once => "Allowed once".to_string(),
            Scope::Timed => {
                if window > 0 {
                    format!("Allowed for {}", duration_text(((window as f64) / MINUTE as f64).round() as i64))
                } else {
                    "Allowed".to_string()
                }
            }
            Scope::Always => "Always allowed".to_string(),
        }
    } else {
        "Denied".to_string()
    };
    let note = if expired {
        format!("{} will ask again", ask.name)
    } else if decision.allow {
        match decision.scope {
            Scope::Timed => match decision.until {
                None => "No end time given".to_string(),
                Some(until) => {
                    let when = until_at
                        .map(|civil| when_text(civil, now_at, until, now))
                        .unwrap_or_else(|| when_text(at, now_at, until, now));
                    format!("{} · until {when}", remaining_text(until - now))
                }
            },
            Scope::Once => format!("At {} · it won't carry over", when_text(at, now_at, decision.at, now)),
            Scope::Always => format!("{} won't ask for this again", ask.name),
        }
    } else {
        format!("{} was told and won't do it", ask.name)
    };
    let button = if decision.allow && !expired && decision.scope != Scope::Once {
        "Revoke"
    } else if expired {
        "Ask again"
    } else {
        "Change"
    };
    let drain = if decision.allow && !expired && decision.scope == Scope::Timed {
        decision.until.map(|until| {
            let span = (until - decision.at).max(1) as f32;
            ((until - now).clamp(0, until - decision.at) as f32) / span
        })
    } else {
        None
    };
    Verdict { kind, head, note, button, drain }
}

pub(crate) fn civil_from_ms(ms: i64) -> Civil {
    let secs = ms.div_euclid(1000);
    let mut tm = unsafe { std::mem::zeroed::<Tm>() };
    let ptr = unsafe { localtime_r(&secs, &mut tm) };
    if ptr.is_null() {
        return civil_utc(ms);
    }
    Civil {
        year: tm.year + 1900,
        month: (tm.mon as u32) + 1,
        day: tm.mday as u32,
        hour: tm.hour as u32,
        min: tm.min as u32,
        wday: tm.wday as u32,
    }
}

fn civil_utc(ms: i64) -> Civil {
    let secs = ms.div_euclid(1000);
    let days = secs.div_euclid(86_400);
    let tod = secs.rem_euclid(86_400) as u32;
    let hour = tod / 3600;
    let min = (tod % 3600) / 60;
    let z = days + 719_468;
    let era = if z >= 0 { z } else { z - 146_096 } / 146_097;
    let doe = (z - era * 146_097) as u64;
    let yoe = (doe - doe / 1460 + doe / 36524 - doe / 146_096) / 365;
    let y = yoe as i64 + era * 400;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let day = (doy - (153 * mp + 2) / 5 + 1) as u32;
    let month = (if mp < 10 { mp + 3 } else { mp - 9 }) as u32;
    let year = (y + if month <= 2 { 1 } else { 0 }) as i32;
    let wday = (days + 4).rem_euclid(7) as u32;
    Civil { year, month, day, hour, min, wday }
}

fn wall_ms() -> i64 {
    SystemTime::now().duration_since(UNIX_EPOCH).map(|d| d.as_millis() as i64).unwrap_or(0)
}

#[repr(C)]
struct Tm {
    sec: i32,
    min: i32,
    hour: i32,
    mday: i32,
    mon: i32,
    year: i32,
    wday: i32,
    yday: i32,
    isdst: i32,
    gmtoff: i64,
    zone: *const std::ffi::c_void,
}

unsafe extern "C" {
    fn localtime_r(t: *const i64, out: *mut Tm) -> *mut Tm;
}

#[cfg(test)]
mod tests {
    use super::*;

    fn steps(state: &mut PermissionRequestState, n: u32) {
        for _ in 0..n {
            state.tick();
        }
    }

    fn noon() -> Civil {
        Civil { year: 2026, month: 12, day: 1, hour: 15, min: 5, wday: 2 }
    }

    #[test]
    fn script_clock_matches_the_demo() {
        let mut state = PermissionRequestState::at(1_000_000);
        steps(&mut state, 29);
        assert_eq!(state.runs[0].scope, Scope::Once);
        assert!(state.runs[0].decision.is_none());
        state.tick();
        assert_eq!(state.runs[0].scope, Scope::Timed);
        assert!(state.runs[0].decision.is_none());
        steps(&mut state, 28);
        let decision = state.runs[0].decision.unwrap();
        assert!(decision.allow);
        assert_eq!(decision.scope, Scope::Timed);
        assert_eq!(decision.until.unwrap() - decision.at, HOUR);
        assert_eq!(state.runs.len(), 1);
        steps(&mut state, 36);
        assert_eq!(state.runs.len(), 2);
        assert_eq!(state.runs[1].req, 1);
        assert_eq!(state.runs[1].scope, Scope::Once);
        assert_eq!(state.runs[0].decision.unwrap().until.unwrap() - state.shown, 2_520_000);
        steps(&mut state, 58);
        assert!(!state.runs[1].decision.unwrap().allow);
        assert!(state.runs[0].decision.unwrap().until.unwrap() > state.shown);
        steps(&mut state, 26);
        assert!(state.shown >= state.runs[0].decision.unwrap().until.unwrap());
        assert_eq!(state.runs.len(), 2);
        steps(&mut state, 10);
        assert_eq!(state.runs[0].req, 1);
        assert_eq!(state.runs[1].req, 2);
        assert!(state.runs[1].decision.is_none());
        steps(&mut state, 58);
        assert!(state.runs[1].decision.unwrap().allow);
        assert_eq!(state.runs[1].decision.unwrap().scope, Scope::Once);
        steps(&mut state, 36);
        assert_eq!(state.runs.len(), 1);
        assert_eq!(state.runs[0].req, 0);
        assert_eq!(state.runs[0].scope, Scope::Once);
        assert!(state.runs[0].decision.is_none());
        assert_eq!(state.shown, state.real);
    }

    #[test]
    fn click_stops_the_script_and_a_timed_grant_keeps_running() {
        let mut state = PermissionRequestState::at(0);
        steps(&mut state, 10);
        state.halt();
        steps(&mut state, 100);
        assert_eq!(state.runs.len(), 1);
        assert_eq!(state.runs[0].scope, Scope::Once);
        assert!(state.runs[0].decision.is_none());

        let mut state = PermissionRequestState::at(0);
        steps(&mut state, 58);
        state.halt();
        let shown = state.shown;
        state.tick();
        assert_eq!(state.shown, shown + STEP * SPEED);
        steps(&mut state, 40);
        assert_eq!(state.runs.len(), 1);
        assert!(state.runs[0].decision.unwrap().allow);
    }

    #[test]
    fn copy_matches_the_web_script() {
        assert_eq!(duration_text(60), "1 hour");
        assert_eq!(duration_text(120), "2 hours");
        assert_eq!(duration_text(1440), "1 day");
        assert_eq!(duration_text(2880), "2 days");
        assert_eq!(duration_text(45), "45 min");
        assert_eq!(duration_text(90), "90 min");
        assert_eq!(remaining_text(0), "0 min left");
        assert_eq!(remaining_text(1), "1 min left");
        assert_eq!(remaining_text(60_000), "1 min left");
        assert_eq!(remaining_text(60_001), "2 min left");
        assert_eq!(remaining_text(3_600_000), "1 h left");
        assert_eq!(remaining_text(3_540_000), "59 min left");
        assert_eq!(remaining_text(5_400_000), "1 h 30 min left");
        assert_eq!(remaining_text(1440 * 60_000), "1 d left");
        assert_eq!(remaining_text((1440 + 120) * 60_000), "1 d 2 h left");
        assert_eq!(scope_text(Scope::Once), "Just once");
        assert_eq!(scope_text(Scope::Timed), "1 hour");
        assert_eq!(scope_text(Scope::Always), "Always");
        assert_eq!(allow_text(Scope::Once), "Allow once");
        assert_eq!(allow_text(Scope::Timed), "Allow for 1 hour");
        assert_eq!(allow_text(Scope::Always), "Always allow");
        assert_eq!(choices(Risk::Destructive), &[Scope::Once, Scope::Timed]);
        assert_eq!(shown_scope(Scope::Always, Risk::Destructive), Scope::Once);
        assert_eq!(clock_text(Civil { hour: 0, min: 7, ..noon() }), "12:07 AM");
        assert_eq!(clock_text(Civil { hour: 9, min: 7, ..noon() }), "09:07 AM");
        assert_eq!(clock_text(noon()), "03:05 PM");
        assert_eq!(clock_text(Civil { hour: 12, min: 0, ..noon() }), "12:00 PM");
        let next = Civil { day: 2, wday: 3, ..noon() };
        assert_eq!(when_text(next, noon(), 86_400_000, 0), "Wed 03:05 PM");
        let far = Civil { day: 20, wday: 0, ..noon() };
        assert_eq!(when_text(far, noon(), 19 * 86_400_000, 0), "Dec 20 03:05 PM");

        let at = noon();
        let later = Civil { hour: 16, min: 5, ..at };
        let timed = describe(
            &ASKS[0],
            Decision { allow: true, scope: Scope::Timed, at: 0, until: Some(HOUR) },
            0,
            at,
            Some(later),
            at,
        );
        assert_eq!(timed.kind, VerdictKind::Allowed);
        assert_eq!(timed.head, "Allowed for 1 hour");
        assert_eq!(timed.note, "1 h left · until 04:05 PM");
        assert_eq!(timed.button, "Revoke");
        assert!((timed.drain.unwrap() - 1.).abs() < f32::EPSILON);

        let expired = describe(
            &ASKS[0],
            Decision { allow: true, scope: Scope::Timed, at: 0, until: Some(HOUR) },
            HOUR,
            at,
            Some(later),
            later,
        );
        assert_eq!(expired.kind, VerdictKind::Expired);
        assert_eq!(expired.head, "Access expired");
        assert_eq!(expired.note, "Coder will ask again");
        assert_eq!(expired.button, "Ask again");
        assert!(expired.drain.is_none());

        let denied = describe(
            &ASKS[1],
            Decision { allow: false, scope: Scope::Once, at: 0, until: None },
            0,
            at,
            None,
            at,
        );
        assert_eq!(denied.head, "Denied");
        assert_eq!(denied.note, "Sales agent was told and won't do it");
        assert_eq!(denied.button, "Change");

        let once = describe(
            &ASKS[2],
            Decision { allow: true, scope: Scope::Once, at: 0, until: None },
            0,
            at,
            None,
            at,
        );
        assert_eq!(once.head, "Allowed once");
        assert_eq!(once.note, "At 03:05 PM · it won't carry over");
        assert_eq!(once.button, "Change");

        let always = describe(
            &ASKS[0],
            Decision { allow: true, scope: Scope::Always, at: 0, until: None },
            0,
            at,
            None,
            at,
        );
        assert_eq!(always.head, "Always allowed");
        assert_eq!(always.note, "Coder won't ask for this again");
        assert_eq!(always.button, "Revoke");

        assert_eq!(ASKS[0].action, "push to main");
        assert_eq!(ASKS[0].target, "acme/web");
        assert_eq!(ASKS[0].title, "What will happen");
        assert_eq!(ASKS[0].rows[0].label, "src/checkout/cart.ts");
        assert_eq!(ASKS[1].name, "Sales agent");
        assert_eq!(ASKS[1].action, "send 40 emails");
        assert_eq!(ASKS[1].title, "Recipients");
        assert_eq!(ASKS[1].extra, 37);
        assert_eq!(ASKS[1].rows[1].meta, Meta::Text("Trial ends Sat"));
        assert_eq!(preview_total(&ASKS[1]), 40);
        assert_eq!(ASKS[2].action, "refund $240");
        assert_eq!(ASKS[2].title, "Refunds");
        assert_eq!(ASKS[2].rows[1].label, "Order #4822 · Tom Okafor");
        assert_eq!(DESTRUCTIVE_HINT, "Destructive actions can't be allowed for always");
    }
}
