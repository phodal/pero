//! Agent Metro Map. Six lines glide through Ship v2.4, then the map fades and starts again.

use std::sync::OnceLock;
use std::time::Duration;

use gpui_kit::prelude::*;
use gpui_kit::*;

use super::agent_metro_draw::{
    bez, ease_css, fade_in, hue, layout, logo, mark, over_white, paint_map, parked, riding,
    FramePaint, GlidePaint, LineIn, Logo, MapGeom, StopIn, ABOVE, AHEAD, BELOW, FAIL, NOW, N_LINES,
    N_STOPS, PALETTE, PASSED, WAIT,
};
use super::gallery::Gallery;
use crate::look::Look;

struct Tool {
    name: &'static str,
    logo: Logo,
}

struct Stop {
    id: &'static str,
    label: &'static str,
    col: i32,
    row: i32,
    prefer: u8,
    detail: &'static str,
    duration: &'static str,
    tools: &'static [Tool],
}

struct Line {
    id: &'static str,
    name: &'static str,
    model: &'static str,
    logo: Logo,
    stops: &'static [&'static str],
}

const STOPS: [Stop; N_STOPS] = [
    Stop {
        id: "question",
        label: "Question",
        col: 0,
        row: 0,
        prefer: ABOVE,
        detail: "Why do invoice totals sometimes differ by a cent?",
        duration: "2s",
        tools: &[Tool {
            name: "Linear – BIL-482",
            logo: Logo::Linear,
        }],
    },
    Stop {
        id: "search",
        label: "Search",
        col: 1,
        row: 0,
        prefer: ABOVE,
        detail: "",
        duration: "18s",
        tools: &[
            Tool {
                name: "GitHub – search_code",
                logo: Logo::GitHub,
            },
            Tool {
                name: "Slack – #billing",
                logo: Logo::Slack,
            },
        ],
    },
    Stop {
        id: "docs",
        label: "Read docs",
        col: 2,
        row: 0,
        prefer: ABOVE,
        detail: "",
        duration: "34s",
        tools: &[Tool {
            name: "Notion – billing rules",
            logo: Logo::Notion,
        }],
    },
    Stop {
        id: "brief",
        label: "Brief",
        col: 0,
        row: 2,
        prefer: BELOW,
        detail: "Ship v2.4 – the invoice rounding fix and its changelog.",
        duration: "4s",
        tools: &[Tool {
            name: "Linear – BIL-482",
            logo: Logo::Linear,
        }],
    },
    Stop {
        id: "split",
        label: "Split work",
        col: 1,
        row: 2,
        prefer: BELOW,
        detail: "Planner hands the fix to Coder and the notes to Writer.",
        duration: "12s",
        tools: &[Tool {
            name: "Linear – two sub-issues",
            logo: Logo::Linear,
        }],
    },
    Stop {
        id: "branch",
        label: "Branch",
        col: 2,
        row: 1,
        prefer: ABOVE,
        detail: "",
        duration: "2s",
        tools: &[Tool {
            name: "GitHub – fix/invoice-rounding",
            logo: Logo::GitHub,
        }],
    },
    Stop {
        id: "code",
        label: "Write fix",
        col: 3,
        row: 1,
        prefer: ABOVE,
        detail: "Researcher's findings come in here – rounds once per invoice instead of per line.",
        duration: "2m 40s",
        tools: &[Tool {
            name: "GitHub – 3 files",
            logo: Logo::GitHub,
        }],
    },
    Stop {
        id: "tests",
        label: "Tests",
        col: 4,
        row: 1,
        prefer: ABOVE,
        detail: "",
        duration: "1m 12s",
        tools: &[Tool {
            name: "GitHub Actions – 214 passed",
            logo: Logo::GitHub,
        }],
    },
    Stop {
        id: "track",
        label: "Track",
        col: 3,
        row: 2,
        prefer: BELOW,
        detail: "Planner watches every line and keeps Linear up to date.",
        duration: "6m 10s",
        tools: &[
            Tool {
                name: "Linear",
                logo: Logo::Linear,
            },
            Tool {
                name: "Slack – #release",
                logo: Logo::Slack,
            },
        ],
    },
    Stop {
        id: "notes",
        label: "Draft notes",
        col: 2,
        row: 3,
        prefer: BELOW,
        detail: "",
        duration: "38s",
        tools: &[Tool {
            name: "Notion – changelog draft",
            logo: Logo::Notion,
        }],
    },
    Stop {
        id: "shots",
        label: "Screenshots",
        col: 3,
        row: 3,
        prefer: BELOW,
        detail: "",
        duration: "21s",
        tools: &[Tool {
            name: "Notion – 2 images",
            logo: Logo::Notion,
        }],
    },
    Stop {
        id: "proof",
        label: "Proofread",
        col: 4,
        row: 3,
        prefer: BELOW,
        detail: "Writer hands the help article over to Support here.",
        duration: "9s",
        tools: &[],
    },
    Stop {
        id: "help",
        label: "Help article",
        col: 5,
        row: 4,
        prefer: BELOW,
        detail: "",
        duration: "1m 30s",
        tools: &[Tool {
            name: "Notion – help center",
            logo: Logo::Notion,
        }],
    },
    Stop {
        id: "translate",
        label: "Translate",
        col: 6,
        row: 4,
        prefer: BELOW,
        detail: "",
        duration: "52s",
        tools: &[Tool {
            name: "Notion – DE, FR, JA",
            logo: Logo::Notion,
        }],
    },
    Stop {
        id: "publish",
        label: "Publish docs",
        col: 7,
        row: 4,
        prefer: BELOW,
        detail: "",
        duration: "6s",
        tools: &[Tool {
            name: "Notion – published",
            logo: Logo::Notion,
        }],
    },
    Stop {
        id: "review",
        label: "Review",
        col: 5,
        row: 2,
        prefer: BELOW,
        detail: "Code and notes come together – one pull request, one changelog entry.",
        duration: "1m 05s",
        tools: &[
            Tool {
                name: "GitHub – PR #482",
                logo: Logo::GitHub,
            },
            Tool {
                name: "Notion",
                logo: Logo::Notion,
            },
        ],
    },
    Stop {
        id: "e2e",
        label: "E2E tests",
        col: 7,
        row: 3,
        prefer: BELOW,
        detail: "",
        duration: "2m 18s",
        tools: &[Tool {
            name: "GitHub Actions – checkout flow",
            logo: Logo::GitHub,
        }],
    },
    Stop {
        id: "load",
        label: "Load test",
        col: 8,
        row: 3,
        prefer: BELOW,
        detail: "",
        duration: "1m 40s",
        tools: &[Tool {
            name: "Vercel – preview",
            logo: Logo::Vercel,
        }],
    },
    Stop {
        id: "staging",
        label: "Staging",
        col: 6,
        row: 2,
        prefer: BELOW,
        detail: "",
        duration: "48s",
        tools: &[Tool {
            name: "Vercel – preview",
            logo: Logo::Vercel,
        }],
    },
    Stop {
        id: "signoff",
        label: "Sign-off",
        col: 8,
        row: 2,
        prefer: BELOW,
        detail: "QA's results and your OK before it goes to production.",
        duration: "6s",
        tools: &[Tool {
            name: "Slack – asks you in a DM",
            logo: Logo::Slack,
        }],
    },
    Stop {
        id: "prod",
        label: "Production",
        col: 9,
        row: 1,
        prefer: ABOVE,
        detail: "",
        duration: "1m 02s",
        tools: &[Tool {
            name: "Vercel – production",
            logo: Logo::Vercel,
        }],
    },
];

