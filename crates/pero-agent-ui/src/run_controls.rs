//! Run Controls, matching the affectUI Clean and Default previews.
//!
//! The gallery ticks every 50ms. The script waits 900ms, then reveals one
//! token per tick. A click or key sets `auto` off, which skips only the
//! scripted "Keep it to three days" steer. Streaming and the queue keep going.

use std::cell::Cell;
use std::collections::VecDeque;

use gpui_kit::ScrollHandle;

use super::gallery::Gallery;
use super::lanes::Look;

const TICK_MS: f32 = 50.;
const FIRST_MS: f32 = 900.;
const TOKEN_MS: f32 = 50.;
const QUEUE_MS: f32 = 1_100.;
const RING_MS: f32 = 400.;

const PROMPT: &str = r#"Plan four days in Lisbon in March – good food, one day trip, nothing too touristy."#;

const PLAN: &str = r#"Day 1 – Alfama and Graça. Start at the Miradouro da Senhora do Monte before the crowds, then walk down through Graça to a late lunch at a tasca near the Feira da Ladra.

Day 2 – Campo de Ourique and the market. Coffee and a pastel at the old bakery on Rua Saraiva de Carvalho, then lunch at the market stalls and a slow afternoon in Estrela park.

Day 3 – Day trip to Setúbal. Grilled cuttlefish by the harbour, a boat out to see the dolphins in the Sado estuary, back by train for dinner.

Day 4 – Marvila and the river. Small breweries in old warehouses, the tile museum on the way, and sunset along the river at Cais do Sodré."#;

const STEER: &str = r#"Keep it to three days"#;

const THREE: &str = r#"Three days it is – the market moves to Day 1's afternoon.

Day 2 – Day trip to Setúbal. Grilled cuttlefish by the harbour, a boat out to the dolphins in the Sado estuary, the train back in time for dinner.

Day 3 – Marvila and the river. Breweries in old warehouses, the tile museum on the way, and sunset at Cais do Sodré."#;

const PACK_ASK: &str = r#"Add a packing list for March weather"#;

const PACK: &str = r#"March in Lisbon is mild but changeable – around 17 °C by day, cooler and windy by the river at night.

· A light rain jacket and a warm layer for the evenings
· Shoes with grip – the calçada gets slippery when it's wet
· A small day bag for the Setúbal trip, sunglasses and sunscreen"#;

const AGENT: &str = "Trip planner";
const AGENT_ID: &str = "travel";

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

    fn at(index: usize) -> Self {
        match index {
            1 => Self::Edits,
            2 => Self::Full,
            _ => Self::Ask,
        }
    }

    pub(crate) fn label(self) -> &'static str {
        match self {
            Self::Ask => "Ask first",
            Self::Edits => "Auto-edit",
            Self::Full => "Full access",
        }
    }

    pub(crate) fn hint(self) -> &'static str {
        match self {
            Self::Ask => "Asks before every change",
            Self::Edits => "Edits files, asks for the rest",
            Self::Full => "Runs commands without asking",
        }
    }
}

#[derive(Clone, Debug)]
pub(crate) struct Steer {
    pub(crate) at: usize,
    pub(crate) text: String,
    pub(crate) born: f32,
}

