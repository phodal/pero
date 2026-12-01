//! Agent Router lanes preview, matching the affectUI demo clock.
//!
//! The inbox shows the first request immediately. A light then runs from that
//! request through the router and into an agent lane. The last request
//! escalates along the fading line to a person.

mod board;
mod draw;
mod stage;

use gpui_kit::prelude::*;
use gpui_kit::*;

use super::gallery::Gallery;
use super::lanes::Look;
use board::{human_tag, inbox, panel};
use draw::{curve_len, ease_of, elbow, hline, hop_ms, hue, mix, vline, Channel, Curve, Logo};
use stage::{comets, dots, empty_slot, link_layer, request_card, seat_card};

const LOOP: f32 = 23_600.;
const INTRO: f32 = 1_200.;
const STAGE: [f32; 3] = [900., 1_700., 2_600.];
const LAST: f32 = 4_200.;
const MOVED: &str = "Moved here by hand.";
const W: f32 = 760.;
const CARD_W: f32 = 224.;

struct Tag {
    label: &'static str,
    tint: Option<u32>,
}

struct Spec {
    title: &'static str,
    from: &'static str,
    channel: Channel,
    preview: &'static str,
    to: u8,
    confidence: f32,
    scores: [Option<f32>; 4],
    reason: &'static str,
    working: &'static str,
    tags: &'static [Tag],
}

struct Seat {
    name: &'static str,
    model: &'static str,
    logo: Option<Logo>,
    color: u32,
    load: f32,
    queue: i32,
    idle: &'static str,
    human: bool,
}

const SEATS: [Seat; 4] = [
    Seat {
        name: "Billing",
        model: "Claude Sonnet",
        logo: Some(Logo::Claude),
        color: 0xa651f0d9,
        load: 0.2,
        queue: 1,
        idle: "Waiting for work",
        human: false,
    },
    Seat {
        name: "Tech support",
        model: "GPT-5",
        logo: Some(Logo::OpenAi),
        color: 0x14b3f0d9,
        load: 0.35,
        queue: 2,
        idle: "Waiting for work",
        human: false,
    },
    Seat {
        name: "Sales",
        model: "Gemini 2.5 Flash",
        logo: Some(Logo::Gemini),
        color: 0x5fc88ae6,
        load: 0.1,
        queue: 0,
        idle: "Waiting for work",
        human: false,
    },
    Seat {
        name: "Support lead",
        model: "Human",
        logo: None,
        color: 0xf28a2eff,
        load: 0.,
        queue: 0,
        idle: "Nothing needs you",
        human: true,
    },
];

const REQS: [Spec; 4] = [
    Spec {
        title: "Refund for order #4821",
        from: "maria@northwind.io",
        channel: Channel::Email,
        preview: "I was charged twice for the same order – can you refund one?",
        to: 0,
        confidence: 0.94,
        scores: [Some(0.94), Some(0.12), Some(0.08), Some(0.05)],
        reason: "Mentions a double charge and an order number – a billing case.",
        working: "Refunding order #4821",
        tags: &[Tag {
            label: "Refund",
            tint: None,
        }],
    },
    Spec {
        title: "Can't log in after reset",
        from: "Jonas · Chat",
        channel: Channel::Chat,
        preview: "The reset link opens, but the new password never works.",
        to: 1,
        confidence: 0.9,
        scores: [Some(0.06), Some(0.9), Some(0.03), Some(0.08)],
        reason: "Login and password reset – the tech agent has the auth tools.",
        working: "Checking the reset token",
        tags: &[
            Tag {
                label: "Auth",
                tint: None,
            },
            Tag {
                label: "Urgent",
                tint: Some(0xe5484d),
            },
        ],
    },
    Spec {
        title: "Pricing for 300 seats",
        from: "Acme · Ticket",
        channel: Channel::Ticket,
        preview: "We'd like an offer for 300 seats with SSO and yearly billing.",
        to: 2,
        confidence: 0.92,
        scores: [Some(0.31), Some(0.07), Some(0.92), Some(0.1)],
        reason: "A large seat count and a request for an offer – sales.",
        working: "Drafting an offer for Acme",
        tags: &[
            Tag {
                label: "Enterprise",
                tint: Some(0x8e4ec6),
            },
            Tag {
                label: "SSO",
                tint: None,
            },
        ],
    },
    Spec {
        title: "Delete all my data",
        from: "lena@fastmail.com",
        channel: Channel::Email,
        preview: "Under GDPR, please delete my account and every record you hold.",
        to: 3,
        confidence: 0.48,
        scores: [Some(0.22), Some(0.41), Some(0.02), Some(0.48)],
        reason:
            "A legal request with a deadline – too unsure to hand to an agent, so a person decides.",
        working: "Review a GDPR deletion request",
        tags: &[Tag {
            label: "GDPR",
            tint: None,
        }],
    },
];

