//! Agent Workbench — Ryan, the assistant, uploaded files, and three Google tools.
//!
//! The gallery ticks every 50ms. That clock runs the affectUI demo: 600ms idle,
//! six steps, a 3.6s hold, then a 400ms fade and a remount. Hovering or an open
//! pop holds the restart. A click freezes the clock.

use std::time::Duration;

use gpui_kit::prelude::*;
use gpui_kit::*;

use super::agent_workbench_mark::*;
use super::gallery::Gallery;
use crate::look::Look;

const MESSAGE: &str =
    "Find 30 minutes with Marc next week and send him the Q4 budget before we meet.";
const INTRO: f32 = 600.;
const HOLD: f32 = 3600.;
const FADE: f32 = 400.;
const STAGE_W: f32 = 900.;
const AGENT_H: f32 = 152.;
const FILES_H: f32 = 146.;
const TOOL_H: f32 = 86.;

struct Step {
    id: &'static str,
    text: &'static str,
    at: &'static str,
    reading: Option<&'static str>,
    ms: f32,
}

struct Tool {
    id: &'static str,
    name: &'static str,
    scope: &'static str,
    last: &'static str,
    when: &'static str,
    facts: &'static [(&'static str, &'static str)],
}

struct File {
    id: &'static str,
    name: &'static str,
    meta: &'static str,
    facts: &'static [(&'static str, &'static str)],
}

const STEPS: [Step; 6] = [
    Step {
        id: "s1",
        text: "Reading Ryan's request",
        at: "user",
        reading: None,
        ms: 1600.,
    },
    Step {
        id: "s2",
        text: "Reading budget-q4.xlsx",
        at: "files",
        reading: Some("budget"),
        ms: 2000.,
    },
    Step {
        id: "s3",
        text: "Checking Marc's calendar next week",
        at: "calendar",
        reading: None,
        ms: 2200.,
    },
    Step {
        id: "s4",
        text: "Booking Tue 10:30 \u{2013} 11:00",
        at: "calendar",
        reading: None,
        ms: 1600.,
    },
    Step {
        id: "s5",
        text: "Sharing budget-q4.xlsx with Marc",
        at: "drive",
        reading: None,
        ms: 1800.,
    },
    Step {
        id: "s6",
        text: "Sending the invite to Marc",
        at: "gmail",
        reading: None,
        ms: 2000.,
    },
];

const TOOLS: [Tool; 3] = [
    Tool {
        id: "gmail",
        name: "Gmail",
        scope: "Read & send · ryan@lumen.co",
        last: "Sent the weekly digest",
        when: "2h ago",
        facts: &[
            ("May", "Read, draft, send"),
            ("Account", "ryan@lumen.co"),
            ("Connected", "Mar 4"),
        ],
    },
    Tool {
        id: "calendar",
        name: "Google Calendar",
        scope: "Read & book · Work",
        last: "Moved the design review",
        when: "Yesterday",
        facts: &[
            ("May", "Read, book, move"),
            ("Calendar", "Work"),
            ("Connected", "Feb 12"),
        ],
    },
    Tool {
        id: "drive",
        name: "Google Drive",
        scope: "Read & share · Finance",
        last: "Found the Q3 report",
        when: "Mon",
        facts: &[
            ("May", "Read, share"),
            ("Folder", "Finance"),
            ("Connected", "Jan 30"),
        ],
    },
];

const FILES: [File; 3] = [
    File {
        id: "budget",
        name: "budget-q4.xlsx",
        meta: "48 KB",
        facts: &[
            ("Type", "Excel spreadsheet"),
            ("Sheets", "3"),
            ("Added by", "Ryan Brooks"),
            ("Added", "Today, 9:40"),
        ],
    },
    File {
        id: "brief",
        name: "kickoff-brief.docx",
        meta: "6 pages",
        facts: &[
            ("Type", "Word document"),
            ("Size", "214 KB"),
            ("Added by", "Ryan Brooks"),
            ("Added", "Yesterday"),
        ],
    },
    File {
        id: "contract",
        name: "vendor-contract.pdf",
        meta: "12 pages",
        facts: &[
            ("Type", "PDF"),
            ("Size", "1.2 MB"),
            ("Added by", "Ryan Brooks"),
            ("Added", "Mon"),
        ],
    },
];

pub(super) struct AgentWorkbenchState {
    pub(super) auto: bool,
    clock: f32,
    hot: bool,
    open: Option<&'static str>,
    leaving: bool,
    leave: f32,
    epoch: u32,
    pop_epoch: u32,
}

impl AgentWorkbenchState {
    pub(super) fn new() -> Self {
        Self {
            auto: true,
            clock: 0.,
            hot: false,
            open: None,
            leaving: false,
            leave: 0.,
            epoch: 0,
            pop_epoch: 0,
        }
    }