#[derive(Clone, Debug)]
pub(crate) struct Queued {
    pub(crate) id: u32,
    pub(crate) text: String,
    pub(crate) born: f32,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(super) enum RunAction {
    Stop,
    Resume,
    Retry,
    Steer,
    Queue,
}

pub(super) struct RunControlsState {
    pub(crate) motion: f32,
    pub(crate) phase: Phase,
    pub(crate) phase_at: f32,
    pub(crate) turn_at: f32,
    pub(crate) answer: String,
    pub(crate) steers: Vec<Steer>,
    pub(crate) prompt: Option<String>,
    pub(crate) queue: VecDeque<Queued>,
    pub(crate) mode: Mode,
    pub(crate) perm: Perm,
    pub(crate) menu: bool,
    pub(crate) menu_index: usize,
    pub(crate) menu_at: f32,
    pub(crate) took: Option<f32>,
    pub(crate) follow: bool,
    pub(crate) scroll: ScrollHandle,
    pub(crate) auto: bool,
    tokens: VecDeque<String>,
    plan: bool,
    wait: f32,
    queue_left: f32,
    run_started: f32,
    next_id: u32,
    drawn: usize,
    ring_from: f32,
    ring_goal: f32,
    ring_t: f32,
    controls: Cell<u8>,
    controls_at: Cell<f32>,
}

impl RunControlsState {
    pub(super) fn new() -> Self {
        Self {
            motion: 0.,
            phase: Phase::Running,
            phase_at: 0.,
            turn_at: 0.,
            answer: String::new(),
            steers: Vec::new(),
            prompt: Some(PROMPT.to_string()),
            queue: VecDeque::from([Queued { id: 1, text: PACK_ASK.to_string(), born: 0. }]),
            mode: Mode::Act,
            perm: Perm::Ask,
            menu: false,
            menu_index: 0,
            menu_at: 0.,
            took: None,
            follow: true,
            scroll: ScrollHandle::new(),
            auto: true,
            tokens: tokenize(PLAN),
            plan: true,
            wait: FIRST_MS,
            queue_left: -1.,
            run_started: 0.,
            next_id: 2,
            drawn: 0,
            ring_from: 0.34,
            ring_goal: 0.34,
            ring_t: 0.,
            controls: Cell::new(255),
            controls_at: Cell::new(0.),
        }
    }

    /// Composer hint. The demo textarea uses the steer sentence only while a
    /// run is in progress (`status === "running"`); every other phase asks.
    pub(crate) fn composer_placeholder(&self) -> &'static str {
        if self.phase == Phase::Running {
            "Steer the agent, or queue what's next\u{2026}"
        } else {
            "Ask the agent\u{2026}"
        }
    }

    pub(super) fn tick(&mut self) {
        self.motion += TICK_MS;
        if self.phase == Phase::Running {
            self.wait -= TICK_MS;
            if self.wait <= 0. {
                if let Some(token) = self.tokens.pop_front() {
                    self.answer.push_str(&token);
                    self.maybe_auto_steer();
                    self.sync_ring();
                    self.wait = TOKEN_MS;
                } else {
                    self.finish();
                }
            }
        } else if self.phase == Phase::Done && self.queue_left >= 0. {
            self.queue_left -= TICK_MS;
            if self.queue_left <= 0. {
                self.queue_left = -1.;
                if let Some(item) = self.queue.pop_front() {
                    self.send(item.text);
                }
            }
        }
        if self.answer.len() != self.drawn {
            if self.follow {
                self.scroll.scroll_to_bottom();
            }
            self.drawn = self.answer.len();
        }
    }

    pub(super) fn apply(&mut self, action: RunAction, draft: &str) -> bool {
        self.nudge();
        let draft = draft.trim();
        match action {
            RunAction::Stop => self.stop_run(),
            RunAction::Resume => self.resume_run(),
            RunAction::Retry => self.retry_run(),
            RunAction::Steer if !draft.is_empty() => {
                self.submit(draft);
                return true;
            }
            RunAction::Queue if !draft.is_empty() => {
                self.enqueue(draft);
                return true;
            }
            _ => {}
        }
        false
    }

    pub(crate) fn nudge(&mut self) {
        self.auto = false;
    }

    pub(crate) fn stop_run(&mut self) {
        self.menu = false;
        if self.phase == Phase::Running {
            self.phase = Phase::Stopped;
            self.phase_at = self.motion;
        }
    }

    pub(crate) fn resume_run(&mut self) {
        self.menu = false;
        if self.phase != Phase::Stopped {
            return;
        }
        self.phase = Phase::Running;
        self.phase_at = self.motion;
        self.wait = if self.answer.is_empty() { FIRST_MS } else { TOKEN_MS };
    }

    pub(crate) fn retry_run(&mut self) {
        self.menu = false;
        if self.phase == Phase::Running {
            return;
        }
        if let Some(prompt) = self.prompt.clone() {
            self.send(prompt);
        }
    }