const EXTRAS: [Spec; 2] = [
    Spec {
        title: "Invoice address change",
        from: "Kai · Chat",
        channel: Channel::Chat,
        preview: "Please put our new office on future invoices.",
        to: 0,
        confidence: 0.96,
        scores: [Some(0.96), None, Some(0.1), None],
        reason: "Invoices – billing.",
        working: "Updating the invoice address",
        tags: &[Tag {
            label: "Invoice",
            tint: None,
        }],
    },
    Spec {
        title: "API returns 502",
        from: "Bolt · Ticket",
        channel: Channel::Ticket,
        preview: "Our webhook calls fail with 502 since this morning.",
        to: 1,
        confidence: 0.88,
        scores: [Some(0.04), Some(0.88), None, None],
        reason: "An API error – tech support.",
        working: "Checking the webhook",
        tags: &[
            Tag {
                label: "Outage",
                tint: Some(0xe5484d),
            },
            Tag {
                label: "API",
                tint: None,
            },
        ],
    },
];

#[derive(Clone, Copy, PartialEq, Eq)]
enum Phase {
    New,
    Routing,
    Routed,
    Escalated,
}

#[derive(Clone, Copy)]
struct Item {
    key: u8,
    spec: &'static Spec,
    status: Phase,
    to: Option<u8>,
    confidence: Option<f32>,
    scores: [Option<f32>; 4],
    reason: &'static str,
    manual: bool,
}

#[derive(Clone, Copy)]
struct Manual {
    key: u8,
    dest: u8,
    at: f32,
}

pub(super) struct AgentRouterState {
    pub(super) auto: bool,
    clock: f32,
    motion: f32,
    loop_n: u32,
    stage_at: f32,
    place: (i32, u8),
    moved: [Option<u8>; 4],
    extra_to: [Option<u8>; 2],
    forced: [bool; 4],
    open: Option<u8>,
    open_n: u32,
    picked: Option<u8>,
    manual: Option<Manual>,
    empty_at: Option<f32>,
}

impl AgentRouterState {
    pub(super) fn new() -> Self {
        Self {
            auto: true,
            clock: 0.,
            motion: 0.,
            loop_n: 0,
            stage_at: 0.,
            place: (-1, 2),
            moved: [None; 4],
            extra_to: [None; 2],
            forced: [false; 4],
            open: None,
            open_n: 0,
            picked: None,
            manual: None,
            empty_at: None,
        }
    }

    pub(super) fn tick(&mut self) {
        self.motion += 50.;
        if self.auto {
            self.clock += 50.;
            if self.clock >= LOOP {
                self.clock = 0.;
                self.loop_n = self.loop_n.wrapping_add(1);
                self.moved = [None; 4];
                self.extra_to = [None; 2];
                self.forced = [false; 4];
                self.open = None;
                self.picked = None;
                self.manual = None;
            }
            let next = at(self.clock);
            if next != self.place {
                self.place = next;
                self.stage_at = self.motion;
            }
        }
        if self.manual.is_some_and(|hop| self.motion - hop.at > 2_200.) {
            self.manual = None;
        }
        let waiting = items(self)
            .iter()
            .any(|item| matches!(item.status, Phase::New | Phase::Routing));
        if waiting {
            self.empty_at = None;
        } else if self.empty_at.is_none() {
            self.empty_at = Some(self.motion);
        }
    }

    fn send(&mut self, key: u8, dest: u8) {
        if key < 4 {
            self.moved[key as usize] = Some(dest);
            self.forced[key as usize] = true;
        } else {
            self.extra_to[(key - 4) as usize] = Some(dest);
        }
        self.manual = Some(Manual {
            key,
            dest,
            at: self.motion,
        });
    }
}

