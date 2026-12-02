//! Clean and Default decision-tree previews. Wide layout only.
use std::cell::RefCell;
use std::sync::Arc;
use std::time::{Duration, Instant};
use gpui_kit::prelude::*;
use gpui_kit::*;
use super::decision_tree_draw::*;
use super::gallery::Gallery;
use crate::look::Look;
macro_rules! tx {
    ($t:literal) => { Bit { text: $t, note: None } };
    ($t:literal, $n:literal, $s:literal) => { Bit { text: $t, note: Some(($n, $s)) } };
}
macro_rules! ln {
    ($($b:expr),+ $(,)?) => { Line { bits: &[$($b),+] } };
}
macro_rules! br {
    ($label:literal, $mark:expr, $pick:expr, $lines:expr, $apps:expr, $next:expr) => {
        Branch { label: $label, mark: $mark, pick: $pick, lines: $lines, apps: $apps, next: $next }
    };
}
static TELL: Follow = Follow {
    question: "Tell customers about it?",
    options: &[
        br!("Post on the status page", Some(Mark::Status), true, &[ln!(tx!("Public · updates every 15 min"))], &[Mark::Status, Mark::Slack], None),
        br!("Only tell the team", Some(Mark::Slack), false, &[ln!(tx!("#incidents only · nothing public"))], &[Mark::Slack], None),
    ],
};
static HOTFIX: Follow = Follow {
    question: "Wait for the test run?",
    options: &[
        br!("Ship right away", None, false, &[ln!(tx!("Skips 1,284 tests", "The last hotfix that skipped the tests broke refunds for two hours.", "GitHub · PR #455"))], &[Mark::GitHub, Mark::Vercel], None),
        br!("After the tests", None, false, &[ln!(tx!("14 min · errors keep coming"))], &[Mark::GitHub], None),
    ],
};
static OFFER: Follow = Follow {
    question: "Tie it to a longer contract?",
    options: &[
        br!("Only with 2 years", None, true, &[ln!(tx!("$71.4k a year until 2028"))], &[Mark::Salesforce, Mark::Stripe], None),
        br!("For one year", None, false, &[ln!(tx!("$71.4k · renews at full price"))], &[Mark::Salesforce], None),
    ],
};
static VP: Follow = Follow {
    question: "What should I send along?",
    options: &[
        br!("The call notes", None, false, &[ln!(tx!("Summary of yesterday's call"))], &[Mark::Slack, Mark::Salesforce], None),
        br!("Usage and margin", None, false, &[ln!(tx!("Margin drops to 41%", "Finance set a 45% floor for any discount above 20%.", "Finance · discount policy"))], &[Mark::Slack, Mark::Stripe], None),
    ],
};
static STOP: Follow = Follow {
    question: "What about the half-done export?",
    options: &[
        br!("Restart from checkpoint", None, true, &[ln!(tx!("Re-runs 3 of 8 hours · ~$40"))], &[Mark::Aws, Mark::Datadog], None),
        br!("Write it off", None, false, &[ln!(tx!("Yesterday's report stays empty", "Finance pulls this report for Friday's board pack.", "Reporting calendar"))], &[Mark::Aws], None),
    ],
};
static LIMIT: Follow = Follow {
    question: "How tight?",
    options: &[
        br!("$50 an hour", None, false, &[ln!(tx!("Throttles 4 other services", "The API and the search index share this account's limit.", "AWS · Budgets"))], &[Mark::Aws], None),
        br!("$200 an hour", None, false, &[ln!(tx!("Only the export slows down"))], &[Mark::Aws, Mark::Datadog], None),
    ],
};
static CLEAN: &[Card] = &[
    Card {
        question: "Checkout errors jumped to 18% after deploy #482 – what should I do?",
        context: "2,140 errors in 12 minutes · about $3.2k in orders an hour at risk.",
        agent: "Incident agent", model: "Opus 5.5", mark: Mark::Claude, high: true,
        options: &[
            br!("Roll back to #481", Some(Mark::Vercel), true, &[], &[], Some(&TELL)),
            br!("Ship a hotfix", Some(Mark::GitHub), false, &[], &[], Some(&HOTFIX)),
            br!("Turn the flag off", Some(Mark::Launch), false, &[ln!(tx!("New checkout off for 30%")), ln!(tx!("The old one takes over"))], &[Mark::Launch, Mark::Sentry], None),
        ],
    },
    Card {
        question: "Acme wants 25% off their $84k renewal or they'll switch – how should I respond?",
        context: "Renewal in 9 days · 212 seats · they asked twice on yesterday's call.",
        agent: "Sales agent", model: "GPT-6 Sol", mark: Mark::OpenAi, high: false,
        options: &[
            br!("Offer 15% instead", Some(Mark::Salesforce), true, &[], &[], Some(&OFFER)),
            br!("Ask the VP", Some(Mark::Slack), false, &[], &[], Some(&VP)),
            br!("Accept 25%", Some(Mark::Stripe), false, &[ln!(tx!("$63k a year · needs sign-off", "Anything above 20% off needs the CRO's approval before the quote goes out.", "Salesforce · approval rules"))], &[Mark::Salesforce, Mark::Stripe], None),
        ],
    },
    Card {
        question: "AWS spend jumped 340% overnight – a stuck export job costs $410 an hour. What should I do?",
        context: "The job export-nightly has retried 9,800 times since 2:14 AM.",
        agent: "Infra agent", model: "Gemini 3.8 Pro", mark: Mark::Gemini, high: true,
        options: &[
            br!("Stop the job", Some(Mark::Aws), true, &[], &[], Some(&STOP)),
            br!("Set a spend limit", Some(Mark::Aws), false, &[], &[], Some(&LIMIT)),
            br!("Page the on-call", Some(Mark::Pager), false, &[ln!(tx!("Wakes Maya, on call this week")), ln!(tx!("Costs run until she's in"))], &[Mark::Pager, Mark::Slack], None),
        ],
    },
];
static DEFAULT: &[Card] = &[
    Card {
        question: "3 customers have two active subscriptions – how should I proceed?",
        context: "All three signed up twice during the checkout outage on Tuesday.",
        agent: "Billing agent", model: "Sonnet 5.5", mark: Mark::Claude, high: true,
        options: &[
            br!("Cancel the newer ones", None, true, &[ln!(tx!("Cancels 3 subscriptions · reversible for 30 days")), ln!(tx!("Sends 3 emails"))], &[], None),
            br!("Refund the newer ones", None, false, &[ln!(tx!("Refunds "), tx!("$147 · not reversible", "One charge is two billing cycles old – Stripe needs a manual approval for it.", "Stripe · refund rules")), ln!(tx!("Cancels 3 subscriptions"))], &[], None),
            br!("Ask the customers", None, false, &[ln!(tx!("Sends 3 emails · waits for answers")), ln!(tx!("Tonight's billing runs as is"))], &[], None),
        ],
    },
    Card {
        question: "214 contacts lost their email in the CRM import – what should I do with them?",
        context: "The CSV had a broken column; the rest of the 9,400 rows imported fine.",
        agent: "Data agent", model: "Opus 5.5", mark: Mark::Claude, high: false,
        options: &[
            br!("Delete the 214 contacts", None, false, &[ln!(tx!("Deletes 214 rows · not reversible", "38 of them have open deals in HubSpot – the deals would lose their contact.", "HubSpot · deals"))], &[], None),
            br!("Archive them", None, true, &[ln!(tx!("Moves 214 rows to the archive · reversible"))], &[], None),
            br!("Fill emails from HubSpot", None, false, &[ln!(tx!("Updates 176 rows")), ln!(tx!("38 stay without an email"))], &[], None),
        ],
    },
    Card {
        question: "The new Team price is ready – how fast should it roll out?",
        context: "Team goes from $12 to $14 per seat; 3,812 customers are on it.",
        agent: "Pricing agent", model: "GPT-6 Sol", mark: Mark::OpenAi, high: true,
        options: &[
            br!("Everyone today", None, false, &[ln!(tx!("3,812 customers · new invoices tonight", "212 annual plans renew tonight – they'd pay the new price without notice.", "Billing · renewals"))], &[], None),
            br!("10% today, all on Monday", None, true, &[ln!(tx!("381 customers today")), ln!(tx!("Watches churn over the weekend"))], &[], None),
            br!("Only new signups", None, false, &[ln!(tx!("Existing customers keep $12"))], &[], None),
        ],
    },
    Card {
        question: "A customer threatens legal action over a late refund – how should I handle it?",
        context: "Ticket #10412 – the refund was promised 14 days ago and never sent.",
        agent: "Support agent", model: "Sonnet 5.5", mark: Mark::Claude, high: true,
        options: &[
            br!("Escalate to Legal", None, true, &[ln!(tx!("Assigns #10412 to Legal")), ln!(tx!("Pauses automated replies"))], &[], None),
            br!("Refund now and apologize", None, false, &[ln!(tx!("Refunds $2,400 · not reversible", "Legal asked to review every refund over $1,000 once a dispute is open.", "Policy · disputes"))], &[], None),
            br!("Reply with the policy", None, false, &[ln!(tx!("Sends the refund policy"))], &[], None),
        ],
    },
];
const CLEAN_PHRASE: &str = "Stop it, keep a snapshot, restart tonight";
const DEFAULT_PHRASE: &str = "EU first, after the notice – everyone else on Monday";
const AWS_REPLY: &str = "On it – job stopped, snapshot saved. I'll restart it at 11 PM when traffic is low.";
const ROLL_REPLY: &str = "Got it – sending the notice to EU customers today, their new price starts in 30 days.";
const GOT_IT: &str = "Got it – I'll take it from here.";
#[derive(Clone, Copy)]
enum Ev { Hover(u8), Choose(u8), Peek(Option<u8>), Send }
const CLEAN_EV: &[(f32, Ev)] = &[
    (3_000., Ev::Hover(0)), (4_000., Ev::Choose(0)), (5_400., Ev::Hover(0)), (6_200., Ev::Choose(0)),
    (9_800., Ev::Peek(Some(1))), (11_800., Ev::Peek(None)), (12_400., Ev::Hover(2)), (13_000., Ev::Hover(0)),
    (13_800., Ev::Choose(0)), (15_200., Ev::Hover(0)), (16_000., Ev::Choose(0)), (19_400., Ev::Choose(3)),
    (22_400., Ev::Send),
];
const DEFAULT_EV: &[(f32, Ev)] = &[
    (3_000., Ev::Hover(0)), (4_000., Ev::Choose(0)), (7_600., Ev::Peek(Some(0))), (9_400., Ev::Peek(None)),
    (9_400., Ev::Hover(2)), (10_400., Ev::Choose(2)), (13_600., Ev::Choose(3)), (17_200., Ev::Send),
    (22_000., Ev::Hover(0)), (22_800., Ev::Choose(0)),
];
#[derive(Clone)]
struct Snap {
    slot: u8, done: [bool; 4],
    hover: Option<u8>, prev_hover: Option<u8>,
    pick: Option<u8>, prev_pick: Option<u8>,
    sub: Option<u8>, prev_sub: Option<u8>,
    sent: bool, prev_sent: bool,
    other_open: bool, draft: String, answer: String, answer_on: bool, leaving: bool, flag: Option<u8>,
    pressed: Option<u8>, press_sub: bool, press_at: f32,
    pending: Option<usize>, leave_at: Option<f32>, gone_at: Option<f32>, answer_at: Option<f32>,
}
#[derive(Clone, Copy)]
struct Vis { hover: Option<u8>, pick: Option<u8>, sub: Option<u8>, sent: bool }
struct Live {
    sig: u64, fade_at: Instant, fade_n: u32, press_clock: f32, press_at: Instant,
    open: bool, field_from: f32, field_to: f32, field_at: Instant,
}
pub(super) struct DecisionTreeState {
    pub(super) auto: bool,
    ui: f32, clock_c: f32, clock_d: f32, epoch_c: u32, epoch_d: u32,
    live_c: Live, live_d: Live, manual: Snap, manual_clean: bool, live_m: Live, resume_at: f32,
    pointer: Option<u8>, pointer_sub: bool, hover_clean: bool, flag_hover: Option<u8>,
    focus: RefCell<Option<FocusHandle>>,
}
fn deck(clean: bool) -> &'static [Card] { if clean { CLEAN } else { DEFAULT } }
fn events(clean: bool) -> &'static [(f32, Ev)] { if clean { CLEAN_EV } else { DEFAULT_EV } }
fn fresh() -> Snap {
    Snap {
        slot: 0, done: [false; 4], hover: None, prev_hover: None, pick: None, prev_pick: None,
        sub: None, prev_sub: None, sent: false, prev_sent: false, other_open: false, draft: String::new(),
        answer: String::new(), answer_on: false, leaving: false, flag: None, pressed: None, press_sub: false,
        press_at: -1_000_000., pending: None, leave_at: None, gone_at: None, answer_at: None,
    }
}
fn origin_of(snap: &Snap, clean: bool) -> Option<usize> {
    let mut seen = 0u8;
    for (i, _) in deck(clean).iter().enumerate() {
        if snap.done[i] { continue; }
        if seen == snap.slot { return Some(i); }
        seen += 1;
    }
    None
}
fn current(snap: &Snap, clean: bool) -> Option<&'static Card> { origin_of(snap, clean).map(|i| &deck(clean)[i]) }
fn waiting(snap: &Snap, clean: bool) -> usize { (0..deck(clean).len()).filter(|i| !snap.done[*i]).count() }
fn asking(snap: &Snap, clean: bool) -> bool {
    let Some(card) = current(snap, clean) else { return false };
    match snap.pick {
        Some(i) if !snap.sent => card.options.get(i as usize).and_then(|opt| opt.next).is_some() && snap.sub.is_none(),
        _ => false,
    }
}
fn asking_vis(card: &Card, v: Vis) -> bool {
    match v.pick {
        Some(i) if !v.sent => card.options.get(i as usize).and_then(|opt| opt.next).is_some() && v.sub.is_none(),
        _ => false,
    }
}
fn vis_now(snap: &Snap) -> Vis { Vis { hover: snap.hover, pick: snap.pick, sub: snap.sub, sent: snap.sent } }
fn vis_prev(snap: &Snap) -> Vis { Vis { hover: snap.prev_hover, pick: snap.prev_pick, sub: snap.prev_sub, sent: snap.prev_sent } }
fn sig(snap: &Snap) -> u64 {
    let mut n = snap.slot as u64;
    for (i, on) in snap.done.iter().enumerate() { if *on { n |= 1 << (8 + i); } }
    n |= (snap.hover.unwrap_or(9) as u64) << 16;
    n |= (snap.pick.unwrap_or(9) as u64) << 20;
    n |= (snap.sub.unwrap_or(9) as u64) << 24;
    n |= (snap.sent as u64) << 28;
    n |= (snap.leaving as u64) << 29;
    n |= (snap.other_open as u64) << 30;
    n
}
fn mark(snap: &mut Snap) {
    snap.prev_hover = snap.hover; snap.prev_pick = snap.pick; snap.prev_sub = snap.sub; snap.prev_sent = snap.sent;
}
fn arm(snap: &mut Snap, origin: usize, now: f32, delay: f32) {
    snap.pending = Some(origin);
    snap.leave_at = Some(now + delay);
    snap.gone_at = Some(now + delay + 280.);
    snap.leaving = false;
}
fn reply(clean: bool, origin: usize) -> String {
    if clean && origin == 2 { AWS_REPLY.into() }
    else if !clean && origin == 2 { ROLL_REPLY.into() }
    else { GOT_IT.into() }
}
fn phrase_of(clean: bool) -> &'static str { if clean { CLEAN_PHRASE } else { DEFAULT_PHRASE } }
fn type_at(clean: bool) -> f32 { if clean { 20_200. } else { 14_200. } }
fn sync_draft(snap: &mut Snap, now: f32, clean: bool) {
    if !(snap.other_open && !snap.sent) || now < type_at(clean) { return; }
    let phrase = phrase_of(clean);
    let count = phrase.chars().count();
    let n = (((now - type_at(clean)) / 45.).floor() as usize + 1).min(count);
    snap.draft = phrase.chars().take(n).collect();
}
fn finish(snap: &mut Snap, now: f32, clean: bool) {
    let Some(origin) = snap.pending else { return };
    if origin < snap.done.len() { snap.done[origin] = true; }
    snap.pick = None; snap.prev_pick = None; snap.sub = None; snap.prev_sub = None;
    snap.sent = false; snap.prev_sent = false; snap.hover = None; snap.prev_hover = None;
    snap.other_open = false; snap.draft.clear(); snap.answer.clear(); snap.answer_on = false;
    snap.flag = None; snap.leaving = false; snap.leave_at = None; snap.gone_at = None; snap.answer_at = None;
    snap.pending = None; snap.pressed = None;
    let wait = waiting(snap, clean);
    if wait == 0 { snap.slot = 0; }
    else if snap.slot as usize >= wait { snap.slot = (wait - 1) as u8; }
    let _ = now;
}
fn flush(snap: &mut Snap, until: f32, clean: bool) {
    if let Some(at) = snap.answer_at {
        if at <= until && !snap.answer_on {
            if let Some(origin) = snap.pending { snap.answer = reply(clean, origin); snap.answer_on = true; }
        }
    }
    if snap.leave_at.is_some_and(|at| at <= until) { snap.leaving = true; }
    if snap.gone_at.is_some_and(|at| at <= until) { finish(snap, until, clean); }
}
fn apply_hover(snap: &mut Snap, index: u8, clean: bool) {
    if snap.pick.is_some() && !asking(snap, clean) { return; }
    if snap.hover == Some(index) { return; }
    mark(snap);
    snap.hover = Some(index);
}
fn apply_choose(snap: &mut Snap, index: u8, sub: bool, now: f32, clean: bool) {
    let Some(origin) = origin_of(snap, clean) else { return };
    let card = &deck(clean)[origin];
    if asking(snap, clean) {
        if !sub { return; }
        let Some(follow) = snap.pick.and_then(|i| card.options.get(i as usize)).and_then(|opt| opt.next) else { return };
        if index as usize >= follow.options.len() { return; }
        mark(snap);
        snap.sub = Some(index); snap.hover = None; snap.flag = None;
        snap.pressed = Some(index); snap.press_sub = true; snap.press_at = now;
        arm(snap, origin, now, 1_500.);
        return;
    }
    if snap.pick.is_some() || sub { return; }
    let n = card.options.len() as u8;
    if index == n {
        mark(snap);
        snap.other_open = true; snap.hover = Some(index); snap.flag = None;
        snap.pressed = Some(index); snap.press_sub = false; snap.press_at = now;
        return;
    }
    if index > n { return; }
    let has_next = card.options[index as usize].next.is_some();
    mark(snap);
    snap.pick = Some(index); snap.hover = None; snap.flag = None;
    snap.pressed = Some(index); snap.press_sub = false; snap.press_at = now;
    if !has_next { arm(snap, origin, now, 1_500.); }
}
fn apply_send(snap: &mut Snap, now: f32, clean: bool) {
    let text = snap.draft.trim().to_string();
    if text.is_empty() || snap.pick.is_some() { return; }
    let Some(origin) = origin_of(snap, clean) else { return };
    let n = deck(clean)[origin].options.len() as u8;
    mark(snap);
    snap.draft = text; snap.pick = Some(n); snap.sent = true; snap.hover = None; snap.flag = None;
    snap.answer_at = Some(now + 700.);
    snap.pressed = Some(n); snap.press_sub = false; snap.press_at = now;
    arm(snap, origin, now, 2_600.);
}
fn play(now: f32, clean: bool) -> Snap {
    let mut snap = fresh();
    for (at, ev) in events(clean) {
        if *at > now { break; }
        sync_draft(&mut snap, *at - 0.01, clean);
        flush(&mut snap, *at - 0.01, clean);
        match *ev {
            Ev::Hover(i) => apply_hover(&mut snap, i, clean),
            Ev::Choose(i) => { let sub = asking(&snap, clean); apply_choose(&mut snap, i, sub, *at, clean); }
            Ev::Peek(flag) => snap.flag = flag,
            Ev::Send => apply_send(&mut snap, *at, clean),
        }
    }
    sync_draft(&mut snap, now, clean);
    flush(&mut snap, now, clean);
    snap
}
fn field_target(draft: &str, clean: bool) -> f32 {
    let inner = if clean { 160. } else { 176. };
    let sample = if draft.is_empty() { "Tell the agent what to do instead…" } else { draft };
    (12. + wrap_count(sample, inner, 13.) as f32 * 20.).clamp(52., 72.)
}
fn field_px(live: &Live, clean: bool) -> f32 {
    let t = ease_of(clean)((live.field_at.elapsed().as_secs_f32() * 1000. / 250.).clamp(0., 1.));
    live.field_from + (live.field_to - live.field_from) * t
}
fn sync_field(live: &mut Live, snap: &Snap, clean: bool) {
    let open = snap.other_open && !snap.sent;
    if !open { live.open = false; return; }
    let target = field_target(&snap.draft, clean);
    if !live.open || (target - live.field_to).abs() > 0.5 {
        live.field_from = if live.open { field_px(live, clean) } else { 32. };
        live.field_to = target;
        live.field_at = Instant::now();
    }
    live.open = true;
}
fn ease_at(at: Instant, ms: f32) -> f32 { ease_css((at.elapsed().as_secs_f32() * 1000. / ms).clamp(0., 1.)) }
fn press_scale(at: Instant) -> f32 {
    let ms = at.elapsed().as_secs_f32() * 1000.;
    if ms >= 360. { 1. }
    else if ms < 140. { 1. - 0.02 * ease_css(ms / 140.) }
    else if ms < 220. { 0.98 }
    else { 0.98 + 0.02 * ease_css((ms - 220.) / 140.) }
}
fn squish(rect: Rect, scale: f32) -> Rect {
    if scale > 0.999 { return rect; }
    let dx = rect.w * (1. - scale) * 0.5;
    let dy = rect.h * (1. - scale) * 0.5;
    Rect { x: rect.x + dx, y: rect.y + dy, w: (rect.w - dx * 2.).max(1.), h: (rect.h - dy * 2.).max(1.) }
}
fn lerp(a: f32, b: f32, t: f32) -> f32 { a + (b - a) * t }
impl Live {
    fn new(snap: &Snap) -> Self {
        let past = Instant::now() - Duration::from_secs(5);
        Self { sig: sig(snap), fade_at: past, fade_n: 0, press_clock: snap.press_at, press_at: past, open: false, field_from: 32., field_to: 32., field_at: past }
    }
}
impl DecisionTreeState {
    pub(super) fn new() -> Self {
        let snap = play(0., true);
        Self {
            auto: true, ui: 0., clock_c: 0., clock_d: 0., epoch_c: 0, epoch_d: 0,
            live_c: Live::new(&snap), live_d: Live::new(&play(0., false)),
            manual: snap.clone(), manual_clean: true, live_m: Live::new(&snap), resume_at: 0.,
            pointer: None, pointer_sub: false, hover_clean: true, flag_hover: None,
            focus: RefCell::new(None),
        }
    }
    pub(super) fn tick(&mut self) {
        self.ui += 50.;
        if self.auto {
            step(&mut self.clock_c, &mut self.epoch_c, 30_000.);
            step(&mut self.clock_d, &mut self.epoch_d, 28_000.);
            self.watch(true);
            self.watch(false);
        } else if self.ui >= self.resume_at {
            self.clock_c = 0.;
            self.clock_d = 0.;
            self.epoch_c = self.epoch_c.wrapping_add(1);
            self.epoch_d = self.epoch_d.wrapping_add(1);
            self.auto = true;
            self.pointer = None;
            self.flag_hover = None;
            self.watch(true);
            self.watch(false);
        } else {
            flush(&mut self.manual, self.ui, self.manual_clean);
            self.poke();
        }
    }
    fn watch(&mut self, clean: bool) {
        let snap = play(if clean { self.clock_c } else { self.clock_d }, clean);
        let live = if clean { &mut self.live_c } else { &mut self.live_d };
        let next = sig(&snap);
        if next != live.sig {
            live.sig = next;
            live.fade_at = Instant::now();
            live.fade_n = live.fade_n.wrapping_add(1);
            if self.hover_clean == clean { self.pointer = None; self.flag_hover = None; }
        }
        if (snap.press_at - live.press_clock).abs() > 0.5 {
            live.press_clock = snap.press_at;
            live.press_at = Instant::now();
        }
        sync_field(live, &snap, clean);
    }
    fn poke(&mut self) {
        let clean = self.manual_clean;
        let next = sig(&self.manual);
        if next != self.live_m.sig {
            self.live_m.sig = next;
            self.live_m.fade_at = Instant::now();
            self.live_m.fade_n = self.live_m.fade_n.wrapping_add(1);
        }
        if (self.manual.press_at - self.live_m.press_clock).abs() > 0.5 {
            self.live_m.press_clock = self.manual.press_at;
            self.live_m.press_at = Instant::now();
        }
        let snap = self.manual.clone();
        sync_field(&mut self.live_m, &snap, clean);
    }
    fn seize(&mut self, clean: bool) {
        if self.auto || self.manual_clean != clean {
            let clock = if clean { self.clock_c } else { self.clock_d };
            let mut snap = play(clock, clean);
            let shift = self.ui - clock;
            for slot in [&mut snap.leave_at, &mut snap.gone_at, &mut snap.answer_at] {
                if let Some(t) = slot.as_mut() { *t += shift; }
            }
            snap.press_at += shift;
            self.manual = snap;
            self.manual_clean = clean;
            self.auto = false;
            let past = Instant::now() - Duration::from_secs(5);
            self.live_m.sig = sig(&self.manual);
            self.live_m.fade_at = past;
            self.live_m.fade_n = self.live_m.fade_n.wrapping_add(1);
            self.live_m.press_clock = self.manual.press_at;
            self.live_m.press_at = past;
            self.live_m.open = self.manual.other_open && !self.manual.sent;
            self.live_m.field_to = field_target(&self.manual.draft, clean);
            self.live_m.field_from = self.live_m.field_to;
            self.live_m.field_at = past;
        }
        self.resume_at = self.ui + 9_000.;
        self.pointer = None;
    }
    fn choose(&mut self, clean: bool, index: u8, sub: bool) {
        self.seize(clean);
        if self.manual_clean != clean { return; }
        apply_choose(&mut self.manual, index, sub, self.ui, clean);
        self.poke();
    }
    fn point(&mut self, clean: bool, index: u8, sub: bool, on: bool) {
        if self.auto || self.manual_clean != clean {
            if on { self.pointer = Some(index); self.pointer_sub = sub; self.hover_clean = clean; }
            else if self.pointer == Some(index) && self.pointer_sub == sub { self.pointer = None; }
            return;
        }
        if !on {
            if self.manual.other_open { return; }
            if self.manual.hover == Some(index) { mark(&mut self.manual); self.manual.hover = None; self.poke(); }
            return;
        }
        let allow = if sub { asking(&self.manual, clean) } else { self.manual.pick.is_none() };
        if allow && self.manual.hover != Some(index) { mark(&mut self.manual); self.manual.hover = Some(index); self.poke(); }
    }
    fn pin_flag(&mut self, clean: bool, index: Option<u8>) {
        if self.auto || self.manual_clean != clean { self.flag_hover = index; self.hover_clean = clean; return; }
        self.manual.flag = index;
    }
    fn on_key(&mut self, clean: bool, key: &Keystroke) -> bool {
        self.seize(clean);
        if self.manual_clean != clean { return true; }
        if key.modifiers.control || key.modifiers.platform || key.modifiers.alt { return true; }
        let field = self.manual.other_open && !self.manual.sent;
        let name = key.key.as_str();
        if field {
            match name {
                "escape" => { self.manual.other_open = false; self.manual.hover = None; self.manual.draft.clear(); }
                "enter" if key.modifiers.shift => self.manual.draft.push('\n'),
                "enter" => apply_send(&mut self.manual, self.ui, clean),
                "backspace" => pop_char(&mut self.manual.draft),
                _ => if let Some(ch) = key.key_char.as_deref() {
                    if ch.chars().all(|c| !c.is_control()) { self.manual.draft.push_str(ch); }
                },
            }
            self.poke();
            return true;
        }
        match name {
            "escape" => {
                if self.manual.flag.is_some() { self.manual.flag = None; }
                else { self.manual.other_open = false; self.manual.hover = None; }
            }
            "f" => self.cycle_flag(clean),
            "left" | "k" => self.nudge(clean, -1),
            "right" | "j" => self.nudge(clean, 1),
            "1" | "2" | "3" | "4" | "5" | "6" | "7" | "8" | "9" => {
                self.pick_key(clean, name.as_bytes()[0] - b'1');
            }
            _ => {}
        }
        self.poke();
        true
    }
    fn pick_key(&mut self, clean: bool, n: u8) {
        let Some(card) = current(&self.manual, clean) else { return };
        if asking(&self.manual, clean) {
            let count = self.manual.pick.and_then(|i| card.options.get(i as usize)).and_then(|opt| opt.next).map(|f| f.options.len()).unwrap_or(0);
            if (n as usize) < count { apply_choose(&mut self.manual, n, true, self.ui, clean); }
            return;
        }
        if self.manual.pick.is_some() { return; }
        let count = (card.options.len() + 1).min(9);
        if (n as usize) < count { apply_choose(&mut self.manual, n, false, self.ui, clean); }
    }
    fn nudge(&mut self, clean: bool, dir: i32) {
        if self.manual.pick.is_some() { return; }
        let wait = waiting(&self.manual, clean);
        if wait < 2 { return; }
        let next = (self.manual.slot as i32 + dir + wait as i32) % wait as i32;
        self.manual.slot = next as u8;
        self.manual.hover = None; self.manual.prev_hover = None; self.manual.flag = None;
        self.manual.other_open = false; self.manual.draft.clear(); self.manual.pressed = None;
    }
    fn cycle_flag(&mut self, clean: bool) {
        let Some(card) = current(&self.manual, clean) else { return };
        let n = flag_bits(card).len() as u8;
        if n == 0 { return; }
        self.manual.flag = match self.manual.flag { None => Some(0), Some(i) if i + 1 >= n => None, Some(i) => Some(i + 1) };
    }
}
fn step(clock: &mut f32, epoch: &mut u32, period: f32) {
    let next = *clock + 50.;
    if next >= period { *epoch = epoch.wrapping_add(1); *clock = if next - period >= period { 0. } else { next - period }; }
    else { *clock = next; }
}
fn pop_char(text: &mut String) {
    if let Some((i, _)) = text.char_indices().next_back() { text.truncate(i); }
}
fn focus_handle(cell: &RefCell<Option<FocusHandle>>, cx: &mut Context<Gallery>) -> FocusHandle {
    if cell.borrow().is_none() { *cell.borrow_mut() = Some(cx.focus_handle()); }
    cell.borrow().clone().expect("focus")
}
fn nums() -> FontFeatures { FontFeatures(Arc::new(vec![("tnum".into(), 1)])) }
fn radius(clean: bool) -> f32 { if clean { 8. } else { 10. } }
fn row_alpha(v: Vis, i: u8) -> f32 {
    if let Some(p) = v.pick { if p == i { 1. } else { 0. } }
    else if let Some(h) = v.hover { if h == i { 1. } else { 0.38 } }
    else { 1. }
}
fn sub_alpha(v: Vis, branch: u8) -> f32 { if v.pick == Some(branch) && !v.sent { 1. } else { 0.62 } }
fn sopt_alpha(v: Vis, branch: u8, j: u8) -> f32 {
    if v.pick != Some(branch) || v.sent { return 1.; }
    let soft = if v.sub.is_none() { v.hover.is_some() && v.hover != Some(j) } else { v.sub != Some(j) };
    if !soft { 1. } else if v.sub.is_some() { 0. } else { 0.38 }
}
fn link_paint(card: &Card, v: Vis, branch: u8, sub_j: Option<u8>, p: &Paint, clean: bool) -> (u32, f32, f32) {
    let opt = card.options.get(branch as usize);
    let agent = match (opt, sub_j) {
        (Some(o), Some(j)) => o.pick && o.next.and_then(|f| f.options.get(j as usize)).is_some_and(|s| s.pick),
        (Some(o), None) => o.pick,
        _ => false,
    };
    let live = v.pick == Some(branch) && !v.sent;
    let hot = if let Some(j) = sub_j { live && if v.sub.is_none() { v.hover == Some(j) } else { v.sub == Some(j) } }
        else if let Some(sel) = v.pick { sel == branch } else { v.hover == Some(branch) };
    let dim = if let Some(sel) = v.pick { sel != branch } else { v.hover.is_some() && v.hover != Some(branch) };
    let soft = sub_j.is_some() && live && if v.sub.is_none() { v.hover.is_some() && v.hover != sub_j } else { v.sub != sub_j };
    let mut alpha = 1.;
    if sub_j.is_some() && !live { alpha = 0.6; }
    if soft { alpha = 0.25; }
    if v.pick.is_some() && !asking_vis(card, v) && soft { alpha = 0.; }
    if dim { alpha = 0.25; }
    if v.pick.is_some() && dim { alpha = 0.; }
    let width = if hot { if clean { 1.25 } else { 1.5 } } else { if clean { 0.5 } else { 1. } };
    let color = if agent && hot { p.link_pick_hot } else if hot { p.link_hot } else if agent { p.link_pick } else { p.link };
    (color, width, alpha)
}
fn tree_links(card: &Card, scene: &Tree, prev: Vis, now: Vis, p: &Paint, clean: bool, t_col: f32, t_alpha: f32) -> Vec<Ink> {
    let mut out = Vec::new();
    let push = |out: &mut Vec<Ink>, x0, y0, x1, y1, down: bool, delay, dur, branch: u8, sub_j: Option<u8>| {
        let (c0, w0, a0) = link_paint(card, prev, branch, sub_j, p, clean);
        let (c1, w1, a1) = link_paint(card, now, branch, sub_j, p, clean);
        out.push(Ink {
            x0, y0, x1, y1, down, delay, dur,
            color: scale_alpha(mix(c0, c1, t_col), lerp(a0, a1, t_alpha)),
            width: lerp(w0, w1, t_col),
        });
    };
    let root = scene.root;
    for (i, row) in scene.rows.iter().enumerate() {
        let other = i == card.options.len();
        let y1 = if other { row.opt.y + 18. } else { row.opt.cy() };
        push(&mut out, root.right(), root.cy(), row.opt.x, y1, false, 180. + i as f32 * 80., 460., i as u8, None);
        if let Some(leaf) = row.leaf {
            push(&mut out, row.opt.right(), row.opt.cy(), leaf.x, leaf.cy(), false, 360. + i as f32 * 80., 460., i as u8, None);
        }
        if let Some(subq) = row.subq {
            for (j, sopt) in row.subs.iter().enumerate() {
                push(&mut out, subq.x + 14., subq.bottom(), sopt.x, sopt.y + 16f32.min(sopt.h * 0.5), true, 520. + i as f32 * 80. + j as f32 * 60., 460., i as u8, Some(j as u8));
            }
        }
    }
    out
}
pub(super) fn decision_tree_view(state: &DecisionTreeState, look: Look, cx: &mut Context<Gallery>) -> AnyElement {
    let clean = look == Look::Clean;
    let scripted = state.auto || state.manual_clean != clean;
    let clock = if clean { state.clock_c } else { state.clock_d };
    let epoch = if clean { state.epoch_c } else { state.epoch_d };
    let mut snap = if scripted { play(clock, clean) } else { state.manual.clone() };
    if scripted && state.hover_clean == clean {
        if let Some(p) = state.pointer {
            let allow = if state.pointer_sub { asking(&snap, clean) } else { snap.pick.is_none() };
            if allow { snap.hover = Some(p); snap.prev_hover = Some(p); }
        }
    }
    let live = if !scripted { &state.live_m } else if clean { &state.live_c } else { &state.live_d };
    let p = paint(clean);
    let ease = ease_of(clean);
    let t_row = ease_at(live.fade_at, 280.);
    let t_col = ease_at(live.fade_at, 220.);
    let t_alpha = ease_at(live.fade_at, 260.);
    let card = current(&snap, clean);
    let field_h = if snap.other_open && !snap.sent { field_px(live, clean) } else { 36. };
    let scene = card.map(|card| layout(card, clean, snap.pick, snap.sub, snap.sent, snap.other_open && !snap.sent, field_h, &snap.draft, &snap.answer, snap.answer_on));
    let origin = origin_of(&snap, clean).unwrap_or(0);
    let final_ = snap.pick.is_some() && !asking(&snap, clean);
    let flagged = if state.hover_clean == clean { state.flag_hover } else { None };
    let shown_flag = if final_ { None } else { flagged.or(snap.flag) };
    let focus = focus_handle(&state.focus, cx);
    let wait = waiting(&snap, clean);
    let total = deck(clean).len();
    let head_w = if clean { FontWeight::MEDIUM } else { FontWeight::SEMIBOLD };
    let count = if wait > 0 { format!("{wait} waiting for you") } else { format!("{} of {total} decided", total - wait) };
    let mut head = div().flex().items_center().gap(px(8.)).min_w_0()
        .child(div().size(px(16.)).flex().items_center().justify_center().child(glyph(Mark::Tree, 16., hue(p.accent))))
        .child(div().font_weight(head_w).text_color(hue(p.strong)).whitespace_nowrap().child("Decisions"))
        .child(div().flex_1().min_w_0().text_size(px(if clean { 12. } else { 13. })).text_color(hue(p.muted)).font_features(nums()).whitespace_nowrap().child(count));
    if wait > 1 {
        let start = (snap.slot as i32 - 3).clamp(0, (wait as i32 - 8).max(0)) as usize;
        let mut dots = div().flex().gap(px(4.));
        for i in start..(start + 8).min(wait) {
            let on = i == snap.slot as usize;
            let side = if on { 5.75 } else { 5. };
            dots = dots.child(div().size(px(side)).rounded(px(if clean { 1.5 } else { 99. })).bg(hue(if on { p.ink } else { p.line_strong })));
        }
        head = head.child(div().flex().items_center().gap(px(10.)).text_size(px(12.)).text_color(hue(p.muted)).font_features(nums()).child(dots).child(div().line_height(px(16.)).child(format!("{} of {wait}", snap.slot as usize + 1))));
    }
    if clean { head = head.mb(px(16.)); } else { head = head.pt(px(8.)).pr(px(14.)).pb(px(12.)).pl(px(12.)); }
    let mut body = div().relative().flex().items_center().justify_center().min_h(px(400.));
    if clean { body = body.pt(px(28.)).pb(px(44.)); }
    else { body = body.pt(px(44.)).px(px(28.)).pb(px(56.)).rounded(px(16.)).bg(hue(p.card)).shadow(body_shadow(false)); }
    if let (Some(card), Some(scene)) = (card, scene.as_ref()) {
        let prev = vis_prev(&snap);
        let now = vis_now(&snap);
        let mut tree = div().relative().w(px(scene.w.max(1.))).h(px(scene.h.max(1.)))
            .child(link_layer(format!("dct-draw-{epoch}-{origin}"), scene.w, scene.h, 1400., tree_links(card, scene, prev, now, &p, clean, t_col, t_alpha), clean));
        if let Some(outcome) = &scene.out {
            let (color, width, alpha) = link_paint(card, now, snap.pick.unwrap_or(0), snap.sub, &p, clean);
            let (x0, y0, x1, y1, down) = if outcome.other {
                (outcome.anchor.right(), outcome.anchor.y + 18., outcome.rect.x, outcome.rect.y + 18., false)
            } else {
                (outcome.anchor.x + 12., outcome.anchor.bottom(), outcome.rect.x, outcome.rect.y + 16f32.min(outcome.rect.h * 0.5), true)
            };
            tree = tree.child(link_layer(format!("dct-out-{epoch}-{origin}"), scene.w, scene.h, 500., vec![Ink { x0, y0, x1, y1, down, color: scale_alpha(color, alpha), width, delay: 120., dur: 380. }], clean));
        }
        tree = tree.child(node(live, scene.root, origin, epoch, ease, 40, false, root_face(card, clean, &p)));
        for (i, row) in scene.rows.iter().enumerate() {
            let index = i as u8;
            let other = i == card.options.len();
            let row_a = lerp(row_alpha(prev, index), row_alpha(now, index), t_row);
            if other {
                tree = tree.child(other_node(state, &snap, live, index, row.opt, origin, epoch, clean, &p, ease, row_a.max(0.001), cx));
                continue;
            }
            let opt = &card.options[i];
            let hot = now.pick == Some(index) || (now.pick.is_none() && now.hover == Some(index));
            let press = snap.pressed == Some(index) && !snap.press_sub;
            let alive = row_a > 0.01;
            tree = tree.child(wire(node(live, row.opt, origin, epoch, ease, 140 + i as u64 * 80, press, opt_face(opt, index, hot, clean, &p)).opacity(row_a.max(0.001)), alive, clean, index, false, cx));
            if let Some(leaf) = row.leaf {
                tree = tree.child(placed(format!("dct-leaf-{epoch}-{origin}-{i}"), leaf, row_a.max(0.001), rise(leaf_face(card, opt, clean, &p, shown_flag, cx), format!("dct-leaf-in-{epoch}-{origin}-{i}"), 300 + i as u64 * 80, 420, -8., 0., ease, true)));
            }
            if let (Some(follow), Some(subq)) = (opt.next, row.subq) {
                let rest = (row_a * lerp(sub_alpha(prev, index), sub_alpha(now, index), t_row)).max(0.001);
                let asking_now = asking_vis(card, now) && now.pick == Some(index);
                let mut block = div().id(format!("dct-sub-{epoch}-{origin}-{i}")).absolute().left(px(subq.x)).top(px(subq.y)).w(px((scene.w - subq.x).max(subq.w))).opacity(rest)
                    .child(rise(subq_face(follow.question, subq.w, asking_now, clean, &p), format!("dct-subq-{epoch}-{origin}-{i}"), 300 + i as u64 * 80, 420, -8., 0., ease, false));
                for (j, sopt) in follow.options.iter().enumerate() {
                    let rect = row.subs[j];
                    let local = Rect { x: rect.x - subq.x, y: rect.y - subq.y, w: rect.w, h: rect.h };
                    let sa = lerp(sopt_alpha(prev, index, j as u8), sopt_alpha(now, index, j as u8), t_row).max(0.001);
                    let hot = asking_now && (now.hover == Some(j as u8) || now.sub == Some(j as u8));
                    let scale = if snap.press_sub && snap.pressed == Some(j as u8) && snap.pick == Some(index) { press_scale(live.press_at) } else { 1. };
                    block = block.child(sopt_node(state, card, sopt, index, j as u8, squish(local, scale), origin, epoch, clean, &p, ease, i, sa, asking_now, hot, shown_flag, sa > 0.01, cx));
                }
                tree = tree.child(block);
            }
        }
        if let Some(outcome) = &scene.out {
            tree = tree.child(placed(format!("dct-outcome-{epoch}-{origin}"), outcome.rect, 1., rise(outcome_face(card, &snap, clean, &p, epoch, origin), format!("dct-out-in-{epoch}-{origin}"), 320, 360, -8., 0., ease, true)));
        }
        if let Some(flag) = shown_flag {
            if let Some(bit) = flag_bits(card).get(flag as usize).copied() {
                if let Some((_, rect)) = scene.flags.iter().find(|(k, _)| *k == flag) {
                    tree = tree.child(tip_el(bit, *rect, scene, epoch, origin, flag, clean, &p, ease));
                }
            }
        }
        let tree_el = if snap.leaving {
            tree.with_animation(format!("dct-leave-{epoch}-{origin}"), Animation::new(Duration::from_millis(260)).with_easing(ease_css), |el, t| el.opacity((1. - t).max(0.001))).into_any_element()
        } else { tree.into_any_element() };
        body = body.child(tree_el);
    } else {
        body = body.child(rise(empty_face(clean, &p), format!("dct-empty-{epoch}-{}", clean as u8), 0, 360, 0., 6., ease, false));
    }
    if let Some(card) = current(&snap, clean) {
        if asking(&snap, clean) || snap.pick.is_none() {
            let n = if asking(&snap, clean) {
                snap.pick.and_then(|i| card.options.get(i as usize)).and_then(|opt| opt.next).map(|f| f.options.len()).unwrap_or(1)
            } else { card.options.len() + 1 };
            let n = n.min(9);
            body = body.child(hint_el(asking(&snap, clean), n, wait > 1, clean, &p, ease, epoch, origin));
        }
    }
    let busy = live.fade_at.elapsed() < Duration::from_millis(420) || live.press_at.elapsed() < Duration::from_millis(400) || (live.open && live.field_at.elapsed() < Duration::from_millis(280)) || snap.leaving;
    let mut root = div().id("decision-tree").w(px(900.)).font_family("Inter").text_size(px(if clean { 13. } else { 14. })).line_height(px(20.)).text_color(hue(p.text)).track_focus(&focus).tab_index(-1)
        .on_mouse_down(MouseButton::Left, cx.listener(move |g, _: &MouseDownEvent, window, cx| {
            if let Some(handle) = g.decision_tree.focus.borrow().clone() { handle.focus(window, cx); }
            g.decision_tree.seize(clean);
            cx.notify();
        }))
        .on_key_down(cx.listener(move |g, ev: &KeyDownEvent, _, cx| { if g.decision_tree.on_key(clean, &ev.keystroke) { cx.notify(); } }))
        .child(head).child(body);
    if !clean { root = root.p(px(4.)).rounded(px(20.)).bg(hue(p.tray)); }
    if busy {
        root = root.child(div().w(px(0.)).h(px(0.)).with_animation(format!("dct-pump-{epoch}-{}-{}", live.fade_n, live.press_clock as i32), Animation::new(Duration::from_millis(420)), |el, _| el));
    }
    root.into_any_element()
}
fn wire(el: Stateful<Div>, alive: bool, clean: bool, index: u8, sub: bool, cx: &mut Context<Gallery>) -> Stateful<Div> {
    if !alive { return el; }
    el.on_hover(cx.listener(move |g, on: &bool, _, cx| { g.decision_tree.point(clean, index, sub, *on); cx.notify(); }))
        .on_click(cx.listener(move |g, _, _, cx| { g.decision_tree.choose(clean, index, sub); cx.notify(); }))
        .cursor_pointer()
}
fn node(live: &Live, rect: Rect, origin: usize, epoch: u32, ease: fn(f32) -> f32, delay: u64, press: bool, face: AnyElement) -> Stateful<Div> {
    let rect = squish(rect, if press { press_scale(live.press_at) } else { 1. });
    div().id(format!("dct-n-{epoch}-{origin}-{delay}")).absolute().left(px(rect.x)).top(px(rect.y)).w(px(rect.w)).h(px(rect.h))
        .child(rise(face, format!("dct-in-{epoch}-{origin}-{delay}"), delay, 420, -8., 0., ease, true))
}
fn placed(id: String, rect: Rect, alpha: f32, child: AnyElement) -> Stateful<Div> {
    div().id(id).absolute().left(px(rect.x)).top(px(rect.y)).w(px(rect.w)).h(px(rect.h)).opacity(alpha).child(child)
}
fn root_face(card: &Card, clean: bool, p: &Paint) -> AnyElement {
    let weight = if clean { FontWeight::MEDIUM } else { FontWeight::SEMIBOLD };
    let mut who = div().flex().gap(px(10.)).min_w_0();
    who = if clean { who.items_center() } else { who.items_start() };
    who = who.child(div().size(px(28.)).flex_shrink_0().rounded(px(if clean { 6. } else { 7. })).bg(hue(p.card)).shadow(avatar_shadow(clean)).overflow_hidden().flex().items_center().justify_center().child(glyph(card.mark, 14., hue(p.strong))));
    let mut meta = div().flex().flex_col().flex_1().min_w_0().gap(px(1.));
    if clean {
        meta = meta.child(div().text_size(px(13.)).line_height(px(18.)).font_weight(FontWeight::MEDIUM).text_color(hue(p.ink)).whitespace_nowrap().child(card.agent))
            .child(div().text_size(px(12.)).line_height(px(16.)).text_color(hue(p.muted)).whitespace_nowrap().child(card.model));
    } else {
        meta = meta.child(div().flex().flex_wrap().items_center().gap_x(px(8.)).gap_y(px(4.))
            .child(div().text_size(px(13.)).line_height(px(18.)).font_weight(FontWeight::SEMIBOLD).text_color(hue(p.ink)).child(card.agent))
            .child(risk_pill(card.high, false, p)))
            .child(div().text_size(px(12.)).line_height(px(16.)).text_color(hue(p.muted)).whitespace_nowrap().child(card.model));
    }
    let mut face = div().relative().size_full().rounded(px(radius(clean))).bg(hue(p.card)).shadow(card_shadow(clean)).pt(px(14.)).px(px(16.)).pb(px(15.)).flex().flex_col().gap(px(10.))
        .child(who.child(meta))
        .child(div().text_size(px(if clean { 13.5 } else { 14. })).line_height(px(20.)).font_weight(weight).text_color(hue(p.strong)).whitespace_normal().child(card.question))
        .child(div().mt(px(-4.)).text_size(px(12.)).line_height(px(17.)).text_color(hue(p.muted)).whitespace_normal().child(card.context));
    if clean { face = face.child(div().absolute().top(px(-26.)).left(px(2.)).child(risk_pill(card.high, true, p))); }
    face.into_any_element()
}
fn risk_pill(high: bool, clean: bool, p: &Paint) -> Div {
    div().h(px(20.)).px(px(if clean { 7. } else { 8. })).rounded(px(if clean { 5. } else { 999. })).flex().items_center()
        .bg(hue(if high { p.high_bg } else { p.mid_bg })).text_size(px(11.5)).line_height(px(20.)).font_weight(FontWeight::MEDIUM)
        .text_color(hue(if high { p.high_fg } else { p.mid_fg })).child(if high { "High risk" } else { "Medium risk" })
}
fn opt_face(opt: &Branch, index: u8, hot: bool, clean: bool, p: &Paint) -> AnyElement {
    let mut face = div().size_full().rounded(px(radius(clean))).bg(hue(p.card)).shadow(opt_shadow(clean, opt.pick, hot)).px(px(12.)).pt(px(9.)).pb(px(9.)).flex().flex_col().justify_center().gap(px(2.))
        .child(div().flex().items_center().gap(px(8.))
            .child(kbd_el(index + 1, clean, p, false))
            .child(name_el(opt, clean, p, 13.)));
    if opt.pick { face = face.child(div().ml(px(if clean { 24. } else { 26. })).text_size(px(11.5)).line_height(px(14.)).text_color(hue(p.accent)).child("Agent's pick")); }
    face.into_any_element()
}
fn name_el(opt: &Branch, clean: bool, p: &Paint, size: f32) -> Div {
    let mut row = div().flex().items_center().gap(px(7.)).min_w_0().flex_1();
    if let Some(mark) = opt.mark {
        row = row.child(div().size(px(18.)).flex_shrink_0().rounded(px(5.)).bg(hue(p.card)).shadow(card_shadow(clean)).overflow_hidden().flex().items_center().justify_center().child(glyph(mark, 11., hue(p.strong))));
    }
    row.child(div().text_size(px(size)).line_height(px(18.)).font_weight(FontWeight::MEDIUM).text_color(hue(p.ink)).whitespace_normal().child(opt.label))
}
fn kbd_el(n: u8, clean: bool, p: &Paint, off: bool) -> Div {
    let side = if clean { 16. } else { 18. };
    div().min_w(px(side)).h(px(side)).px(px(4.)).rounded(px(if clean { 4. } else { 5. })).bg(hue(p.fill)).flex().items_center().justify_center()
        .text_size(px(10.5)).line_height(px(side)).font_weight(FontWeight::MEDIUM).text_color(hue(p.muted)).opacity(if off { 0. } else { 1. }).child(format!("{n}"))
}
fn leaf_face(card: &Card, opt: &Branch, clean: bool, p: &Paint, shown: Option<u8>, cx: &mut Context<Gallery>) -> AnyElement {
    let mut face = div().rounded(px(radius(clean))).bg(hue(p.leaf)).shadow(leaf_shadow(clean)).px(px(12.)).pt(px(8.)).pb(px(8.));
    let effects = effects_el(card, opt.lines, clean, p, 12.5, 18., shown, cx);
    if clean {
        face = face.flex().items_center().gap(px(12.)).child(effects);
        if !opt.apps.is_empty() { face = face.child(apps_el(opt.apps, clean, p)); }
    } else { face = face.flex().flex_col().gap(px(3.)).child(effects); }
    face.into_any_element()
}
fn effects_el(card: &Card, lines: &[Line], clean: bool, p: &Paint, size: f32, lh: f32, shown: Option<u8>, cx: &mut Context<Gallery>) -> Div {
    let mut col = div().flex().flex_col().gap(px(if clean { 1. } else { 3. })).min_w_0();
    for line in lines { col = col.child(rich_line(card, line, clean, p, size, lh, shown, cx)); }
    col
}
fn rich_line(card: &Card, line: &Line, clean: bool, p: &Paint, size: f32, lh: f32, shown: Option<u8>, cx: &mut Context<Gallery>) -> Div {
    let mut row = div().flex().flex_wrap().items_center().min_w_0();
    for bit in line.bits {
        if bit.note.is_some() {
            let idx = flag_at(card, bit).unwrap_or(0);
            let hot = shown == Some(idx);
            row = row.child(div().id(format!("dct-flag-{idx}-{}", bit.text.len())).flex().items_center().px(px(2.)).py(px(1.)).mx(px(-1.)).rounded(px(if clean { 3. } else { 4. })).bg(hue(if hot { p.flag_hot } else { p.flag_bg })).shadow(flag_shadow(hot, clean)).text_size(px(size)).line_height(px(lh)).text_color(hue(p.flag_ink))
                .on_hover(cx.listener(move |g, on: &bool, _, cx| { g.decision_tree.pin_flag(clean, if *on { Some(idx) } else { None }); cx.notify(); }))
                .cursor_pointer().child(bit.text));
        } else {
            row = row.child(div().text_size(px(size)).line_height(px(lh)).text_color(hue(p.text)).child(bit.text));
        }
    }
    row
}
fn flag_at(card: &Card, bit: &Bit) -> Option<u8> {
    flag_bits(card).iter().position(|item| std::ptr::eq(*item, bit)).map(|i| i as u8)
}
fn apps_el(apps: &[Mark], clean: bool, p: &Paint) -> Div {
    let mut row = div().flex().flex_shrink_0();
    for (i, mark) in apps.iter().enumerate() {
        let mut app = div().size(px(20.)).rounded(px(6.)).bg(hue(p.card)).shadow(app_shadow(clean)).overflow_hidden().flex().items_center().justify_center().child(glyph(*mark, 12., hue(p.strong)));
        if i > 0 { app = app.ml(px(-3.)); }
        row = row.child(app);
    }
    row
}
fn subq_face(question: &'static str, w: f32, asking: bool, clean: bool, p: &Paint) -> AnyElement {
    div().w(px(w)).rounded(px(radius(clean))).bg(hue(p.card)).shadow(if asking { raised_shadow(clean) } else { card_shadow(clean) }).px(px(10.)).pt(px(6.)).pb(px(6.))
        .text_size(px(12.5)).line_height(px(17.)).font_weight(FontWeight::MEDIUM).text_color(hue(p.ink)).whitespace_normal().child(question).into_any_element()
}
fn sopt_node(_state: &DecisionTreeState, card: &Card, opt: &Branch, branch: u8, j: u8, rect: Rect, origin: usize, epoch: u32, clean: bool, p: &Paint, ease: fn(f32) -> f32, row: usize, alpha: f32, kbd: bool, hot: bool, shown: Option<u8>, alive: bool, cx: &mut Context<Gallery>) -> Stateful<Div> {
    let mut top = div().flex().flex_wrap().items_center().gap_x(px(8.)).gap_y(px(2.));
    if kbd { top = top.child(kbd_el(j + 1, clean, p, false)); }
    top = top.child(name_el(opt, clean, p, 12.5));
    if opt.pick { top = top.child(div().text_size(px(11.5)).line_height(px(14.)).text_color(hue(p.accent)).child("Agent's pick")); }
    let mut face = div().rounded(px(radius(clean))).bg(hue(p.card)).shadow(opt_shadow(clean, opt.pick, hot)).px(px(10.)).pt(px(6.)).pb(px(7.)).flex().flex_col().gap(px(2.)).child(top);
    if !opt.lines.is_empty() || !opt.apps.is_empty() {
        let mut effects = div().flex().items_center().gap(px(10.));
        if !opt.lines.is_empty() { effects = effects.child(effects_el(card, opt.lines, clean, p, 12., 17., shown, cx)); }
        if !opt.apps.is_empty() { effects = effects.child(apps_el(opt.apps, clean, p)); }
        face = face.child(effects);
    }
    wire(div().id(format!("dct-sopt-{epoch}-{origin}-{branch}-{j}")).absolute().left(px(rect.x)).top(px(rect.y)).w(px(rect.w)).h(px(rect.h)).opacity(alpha)
        .child(rise(face.into_any_element(), format!("dct-sopt-in-{epoch}-{origin}-{branch}-{j}"), 560 + row as u64 * 80 + j as u64 * 60, 420, -8., 0., ease, true)), alive, clean, j, true, cx)
}
fn other_node(_state: &DecisionTreeState, snap: &Snap, live: &Live, index: u8, rect: Rect, origin: usize, epoch: u32, clean: bool, p: &Paint, ease: fn(f32) -> f32, alpha: f32, cx: &mut Context<Gallery>) -> Stateful<Div> {
    let open = snap.other_open || snap.sent;
    let rect = squish(rect, if snap.pressed == Some(index) && !snap.press_sub { press_scale(live.press_at) } else { 1. });
    let face = if snap.sent && snap.pick == Some(index) {
        div().size_full().rounded(px(radius(clean))).bg(hue(p.card)).shadow(other_shadow(false, clean)).px(px(12.)).pt(px(6.)).pb(px(6.)).text_size(px(13.)).line_height(px(20.)).text_color(hue(p.ink)).whitespace_normal().child(snap.draft.clone()).into_any_element()
    } else if snap.other_open {
        let text = if snap.draft.is_empty() { "Tell the agent what to do instead…" } else { snap.draft.as_str() };
        let color = if snap.draft.is_empty() { p.muted } else { p.ink };
        div().size_full().rounded(px(radius(clean))).bg(hue(p.card)).shadow(other_shadow(true, clean)).px(px(12.)).pt(px(6.)).pb(px(6.))
            .child(div().flex().flex_wrap().items_center().w_full().text_size(px(13.)).line_height(px(20.)).text_color(hue(color)).whitespace_normal().child(text.to_string())
                .child(div().w(px(1.)).h(px(16.)).ml(px(1.)).bg(hue(p.ink)).with_animation(format!("dct-caret-{epoch}-{origin}"), Animation::new(Duration::from_millis(1000)).repeat(), |el, t| el.opacity(if t < 0.5 { 1. } else { 0. }))))
            .into_any_element()
    } else {
        let hot = snap.pick.is_none() && snap.hover == Some(index);
        div().size_full().rounded(px(radius(clean))).shadow(if hot { hot_shadow(clean) } else { other_shadow(false, clean) }).px(px(12.)).flex().items_center().gap(px(8.))
            .child(kbd_el(index + 1, clean, p, false))
            .child(div().text_size(px(13.)).line_height(px(18.)).text_color(hue(p.muted)).child("Other…"))
            .into_any_element()
    };
    wire(div().id(format!("dct-other-{epoch}-{origin}")).absolute().left(px(rect.x)).top(px(rect.y)).w(px(rect.w)).h(px(rect.h)).opacity(alpha.max(0.001))
        .child(rise(face, format!("dct-other-in-{epoch}-{origin}"), 140 + index as u64 * 80, 420, -8., 0., ease, true)), !open && alpha > 0.05, clean, index, false, cx)
}
fn outcome_face(card: &Card, snap: &Snap, clean: bool, p: &Paint, epoch: u32, origin: usize) -> AnyElement {
    let replied = snap.sent;
    let mut face = div().rounded(px(radius(clean))).bg(hue(p.card)).shadow(if replied { lift_shadow(clean) } else { ok_shadow(clean) }).px(px(12.)).pt(px(9.)).pb(px(9.)).flex().flex_col().gap(px(6.));
    let mut head = div().flex().items_center().gap(px(6.)).text_size(px(13.)).font_weight(FontWeight::MEDIUM).text_color(hue(p.ink))
        .child(glyph(Mark::Check, 15., hue(p.ok_fg)));
    if replied {
        head = head.child(format!("Sent to the {}", card.agent.to_lowercase()));
        face = face.child(head);
        if snap.answer_on {
            face = face.child(rise(div().text_size(px(12.5)).line_height(px(18.)).text_color(hue(p.text)).whitespace_normal().child(snap.answer.clone()), format!("dct-answer-{epoch}-{origin}"), 0, 280, 0., 6., ease_of(clean), false));
        } else {
            face = face.child(div().flex().gap(px(4.)).pt(px(6.)).pb(px(4.))
                .child(dot_el(0., p.muted)).child(dot_el(150., p.muted)).child(dot_el(300., p.muted)));
        }
    } else {
        head = head.child("Approved ").child(div().font_weight(FontWeight::NORMAL).text_color(hue(p.muted)).child("· running"));
        face = face.child(head);
    }
    face.into_any_element()
}
fn dot_el(delay: f32, color: u32) -> AnyElement {
    div().size(px(5.)).rounded(px(2.5)).bg(hue(color)).with_animation(format!("dct-dot-{delay}"), Animation::new(Duration::from_millis(1100)).repeat(), move |el, t| {
        let phase = (t + delay / 1100.) % 1.;
        let op = if phase < 0.3 { 0.35 + 0.65 * ease_css(phase / 0.3) } else if phase < 0.6 { 1. - 0.65 * ease_css((phase - 0.3) / 0.3) } else { 0.35 };
        el.opacity(op)
    }).into_any_element()
}
fn tip_el(bit: &Bit, anchor: Rect, scene: &Tree, epoch: u32, origin: usize, flag: u8, clean: bool, p: &Paint, ease: fn(f32) -> f32) -> AnyElement {
    let Some((note, source)) = bit.note else { return div().into_any_element() };
    let w = 300f32.min(scene.w - 20.);
    let h = 78. + wrap_count(note, w - 24., 12.5) as f32 * 18.;
    let mut y = anchor.bottom() + 8.;
    if y + h > scene.h { y = (anchor.y - h - 8.).max(4.); }
    let x = anchor.x.min((scene.w - w - 8.).max(0.));
    let head = if clean { "AGENT'S NOTE" } else { "Agent's note" };
    let face = div().w(px(w)).rounded(px(if clean { 10. } else { 12. })).bg(hue(p.card)).shadow(pop_shadow(clean)).px(px(12.)).pt(px(10.)).pb(px(11.)).flex().flex_col().gap(px(if clean { 2. } else { 4. }))
        .child(div().flex().items_center().gap(px(6.)).text_size(px(if clean { 10. } else { 11.5 })).line_height(px(16.)).font_weight(if clean { FontWeight::MEDIUM } else { FontWeight::SEMIBOLD }).text_color(hue(p.mid_fg)).child(glyph(Mark::Alert, 12., hue(p.mid_fg))).child(head))
        .child(div().text_size(px(12.5)).line_height(px(18.)).text_color(hue(p.ink)).whitespace_normal().child(note))
        .child(div().mt(px(2.)).px(px(7.)).py(px(1.)).flex().items_center().rounded(px(if clean { 4. } else { 5. })).bg(hue(p.fill)).text_size(px(11.5)).line_height(px(16.)).text_color(hue(p.text)).child(source));
    div().absolute().left(px(x)).top(px(y)).child(rise(face, format!("dct-tip-{epoch}-{origin}-{flag}"), 0, 200, 0., 4., ease, false)).into_any_element()
}
fn empty_face(clean: bool, p: &Paint) -> AnyElement {
    div().flex().flex_col().items_center().gap(px(4.))
        .child(div().size(px(44.)).mb(px(8.)).rounded(px(if clean { 10. } else { 14. })).bg(hue(p.card)).shadow(empty_shadow(clean)).flex().items_center().justify_center().text_color(hue(p.ok_fg)).child(glyph(Mark::Check, 22., hue(p.ok_fg))))
        .child(div().text_size(px(15.)).line_height(px(22.)).font_weight(if clean { FontWeight::MEDIUM } else { FontWeight::SEMIBOLD }).text_color(hue(p.strong)).child("All decided"))
        .child(div().text_size(px(13.)).text_color(hue(p.muted)).child("New decisions from your agents show up here."))
        .into_any_element()
}
fn hint_el(then: bool, n: usize, more: bool, clean: bool, p: &Paint, ease: fn(f32) -> f32, epoch: u32, origin: usize) -> AnyElement {
    let side = if clean { 16. } else { 18. };
    let mut row = div().flex().items_center().gap(px(5.)).text_size(px(12.)).text_color(hue(p.muted))
        .child(if then { "Then " } else { "Pick a branch " }).child(kbd_el(1, clean, p, false)).child("–").child(kbd_el(n as u8, clean, p, false));
    if !then && more {
        row = row.child(div().mx(px(3.)).text_color(hue(p.faint)).child("·")).child("next ").child(
            div().min_w(px(side)).h(px(side)).px(px(4.)).rounded(px(if clean { 4. } else { 5. })).bg(hue(p.fill)).flex().items_center().justify_center().text_size(px(10.5)).line_height(px(side)).font_weight(FontWeight::MEDIUM).text_color(hue(p.muted)).child("→"),
        );
    }
    div().absolute().bottom(px(if clean { 8. } else { 16. })).left(px(if clean { 0. } else { 24. }))
        .child(rise(row, format!("dct-hint-{epoch}-{origin}-{then}"), 600, 300, 0., 0., ease, false)).into_any_element()
}