    pub(crate) fn dismiss(&mut self) {
        self.nudge();
        self.menu = false;
        self.tokens.clear();
        self.prompt = None;
        self.answer.clear();
        self.steers.clear();
        self.plan = false;
        self.phase = Phase::Idle;
        self.phase_at = self.motion;
        self.took = None;
        self.queue_left = -1.;
        self.sync_ring();
    }

    pub(crate) fn set_mode(&mut self, mode: Mode) {
        self.nudge();
        self.mode = mode;
        self.menu = false;
    }

    pub(crate) fn set_perm(&mut self, perm: Perm) {
        self.nudge();
        self.menu = false;
        if self.mode != Mode::Chat {
            self.perm = perm;
        }
    }

    pub(crate) fn toggle_menu(&mut self) {
        self.nudge();
        if self.mode == Mode::Chat {
            self.menu = false;
            return;
        }
        self.menu = !self.menu;
        if self.menu {
            self.menu_at = self.motion;
            self.menu_index = self.perm.index();
        }
    }

    pub(crate) fn close_menu(&mut self) {
        self.menu = false;
    }

    pub(crate) fn menu_move(&mut self, delta: i32) {
        if self.menu {
            self.menu_index = (self.menu_index as i32 + delta).rem_euclid(3) as usize;
        }
    }

    pub(crate) fn menu_edge(&mut self, end: bool) {
        if self.menu {
            self.menu_index = if end { 2 } else { 0 };
        }
    }

    pub(crate) fn menu_pick(&mut self) {
        if self.menu {
            self.set_perm(Perm::at(self.menu_index));
        }
    }

    pub(crate) fn unqueue(&mut self, id: u32) {
        self.nudge();
        self.menu = false;
        self.queue.retain(|item| item.id != id);
        if self.phase == Phase::Done {
            self.queue_left = if self.queue.is_empty() { -1. } else { QUEUE_MS };
        }
    }

    pub(crate) fn on_log_scroll(&mut self, delta_y: f32) {
        if delta_y > 0.5 {
            self.follow = false;
        }
        let max = self.scroll.max_offset().y.as_f32();
        let gap = self.scroll.offset().y.as_f32() + max;
        if max < 8. || gap < 24. {
            self.follow = true;
        }
    }

    pub(crate) fn control_age(&self, kind: u8) -> f32 {
        if self.controls.get() != kind {
            self.controls.set(kind);
            self.controls_at.set(self.motion);
        }
        self.motion - self.controls_at.get()
    }

    pub(crate) fn ring(&self) -> f32 {
        let u = ease_out(((self.motion - self.ring_t) / RING_MS).clamp(0., 1.));
        self.ring_from + (self.ring_goal - self.ring_from) * u
    }

    pub(crate) fn context(&self) -> f32 {
        context_ratio(&self.answer)
    }

    fn submit(&mut self, text: &str) {
        self.menu = false;
        if self.phase == Phase::Running {
            self.insert_steer(text);
        } else {
            self.send(text.to_string());
        }
    }

    fn enqueue(&mut self, text: &str) {
        self.menu = false;
        self.queue.push_back(Queued { id: self.next_id, text: text.to_string(), born: self.motion });
        self.next_id += 1;
        if self.phase == Phase::Done {
            self.queue_left = QUEUE_MS;
        }
    }

    fn send(&mut self, text: String) {
        let fresh = self.prompt.is_none();
        self.menu = false;
        self.plan = text == PROMPT;
        let script = if text == PROMPT {
            PLAN.to_string()
        } else if text == PACK_ASK {
            PACK.to_string()
        } else {
            first_pass(&text)
        };
        self.prompt = Some(text);
        self.answer.clear();
        self.steers.clear();
        self.tokens = tokenize(&script);
        self.took = None;
        self.phase = Phase::Running;
        self.phase_at = self.motion;
        self.wait = FIRST_MS;
        self.run_started = self.motion;
        self.follow = true;
        self.queue_left = -1.;
        if fresh {
            self.turn_at = self.motion;
        }
        self.sync_ring();
    }