fn at(clock: f32) -> (i32, u8) {
    if clock < INTRO {
        return (-1, 2);
    }
    let mut t = clock - INTRO;
    for i in 0..4 {
        for stage in 0..3u8 {
            let dur = if i == 3 && stage == 2 {
                LAST
            } else {
                STAGE[stage as usize]
            };
            if t < dur {
                return (i as i32, stage);
            }
            t -= dur;
        }
    }
    (-1, 2)
}

fn script_item(state: &AgentRouterState, n: usize, stage: u8) -> Item {
    let spec = &REQS[n];
    let manual = state.moved[n].is_some();
    let dest = state.moved[n].unwrap_or(spec.to);
    let stage = if state.forced[n] { 2 } else { stage };
    let status = match stage {
        0 => Phase::New,
        1 => Phase::Routing,
        _ if dest == 3 => Phase::Escalated,
        _ => Phase::Routed,
    };
    Item {
        key: n as u8,
        spec,
        status,
        to: (stage == 2).then_some(dest),
        confidence: if stage == 0 || manual {
            None
        } else {
            Some(spec.confidence)
        },
        scores: if stage == 2 { spec.scores } else { [None; 4] },
        reason: if manual { MOVED } else { spec.reason },
        manual,
    }
}

fn extra_item(state: &AgentRouterState, n: usize) -> Item {
    let spec = &EXTRAS[n];
    let manual = state.extra_to[n].is_some();
    let dest = state.extra_to[n].unwrap_or(spec.to);
    Item {
        key: 4 + n as u8,
        spec,
        status: if dest == 3 {
            Phase::Escalated
        } else {
            Phase::Routed
        },
        to: Some(dest),
        confidence: if manual { None } else { Some(spec.confidence) },
        scores: spec.scores,
        reason: if manual { MOVED } else { spec.reason },
        manual,
    }
}

fn items(state: &AgentRouterState) -> Vec<Item> {
    let (idx, stage) = state.place;
    let mut list = Vec::new();
    if idx >= 0 {
        for n in (0..=idx as usize).rev() {
            let stage_n = if (n as i32) < idx { 2 } else { stage };
            list.push(script_item(state, n, stage_n));
        }
    }
    if stage == 2 && (0..4).contains(&(idx + 1)) {
        list.insert(0, script_item(state, (idx + 1) as usize, 0));
    }
    for n in 0..2 {
        list.push(extra_item(state, n));
    }
    list
}

fn pct(value: f32) -> i32 {
    (value.clamp(0., 1.) * 100.).round() as i32
}

fn score_of(item: &Item, seat: u8) -> Option<f32> {
    item.scores[seat as usize].or(if item.to == Some(seat) {
        item.confidence
    } else {
        None
    })
}

#[derive(Clone, Copy)]
struct R {
    x: f32,
    y: f32,
    w: f32,
    h: f32,
}

impl R {
    fn cx(self) -> f32 {
        self.x + self.w / 2.
    }
    fn cy(self) -> f32 {
        self.y + self.h / 2.
    }
    fn right(self) -> f32 {
        self.x + self.w
    }
    fn bottom(self) -> f32 {
        self.y + self.h
    }
}

struct Geom {
    h: f32,
    map_top: f32,
    map_h: f32,
    slot: R,
    hub: R,
    lane: [R; 3],
    inbox: [R; 3],
}

fn geom(clean: bool, filled: bool) -> Geom {
    let card_h = if clean { 115. } else { 127. };
    let slot_h = if filled { card_h } else { 96. };
    let map_top = 36.;
    let hub_y = slot_h + 40.;
    let lane_y = hub_y + card_h + 40.;
    let inbox_y = lane_y + card_h + 10.;
    let map_h = inbox_y + 204.;
    let x = (W - CARD_W) / 2.;
    let lane_w = (W - 24.) / 3.;
    let mut lane = [R {
        x: 0.,
        y: lane_y,
        w: lane_w,
        h: card_h,
    }; 3];
    let mut inbox = [R {
        x: 0.,
        y: inbox_y,
        w: lane_w,
        h: 204.,
    }; 3];
    for i in 0..3 {
        let at = i as f32 * (lane_w + 12.);
        lane[i].x = at;
        inbox[i].x = at;
    }
    Geom {
        h: map_top + map_h,
        map_top,
        map_h,
        slot: R {
            x,
            y: 0.,
            w: CARD_W,
            h: slot_h,
        },
        hub: R {
            x,
            y: hub_y,
            w: CARD_W,
            h: card_h,
        },
        lane,
        inbox,
    }
}