const LINES: [Line; N_LINES] = [
    Line {
        id: "planner",
        name: "Planner",
        model: "Claude Opus 5.5",
        logo: Logo::Claude,
        stops: &[
            "brief", "split", "track", "review", "staging", "signoff", "prod",
        ],
    },
    Line {
        id: "coder",
        name: "Coder",
        model: "GPT-5.5 Codex",
        logo: Logo::OpenAi,
        stops: &["split", "branch", "code", "tests", "review"],
    },
    Line {
        id: "writer",
        name: "Writer",
        model: "Gemini 3 Pro",
        logo: Logo::Gemini,
        stops: &["split", "notes", "shots", "proof", "review"],
    },
    Line {
        id: "research",
        name: "Researcher",
        model: "Claude Sonnet 5.5",
        logo: Logo::Claude,
        stops: &["question", "search", "docs", "code"],
    },
    Line {
        id: "qa",
        name: "QA",
        model: "GPT-5.5",
        logo: Logo::OpenAi,
        stops: &["review", "e2e", "load", "signoff"],
    },
    Line {
        id: "support",
        name: "Support",
        model: "Gemini 3 Flash",
        logo: Logo::Gemini,
        stops: &["proof", "help", "translate", "publish"],
    },
];

const FRAMES: [[&str; N_LINES]; 11] = [
    ["brief", "", "", "question", "", ""],
    ["split", "", "", "search", "", ""],
    ["track", "branch", "notes", "docs", "", ""],
    ["track", "code", "shots", "code!", "", ""],
    ["track", "tests", "proof", "code!", "", ""],
    ["track", "review!", "proof", "code!", "", "help"],
    ["track", "review!", "review!", "code!", "", "translate"],
    ["review", "review!", "review!", "code!", "e2e", "publish!"],
    ["staging", "review!", "review!", "code!", "load", "publish!"],
    [
        "signoff", "review!", "review!", "code!", "signoff!", "publish!",
    ],
    [
        "prod!", "review!", "review!", "code!", "signoff!", "publish!",
    ],
];

const HOLDS: [f32; 11] = [
    1800., 1700., 2000., 1800., 1800., 1800., 1800., 1900., 1900., 4200., 4200.,
];
const HEAD: f32 = 28.;
const GAP: f32 = 16.;