    fn insert_steer(&mut self, text: &str) {
        self.steers.push(Steer { at: self.answer.len(), text: text.to_string(), born: self.motion });
        let next = if text == STEER {
            THREE.to_string()
        } else {
            let rest: String = self.tokens.iter().cloned().collect();
            let cleaned = text.trim_end_matches(['.', '!']);
            format!(" Noted – {}. {rest}", cleaned.to_lowercase())
        };
        self.tokens = tokenize(&next);
    }

    fn maybe_auto_steer(&mut self) {
        if self.auto && self.plan && self.answer.chars().count() > 100 && self.answer.ends_with("\n\n") {
            self.plan = false;
            self.insert_steer(STEER);
        }
    }

    fn finish(&mut self) {
        self.phase = Phase::Done;
        self.phase_at = self.motion;
        self.took = Some((self.motion - self.run_started) / 1_000.);
        self.queue_left = if self.queue.is_empty() { -1. } else { QUEUE_MS };
    }

    fn sync_ring(&mut self) {
        let goal = context_ratio(&self.answer);
        if (goal - self.ring_goal).abs() < 0.000_5 {
            return;
        }
        self.ring_from = self.ring();
        self.ring_goal = goal;
        self.ring_t = self.motion;
    }
}

pub(super) fn apply_run_action(
    gallery: &mut Gallery,
    action: RunAction,
    window: &mut gpui_kit::Window,
    cx: &mut gpui_kit::Context<Gallery>,
) {
    let draft = gallery.run_controls_input.read(cx).value();
    if gallery.run_controls.apply(action, &draft) {
        gallery.run_controls_input.update(cx, |input, cx| input.set_value("", window, cx));
    }
    cx.notify();
}

pub(super) fn run_controls_view(
    state: &RunControlsState,
    input: &gpui_kit::Entity<gpui_kit::component::input::InputState>,
    look: Look,
    cx: &mut gpui_kit::Context<Gallery>,
) -> gpui_kit::AnyElement {
    super::run_controls_view::view(state, input, look, cx)
}

pub(crate) fn agent_name() -> &'static str {
    AGENT
}

pub(crate) fn agent_id() -> &'static str {
    AGENT_ID
}

pub(crate) fn word_like(text: &str) -> usize {
    if text.trim().is_empty() {
        return 0;
    }
    let mut count = 0;
    let mut in_word = false;
    for ch in text.chars() {
        let word = ch.is_alphanumeric();
        if word && !in_word {
            count += 1;
        }
        in_word = word;
    }
    count
}

pub(crate) fn context_ratio(answer: &str) -> f32 {
    let words = if answer.trim().is_empty() { 0. } else { answer.split_whitespace().count() as f32 };
    (0.34 + words * 0.0021).min(0.96)
}

pub(crate) fn format_clock(seconds: f32) -> String {
    let total = seconds.max(0.).round() as u32;
    let hours = total / 3_600;
    let minutes = (total % 3_600) / 60;
    let secs = total % 60;
    if hours > 0 { format!("{hours}:{minutes:02}:{secs:02}") } else { format!("{minutes}:{secs:02}") }
}

pub(crate) fn pixel_bits(id: &str) -> [bool; 9] {
    let mut t: u32 = 0;
    for ch in id.chars() {
        t = t.wrapping_mul(31).wrapping_add(ch as u32);
    }
    for i in 0..64u32 {
        let n = (t >> (i % 26)) & 63;
        let mut bits = [false; 9];
        let mut count = 0u32;
        for row in 0..3u32 {
            let left = ((n >> (row * 2)) & 1) == 1;
            let mid = ((n >> (row * 2 + 1)) & 1) == 1;
            bits[(row * 3) as usize] = left;
            bits[(row * 3 + 1) as usize] = mid;
            bits[(row * 3 + 2) as usize] = left;
            count += u32::from(left) * 2 + u32::from(mid);
        }
        if count >= 5 {
            return bits;
        }
        t = t.wrapping_mul(1_103_515_245).wrapping_add(12_345);
    }
    [true, false, true, false, true, false, true, false, true]
}

pub(crate) fn ease_out(t: f32) -> f32 {
    bez(t, 0.22, 1., 0.36, 1.)
}

pub(crate) fn ease_css(t: f32) -> f32 {
    bez(t, 0.25, 0.1, 0.25, 1.)
}

