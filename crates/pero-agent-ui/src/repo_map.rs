//! Repo Map — a codebase treemap. Tiles are sized by line count, and three agents
//! hop across acme/web, coloring the files they edit.
//!
//! The demo opens on step 1. Steps 1–6 and step 0 each hold 1500ms. Step 7 holds
//! 3600ms (1500 × 2.4). Then the cycle returns to step 1: 7 × 1500 + 3600 = 14100ms.
//! Gallery ticks are 50ms. A click sets `auto` false and freezes that step clock.
//! `born` keeps moving so sheen, blink, pixel pulse, and in-flight fades finish.

use gpui_kit::prelude::*;
use gpui_kit::AnyElement;

use super::gallery::Gallery;
use super::lanes::Look;
use super::repo_map_draw::frame;

pub(crate) const FILE_N: usize = 23;
pub(crate) const FOLDER_N: usize = 6;
pub(crate) const AGENT_N: usize = 3;
pub(crate) const PREVIEW_W: f32 = 760.;
pub(crate) const AREA_H: f32 = 340.;
pub(crate) const STEP_MS: f32 = 1_500.;
pub(crate) const HOLD_MS: f32 = 3_600.;
pub(crate) const CYCLE_MS: f32 = 14_100.;

#[derive(Clone, Copy)]
pub(crate) struct File {
    pub path: &'static str,
    pub lines: u32,
}

pub(crate) const FILES: [File; FILE_N] = [
    File { path: "src/app/layout.tsx", lines: 140 },
    File { path: "src/app/page.tsx", lines: 220 },
    File { path: "src/app/login/page.tsx", lines: 180 },
    File { path: "src/app/settings/page.tsx", lines: 260 },
    File { path: "src/app/api/auth/route.ts", lines: 120 },
    File { path: "src/components/LoginForm.tsx", lines: 210 },
    File { path: "src/components/Header.tsx", lines: 150 },
    File { path: "src/components/Sidebar.tsx", lines: 190 },
    File { path: "src/components/Button.tsx", lines: 90 },
    File { path: "src/components/Dialog.tsx", lines: 170 },
    File { path: "src/components/Toast.tsx", lines: 80 },
    File { path: "src/lib/auth.ts", lines: 320 },
    File { path: "src/lib/session.ts", lines: 240 },
    File { path: "src/lib/api.ts", lines: 280 },
    File { path: "src/lib/db.ts", lines: 160 },
    File { path: "src/lib/utils.ts", lines: 110 },
    File { path: "tests/auth.test.ts", lines: 230 },
    File { path: "tests/session.test.ts", lines: 150 },
    File { path: "tests/login.spec.ts", lines: 170 },
    File { path: "docs/auth.md", lines: 130 },
    File { path: "docs/setup.md", lines: 90 },
    File { path: "package.json", lines: 70 },
    File { path: "README.md", lines: 110 },
];

pub(crate) const FOLDER_NAMES: [&str; FOLDER_N] =
    ["src/app", "src/components", "src/lib", "tests", "docs", "/"];

pub(crate) const FOLDER_FILES: [&[u8]; FOLDER_N] = [
    &[0, 1, 2, 3, 4],
    &[5, 6, 7, 8, 9, 10],
    &[11, 12, 13, 14, 15],
    &[16, 17, 18],
    &[19, 20],
    &[21, 22],
];

#[derive(Clone, Copy)]
pub(crate) struct Act {
    pub file: u8,
    pub edit: bool,
    pub add: u16,
    pub del: u16,
}

#[derive(Clone, Copy)]
pub(crate) struct Agent {
    pub id: &'static str,
    pub name: &'static str,
    pub color: u32,
    pub acts: [Act; 8],
}

const READ: bool = false;
const EDIT: bool = true;