fn out_curve(geom: &Geom, dest: u8) -> Curve {
    if dest >= 3 {
        hline(geom.hub.right(), W, geom.hub.cy())
    } else {
        let lane = geom.lane[dest as usize];
        elbow(geom.hub.cx(), geom.hub.bottom(), lane.cx(), lane.y)
    }
}

fn in_curve(geom: &Geom) -> Curve {
    vline(geom.hub.cx(), geom.slot.bottom(), geom.hub.y)
}

fn arriving(elapsed: f32, dur: f32) -> bool {
    let start = dur - 120.;
    elapsed >= start && elapsed < start + 950.
}

fn flying(state: &AgentRouterState, geom: &Geom, key: u8, dest: u8) -> bool {
    if let Some(hop) = state.manual {
        if hop.key == key && hop.dest == dest {
            let dur = hop_ms(curve_len(&out_curve(geom, dest)));
            return state.motion - hop.at < dur - 120.;
        }
    }
    let (idx, stage) = state.place;
    if stage == 2 && idx == i32::from(key) && key < 4 && !state.forced[key as usize] {
        let dest_now = state.moved[key as usize].unwrap_or(REQS[key as usize].to);
        if dest_now == dest {
            let dur = hop_ms(curve_len(&out_curve(geom, dest)));
            return state.motion - state.stage_at < dur - 120.;
        }
    }
    false
}

struct Live {
    status: u8,
    activity: String,
    meter: f32,
    sure: bool,
    queue: i32,
    foot: String,
    shine: bool,
}

fn live_router(items: &[Item]) -> Live {
    let routing = items.iter().find(|item| item.status == Phase::Routing);
    let sent = items
        .iter()
        .find(|item| matches!(item.status, Phase::Routed | Phase::Escalated));
    let sure = routing
        .and_then(|item| item.confidence)
        .or_else(|| sent.and_then(|item| item.confidence));
    Live {
        status: if routing.is_some() { 1 } else { 0 },
        activity: if let Some(item) = routing {
            format!("Reading “{}”", item.spec.title)
        } else {
            "Waiting for requests".to_string()
        },
        meter: sure.unwrap_or(0.),
        sure: sure.is_some(),
        queue: 0,
        foot: routing
            .or(sent)
            .map(|item| item.spec.title.to_string())
            .unwrap_or_else(|| "Waiting for requests".to_string()),
        shine: routing.is_some(),
    }
}

fn live_seat(items: &[Item], seat: usize) -> Live {
    let id = seat as u8;
    let spec = &SEATS[seat];
    let n = items
        .iter()
        .filter(|item| item.to == Some(id) && !matches!(item.status, Phase::New | Phase::Routing))
        .count() as i32;
    let lead = items
        .iter()
        .find(|item| matches!(item.status, Phase::Routed | Phase::Escalated));
    let hot = lead.filter(|item| item.to == Some(id) && item.key < 4);
    let foot = items
        .iter()
        .find(|item| item.to == Some(id))
        .map(|item| item.spec.title.to_string())
        .unwrap_or_else(|| "Nothing yet".to_string());
    if let Some(req) = hot {
        let waiting = spec.human;
        Live {
            status: if waiting { 2 } else { 1 },
            activity: req.spec.working.to_string(),
            meter: (spec.load + 0.25).min(1.),
            sure: false,
            queue: spec.queue + n,
            foot,
            shine: !waiting,
        }
    } else {
        let bump = if seat <= 1 { 1 } else { 0 };
        Live {
            status: 0,
            activity: spec.idle.to_string(),
            meter: spec.load,
            sure: false,
            queue: spec.queue + (n - bump).max(0),
            foot,
            shine: false,
        }
    }
}