#[derive(Clone, Copy, PartialEq, Eq)]
enum Pick {
    Stop(&'static str),
    Line(&'static str),
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Run {
    Idle,
    Running,
    Done,
}

pub(super) struct AgentMetroMapState {
    pub(super) auto: bool,
    frame: usize,
    elapsed: f32,
    fading: bool,
    fade: f32,
    back: bool,
    back_ms: f32,
    clock: f32,
    open: Option<Pick>,
    pop_n: u32,
    hover_line: Option<&'static str>,
    hover_stop: Option<&'static str>,
    pos: [u8; N_LINES],
    glide: [Option<GlidePaint>; N_LINES],
}

impl AgentMetroMapState {
    pub(super) fn new() -> Self {
        Self {
            auto: true,
            frame: 0,
            elapsed: 0.,
            fading: false,
            fade: 0.,
            back: false,
            back_ms: 0.,
            clock: 0.,
            open: None,
            pop_n: 0,
            hover_line: None,
            hover_stop: None,
            pos: at_frame(0),
            glide: [None; N_LINES],
        }
    }

    pub(super) fn tick(&mut self) {
        self.clock += 50.;
        self.advance_glides();
        if !self.auto {
            return;
        }
        if self.fading {
            self.fade += 50.;
            if self.fade >= 420. {
                self.fading = false;
                self.fade = 0.;
                self.frame = 0;
                self.elapsed = 0.;
                self.back = true;
                self.back_ms = 0.;
                self.glide = [None; N_LINES];
                self.pos = at_frame(0);
            }
            return;
        }
        if self.back {
            self.back_ms += 50.;
            if self.back_ms >= 400. {
                self.back = false;
            }
            return;
        }
        self.elapsed += 50.;
        if self.elapsed >= HOLDS[self.frame] {
            self.elapsed = 0.;
            if self.frame + 1 >= FRAMES.len() {
                self.fading = true;
                self.fade = 0.;
            } else {
                self.frame += 1;
                self.retarget();
            }
        }
    }

    fn advance_glides(&mut self) {
        for slot in &mut self.glide {
            let finished = slot.as_ref().is_some_and(|glide| glide.ms + 50. >= 1100.);
            if finished {
                *slot = None;
            } else if let Some(glide) = slot.as_mut() {
                glide.ms += 50.;
            }
        }
    }

    fn retarget(&mut self) {
        let next = at_frame(self.frame);
        for i in 0..N_LINES {
            if next[i] > self.pos[i] {
                self.glide[i] = Some(GlidePaint {
                    from: self.pos[i],
                    to: next[i],
                    ms: 0.,
                });
            } else if next[i] < self.pos[i] {
                self.glide[i] = None;
            }
            self.pos[i] = next[i];
        }
    }

    fn pick(&mut self, pick: Pick) {
        self.auto = false;
        if self.open == Some(pick) {
            self.open = None;
        } else {
            self.open = Some(pick);
            self.pop_n = self.pop_n.wrapping_add(1);
        }
    }

    fn shut(&mut self) {
        self.auto = false;
        self.open = None;
    }

    fn approve(&mut self) {
        self.auto = false;
        self.open = None;
        if FRAMES[self.frame][0] == "signoff" {
            self.elapsed = 0.;
            self.fading = false;
            self.fade = 0.;
            self.frame += 1;
            self.retarget();
        }
    }

    fn reject(&mut self) {
        self.auto = false;
        self.open = None;
        self.frame = 0;
        self.elapsed = 0.;
        self.fading = false;
        self.fade = 0.;
        self.back = false;
        self.back_ms = 0.;
        self.glide = [None; N_LINES];
        self.pos = at_frame(0);
    }

    fn hover_line(&mut self, id: &'static str, on: bool) {
        if on {
            self.hover_line = Some(id);
            self.hover_stop = None;
        } else if self.hover_line == Some(id) {
            self.hover_line = None;
        }
    }

    fn hover_stop(&mut self, id: &'static str, on: bool) {
        if on {
            self.hover_stop = Some(id);
            self.hover_line = None;
        } else if self.hover_stop == Some(id) {
            self.hover_stop = None;
        }
    }
}

fn at_frame(frame: usize) -> [u8; N_LINES] {
    let mut pos = [0; N_LINES];
    for i in 0..N_LINES {
        let cell = FRAMES[frame][i];
        let name = cell.trim_end_matches('!');
        let name = if name.is_empty() {
            LINES[i].stops[0]
        } else {
            name
        };
        pos[i] = LINES[i]
            .stops
            .iter()
            .position(|stop| *stop == name)
            .unwrap_or(0) as u8;
    }
    pos
}

fn run(frame: usize, line: usize) -> Run {
    let cell = FRAMES[frame][line];
    if cell.is_empty() {
        Run::Idle
    } else if cell.ends_with('!') {
        Run::Done
    } else {
        Run::Running
    }
}

fn kind_of(frame: usize, pos: &[u8; N_LINES], id: &str) -> u8 {
    if id == "signoff" && FRAMES[frame][0] == "signoff" {
        return WAIT;
    }
    let mut now = false;
    let mut passed = false;
    for i in 0..N_LINES {
        let Some(idx) = LINES[i].stops.iter().position(|stop| *stop == id) else {
            continue;
        };
        let idx = idx as u8;
        match run(frame, i) {
            Run::Running if idx == pos[i] => now = true,
            Run::Done => passed = true,
            Run::Running if idx < pos[i] => passed = true,
            _ => {}
        }
    }
    if now {
        NOW
    } else if passed {
        PASSED
    } else {
        AHEAD
    }
}

fn timed(frame: usize, pos: &[u8; N_LINES], id: &str) -> bool {
    for i in 0..N_LINES {
        let Some(idx) = LINES[i].stops.iter().position(|stop| *stop == id) else {
            continue;
        };
        match run(frame, i) {
            Run::Done => return true,
            Run::Running if (idx as u8) < pos[i] => return true,
            _ => {}
        }
    }
    false
}

fn focus_line(state: &AgentMetroMapState) -> Option<&'static str> {
    state.hover_line.or(match state.open {
        Some(Pick::Line(id)) => Some(id),
        _ => None,
    })
}

fn focus_stop(state: &AgentMetroMapState) -> Option<&'static str> {
    state.hover_stop.or(match state.open {
        Some(Pick::Stop(id)) => Some(id),
        _ => None,
    })
}

fn opened_stop(state: &AgentMetroMapState) -> Option<&'static str> {
    match state.open {
        Some(Pick::Stop(id)) => Some(id),
        _ => None,
    }
}

fn geom() -> &'static MapGeom {
    static CELL: OnceLock<MapGeom> = OnceLock::new();
    CELL.get_or_init(|| {
        let stops: Vec<StopIn> = STOPS
            .iter()
            .map(|stop| StopIn {
                id: stop.id,
                label: stop.label,
                col: stop.col,
                row: stop.row,
                prefer: stop.prefer,
            })
            .collect();
        let lines: Vec<LineIn> = LINES
            .iter()
            .map(|line| LineIn {
                id: line.id,
                stops: line.stops,
            })
            .collect();
        layout(&stops, &lines, 856.)
    })
}

fn paint_of(state: &AgentMetroMapState) -> FramePaint {
    let line = focus_line(state);
    let stop = focus_stop(state);
    let open = opened_stop(state);
    let mut frame = FramePaint {
        clock: state.clock,
        focus: line.is_some() || stop.is_some(),
        lit_line: [false; N_LINES],
        lit_stop: [false; N_STOPS],
        open_stop: [false; N_STOPS],
        kind: [AHEAD; N_STOPS],
        solid: [0; N_LINES],
        glide: state.glide,
    };
    for i in 0..N_LINES {
        frame.lit_line[i] = if let Some(id) = line {
            LINES[i].id == id
        } else if let Some(id) = stop {
            LINES[i].stops.contains(&id)
        } else {
            false
        };
        frame.solid[i] = if let Some(glide) = state.glide[i] {
            glide.from
        } else if run(state.frame, i) == Run::Done {
            LINES[i].stops.len() as u8 - 1
        } else {
            state.pos[i]
        };
    }
    for (i, place) in geom().places.iter().enumerate() {
        frame.kind[i] = kind_of(state.frame, &state.pos, place.id);
        frame.open_stop[i] = open == Some(place.id);
        frame.lit_stop[i] = if stop == Some(place.id) {
            true
        } else if let Some(id) = line {
            place.lines.iter().any(|&n| LINES[n].id == id)
        } else {
            false
        };
    }
    frame
}