    pub(super) fn tick(&mut self) {
        if self.leaving {
            self.leave += 50.;
            if self.leave >= 130. {
                self.open = None;
                self.leaving = false;
                self.leave = 0.;
            }
        }
        if !self.auto {
            return;
        }
        let end = hold_end();
        if self.clock <= end && self.clock + 50. > end && (self.hot || self.open.is_some()) {
            self.clock = end;
            return;
        }
        self.clock += 50.;
        if self.clock >= end + FADE {
            self.clock = 0.;
            self.open = None;
            self.leaving = false;
            self.leave = 0.;
            self.epoch = self.epoch.wrapping_add(1);
        }
    }

    fn toggle(&mut self, id: &'static str) {
        self.auto = false;
        if self.open == Some(id) && !self.leaving {
            self.leaving = true;
            self.leave = 0.;
            return;
        }
        self.leaving = false;
        self.leave = 0.;
        self.pop_epoch = self.pop_epoch.wrapping_add(1);
        self.open = Some(id);
    }

    fn dismiss(&mut self) {
        self.auto = false;
        if self.open.is_some() && !self.leaving {
            self.leaving = true;
            self.leave = 0.;
        }
    }

    fn escape(&mut self) {
        if self.open.is_some() && !self.leaving {
            self.leaving = true;
            self.leave = 0.;
        }
    }
}

fn hold_end() -> f32 {
    INTRO + STEPS.iter().map(|step| step.ms).sum::<f32>() + HOLD
}

struct Play {
    shown: usize,
    done: bool,
    fade: f32,
    at: Option<&'static str>,
    reading: Option<&'static str>,
    elapsed: f32,
    prev_at: Option<&'static str>,
    prev_reading: Option<&'static str>,
}

fn play(clock: f32) -> Play {
    let end = hold_end();
    let fade = if clock <= end {
        1.
    } else {
        1. - ease_std(((clock - end) / FADE).min(1.))
    };
    let (shown, elapsed, prev_at, prev_reading) = cursor(clock);
    let current = (1..=STEPS.len())
        .contains(&shown)
        .then(|| &STEPS[shown - 1]);
    Play {
        shown,
        done: shown > STEPS.len(),
        fade,
        at: current.map(|step| step.at),
        reading: current.and_then(|step| step.reading),
        elapsed,
        prev_at,
        prev_reading,
    }
}

fn cursor(clock: f32) -> (usize, f32, Option<&'static str>, Option<&'static str>) {
    if clock < INTRO {
        return (0, clock, None, None);
    }
    let mut t = INTRO;
    let mut prev_at = None;
    let mut prev_reading = None;
    for (i, step) in STEPS.iter().enumerate() {
        if clock < t + step.ms {
            return (i + 1, clock - t, prev_at, prev_reading);
        }
        t += step.ms;
        prev_at = Some(step.at);
        prev_reading = step.reading;
    }
    (STEPS.len() + 1, clock - t, prev_at, prev_reading)
}

fn running(play: &Play) -> Option<&'static Step> {
    if play.done || play.shown == 0 || play.shown > STEPS.len() {
        None
    } else {
        Some(&STEPS[play.shown - 1])
    }
}

fn finished(play: &Play) -> usize {
    if play.done {
        play.shown.min(STEPS.len())
    } else {
        play.shown.saturating_sub(1)
    }
}

fn working(play: &Play) -> bool {
    running(play).is_some()
}

fn link_on(play: &Play, id: &str) -> f32 {
    let now = play.at == Some(id);
    let was = play.prev_at == Some(id);
    let u = ease_std((play.elapsed / 300.).clamp(0., 1.));
    if now && was {
        1.
    } else if now {
        u
    } else if was {
        1. - u
    } else {
        0.
    }
}

fn read_on(play: &Play, id: &str) -> f32 {
    let now = play.at == Some("files") && play.reading == Some(id);
    let was = play.prev_at == Some("files") && play.prev_reading == Some(id);
    let u = ease_std((play.elapsed / 240.).clamp(0., 1.));
    if now && was {
        1.
    } else if now {
        u
    } else if was {
        1. - u
    } else {
        0.
    }
}

#[derive(Clone, Copy)]
enum Use {
    Ready,
    Calling,
    Used,
}

fn tool_use(id: &str, play: &Play) -> Use {
    if play.at == Some(id) && !play.done {
        Use::Calling
    } else if STEPS[..finished(play)].iter().any(|step| step.at == id) {
        Use::Used
    } else {
        Use::Ready
    }
}

fn tools_used(play: &Play) -> usize {
    let n = play.shown.min(STEPS.len());
    TOOLS
        .iter()
        .filter(|tool| STEPS[..n].iter().any(|step| step.at == tool.id))
        .count()
}

fn past(text: &str) -> String {
    for (from, to) in [
        ("Checking", "Checked"),
        ("Booking", "Booked"),
        ("Sharing", "Shared"),
        ("Sending", "Sent"),
    ] {
        if let Some(rest) = text.strip_prefix(from) {
            return format!("{to}{rest}");
        }
    }
    text.to_string()
}

#[derive(Clone, Copy)]
struct Slot {
    x: f32,
    y: f32,
    w: f32,
    h: f32,
}