pub(crate) fn ease_io(t: f32) -> f32 {
    bez(t, 0.42, 0., 0.58, 1.)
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

fn tokenize(text: &str) -> VecDeque<String> {
    let mut out = VecDeque::new();
    let mut chars = text.char_indices().peekable();
    while let Some((start, ch)) = chars.next() {
        let word = !ch.is_whitespace();
        let mut end = start + ch.len_utf8();
        if word {
            while let Some(&(i, c)) = chars.peek() {
                if c.is_whitespace() {
                    break;
                }
                chars.next();
                end = i + c.len_utf8();
            }
        }
        while let Some(&(i, c)) = chars.peek() {
            if !c.is_whitespace() {
                break;
            }
            chars.next();
            end = i + c.len_utf8();
        }
        out.push_back(text[start..end].to_string());
    }
    out
}

fn first_pass(text: &str) -> String {
    let count = text.chars().count();
    let shown = if count <= 60 {
        text.to_string()
    } else {
        format!("{}…", text.chars().take(57).collect::<String>())
    };
    format!(
        "Here's a first pass at “{shown}”. I'll keep it short and to the point, then you can steer me if it should go a different way – or stop me and pick it up later from where I left off."
    )
}

pub(crate) const SEND_A: &str = "M12 5.5V19";
pub(crate) const SEND_B: &str = "M18 11C18 11 13.5811 5.00001 12 5C10.4188 4.99999 6 11 6 11";
pub(crate) const PLAY: &str = "M18.8906 12.846C18.5371 14.189 16.8667 15.138 13.5257 17.0361C10.296 18.8709 8.6812 19.7884 7.37983 19.4196C6.8418 19.2671 6.35159 18.9776 5.95624 18.5787C5 17.6139 5 15.7426 5 12C5 8.2574 5 6.3861 5.95624 5.42132C6.35159 5.02245 6.8418 4.73288 7.37983 4.58042C8.6812 4.21165 10.296 5.12907 13.5257 6.96393C16.8667 8.86197 18.5371 9.811 18.8906 11.154C19.0365 11.7084 19.0365 12.2916 18.8906 12.846Z";
pub(crate) const RETRY: &str = "M20.0092 2V5.13219C20.0092 5.42605 19.6418 5.55908 19.4537 5.33333C17.6226 3.2875 14.9617 2 12 2C6.47715 2 2 6.47715 2 12C2 17.5228 6.47715 22 12 22C17.5228 22 22 17.5228 22 12";
pub(crate) const CLOSE: &str = "M18 6L6.00081 17.9992M17.9992 18L6 6.00085";
pub(crate) const STEER_A: &str = "M4 3V5.07692C4 7.07786 4 8.07833 4.14533 8.91545C4.94529 13.5235 8.90656 17.1376 13.9574 17.8674C14.8749 18 16.8068 18 19 18";
pub(crate) const STEER_B: &str = "M17 21C17.6068 20.4102 20 18.8403 20 18C20 17.1597 17.6068 15.5898 17 15";
pub(crate) const QUEUE_A: &str = "M18 18H6C5.05719 18 4.58579 18 4.29289 17.7071C4 17.4142 4 16.9428 4 16C4 15.0572 4 14.5858 4.29289 14.2929C4.58579 14 5.05719 14 6 14H18C18.9428 14 19.4142 14 19.7071 14.2929C20 14.5858 20 15.0572 20 16C20 16.9428 20 17.4142 19.7071 17.7071C19.4142 18 18.9428 18 18 18Z";
pub(crate) const QUEUE_B: &str = "M4 10H20";
pub(crate) const QUEUE_C: &str = "M4 6H20";
pub(crate) const CHEVRON: &str = "M18 9.00005C18 9.00005 13.5811 15 12 15C10.4188 15 6 9 6 9";
pub(crate) const CHECK: &str = "M5 14L8.5 17.5L19 6.5";
pub(crate) const SHIELD: &str = "M18.7088 3.49534C16.8165 2.55382 14.5009 2 12 2C9.4991 2 7.1835 2.55382 5.29116 3.49534C4.36318 3.95706 3.89919 4.18792 3.4496 4.91378C3 5.63965 3 6.34248 3 7.74814V11.2371C3 16.9205 7.54236 20.0804 10.173 21.4338C10.9067 21.8113 11.2735 22 12 22C12.7265 22 13.0933 21.8113 13.8269 21.4338C16.4576 20.0804 21 16.9205 21 11.2371L21 7.74814C21 6.34249 21 5.63966 20.5504 4.91378C20.1008 4.18791 19.6368 3.95706 18.7088 3.49534Z";
pub(crate) const PENCIL_A: &str = "M16.4249 4.60509L17.4149 3.6151C18.2351 2.79497 19.5648 2.79497 20.3849 3.6151C21.205 4.43524 21.205 5.76493 20.3849 6.58507L19.3949 7.57506M16.4249 4.60509L9.76558 11.2644C9.25807 11.772 8.89804 12.4078 8.72397 13.1041L8 16L10.8959 15.276C11.5922 15.102 12.228 14.7419 12.7356 14.2344L19.3949 7.57506M16.4249 4.60509L19.3949 7.57506";
pub(crate) const PENCIL_B: &str = "M18.9999 13.5C18.9999 16.7875 18.9999 18.4312 18.092 19.5376C17.9258 19.7401 17.7401 19.9258 17.5375 20.092C16.4312 21 14.7874 21 11.4999 21H11C7.22876 21 5.34316 21 4.17159 19.8284C3.00003 18.6569 3 16.7712 3 13V12.5C3 9.21252 3 7.56879 3.90794 6.46244C4.07417 6.2599 4.2599 6.07417 4.46244 5.90794C5.56879 5 7.21252 5 10.5 5";
pub(crate) const BOLT: &str = "M5.22576 11.3294L12.224 2.34651C12.7713 1.64397 13.7972 2.08124 13.7972 3.01707V9.96994C13.7972 10.5305 14.1995 10.985 14.6958 10.985H18.0996C18.8729 10.985 19.2851 12.0149 18.7742 12.6706L11.776 21.6535C11.2287 22.356 10.2028 21.9188 10.2028 20.9829V14.0301C10.2028 13.4695 9.80048 13.015 9.3042 13.015H5.90035C5.12711 13.015 4.71494 11.9851 5.22576 11.3294Z";

#[cfg(test)]
mod tests {
    use super::*;

    fn pump(ms: f32) -> RunControlsState {
        let mut run = RunControlsState::new();
        for _ in 0..(ms / TICK_MS).round() as i32 {
            run.tick();
        }
        run
    }

    #[test]
    fn the_preview_clock_steers_then_drains_the_queue() {
        assert_eq!(PROMPT.chars().count(), 82);
        assert_eq!(PLAN.chars().count(), 629);
        assert_eq!(THREE.chars().count(), 323);
        assert_eq!(PACK.chars().count(), 283);
        assert_eq!(tokenize(PLAN).len(), 124);
        assert_eq!(tokenize(THREE).len(), 64);
        assert_eq!(tokenize(PACK).len(), 57);
        assert_eq!(tokenize(PLAN).into_iter().collect::<String>(), PLAN);

        let early = pump(850.);
        assert!(early.answer.is_empty() && early.phase == Phase::Running);
        assert!(pump(900.).answer.starts_with("Day "));

        let steered = pump(2_550.);
        assert_eq!(steered.steers.len(), 1);
        assert_eq!(steered.steers[0].text, STEER);
        assert!(steered.answer.ends_with("\n\n"));
        assert_eq!(steered.answer.chars().count(), 170);
        assert_eq!(word_like(&steered.answer), 33);
        assert!(!steered.answer.contains("Three"));
        assert_eq!(steered.tokens.into_iter().collect::<String>(), THREE);
        assert!(pump(2_600.).answer.contains("Three"));
        assert_eq!(pump(5_750.).phase, Phase::Running);

        let done = pump(5_800.);
        assert_eq!(done.phase, Phase::Done);
        assert_eq!(format_clock(done.took.unwrap()), "0:06");
        assert_eq!(done.queue.len(), 1);
        assert_eq!(pump(6_850.).phase, Phase::Done);

        let packed = pump(6_900.);
        assert_eq!(packed.phase, Phase::Running);
        assert_eq!(packed.prompt.as_deref(), Some(PACK_ASK));
        assert!(packed.answer.is_empty() && packed.queue.is_empty());
        assert!(pump(7_800.).answer.starts_with("March"));
        assert_eq!(format_clock(3.75), "0:04");
        assert_eq!(format_clock(7.1), "0:07");
        assert_eq!(format_clock(3_661.), "1:01:01");
        assert_eq!(
            pixel_bits(AGENT_ID),
            [true, false, true, true, false, true, false, true, false]
        );
    }

    #[test]
    fn a_click_skips_the_scripted_steer_and_the_queue_still_drains() {
        let mut run = RunControlsState::new();
        run.nudge();
        for _ in 0..141 {
            run.tick();
        }
        assert_eq!(run.answer, PLAN);
        assert!(run.steers.is_empty() && run.phase == Phase::Running);
        run.tick();
        assert_eq!(run.phase, Phase::Done);
        assert_eq!(format_clock(run.took.unwrap()), "0:07");
        for _ in 0..22 {
            run.tick();
        }
        assert_eq!(run.phase, Phase::Running);
        assert_eq!(run.prompt.as_deref(), Some(PACK_ASK));
        assert!(run.answer.is_empty());
    }

    #[test]
    fn controls_stop_resume_steer_and_dismiss() {
        let mut run = pump(1_000.);
        let frozen = run.answer.clone();
        let left = run.tokens.len();
        run.stop_run();
        run.tick();
        assert_eq!(run.phase, Phase::Stopped);
        assert_eq!(run.answer, frozen);
        assert_eq!(run.tokens.len(), left);
        run.resume_run();
        run.tick();
        assert_eq!(run.phase, Phase::Running);
        assert!(run.answer.len() > frozen.len());

        let mut run = RunControlsState::new();
        run.stop_run();
        run.resume_run();
        for _ in 0..17 {
            run.tick();
        }
        assert!(run.answer.is_empty());
        run.tick();
        assert!(run.answer.starts_with("Day "));

        let mut run = pump(900.);
        let rest: String = run.tokens.iter().cloned().collect();
        assert!(run.apply(RunAction::Steer, "Make it cheaper!"));
        assert!(!run.auto);
        assert_eq!(run.steers[0].text, "Make it cheaper!");
        let steered: String = run.tokens.iter().cloned().collect();
        assert_eq!(steered, format!(" Noted – make it cheaper. {rest}"));
        assert!(!run.apply(RunAction::Queue, "   "));
        assert!(run.apply(RunAction::Queue, "  bring a coat  "));
        assert_eq!(run.queue.back().map(|item| item.text.as_str()), Some("bring a coat"));

        let mut run = RunControlsState::new();
        run.nudge();
        for _ in 0..142 {
            run.tick();
        }
        assert_eq!(run.phase, Phase::Done);
        run.unqueue(1);
        assert!(run.queue.is_empty() && run.queue_left < 0.);
        run.tick();
        assert_eq!(run.phase, Phase::Done);
        run.apply(RunAction::Retry, "");
        assert_eq!(run.phase, Phase::Running);
        assert!(run.answer.is_empty() && run.plan);
        assert_eq!(run.prompt.as_deref(), Some(PROMPT));

        run.dismiss();
        assert_eq!(run.phase, Phase::Idle);
        assert!(run.prompt.is_none() && run.answer.is_empty());
        assert_eq!(run.queue.len(), 1);
        assert!(run.apply(RunAction::Steer, "Hello"));
        let script: String = run.tokens.iter().cloned().collect();
        assert!(script.starts_with("Here's a first pass at “Hello”."));

        let mut run = RunControlsState::new();
        run.set_mode(Mode::Chat);
        run.set_perm(Perm::Full);
        assert_eq!(run.perm, Perm::Ask);
        assert!((context_ratio("") - 0.34).abs() < 1e-6);
        assert!(context_ratio(&"w ".repeat(220)) >= 0.8);
        assert!((context_ratio(&"w ".repeat(400)) - 0.96).abs() < 1e-4);
    }
}