fn veil(state: &AgentMetroMapState) -> f32 {
    if state.fading {
        1. - (state.fade / 400.).min(1.)
    } else if state.back {
        (state.back_ms / 400.).min(1.)
    } else {
        1.
    }
}

struct Skin {
    clean: bool,
    card: Hsla,
    strong: Hsla,
    ink: Hsla,
    text: Hsla,
    muted: Hsla,
    line: Hsla,
    tag: Hsla,
    box_bg: Hsla,
    radius: f32,
    card_r: f32,
    font: f32,
    weight: FontWeight,
    train_r: f32,
    tile_r: f32,
    chip_r: f32,
    chip_px: f32,
    legend_r: f32,
    legend_pl: f32,
    legend_pr: f32,
    btn_r: f32,
    btn_px: f32,
    primary: FontWeight,
    pad_t: f32,
    pad_x: f32,
    pad_b: f32,
    shadow: Vec<BoxShadow>,
    shadow_on: Vec<BoxShadow>,
    pop: Vec<BoxShadow>,
    run_bg: Hsla,
    run_fg: Hsla,
    ok_bg: Hsla,
    ok_fg: Hsla,
    warn_fg: Hsla,
    warn_bg: Hsla,
    bad_fg: Hsla,
    bad_bg: Hsla,
}

fn shade(y: f32, blur: f32, spread: f32, color: u32) -> BoxShadow {
    BoxShadow::new(px(0.), px(y), hue(color))
        .blur_radius(px(blur))
        .spread_radius(px(spread))
}

fn skin(look: Look) -> Skin {
    let clean = look == Look::Clean;
    let (shadow, shadow_on, pop) = if clean {
        (
            vec![
                shade(0., 0., 0.5, 0x0000000f),
                shade(1., 1., -1., 0x0000001a),
                shade(1., 2., 0., 0x0000000d),
            ],
            vec![
                shade(0., 0., 0.5, 0x00000024),
                shade(1., 1., -1., 0x0000001f),
                shade(2., 4., 0., 0x0000000f),
            ],
            vec![
                shade(0., 0., 0.5, 0x00000014),
                shade(12., 28., -10., 0x0000002e),
                shade(1., 2., 0., 0x0000000d),
            ],
        )
    } else {
        (
            vec![shade(0., 0., 1., 0xecececff), shade(1., 2., 0., 0x0000000a)],
            vec![shade(0., 0., 1., 0xd6d6d6ff), shade(2., 6., 0., 0x0000000f)],
            vec![
                shade(0., 0., 1., 0xecececff),
                shade(16., 32., -12., 0x00000033),
            ],
        )
    };
    Skin {
        clean,
        card: hue(0xffffffff),
        strong: hue(if clean { 0x000000ff } else { 0x171717ff }),
        ink: hue(if clean { 0x000000e0 } else { 0x171717ff }),
        text: hue(if clean { 0x0000009c } else { 0x6b6b6bff }),
        muted: hue(if clean { 0x00000073 } else { 0x8a8a8aff }),
        line: hue(if clean { 0x0000000f } else { 0xecececff }),
        tag: hue(if clean { 0x0000000a } else { 0xf3f3f3ff }),
        box_bg: hue(0xffffffff),
        radius: if clean { 14. } else { 16. },
        card_r: if clean { 8. } else { 14. },
        font: if clean { 13. } else { 14. },
        weight: if clean {
            FontWeight::MEDIUM
        } else {
            FontWeight::SEMIBOLD
        },
        train_r: if clean { 6. } else { 7. },
        tile_r: if clean { 5. } else { 6. },
        chip_r: if clean { 5. } else { 999. },
        chip_px: if clean { 6. } else { 8. },
        legend_r: if clean { 7. } else { 999. },
        legend_pl: if clean { 9. } else { 11. },
        legend_pr: if clean { 8. } else { 10. },
        btn_r: if clean { 6. } else { 999. },
        btn_px: if clean { 10. } else { 14. },
        primary: if clean {
            FontWeight::MEDIUM
        } else {
            FontWeight::SEMIBOLD
        },
        pad_t: if clean { 10. } else { 12. },
        pad_x: if clean { 10. } else { 12. },
        pad_b: if clean { 11. } else { 13. },
        shadow,
        shadow_on,
        pop,
        run_bg: hue(0x0060e214),
        run_fg: hue(0x006dcbf2),
        ok_bg: hue(0x00a43319),
        ok_fg: hue(0x007d2ee0),
        warn_fg: hue(0xb25e00ff),
        warn_bg: hue(0xff9c0029),
        bad_fg: hue(0xd72400da),
        bad_bg: hue(0xf52b0018),
    }
}

fn wash(color: u32, t: f32) -> u32 {
    let ch = |shift: u32| {
        let c = ((color >> shift) & 0xff) as f32;
        (c * t + 255. * (1. - t)).round() as u32
    };
    (ch(24) << 24) | (ch(16) << 16) | (ch(8) << 8) | 0xff
}

fn ask_stroke(t: f32) -> f32 {
    let p = t.rem_euclid(1.);
    let (u, a, b) = if p < 0.5 {
        (p / 0.5, 2., 4.)
    } else {
        ((p - 0.5) / 0.5, 4., 2.)
    };
    a + (b - a) * bez(u, 0.42, 0., 0.58, 1.)
}

fn chip_w(name: &str, clean: bool) -> f32 {
    name.len() as f32 * 6.6 + if clean { 61. } else { 65. }
}

fn legend_w(clean: bool) -> f32 {
    LINES
        .iter()
        .map(|line| chip_w(line.name, clean))
        .sum::<f32>()
        + 6. * (N_LINES - 1) as f32
}

fn chip_center(id: &str, clean: bool, width: f32) -> f32 {
    let mut x = width - legend_w(clean);
    for line in LINES {
        let w = chip_w(line.name, clean);
        if line.id == id {
            return x + w / 2.;
        }
        x += w + 6.;
    }
    width / 2.
}