struct Wire {
    id: &'static str,
    segs: Vec<Seg>,
    len: f32,
    from: (f32, f32),
    to: (f32, f32),
}

struct Geom {
    user: Slot,
    agent: Slot,
    files: Slot,
    tools: [Slot; 3],
    wires: Vec<Wire>,
    stage_h: f32,
    message_h: f32,
}

fn geom(clean: bool) -> Geom {
    let message_h = if clean { 76. } else { 96. };
    let user_h: f32 = 12. + 26. + 10. + message_h + 14.;
    let row = user_h.max(AGENT_H).max(FILES_H);
    let unit = (STAGE_W - 72.) / 3.55;
    let user = Slot {
        x: 0.,
        y: (row - user_h) / 2.,
        w: unit,
        h: user_h,
    };
    let agent = Slot {
        x: unit + 36.,
        y: (row - AGENT_H) / 2.,
        w: unit * 1.45,
        h: AGENT_H,
    };
    let files = Slot {
        x: agent.x + agent.w + 36.,
        y: (row - FILES_H) / 2.,
        w: unit * 1.1,
        h: FILES_H,
    };
    let tool_w = (STAGE_W - 32.) / 3.;
    let tools_y = row + 64.;
    let tools = [
        Slot {
            x: 0.,
            y: tools_y,
            w: tool_w,
            h: TOOL_H,
        },
        Slot {
            x: tool_w + 16.,
            y: tools_y,
            w: tool_w,
            h: TOOL_H,
        },
        Slot {
            x: (tool_w + 16.) * 2.,
            y: tools_y,
            w: tool_w,
            h: TOOL_H,
        },
    ];
    let mid = row / 2.;
    let mut wires = vec![
        straight("user", user.x + user.w, mid, agent.x, mid),
        straight("files", agent.x + agent.w, mid, files.x, mid),
    ];
    let y0 = agent.y + agent.h;
    for (i, tool) in tools.iter().enumerate() {
        let r = agent.x + agent.w * (i as f32 + 1.) / 4.;
        let s = tool.x + tool.w / 2.;
        let inside = s > agent.x + 12. && s < agent.x + agent.w - 12.;
        let segs = if (r - s).abs() < 16. && inside {
            vec![line(s, y0, s, tool.y)]
        } else {
            elbow(r, s, y0, tool.y)
        };
        let from = match segs[0] {
            Seg::Line(x, y, _, _) | Seg::Cubic(x, y, _, _, _, _, _, _) => (x, y),
        };
        let to = match segs[segs.len() - 1] {
            Seg::Line(_, _, x, y) | Seg::Cubic(_, _, _, _, _, _, x, y) => (x, y),
        };
        let len = segs_len(&segs);
        wires.push(Wire {
            id: TOOLS[i].id,
            segs,
            len,
            from,
            to,
        });
    }
    Geom {
        user,
        agent,
        files,
        tools,
        wires,
        stage_h: tools_y + TOOL_H + 280.,
        message_h,
    }
}

fn straight(id: &'static str, x0: f32, y0: f32, x1: f32, y1: f32) -> Wire {
    let segs = vec![line(x0, y0, x1, y1)];
    let len = segs_len(&segs);
    Wire {
        id,
        segs,
        len,
        from: (x0, y0),
        to: (x1, y1),
    }
}

fn elbow(r: f32, s: f32, y0: f32, y1: f32) -> Vec<Seg> {
    let mid = (y0 + y1) * 0.5;
    let dir = if s > r { 1. } else { -1. };
    let u = 10_f32
        .min((s - r).abs() * 0.5)
        .min((mid - y0) * 0.5)
        .max(0.);
    vec![
        line(r, y0, r, mid - u),
        bend(r, mid - u, r, mid, r + dir * u, mid),
        line(r + dir * u, mid, s - dir * u, mid),
        bend(s - dir * u, mid, s, mid, s, mid + u),
        line(s, mid + u, s, y1),
    ]
}

pub(super) fn agent_workbench_view(
    state: &AgentWorkbenchState,
    look: Look,
    cx: &mut Context<Gallery>,
) -> AnyElement {
    let skin = skin(look);
    let play = play(state.clock);
    let geom = geom(skin.clean);
    let wires = geom
        .wires
        .iter()
        .map(|wire| {
            (
                wire.segs.clone(),
                mix(0x0060e238, 0x0060e26d, link_on(&play, wire.id)),
            )
        })
        .collect();
    let mut root = div()
        .id("agent-workbench")
        .relative()
        .w(px(STAGE_W))
        .h(px(geom.stage_h))
        .opacity(play.fade)
        .font_family("Inter")
        .text_size(px(skin.font))
        .line_height(px(20.))
        .text_color(skin.text)
        .focusable()
        .on_hover(cx.listener(|g, on: &bool, _, cx| {
            g.agent_workbench.hot = *on;
            cx.notify();
        }))
        .on_key_down(cx.listener(|g, ev: &KeyDownEvent, _, cx| on_escape(g, ev, cx)))
        .on_click(cx.listener(|g, _, _, cx| {
            g.agent_workbench.dismiss();
            cx.notify();
        }))
        .child(wires_canvas(wires));
    if let Some(step) = running(&play) {
        if let Some(wire) = geom.wires.iter().find(|wire| wire.id == step.at) {
            let ms = (wire.len * 4.).max(700.) as u64;
            root = root.child(comet(
                format!("awb-comet-{}-{}", state.epoch, step.id),
                wire.segs.clone(),
                ms,
            ));
        }
    }
    root = root
        .child(user_card(&geom, state.epoch, &skin))
        .child(agent_card(&geom, &play, state, &skin, cx))
        .child(files_card(&geom, &play, state, &skin, cx));
    for (i, tool) in TOOLS.iter().enumerate() {
        root = root.child(tool_card(tool, geom.tools[i], &play, state, &skin, cx));
    }
    for wire in &geom.wires {
        let on = link_on(&play, wire.id);
        root = root
            .child(port(wire.from, on, skin.card))
            .child(port(wire.to, on, skin.card));
    }
    if let Some(id) = state.open {
        root = root.child(popover(id, &geom, &play, state, &skin, cx));
    }
    root.into_any_element()
}