struct Skin {
    clean: bool,
    font: f32,
    card: Hsla,
    tray: Hsla,
    strong: Hsla,
    ink: Hsla,
    text: Hsla,
    muted: Hsla,
    line: Hsla,
    fill: Hsla,
    lane: Hsla,
    ghost: Hsla,
    pink_fg: Hsla,
    pink_bg: Hsla,
    brand_bg: Hsla,
    brand_fg: Hsla,
    ok_bg: Hsla,
    ok_fg: Hsla,
    warn_bg: Hsla,
    warn_fg: Hsla,
    light: Hsla,
    link: Hsla,
    blue: Hsla,
    page: Hsla,
    human_bg: Hsla,
    shadow: Vec<BoxShadow>,
    lift: Vec<BoxShadow>,
    mail: Vec<BoxShadow>,
    mail_hot: Vec<BoxShadow>,
    pop: Vec<BoxShadow>,
    well: Vec<BoxShadow>,
    ease: fn(f32) -> f32,
}

fn drop_shadow(y: f32, blur: f32, spread: f32, color: u32) -> BoxShadow {
    let mut shadow = BoxShadow::new(px(0.), px(y), hue(color)).blur_radius(px(blur));
    if spread != 0. {
        shadow = shadow.spread_radius(px(spread));
    }
    shadow
}

fn ring(color: Hsla, spread: f32) -> BoxShadow {
    BoxShadow::new(px(0.), px(0.), color).spread_radius(px(spread))
}

fn skin(look: Look) -> Skin {
    let clean = look == Look::Clean;
    let line = hue(if clean { 0x0000000f } else { 0xecececff });
    let card = hue(0xffffffff);
    let brand_fg = hue(if clean { 0x006dcbf2 } else { 0x2456d6ff });
    let shadow = if clean {
        vec![
            ring(line, 0.5),
            drop_shadow(1., 1., -1., 0x0000001a),
            drop_shadow(1., 2., 0., 0x0000000d),
        ]
    } else {
        vec![ring(line, 1.), drop_shadow(1., 2., 0., 0x0000000a)]
    };
    let lift = if clean {
        vec![
            ring(hue(0x0000001a), 0.5),
            drop_shadow(2., 6., -2., 0x0000001f),
        ]
    } else {
        vec![
            ring(hue(0xe0e0e0ff), 1.),
            drop_shadow(4., 12., -4., 0x0000001a),
        ]
    };
    Skin {
        clean,
        font: if clean { 13. } else { 14. },
        card,
        tray: hue(0xf0f0f0ff),
        strong: hue(if clean { 0x000000ff } else { 0x171717ff }),
        ink: hue(if clean { 0x000000e0 } else { 0x171717ff }),
        text: hue(if clean { 0x0000009c } else { 0x6b6b6bff }),
        muted: hue(if clean { 0x00000073 } else { 0x8a8a8aff }),
        line,
        fill: hue(if clean { 0x0000000f } else { 0xf5f5f5ff }),
        lane: hue(0xf4f4f5ff),
        ghost: hue(0x0000002e),
        pink_fg: hue(0xc21f78ff),
        pink_bg: hue(0xee3e9e1a),
        brand_bg: hue(if clean { 0x008ff519 } else { 0xeaf1ffff }),
        brand_fg,
        ok_bg: hue(if clean { 0x00a43319 } else { 0xe6f6edff }),
        ok_fg: hue(if clean { 0x007d2ee0 } else { 0x1e8a4fff }),
        warn_bg: hue(if clean { 0xff9c0029 } else { 0xfff1e0ff }),
        warn_fg: hue(0xb25e00ff),
        light: hue(0x0190feff),
        link: hue(mix(0x0190feff, 0xffffffff, 0.5)),
        blue: hue(0x0060e2c7),
        page: hue(0xf7f7f8ff),
        human_bg: hue(mix(
            if clean { 0x006dcbff } else { 0x2456d6ff },
            0xffffffff,
            0.11,
        )),
        shadow,
        lift,
        mail: vec![ring(line, 1.), drop_shadow(1., 2., 0., 0x0000000a)],
        mail_hot: vec![
            ring(hue(0x0000001f), 1.),
            drop_shadow(4., 14., -6., 0x0000001f),
        ],
        pop: vec![
            ring(hue(0x0000001a), 0.5),
            drop_shadow(20., 44., -12., 0x00000047),
            drop_shadow(6., 14., -4., 0x0000001a),
            drop_shadow(1., 2., 0., 0x0000000f),
        ],
        well: vec![
            BoxShadow::new(px(0.), px(1.), hue(0x00000014))
                .blur_radius(px(3.))
                .inset(),
            BoxShadow::new(px(0.), px(0.), hue(0x0000000a))
                .spread_radius(px(1.))
                .inset(),
        ],
        ease: ease_of(clean),
    }
}