pub(super) fn agent_metro_map_view(
    state: &AgentMetroMapState,
    look: Look,
    cx: &mut Context<Gallery>,
) -> AnyElement {
    let skin = skin(look);
    let g = geom();
    if g.places.is_empty() {
        return div()
            .py(px(24.))
            .text_size(px(13.))
            .text_color(skin.muted)
            .child("No lines yet")
            .into_any_element();
    }
    let frame = paint_of(state);
    let mut names = Vec::new();
    let mut waits = Vec::new();
    let mut hits = Vec::new();
    for i in 0..g.places.len() {
        names.push(station_name(i, &frame, &skin, cx));
        hits.push(station_hit(i, cx));
        if frame.kind[i] == WAIT {
            let (outer, inner) = waiting_ring(i, state, &frame);
            waits.push(outer);
            waits.push(inner);
        }
    }
    let mut trains = Vec::new();
    for i in 0..N_LINES {
        if state.glide[i].is_some() || run(state.frame, i) == Run::Running {
            trains.push(train(i, state, &skin, frame.focus && !frame.lit_line[i]));
        }
    }
    let map = div()
        .relative()
        .w(px(g.width))
        .h(px(g.height))
        .child(rails(frame, g))
        .children(waits)
        .children(names)
        .children(trains)
        .children(hits);
    let title = div()
        .flex_1()
        .min_w(px(140.))
        .overflow_hidden()
        .text_ellipsis()
        .whitespace_nowrap()
        .font_weight(skin.weight)
        .text_color(skin.strong)
        .child("Ship v2.4");
    let head = div()
        .flex()
        .flex_wrap()
        .items_center()
        .gap_x(px(16.))
        .gap_y(px(8.))
        .child(title)
        .child(legend(state, &skin, cx));
    let mut inner = div()
        .relative()
        .w(px(g.width))
        .flex()
        .flex_col()
        .gap(px(GAP))
        .child(head)
        .child(map);
    if let Some(pick) = state.open {
        inner = inner.child(match pick {
            Pick::Stop(id) => station_card(id, state, &skin, cx),
            Pick::Line(id) => line_card(id, state, &skin, cx),
        });
    }
    div()
        .id("agent-metro-map")
        .flex_shrink_0()
        .w(px(g.width + 44.))
        .pt(px(20.))
        .px(px(22.))
        .pb(px(18.))
        .rounded(px(skin.radius))
        .bg(skin.card)
        .shadow(skin.shadow.clone())
        .font_family("Inter")
        .text_size(px(skin.font))
        .line_height(px(20.))
        .text_color(skin.text)
        .opacity(veil(state))
        .child(inner)
        .into_any_element()
}

fn rails(frame: FramePaint, g: &'static MapGeom) -> AnyElement {
    div()
        .absolute()
        .inset_0()
        .with_animation(
            format!("amm-canvas-{}", frame.clock as u32),
            Animation::new(Duration::from_millis(50)),
            move |el, t| {
                let mut frame = frame;
                let extra = t * 50.;
                frame.clock += extra;
                for slot in &mut frame.glide {
                    if let Some(glide) = slot.as_mut() {
                        glide.ms = (glide.ms + extra).min(1100.);
                    }
                }
                el.child(
                    canvas(
                        |_, _, _| {},
                        move |bounds, _, window, _| paint_map(bounds, g, &frame, window),
                    )
                    .absolute()
                    .inset_0(),
                )
            },
        )
        .into_any_element()
}

fn legend(state: &AgentMetroMapState, skin: &Skin, cx: &mut Context<Gallery>) -> AnyElement {
    let line = focus_line(state);
    let stop = focus_stop(state);
    let focus = line.is_some() || stop.is_some();
    let mut items = Vec::new();
    for (i, row) in LINES.iter().enumerate() {
        let id = row.id;
        let lit = if let Some(focus_id) = line {
            focus_id == id
        } else if let Some(focus_id) = stop {
            row.stops.contains(&focus_id)
        } else {
            false
        };
        let hot = state.hover_line == Some(id) || state.open == Some(Pick::Line(id));
        let name = div()
            .min_w_0()
            .overflow_hidden()
            .text_ellipsis()
            .whitespace_nowrap()
            .text_size(px(12.))
            .line_height(px(28.))
            .font_weight(FontWeight::MEDIUM)
            .text_color(skin.ink)
            .child(row.name);
        items.push(
            div()
                .id(format!("amm-legend-{id}"))
                .h(px(28.))
                .pl(px(skin.legend_pl))
                .pr(px(skin.legend_pr))
                .rounded(px(skin.legend_r))
                .bg(skin.box_bg)
                .text_size(px(12.))
                .line_height(px(28.))
                .shadow(if hot {
                    skin.shadow_on.clone()
                } else {
                    skin.shadow.clone()
                })
                .flex()
                .items_center()
                .gap(px(7.))
                .max_w(px(220.))
                .cursor_pointer()
                .opacity(if focus && !lit { 0.45 } else { 1. })
                .on_hover(cx.listener(move |g, on, _, cx| {
                    g.agent_metro_map.hover_line(id, *on);
                    cx.notify();
                }))
                .on_click(cx.listener(move |g, _, _, cx| {
                    g.agent_metro_map.pick(Pick::Line(id));
                    cx.notify();
                }))
                .child(
                    div()
                        .w(px(12.))
                        .h(px(3.))
                        .rounded(px(2.))
                        .bg(hue(PALETTE[i])),
                )
                .child(name)
                .child(tile(row.logo, skin.tile_r))
                .into_any_element(),
        );
    }
    div()
        .flex()
        .flex_wrap()
        .gap(px(6.))
        .children(items)
        .into_any_element()
}

fn station_name(
    index: usize,
    frame: &FramePaint,
    skin: &Skin,
    cx: &mut Context<Gallery>,
) -> AnyElement {
    let place = &geom().places[index];
    let id = place.id;
    let dim = if frame.focus && !frame.lit_stop[index] {
        0.35
    } else {
        1.
    };
    let color = name_color(frame.kind[index], skin);
    div()
        .id(format!("amm-name-{id}"))
        .absolute()
        .left(px(place.lx))
        .top(px(place.ly))
        .max_w(px(120.))
        .h(px(16.))
        .px(px(3.))
        .rounded(px(4.))
        .bg(skin.card)
        .text_size(px(12.))
        .line_height(px(16.))
        .font_weight(FontWeight::MEDIUM)
        .whitespace_nowrap()
        .overflow_hidden()
        .text_ellipsis()
        .cursor_pointer()
        .on_hover(cx.listener(move |g, on, _, cx| {
            g.agent_metro_map.hover_stop(id, *on);
            cx.notify();
        }))
        .on_click(cx.listener(move |g, _, _, cx| {
            g.agent_metro_map.pick(Pick::Stop(id));
            cx.notify();
        }))
        .child(STOPS[index].label)
        .with_animation(
            format!("amm-fade-{id}"),
            Animation::new(Duration::from_millis(700)),
            move |el, t| {
                let intro = if t < 300. / 700. {
                    0.
                } else {
                    ease_css((t - 300. / 700.) / (400. / 700.))
                };
                el.opacity(intro * dim).text_color(color)
            },
        )
        .into_any_element()
}