fn on_escape(g: &mut Gallery, ev: &KeyDownEvent, cx: &mut Context<Gallery>) {
    if ev.keystroke.key == "escape" {
        g.agent_workbench.escape();
        cx.stop_propagation();
        cx.notify();
    }
}

fn take(g: &mut Gallery, id: &'static str, cx: &mut Context<Gallery>) {
    cx.stop_propagation();
    g.agent_workbench.toggle(id);
    cx.notify();
}

fn place(slot: Slot, child: impl IntoElement) -> AnyElement {
    div()
        .absolute()
        .left(px(slot.x))
        .top(px(slot.y))
        .w(px(slot.w))
        .h(px(slot.h))
        .child(child)
        .into_any_element()
}

fn face(open: bool, hover: bool, skin: &Skin) -> Div {
    let lift = skin.lift.clone();
    let shadow = if open {
        skin.lift.clone()
    } else {
        skin.shadow.clone()
    };
    let el = div()
        .size_full()
        .relative()
        .rounded(px(skin.radius))
        .bg(skin.card)
        .shadow(shadow);
    if hover {
        el.hover(move |el| el.shadow(lift))
    } else {
        el
    }
}

fn port(at: (f32, f32), on: f32, card: Hsla) -> AnyElement {
    div()
        .absolute()
        .left(px(at.0 - 4.))
        .top(px(at.1 - 4.))
        .size(px(8.))
        .rounded_full()
        .bg(card)
        .border(px(1.5))
        .border_color(mix(0x0060e250, 0x0060e2c7, on))
        .into_any_element()
}

fn user_card(geom: &Geom, epoch: u32, skin: &Skin) -> AnyElement {
    let (tl, tr, br, bl) = skin.msg;
    let message = div()
        .h(px(geom.message_h))
        .overflow_hidden()
        .rounded_tl(px(tl))
        .rounded_tr(px(tr))
        .rounded_br(px(br))
        .rounded_bl(px(bl))
        .bg(skin.fill)
        .shadow(inset(skin.edge))
        .px(px(10.))
        .py(px(8.))
        .text_color(skin.ink)
        .whitespace_normal()
        .child(MESSAGE);
    let body = face(false, false, skin)
        .flex()
        .flex_col()
        .gap(px(10.))
        .pt(px(12.))
        .px(px(14.))
        .pb(px(14.))
        .child(
            div()
                .flex()
                .items_center()
                .gap(px(8.))
                .min_w(px(0.))
                .child(avatar(true, false, epoch, skin))
                .child(name("Ryan Brooks", skin)),
        )
        .child(message);
    place(geom.user, body)
}

fn agent_card(
    geom: &Geom,
    play: &Play,
    state: &AgentWorkbenchState,
    skin: &Skin,
    cx: &mut Context<Gallery>,
) -> AnyElement {
    let open = state.open == Some("assistant");
    let head = div()
        .flex()
        .items_center()
        .gap(px(8.))
        .min_w(px(0.))
        .child(avatar(false, working(play), state.epoch, skin))
        .child(titles(
            "Assistant",
            Some("Works in your Google account"),
            skin,
        ))
        .child(chip(play, skin));
    let body = face(open, true, skin)
        .id("awb-agent")
        .cursor_pointer()
        .focusable()
        .on_key_down(cx.listener(|g, ev: &KeyDownEvent, _, cx| on_escape(g, ev, cx)))
        .on_click(cx.listener(|g, _, _, cx| take(g, "assistant", cx)))
        .flex()
        .flex_col()
        .gap(px(10.))
        .pt(px(12.))
        .px(px(14.))
        .pb(px(14.))
        .child(head)
        .child(work(play, state, skin));
    place(geom.agent, body)
}