pub(crate) const AGENTS: [Agent; AGENT_N] = [
    Agent {
        id: "auth",
        name: "Auth agent",
        color: 0xa651f0d9,
        acts: [
            Act { file: 11, edit: READ, add: 0, del: 0 },
            Act { file: 11, edit: EDIT, add: 64, del: 12 },
            Act { file: 13, edit: EDIT, add: 28, del: 6 },
            Act { file: 12, edit: EDIT, add: 41, del: 9 },
            Act { file: 4, edit: EDIT, add: 22, del: 4 },
            Act { file: 14, edit: READ, add: 0, del: 0 },
            Act { file: 19, edit: EDIT, add: 18, del: 2 },
            Act { file: 15, edit: EDIT, add: 9, del: 1 },
        ],
    },
    Agent {
        id: "ui",
        name: "UI agent",
        color: 0x14b3f0d9,
        acts: [
            Act { file: 5, edit: EDIT, add: 36, del: 14 },
            Act { file: 2, edit: EDIT, add: 19, del: 7 },
            Act { file: 10, edit: EDIT, add: 12, del: 0 },
            Act { file: 12, edit: EDIT, add: 8, del: 3 },
            Act { file: 6, edit: EDIT, add: 15, del: 5 },
            Act { file: 9, edit: EDIT, add: 24, del: 2 },
            Act { file: 3, edit: EDIT, add: 31, del: 11 },
            Act { file: 7, edit: READ, add: 0, del: 0 },
        ],
    },
    Agent {
        id: "tests",
        name: "Test agent",
        color: 0x5fc88ae6,
        acts: [
            Act { file: 16, edit: READ, add: 0, del: 0 },
            Act { file: 11, edit: READ, add: 0, del: 0 },
            Act { file: 16, edit: EDIT, add: 58, del: 3 },
            Act { file: 17, edit: EDIT, add: 44, del: 0 },
            Act { file: 18, edit: EDIT, add: 37, del: 8 },
            Act { file: 5, edit: READ, add: 0, del: 0 },
            Act { file: 21, edit: EDIT, add: 2, del: 1 },
            Act { file: 22, edit: EDIT, add: 6, del: 0 },
        ],
    },
];

#[derive(Clone, Copy)]
pub(crate) struct Rect {
    pub x: f32,
    pub y: f32,
    pub w: f32,
    pub h: f32,
}

pub(crate) struct MapLayout {
    pub folders: [Rect; FOLDER_N],
    pub files: [Rect; FILE_N],
    pub named: [bool; FOLDER_N],
}

#[derive(Clone, Copy, Default)]
pub(crate) struct Presence {
    pub editors: [u8; 3],
    pub editor_n: u8,
    pub readers: [u8; 3],
    pub reader_n: u8,
    pub authors: [u8; 3],
    pub author_add: [u32; 3],
    pub author_del: [u32; 3],
    pub author_n: u8,
    pub added: u32,
    pub removed: u32,
    pub last: Option<u8>,
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub(crate) enum Phase {
    Idle,
    Changed,
    Editing,
    Conflict,
}

impl Presence {
    pub(crate) fn phase(self) -> Phase {
        if self.editor_n > 1 {
            Phase::Conflict
        } else if self.editor_n > 0 {
            Phase::Editing
        } else if self.author_n > 0 {
            Phase::Changed
        } else {
            Phase::Idle
        }
    }

    pub(crate) fn tint(self) -> Option<u8> {
        if self.editor_n > 0 { Some(self.editors[0]) } else { self.last }
    }
}

pub(super) struct RepoMapState {
    pub(super) auto: bool,
    pub(crate) clock: f32,
    pub(crate) born: f32,
    pub(crate) intro: bool,
    pub(crate) step_born: f32,
    pub(crate) focus: Option<u8>,
    pub(crate) focus_prev: Option<u8>,
    pub(crate) focus_at: f32,
    pub(crate) hover: Option<u8>,
    pub(crate) hover_at: f32,
}

impl RepoMapState {
    pub(super) fn new() -> Self {
        Self {
            auto: true,
            clock: 0.,
            born: 0.,
            intro: true,
            step_born: 0.,
            focus: None,
            focus_prev: None,
            focus_at: 0.,
            hover: None,
            hover_at: 0.,
        }
    }