fn station_hit(index: usize, cx: &mut Context<Gallery>) -> AnyElement {
    let place = &geom().places[index];
    let id = place.id;
    let (x, y) = (place.x, place.y);
    div()
        .id(format!("amm-hit-{id}"))
        .absolute()
        .left(px(x - 10.))
        .top(px(y - 10.))
        .size(px(20.))
        .cursor_pointer()
        .on_hover(cx.listener(move |g, on, _, cx| {
            g.agent_metro_map.hover_stop(id, *on);
            cx.notify();
        }))
        .on_click(cx.listener(move |g, _, _, cx| {
            g.agent_metro_map.pick(Pick::Stop(id));
            cx.notify();
        }))
        .into_any_element()
}

fn waiting_ring(
    index: usize,
    state: &AgentMetroMapState,
    frame: &FramePaint,
) -> (AnyElement, AnyElement) {
    let place = &geom().places[index];
    let id = place.id;
    let (x, y) = (place.x, place.y);
    let scale = if frame.lit_stop[index] || frame.open_stop[index] {
        1.15
    } else {
        1.
    };
    let fade = fade_in(state.clock, 300., 400.)
        * if frame.focus && !frame.lit_stop[index] {
            0.35
        } else {
            1.
        };
    let fill = hue(wash(0xe8a200ff, 0.18));
    let stroke = hue(0xe8a200ff);
    let outer = div().absolute().rounded_full().bg(stroke).with_animation(
        format!("amm-ask-o-{id}"),
        Animation::new(Duration::from_millis(2000)).repeat(),
        move |el, t| {
            let width = ask_stroke(t) * scale;
            let d = 10. * scale + width;
            el.left(px(x - d / 2.))
                .top(px(y - d / 2.))
                .size(px(d))
                .opacity(fade)
        },
    );
    let inner = div().absolute().rounded_full().bg(fill).with_animation(
        format!("amm-ask-i-{id}"),
        Animation::new(Duration::from_millis(2000)).repeat(),
        move |el, t| {
            let width = ask_stroke(t) * scale;
            let d = (10. * scale - width).max(1.);
            el.left(px(x - d / 2.))
                .top(px(y - d / 2.))
                .size(px(d))
                .opacity(fade)
        },
    );
    (outer.into_any_element(), inner.into_any_element())
}

fn train(index: usize, state: &AgentMetroMapState, skin: &Skin, dim: bool) -> AnyElement {
    let id = LINES[index].id;
    let color = PALETTE[index];
    let busy = run(state.frame, index) == Run::Running;
    let node = div()
        .absolute()
        .size(px(20.))
        .rounded(px(skin.train_r))
        .bg(hue(over_white(color, 0.14)))
        .shadow(vec![
            BoxShadow::new(px(0.), px(0.), hue(color).opacity(0.45)).spread_radius(px(0.5)),
            BoxShadow::new(px(0.), px(1.), hue(0x00000014)).blur_radius(px(3.)),
        ])
        .flex()
        .items_center()
        .justify_center()
        .opacity(if dim { 0.3 } else { 1. })
        .child(mark(id, "train", hue(color), busy, false));
    let g = geom();
    if let Some(glide) = state.glide[index] {
        let (from, to, ms) = (glide.from as usize, glide.to as usize, glide.ms);
        node.with_animation(
            format!("amm-train-{id}-{}", ms as u32),
            Animation::new(Duration::from_millis(50)),
            move |el, t| {
                let p = riding(g, index, from, to, (ms + t * 50.).min(1100.));
                el.left(px(p.x - 10.)).top(px(p.y - 10.))
            },
        )
        .into_any_element()
    } else {
        let p = parked(g, index, state.pos[index] as usize);
        node.left(px(p.x - 10.))
            .top(px(p.y - 10.))
            .into_any_element()
    }
}

fn name_color(kind: u8, skin: &Skin) -> Hsla {
    match kind {
        AHEAD => skin.muted,
        NOW => skin.strong,
        WAIT => skin.warn_fg,
        FAIL => skin.bad_fg,
        _ => skin.ink,
    }
}

fn chip_look(kind: u8, skin: &Skin) -> (Hsla, Hsla, &'static str) {
    match kind {
        NOW => (skin.run_bg, skin.run_fg, "Train here"),
        PASSED => (skin.ok_bg, skin.ok_fg, "Passed"),
        WAIT => (skin.warn_bg, skin.warn_fg, "Waiting for you"),
        FAIL => (skin.bad_bg, skin.bad_fg, "Failed"),
        _ => (skin.tag, skin.text, "Not reached"),
    }
}

fn chip(text: &str, bg: Hsla, fg: Hsla, skin: &Skin) -> AnyElement {
    div()
        .px(px(skin.chip_px))
        .py(px(1.))
        .rounded(px(skin.chip_r))
        .bg(bg)
        .flex()
        .items_center()
        .text_color(fg)
        .text_size(px(11.))
        .line_height(px(16.))
        .whitespace_nowrap()
        .child(text.to_string())
        .into_any_element()
}

fn tile(kind: Logo, radius: f32) -> AnyElement {
    div()
        .size(px(18.))
        .flex_shrink_0()
        .rounded(px(radius))
        .bg(hue(0xffffffff))
        .shadow(vec![
            shade(0., 0., 0.5, 0x0000001a),
            shade(1., 2., 0., 0x00000014),
        ])
        .flex()
        .items_center()
        .justify_center()
        .child(logo(kind))
        .into_any_element()
}