fn files_card(
    geom: &Geom,
    play: &Play,
    state: &AgentWorkbenchState,
    skin: &Skin,
    cx: &mut Context<Gallery>,
) -> AnyElement {
    let open = state
        .open
        .is_some_and(|id| FILES.iter().any(|file| file.id == id));
    let head = div()
        .flex()
        .items_center()
        .gap(px(10.))
        .px(px(4.))
        .min_w(px(0.))
        .child(folder_slot(skin))
        .child(titles("Uploaded files", Some("3 files"), skin));
    let mut list = div();
    for file in &FILES {
        list = list.child(file_row(file, play, state, skin, cx));
    }
    let body = face(open, false, skin)
        .flex()
        .flex_col()
        .gap(px(8.))
        .pt(px(12.))
        .px(px(10.))
        .pb(px(10.))
        .child(head)
        .child(list);
    place(geom.files, body)
}

fn file_row(
    file: &File,
    play: &Play,
    state: &AgentWorkbenchState,
    skin: &Skin,
    cx: &mut Context<Gallery>,
) -> AnyElement {
    let id = file.id;
    let read = read_on(play, id);
    let open = state.open == Some(id);
    // Hover and the open row beat the reading wash: those rules are more specific.
    let bg = if open {
        skin.fill
    } else if read > 0. {
        mix(0x0060e200, 0x0060e20f, read)
    } else {
        hue(0x00000000)
    };
    let mut row = div()
        .id(format!("awb-file-{id}"))
        .h(px(28.))
        .w_full()
        .px(px(4.))
        .rounded(px(skin.file_r))
        .flex()
        .items_center()
        .line_height(px(28.))
        .gap(px(8.))
        .bg(bg)
        .cursor_pointer()
        .focusable()
        .on_key_down(cx.listener(|g, ev: &KeyDownEvent, _, cx| on_escape(g, ev, cx)))
        .on_click(cx.listener(move |g, _, _, cx| take(g, id, cx)));
    let fill = skin.fill;
    row = row.hover(move |el| el.bg(fill));
    row.child(
        div()
            .size(px(16.))
            .flex()
            .items_center()
            .justify_center()
            .flex_shrink_0()
            .child(logo(file_kind(id), 15., 15.)),
    )
    .child(
        div()
            .flex_1()
            .min_w(px(0.))
            .overflow_hidden()
            .text_ellipsis()
            .whitespace_nowrap()
            .text_color(skin.ink)
            .child(file.name),
    )
    .child(
        div()
            .flex_shrink_0()
            .text_size(px(12.))
            .text_color(skin.muted)
            .child(file.meta),
    )
    .into_any_element()
}

fn tool_card(
    tool: &Tool,
    slot: Slot,
    play: &Play,
    state: &AgentWorkbenchState,
    skin: &Skin,
    cx: &mut Context<Gallery>,
) -> AnyElement {
    let id = tool.id;
    let open = state.open == Some(id);
    let use_ = tool_use(id, play);
    let head = div()
        .flex()
        .items_center()
        .gap(px(10.))
        .min_w(px(0.))
        .child(logo_slot(tool_kind(id), 17., skin))
        .child(titles(tool.name, Some(tool.scope), skin))
        .child(tag(use_label(use_), use_, true, skin));
    let body = face(open, true, skin)
        .id(format!("awb-tool-{id}"))
        .cursor_pointer()
        .focusable()
        .on_key_down(cx.listener(|g, ev: &KeyDownEvent, _, cx| on_escape(g, ev, cx)))
        .on_click(cx.listener(move |g, _, _, cx| take(g, id, cx)))
        .flex()
        .flex_col()
        .gap(px(10.))
        .pt(px(12.))
        .px(px(14.))
        .pb(px(12.))
        .child(head)
        .child(tool_last(tool, play, skin));
    place(slot, body)
}

fn tool_last(tool: &Tool, play: &Play, skin: &Skin) -> AnyElement {
    if play.at == Some(tool.id) && !play.done {
        if let Some(step) = running(play) {
            return div()
                .h(px(20.))
                .line_height(px(20.))
                .flex()
                .items_center()
                .text_size(px(12.))
                .child(shine(
                    format!("awb-shine-tool-{}", tool.id),
                    step.text,
                    skin.text_u,
                    skin.strong_u,
                ))
                .into_any_element();
        }
    }
    let (text, when) = if let Some(step) = STEPS[..finished(play)]
        .iter()
        .rev()
        .find(|step| step.at == tool.id)
    {
        (past(step.text), "Just now".to_string())
    } else {
        (tool.last.to_string(), tool.when.to_string())
    };
    div()
        .h(px(20.))
        .line_height(px(20.))
        .flex()
        .items_baseline()
        .gap(px(8.))
        .min_w(px(0.))
        .text_size(px(12.))
        .child(
            div()
                .flex_1()
                .min_w(px(0.))
                .overflow_hidden()
                .text_ellipsis()
                .whitespace_nowrap()
                .text_color(skin.text)
                .child(text),
        )
        .child(div().flex_shrink_0().text_color(skin.muted).child(when))
        .into_any_element()
}