fn text_w(skin: &Skin) -> f32 {
    if skin.clean {
        CARD_W - 20.
    } else {
        CARD_W - 28.
    }
}

pub(super) fn agent_router_view(
    state: &AgentRouterState,
    look: Look,
    cx: &mut Context<Gallery>,
) -> AnyElement {
    let skin = skin(look);
    let list = items(state);
    let incoming = list
        .iter()
        .find(|item| item.status == Phase::Routing)
        .or_else(|| list.iter().find(|item| item.status == Phase::New))
        .copied();
    let geom = geom(skin.clean, incoming.is_some());
    let mut root = div()
        .id("agent-router")
        .relative()
        .w(px(W))
        .h(px(geom.h))
        .font_family("Inter")
        .text_size(px(skin.font))
        .line_height(px(20.))
        .text_color(skin.text)
        .child(header(&list, &skin))
        .child(map_view(state, &list, incoming, &geom, &skin, cx));
    if let Some(key) = state.open {
        if let Some(item) = list.iter().find(|item| item.key == key) {
            root = root.child(panel(state, item, &list, &geom, &skin, cx));
        }
    }
    root.into_any_element()
}

fn header(list: &[Item], skin: &Skin) -> AnyElement {
    let routing = list
        .iter()
        .filter(|item| item.status == Phase::Routing)
        .count();
    let needs = list
        .iter()
        .filter(|item| item.status == Phase::Escalated)
        .count();
    let routed = list
        .iter()
        .filter(|item| item.status == Phase::Routed)
        .count();
    let mut sum = div()
        .ml_auto()
        .flex()
        .items_center()
        .gap(px(10.))
        .text_size(px(12.))
        .line_height(px(16.))
        .text_color(skin.muted);
    if routing > 0 {
        sum = sum.child(
            div()
                .text_color(skin.brand_fg)
                .child(format!("{routing} routing")),
        );
    }
    if needs > 0 {
        sum = sum.child(
            div()
                .text_color(skin.warn_fg)
                .child(format!("{needs} needs you")),
        );
    }
    sum = sum.child(format!("{routed} routed"));
    div()
        .h(px(20.))
        .mb(px(16.))
        .flex()
        .items_center()
        .gap(px(8.))
        .child(
            div()
                .flex_1()
                .min_w_0()
                .truncate()
                .font_weight(FontWeight::MEDIUM)
                .text_color(skin.strong)
                .child("Support inbox"),
        )
        .child(sum)
        .into_any_element()
}

fn map_view(
    state: &AgentRouterState,
    list: &[Item],
    incoming: Option<Item>,
    geom: &Geom,
    skin: &Skin,
    cx: &mut Context<Gallery>,
) -> AnyElement {
    let reveal = (skin.ease)(((state.motion - 120.) / 520.).clamp(0., 1.));
    let mut layer = div()
        .absolute()
        .left(px(0.))
        .top(px(geom.map_top))
        .w(px(W))
        .h(px(geom.map_h));
    layer = layer.child(link_layer(state, list, incoming, geom, skin, reveal));
    for comet in comets(state, geom, skin) {
        layer = layer.child(comet);
    }
    layer = match incoming {
        Some(item) => layer.child(request_card(state, &item, geom.slot, skin, cx)),
        None => layer.child(empty_slot(geom, skin)),
    };
    layer = layer.child(seat_card(state, list, None, geom.hub, geom, skin, cx));
    for i in 0..3u8 {
        layer = layer.child(seat_card(
            state,
            list,
            Some(i),
            geom.lane[i as usize],
            geom,
            skin,
            cx,
        ));
        layer = layer.child(inbox(state, list, i, geom, skin, cx));
    }
    layer = layer.child(dots(state, list, incoming, geom, skin));
    layer = layer.child(human_tag(state, list, geom, skin));
    layer.into_any_element()
}