fn action(
    id: &'static str,
    label: &'static str,
    primary: bool,
    skin: &Skin,
    cx: &mut Context<Gallery>,
) -> AnyElement {
    let mut button = div()
        .id(id)
        .h(px(28.))
        .px(px(skin.btn_px))
        .rounded(px(skin.btn_r))
        .text_size(px(13.))
        .line_height(px(28.))
        .flex()
        .items_center()
        .cursor_pointer();
    button = if primary {
        button
            .bg(skin.strong)
            .font_weight(skin.primary)
            .text_color(skin.card)
            .hover(|el| el.opacity(0.88))
            .on_click(cx.listener(|g, _, _, cx| {
                g.agent_metro_map.approve();
                cx.notify();
            }))
    } else {
        let lift = skin.shadow_on.clone();
        button
            .bg(skin.box_bg)
            .shadow(skin.shadow.clone())
            .font_weight(FontWeight::MEDIUM)
            .text_color(skin.strong)
            .hover(move |el| el.shadow(lift))
            .on_click(cx.listener(|g, _, _, cx| {
                g.agent_metro_map.reject();
                cx.notify();
            }))
    };
    button.child(label).into_any_element()
}

fn close_btn(skin: &Skin, cx: &mut Context<Gallery>) -> AnyElement {
    div()
        .id("amm-close")
        .mt(px(-2.))
        .mr(px(-4.))
        .mb(px(-2.))
        .ml_auto()
        .size(px(22.))
        .flex_shrink_0()
        .rounded(px(5.))
        .flex()
        .items_center()
        .justify_center()
        .text_size(px(12.))
        .line_height(px(22.))
        .text_color(skin.muted)
        .hover({
            let (tag, ink) = (skin.tag, skin.ink);
            move |el| el.bg(tag).text_color(ink)
        })
        .cursor_pointer()
        .on_click(cx.listener(|g, _, _, cx| {
            g.agent_metro_map.shut();
            cx.notify();
        }))
        .child("×")
        .into_any_element()
}

fn pop(
    key: String,
    left: f32,
    top: f32,
    dy: f32,
    skin: &Skin,
    body: impl IntoElement,
) -> AnyElement {
    let clean = skin.clean;
    div()
        .absolute()
        .left(px(left))
        .w(px(256.))
        .pt(px(skin.pad_t))
        .px(px(skin.pad_x))
        .pb(px(skin.pad_b))
        .rounded(px(skin.card_r))
        .bg(skin.card)
        .shadow(skin.pop.clone())
        .flex()
        .flex_col()
        .gap(px(8.))
        .text_size(px(12.))
        .line_height(px(16.))
        .text_color(skin.text)
        .child(body)
        .with_animation(
            format!("amm-pop-{key}"),
            Animation::new(Duration::from_millis(180)),
            move |el, t| {
                let e = if clean {
                    bez(t, 0.32, 0.72, 0.24, 1.)
                } else {
                    bez(t, 0.22, 1., 0.36, 1.)
                };
                el.opacity(e).top(px(top + (1. - e) * dy))
            },
        )
        .into_any_element()
}

fn place_card(x: f32, y: f32, h: f32, width: f32) -> (f32, f32, f32) {
    let left = (x - 128.).clamp(0., (width - 256.).max(0.));
    let anchor = HEAD + GAP + y;
    if anchor + 10. + h > HEAD + GAP + geom().height + 18. {
        ((anchor - 10. - h).max(4.), 3., left)
    } else {
        (anchor + 10., -3., left)
    }
}

fn station_card(
    id: &'static str,
    state: &AgentMetroMapState,
    skin: &Skin,
    cx: &mut Context<Gallery>,
) -> AnyElement {
    let Some(index) = STOPS.iter().position(|stop| stop.id == id) else {
        return div().into_any_element();
    };
    let stop = &STOPS[index];
    let place = &geom().places[index];
    let kind = kind_of(state.frame, &state.pos, id);
    let (bg, fg, status) = chip_look(kind, skin);
    let mut top = div()
        .flex()
        .items_center()
        .gap(px(4.))
        .min_h(px(20.))
        .child(chip(
            if place.lines.len() > 1 {
                "Interchange"
            } else {
                "Station"
            },
            skin.tag,
            skin.text,
            skin,
        ))
        .child(chip(status, bg, fg, skin));
    if timed(state.frame, &state.pos, id) {
        top = top.child(
            div()
                .text_size(px(12.))
                .line_height(px(20.))
                .text_color(skin.muted)
                .whitespace_nowrap()
                .child(stop.duration),
        );
    }
    top = top.child(close_btn(skin, cx));
    let mut lines = div()
        .pt(px(8.))
        .border_t(px(0.5))
        .border_color(skin.line)
        .flex()
        .flex_col()
        .gap(px(4.));
    for &n in &place.lines {
        let at = LINES[n]
            .stops
            .iter()
            .position(|stop| *stop == id)
            .unwrap_or(0)
            + 1;
        let who = div()
            .min_w_0()
            .overflow_hidden()
            .text_ellipsis()
            .whitespace_nowrap()
            .font_weight(FontWeight::MEDIUM)
            .text_color(skin.ink)
            .child(LINES[n].name);
        lines = lines.child(
            div()
                .flex()
                .items_center()
                .gap(px(6.))
                .min_w_0()
                .child(
                    div()
                        .w(px(12.))
                        .h(px(3.))
                        .rounded(px(2.))
                        .flex_shrink_0()
                        .bg(hue(PALETTE[n])),
                )
                .child(who)
                .child(
                    div()
                        .ml_auto()
                        .flex_shrink_0()
                        .text_color(skin.muted)
                        .child(format!("stop {at} of {}", LINES[n].stops.len())),
                ),
        );
    }
    let mut tools = div()
        .pt(px(8.))
        .border_t(px(0.5))
        .border_color(skin.line)
        .flex()
        .flex_col()
        .gap(px(4.));
    for tool in stop.tools {
        tools = tools.child(
            div()
                .flex()
                .items_center()
                .gap(px(6.))
                .min_h(px(18.))
                .min_w_0()
                .text_color(skin.ink)
                .child(tile(tool.logo, skin.tile_r))
                .child(
                    div()
                        .min_w_0()
                        .overflow_hidden()
                        .text_ellipsis()
                        .whitespace_nowrap()
                        .line_height(px(18.))
                        .child(tool.name),
                ),
        );
    }
    let mut body = div()
        .w_full()
        .flex()
        .flex_col()
        .gap(px(8.))
        .child(top)
        .child(
            div()
                .text_size(px(13.))
                .line_height(px(18.))
                .font_weight(skin.weight)
                .text_color(skin.strong)
                .whitespace_normal()
                .child(stop.label),
        );
    if !stop.detail.is_empty() {
        body = body.child(
            div()
                .whitespace_normal()
                .text_color(skin.text)
                .child(stop.detail),
        );
    }
    body = body.child(lines);
    if !stop.tools.is_empty() {
        body = body.child(tools);
    }
    if kind == WAIT {
        let reject = action("amm-reject", "Reject", false, skin, cx);
        let approve = action("amm-approve", "Approve", true, skin, cx);
        body = body.child(
            div()
                .flex()
                .justify_end()
                .gap(px(6.))
                .pt(px(8.))
                .border_t(px(0.5))
                .border_color(skin.line)
                .child(reject)
                .child(approve),
        );
    }
    let h = station_h(stop, place.lines.len(), kind == WAIT, skin.clean);
    let (top_y, dy, left) = place_card(place.x, place.y, h, geom().width);
    pop(
        format!("stop-{id}-{}", state.pop_n),
        left,
        top_y,
        dy,
        skin,
        body,
    )
}