fn work(play: &Play, state: &AgentWorkbenchState, skin: &Skin) -> AnyElement {
    let n = play.shown.min(STEPS.len());
    let mut stack = div().relative().h(px(72.));
    if n == 0 {
        stack = stack.child(
            div()
                .h(px(24.))
                .line_height(px(24.))
                .flex()
                .items_center()
                .text_color(skin.muted)
                .child("Waiting for a request"),
        );
    }
    for i in 0..n {
        let visual = (n - 1 - i) as f32;
        let hide = if visual >= 3. { 0. } else { 1. };
        let y = if visual >= 3. { 72. } else { visual * 24. };
        let live = !play.done && i + 1 == n;
        let body = step_line(&STEPS[i], live, true, true, "awb-work", skin);
        let clean = skin.clean;
        let row = div()
            .absolute()
            .left(px(0.))
            .w_full()
            .h(px(24.))
            .child(body);
        stack = stack.child(row.with_animation(
            format!("awb-in-{}-{}", state.epoch, STEPS[i].id),
            Animation::new(Duration::from_millis(320)).with_easing(move |t| ease(clean, t)),
            move |el, t| el.top(px(y - 8. * (1. - t))).opacity(t * hide),
        ));
    }
    div()
        .h(px(84.))
        .px(px(10.))
        .py(px(6.))
        .rounded(px(skin.work_r))
        .bg(skin.fill)
        .shadow(inset(skin.edge))
        .child(stack)
        .into_any_element()
}

fn step_line(
    step: &Step,
    live: bool,
    mark: bool,
    dim: bool,
    prefix: &str,
    skin: &Skin,
) -> AnyElement {
    let text = if live {
        shine(
            format!("{prefix}-shine-{}", step.id),
            step.text,
            skin.text_u,
            skin.strong_u,
        )
    } else {
        div()
            .min_w(px(0.))
            .overflow_hidden()
            .text_ellipsis()
            .whitespace_nowrap()
            .child(step.text)
            .into_any_element()
    };
    let icon = if live {
        spinner(format!("{prefix}-spin-{}", step.id), Ring::Step)
    } else {
        check_mark(skin.ok)
    };
    let mut row = div()
        .h(px(24.))
        .line_height(px(24.))
        .flex()
        .items_center()
        .gap(px(8.))
        .min_w(px(0.))
        .text_color(if live {
            skin.ink
        } else if dim {
            skin.muted
        } else {
            skin.text
        })
        .child(
            div()
                .size(px(16.))
                .flex()
                .items_center()
                .justify_center()
                .flex_shrink_0()
                .child(icon),
        )
        .child(div().flex_1().min_w(px(0.)).child(text));
    if mark {
        if let Some(kind) = step_kind(step.at) {
            row = row.child(
                div()
                    .size(px(14.))
                    .flex()
                    .items_center()
                    .justify_center()
                    .flex_shrink_0()
                    .child(logo(kind, 13., 13.)),
            );
        }
    }
    row.into_any_element()
}

fn chip(play: &Play, skin: &Skin) -> AnyElement {
    let el = div()
        .h(px(22.))
        .px(px(skin.chip_px))
        .rounded(px(skin.chip_r))
        .flex()
        .items_center()
        .flex_shrink_0()
        .text_size(px(12.))
        .line_height(px(22.))
        .font_weight(FontWeight::MEDIUM);
    if play.done {
        el.gap(px(4.))
            .bg(skin.ok_bg)
            .text_color(skin.ok)
            .child(check_mark(skin.ok))
            .child("Done")
            .into_any_element()
    } else if working(play) {
        el.gap(px(6.))
            .bg(skin.blue_bg)
            .text_color(skin.blue_fg)
            .child(spinner("awb-state-spin".into(), Ring::State))
            .child("Working")
            .into_any_element()
    } else {
        el.bg(skin.blue_bg)
            .text_color(skin.blue_fg)
            .child("Idle")
            .into_any_element()
    }
}

fn tag(label: &str, kind: Use, start: bool, skin: &Skin) -> AnyElement {
    let (bg, fg) = match kind {
        Use::Calling => (skin.blue_bg, skin.blue_fg),
        Use::Used => (skin.ok_bg, skin.ok),
        Use::Ready => (skin.tag_bg, skin.text),
    };
    let mut el = div()
        .h(px(18.))
        .flex()
        .items_center()
        .flex_shrink_0()
        .px(px(skin.tag_px))
        .rounded(px(skin.tag_r))
        .bg(bg)
        .text_color(fg)
        .text_size(px(11.))
        .font_weight(FontWeight::MEDIUM)
        .line_height(px(18.))
        .child(label.to_string());
    if start {
        el = el.self_start();
    }
    el.into_any_element()
}

fn use_label(kind: Use) -> &'static str {
    match kind {
        Use::Calling => "Calling",
        Use::Used => "Used",
        Use::Ready => "Ready",
    }
}