    pub(super) fn tick(&mut self) {
        self.born += 50.;
        if !self.auto {
            return;
        }
        let previous = step_at(self.clock);
        self.clock += 50.;
        if self.clock >= CYCLE_MS {
            self.clock -= CYCLE_MS;
        }
        if self.intro && self.clock >= STEP_MS {
            self.intro = false;
        }
        if step_at(self.clock) != previous {
            self.step_born = self.born;
        }
    }
}

pub(super) fn repo_map_view(state: &RepoMapState, look: Look, cx: &mut Context<Gallery>) -> AnyElement {
    frame(state, look, cx)
}

pub(crate) fn content_w(clean: bool) -> f32 {
    if clean { PREVIEW_W } else { PREVIEW_W - 8. }
}

pub(crate) fn step_at(clock: f32) -> usize {
    let t = clock.rem_euclid(CYCLE_MS);
    if t < STEP_MS * 6. {
        1 + (t / STEP_MS) as usize
    } else if t < STEP_MS * 6. + HOLD_MS {
        7
    } else {
        0
    }
}

pub(crate) fn before(step: usize) -> usize {
    if step == 0 { 7 } else { step - 1 }
}

pub(crate) fn name_of(path: &str) -> &str {
    path.rsplit('/').next().unwrap_or(path)
}

pub(crate) fn dir_of(path: &str) -> Option<&str> {
    path.rfind('/').map(|index| &path[..=index])
}

pub(crate) fn presence(step: usize, file: u8) -> Presence {
    let mut found = Presence::default();
    for (index, agent) in AGENTS.iter().enumerate() {
        let id = index as u8;
        let act = agent.acts[step];
        if act.file == file {
            if act.edit && found.editor_n < 3 {
                found.editors[found.editor_n as usize] = id;
                found.editor_n += 1;
            } else if !act.edit && found.reader_n < 3 {
                found.readers[found.reader_n as usize] = id;
                found.reader_n += 1;
            }
        }
        for past in &agent.acts[..step] {
            if past.file != file || !past.edit {
                continue;
            }
            found.added += u32::from(past.add);
            found.removed += u32::from(past.del);
            found.last = Some(id);
            if let Some(slot) = found.authors[..found.author_n as usize].iter().position(|who| *who == id) {
                found.author_add[slot] += u32::from(past.add);
                found.author_del[slot] += u32::from(past.del);
            } else if found.author_n < 3 {
                let slot = found.author_n as usize;
                found.authors[slot] = id;
                found.author_add[slot] = u32::from(past.add);
                found.author_del[slot] = u32::from(past.del);
                found.author_n += 1;
            }
        }
    }
    found
}

pub(crate) fn visitors(step: usize, file: u8) -> (usize, [u8; 3]) {
    let mut ids = [0u8; 3];
    let mut count = 0;
    for (index, agent) in AGENTS.iter().enumerate() {
        if agent.acts[step].file == file && count < 3 {
            ids[count] = index as u8;
            count += 1;
        }
    }
    (count, ids)
}

pub(crate) fn touched(step: usize, file: u8, agent: u8) -> bool {
    let here = presence(step, file);
    here.editors[..here.editor_n as usize].contains(&agent)
        || here.readers[..here.reader_n as usize].contains(&agent)
        || here.authors[..here.author_n as usize].contains(&agent)
}

pub(crate) fn badge(step: usize, agent: u8) -> usize {
    (0..FILE_N as u8).filter(|file| touched(step, *file, agent)).count()
}

pub(crate) fn totals(step: usize) -> (usize, usize) {
    let mut changed = 0;
    let mut conflicts = 0;
    for file in 0..FILE_N as u8 {
        let here = presence(step, file);
        if here.editor_n > 1 {
            conflicts += 1;
        }
        if here.author_n > 0 || here.editor_n > 0 {
            changed += 1;
        }
    }
    (changed, conflicts)
}

pub(crate) fn labels(rect: Rect, visitors: usize) -> (bool, bool) {
    let name = rect.w >= 56. && rect.h >= if visitors > 0 { 50. } else { 28. };
    let lines = name && rect.h >= if visitors > 0 { 66. } else { 44. };
    (name, lines)
}

pub(crate) fn pin_slot(step: usize, agent: u8) -> (u8, usize, usize) {
    let file = AGENTS[agent as usize].acts[step].file;
    let (count, ids) = visitors(step, file);
    let index = ids[..count].iter().position(|id| *id == agent).unwrap_or(0);
    (file, index, count.max(1))
}

pub(crate) fn pin_xy(rect: Rect, index: usize, count: usize, area_w: f32, area_h: f32) -> (f32, f32) {
    let roomy = rect.w >= 30. && rect.h >= 28.;
    let room = (rect.w - 34.).max(0.);
    let step = if count > 1 { (room / (count - 1) as f32).clamp(6., 22.) } else { 0. };
    let n = index as f32;
    let raw_x = if roomy { rect.x + 6. + n * step } else { rect.x + rect.w / 2. - 11. + n * step };
    let raw_y = if roomy { rect.y + rect.h - 28. } else { rect.y + rect.h / 2. - 11. };
    (
        raw_x.clamp(2., (area_w - 24.).max(2.)).round(),
        raw_y.clamp(2., (area_h - 24.).max(2.)).round(),
    )
}

pub(crate) fn map_layout(area_w: f32, area_h: f32) -> MapLayout {
    let zero = Rect { x: 0., y: 0., w: 0., h: 0. };
    let mut folders = [zero; FOLDER_N];
    let mut files = [zero; FILE_N];
    let mut named = [false; FOLDER_N];
    let folder_ids: [u8; FOLDER_N] = [0, 1, 2, 3, 4, 5];
    let mut weight = [0f32; FOLDER_N];
    for (folder, members) in FOLDER_FILES.iter().enumerate() {
        weight[folder] = members.iter().map(|id| FILES[*id as usize].lines as f32).sum();
    }
    layout(
        &folder_ids,
        &weight,
        Rect { x: 2., y: 2., w: (area_w - 4.).max(0.), h: (area_h - 4.).max(0.) },
        &mut folders,
    );
    for (folder, members) in FOLDER_FILES.iter().enumerate() {
        let rect = folders[folder];
        let show = rect.w >= 72. && rect.h >= 56.;
        named[folder] = show;
        let pad = 3.;
        let top = if show { 22. } else { pad };
        let mut file_weight = [0f32; FILE_N];
        for id in *members {
            file_weight[*id as usize] = (FILES[*id as usize].lines as f32).max(1.);
        }
        layout(
            members,
            &file_weight,
            Rect {
                x: rect.x + pad,
                y: rect.y + top,
                w: (rect.w - pad * 2.).max(0.),
                h: (rect.h - top - pad).max(0.),
            },
            &mut files,
        );
    }
    MapLayout { folders, files, named }
}

fn layout(ids: &[u8], values: &[f32], rect: Rect, out: &mut [Rect]) {
    if ids.is_empty() {
        return;
    }
    if ids.len() == 1 {
        out[ids[0] as usize] = rect;
        return;
    }
    let total = ids.iter().map(|id| values[*id as usize]).sum::<f32>().max(1.);
    let mut acc = 0.;
    let mut cut = 1;
    for index in 0..ids.len() - 1 {
        acc += values[ids[index] as usize];
        cut = index + 1;
        if acc >= total / 2. {
            break;
        }
    }
    let share = ids[..cut].iter().map(|id| values[*id as usize]).sum::<f32>() / total;
    if rect.w >= rect.h {
        let width = rect.w * share;
        layout(&ids[..cut], values, Rect { w: width, ..rect }, out);
        layout(&ids[cut..], values, Rect { x: rect.x + width, w: rect.w - width, ..rect }, out);
    } else {
        let height = rect.h * share;
        layout(&ids[..cut], values, Rect { h: height, ..rect }, out);
        layout(&ids[cut..], values, Rect { y: rect.y + height, h: rect.h - height, ..rect }, out);
    }
}