fn station_h(stop: &Stop, n_lines: usize, waiting: bool, clean: bool) -> f32 {
    let mut blocks = 3.;
    let mut h = 38. + 8. + n_lines as f32 * 22.;
    if !stop.detail.is_empty() {
        blocks += 1.;
        h += (stop.detail.len() as f32 / 36.).ceil().max(1.) * 16.;
    }
    if !stop.tools.is_empty() {
        blocks += 1.;
        h += 8. + stop.tools.len() as f32 * 22.;
    }
    if waiting {
        blocks += 1.;
        h += 36.;
    }
    (if clean { 21. } else { 25. }) + h + (blocks - 1.) * 8.
}

fn line_card(
    id: &'static str,
    state: &AgentMetroMapState,
    skin: &Skin,
    cx: &mut Context<Gallery>,
) -> AnyElement {
    let Some(index) = LINES.iter().position(|line| line.id == id) else {
        return div().into_any_element();
    };
    let line = &LINES[index];
    let color = PALETTE[index];
    let status = run(state.frame, index);
    let pos = state.pos[index] as usize;
    let q = if status == Run::Done {
        line.stops.len()
    } else {
        pos
    };
    let busy = status == Run::Running;
    let mut rows = div()
        .pt(px(8.))
        .border_t(px(0.5))
        .border_color(skin.line)
        .flex()
        .flex_col()
        .gap(px(2.));
    for (n, sid) in line.stops.iter().enumerate() {
        let label = STOPS
            .iter()
            .find(|stop| stop.id == *sid)
            .map(|stop| stop.label)
            .unwrap_or(sid);
        let passed = n < q;
        let here = n == pos && status != Run::Done;
        let fg = if passed || here { skin.ink } else { skin.muted };
        let dot_color = if passed || here {
            color
        } else {
            wash(color, 0.30)
        };
        let mut row = div()
            .relative()
            .min_h(px(20.))
            .line_height(px(20.))
            .flex()
            .items_center()
            .gap(px(8.))
            .pl(px(2.))
            .text_color(fg);
        if n > 0 {
            let link = if n - 1 < q { color } else { wash(color, 0.28) };
            row = row.child(
                div()
                    .absolute()
                    .left(px(6.))
                    .top(px(-9.))
                    .w(px(3.))
                    .h(px(14.))
                    .rounded(px(2.))
                    .bg(hue(link)),
            );
        }
        let text = div()
            .min_w_0()
            .overflow_hidden()
            .text_ellipsis()
            .whitespace_nowrap()
            .line_height(px(20.))
            .font_weight(if here {
                FontWeight::MEDIUM
            } else {
                FontWeight::NORMAL
            })
            .child(label);
        row = row
            .child(stop_dot(dot_color, skin.card))
            .child(text);
        if here {
            row = row.child(
                div()
                    .ml_auto()
                    .child(chip("Now", skin.run_bg, skin.run_fg, skin)),
            );
        }
        rows = rows.child(row);
    }
    let title = div()
        .flex_1()
        .min_w_0()
        .pl(px(2.))
        .overflow_hidden()
        .text_ellipsis()
        .whitespace_nowrap()
        .text_size(px(13.))
        .line_height(px(20.))
        .font_weight(skin.weight)
        .text_color(skin.strong)
        .child(line.name);
    let model = div()
        .min_w_0()
        .overflow_hidden()
        .text_ellipsis()
        .whitespace_nowrap()
        .line_height(px(18.))
        .child(line.model);
    let body = div()
        .w_full()
        .flex()
        .flex_col()
        .gap(px(8.))
        .child(
            div()
                .flex()
                .items_center()
                .gap(px(4.))
                .min_h(px(20.))
                .child(mark(id, "card", hue(color), busy, true))
                .child(title)
                .child(close_btn(skin, cx)),
        )
        .child(
            div()
                .flex()
                .items_center()
                .gap(px(6.))
                .min_h(px(18.))
                .min_w_0()
                .text_color(skin.muted)
                .child(tile(line.logo, skin.tile_r))
                .child(model),
        )
        .child(rows);
    let center = chip_center(id, skin.clean, geom().width);
    let left = (center - 128.).clamp(0., (geom().width - 256.).max(0.));
    pop(
        format!("line-{id}-{}", state.pop_n),
        left,
        HEAD + 10.,
        -3.,
        skin,
        body,
    )
}

fn stop_dot(color: u32, card: Hsla) -> AnyElement {
    div()
        .size(px(11.))
        .flex_shrink_0()
        .rounded_full()
        .bg(hue(color))
        .flex()
        .items_center()
        .justify_center()
        .child(div().size(px(6.)).rounded_full().bg(card))
        .into_any_element()
}