fn popover(
    id: &'static str,
    geom: &Geom,
    play: &Play,
    state: &AgentWorkbenchState,
    skin: &Skin,
    cx: &mut Context<Gallery>,
) -> AnyElement {
    let (x, y, w) = pop_anchor(id, geom);
    let leaving = state.leaving;
    let clean = skin.clean;
    let body = div()
        .w_full()
        .flex()
        .flex_col()
        .gap(px(10.))
        .p(px(12.))
        .rounded(px(skin.pop_r))
        .bg(skin.card)
        .shadow(skin.pop.clone())
        .child(pop_body(id, play, skin));
    let shell = div()
        .id(format!("awb-pop-{id}-{}", state.pop_epoch))
        .absolute()
        .focusable()
        .on_key_down(cx.listener(|g, ev: &KeyDownEvent, _, cx| on_escape(g, ev, cx)))
        .on_click(cx.listener(|_, _, _, cx| cx.stop_propagation()))
        .child(body);
    let anim = if leaving {
        Animation::new(Duration::from_millis(130)).with_easing(ease_in)
    } else {
        Animation::new(Duration::from_millis(180)).with_easing(move |t| ease(clean, t))
    };
    shell
        .with_animation(
            format!("awb-pop-move-{id}-{}-{}", state.pop_epoch, leaving as u8),
            anim,
            move |el, t| {
                let (scale, dy, op) = if leaving {
                    (1. - 0.02 * t, -4. * t, 1. - t)
                } else {
                    (0.97 + 0.03 * t, -4. * (1. - t), t)
                };
                let width = w * scale;
                el.left(px(x + (w - width) * 0.5))
                    .top(px(y + dy))
                    .w(px(width))
                    .opacity(op)
            },
        )
        .into_any_element()
}

fn pop_anchor(id: &str, geom: &Geom) -> (f32, f32, f32) {
    if id == "assistant" {
        (geom.agent.x, geom.agent.y + geom.agent.h + 8., geom.agent.w)
    } else if let Some(i) = TOOLS.iter().position(|tool| tool.id == id) {
        let tool = geom.tools[i];
        (tool.x, tool.y + tool.h + 8., tool.w)
    } else if let Some(i) = FILES.iter().position(|file| file.id == id) {
        (
            geom.files.x,
            geom.files.y + 58. + (i as f32 + 1.) * 28.,
            geom.files.w,
        )
    } else {
        (0., 0., 0.)
    }
}

fn pop_body(id: &str, play: &Play, skin: &Skin) -> AnyElement {
    if id == "assistant" {
        let now = if play.done {
            "Finished".to_string()
        } else if let Some(step) = running(play) {
            step.text.to_string()
        } else {
            "Idle".to_string()
        };
        let rows = vec![
            ("Model", "Claude Sonnet 4.5".to_string()),
            ("Asks first", "Before it sends mail".to_string()),
            ("Started", "9:41 AM".to_string()),
            ("Now", now),
            ("Steps", format!("{} done", finished(play))),
            ("Tools used", format!("{} of 3", tools_used(play))),
        ];
        return column(vec![
            head_row(
                pop_mark(working(play), skin),
                "Assistant",
                Some("Works in your Google account"),
                None,
                skin,
            ),
            fact_list(rows, skin),
        ]);
    }
    if let Some(tool) = TOOLS.iter().find(|tool| tool.id == id) {
        let use_ = tool_use(tool.id, play);
        let head = head_row(
            logo_slot(tool_kind(tool.id), 17., skin),
            tool.name,
            Some(tool.scope),
            Some(tag(use_label(use_), use_, false, skin)),
            skin,
        );
        return column(vec![
            head,
            fact_list(owned(tool.facts), skin),
            request_block(tool.id, play, skin),
        ]);
    }
    if let Some(file) = FILES.iter().find(|file| file.id == id) {
        let reading = play.at == Some("files") && play.reading == Some(file.id);
        let badge = reading.then(|| tag("Reading", Use::Calling, false, skin));
        let head = head_row(
            logo_slot(file_kind(file.id), 17., skin),
            file.name,
            Some(file.meta),
            badge,
            skin,
        );
        return column(vec![head, fact_list(owned(file.facts), skin)]);
    }
    div().into_any_element()
}

fn request_block(id: &str, play: &Play, skin: &Skin) -> AnyElement {
    let n = play.shown.min(STEPS.len());
    let mut hits: Vec<&Step> = STEPS[..n].iter().filter(|step| step.at == id).collect();
    if hits.len() > 3 {
        hits.drain(0..hits.len() - 3);
    }
    hits.reverse();
    let mut block = div().flex().flex_col().gap(px(2.)).px(px(2.)).child(
        div()
            .text_size(px(12.))
            .line_height(px(18.))
            .text_color(skin.muted)
            .child("This request"),
    );
    if hits.is_empty() {
        block = block.child(
            div()
                .text_size(px(12.))
                .line_height(px(24.))
                .text_color(skin.muted)
                .child("Not called yet"),
        );
    } else {
        let mut list = div().text_size(px(12.));
        for step in hits {
            let live = running(play).is_some_and(|current| current.id == step.id);
            list = list.child(step_line(step, live, false, false, "awb-pop", skin));
        }
        block = block.child(list);
    }
    block.into_any_element()
}

fn column(rows: Vec<AnyElement>) -> AnyElement {
    let mut el = div().flex().flex_col().gap(px(10.));
    for row in rows {
        el = el.child(row);
    }
    el.into_any_element()
}

fn head_row(
    mark: AnyElement,
    title: &str,
    sub: Option<&str>,
    badge: Option<AnyElement>,
    skin: &Skin,
) -> AnyElement {
    let mut row = div()
        .flex()
        .items_center()
        .gap(px(10.))
        .px(px(2.))
        .min_w(px(0.))
        .child(mark)
        .child(titles(title, sub, skin));
    if let Some(badge) = badge {
        row = row.child(badge);
    }
    row.into_any_element()
}

fn fact_list(rows: Vec<(&'static str, String)>, skin: &Skin) -> AnyElement {
    let mut list = div()
        .rounded(px(skin.facts_r))
        .bg(skin.fill)
        .shadow(inset(skin.edge))
        .px(px(10.))
        .py(px(4.));
    for (label, value) in rows {
        list = list.child(
            div()
                .h(px(24.))
                .line_height(px(24.))
                .flex()
                .items_center()
                .gap(px(16.))
                .text_size(px(12.))
                .child(div().flex_shrink_0().text_color(skin.muted).child(label))
                .child(
                    div()
                        .flex_1()
                        .min_w(px(0.))
                        .overflow_hidden()
                        .text_ellipsis()
                        .whitespace_nowrap()
                        .text_right()
                        .text_color(skin.ink)
                        .child(value),
                ),
        );
    }
    list.into_any_element()
}

fn owned(rows: &'static [(&'static str, &'static str)]) -> Vec<(&'static str, String)> {
    rows.iter()
        .map(|(label, value)| (*label, (*value).to_string()))
        .collect()
}

fn pop_mark(busy: bool, skin: &Skin) -> AnyElement {
    div()
        .size(px(30.))
        .flex_shrink_0()
        .rounded(px(skin.logo_r))
        .bg(skin.card)
        .shadow(skin.shadow.clone())
        .flex()
        .items_center()
        .justify_center()
        .child(pixel("assistant", false, busy, 0, hue(0x0060e2c7)))
        .into_any_element()
}

fn avatar(person: bool, busy: bool, epoch: u32, skin: &Skin) -> AnyElement {
    let color = if person { skin.ink } else { hue(0x0060e2c7) };
    div()
        .size(px(26.))
        .flex_shrink_0()
        .rounded(px(skin.avatar_r))
        .bg(skin.card)
        .shadow(skin.shadow.clone())
        .flex()
        .items_center()
        .justify_center()
        .child(pixel(
            if person { "person" } else { "assistant" },
            person,
            busy,
            epoch,
            color,
        ))
        .into_any_element()
}

fn folder_slot(skin: &Skin) -> AnyElement {
    div()
        .size(px(30.))
        .flex_shrink_0()
        .rounded(px(skin.logo_r))
        .bg(skin.card)
        .shadow(skin.shadow.clone())
        .flex()
        .items_center()
        .justify_center()
        .child(logo(Logo::Folder, 18., 15.))
        .into_any_element()
}

fn logo_slot(kind: Logo, icon: f32, skin: &Skin) -> AnyElement {
    div()
        .size(px(30.))
        .flex_shrink_0()
        .rounded(px(skin.logo_r))
        .bg(skin.card)
        .shadow(skin.shadow.clone())
        .flex()
        .items_center()
        .justify_center()
        .child(logo(kind, icon, icon))
        .into_any_element()
}

fn name(text: &str, skin: &Skin) -> AnyElement {
    div()
        .min_w(px(0.))
        .overflow_hidden()
        .text_ellipsis()
        .whitespace_nowrap()
        .font_weight(skin.weight)
        .text_color(skin.strong)
        .child(text.to_string())
        .into_any_element()
}

fn titles(title: &str, sub: Option<&str>, skin: &Skin) -> AnyElement {
    let mut block = div()
        .flex_1()
        .min_w(px(0.))
        .line_height(px(16.))
        .child(name(title, skin));
    if let Some(sub) = sub {
        block = block.child(
            div()
                .overflow_hidden()
                .text_ellipsis()
                .whitespace_nowrap()
                .text_size(px(12.))
                .text_color(skin.muted)
                .child(sub.to_string()),
        );
    }
    block.into_any_element()
}

fn tool_kind(id: &str) -> Logo {
    match id {
        "gmail" => Logo::Gmail,
        "calendar" => Logo::Calendar,
        _ => Logo::Drive,
    }
}

fn file_kind(id: &str) -> Logo {
    match id {
        "budget" => Logo::Excel,
        "brief" => Logo::Word,
        _ => Logo::Pdf,
    }
}

fn step_kind(at: &str) -> Option<Logo> {
    match at {
        "files" => Some(Logo::Folder),
        "gmail" => Some(Logo::Gmail),
        "calendar" => Some(Logo::Calendar),
        "drive" => Some(Logo::Drive),
        _ => None,
    }
}
