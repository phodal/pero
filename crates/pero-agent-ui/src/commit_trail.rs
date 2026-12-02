//! Commit Trail — one line per commit on a blue trail, merges that fold open.
//!
//! Matches the affectUI Clean (`.ui-cmtc`) and Default (`.ui-cmt`) previews.
//! Gallery calls `tick` every 50ms. The script loops after the last beat while
//! `auto` is set. A click clears `auto`.

use std::f32::consts::PI;
use std::sync::Arc;
use std::time::{Duration, SystemTime, UNIX_EPOCH};

use gpui_kit::prelude::*;
use gpui_kit::*;

use super::commit_trail_mark::{
    chevron, ease, ease_std, hue, icon, marker_done, marker_run, scaled_check, shine, skin, spark,
    wire, Glyph, Skin,
};
use super::gallery::Gallery;
use crate::look::Look;

const ROW: f32 = 32.;
const PDF: &str = "9be20f11";
const TAX: &str = "7c4be5f3";
const STEPS: [(u8, bool, f32); 5] = [
    (0, false, 1600.),
    (1, true, 2800.),
    (1, false, 4200.),
    (2, true, 2800.),
    (2, false, 7000.),
];

#[derive(Clone, Copy, PartialEq, Eq)]
enum Kind {
    Feat,
    Fix,
    Release,
}

#[derive(Clone, Copy)]
struct Who {
    name: &'static str,
    agent: bool,
}

#[derive(Clone, Copy)]
struct Node {
    id: &'static str,
    message: &'static str,
    author: Who,
    co: Option<Who>,
    mins: u16,
    kind: Option<Kind>,
    files: u16,
    added: u16,
    removed: u16,
    body: &'static str,
    kids: &'static [Node],
}

const fn n(
    id: &'static str,
    message: &'static str,
    author: Who,
    co: Option<Who>,
    mins: u16,
    kind: Option<Kind>,
    files: u16,
    added: u16,
    removed: u16,
    body: &'static str,
    kids: &'static [Node],
) -> Node {
    Node {
        id,
        message,
        author,
        co,
        mins,
        kind,
        files,
        added,
        removed,
        body,
        kids,
    }
}

const CLAUDE: Who = Who {
    name: "Claude",
    agent: true,
};
const MARA: Who = Who {
    name: "Mara Lind",
    agent: false,
};
const TOMAS: Who = Who {
    name: "Tomás Reyes",
    agent: false,
};
const INES: Who = Who {
    name: "Ines Okoro",
    agent: false,
};
const KAI: Who = Who {
    name: "Kai Brandt",
    agent: false,
};
const YUKI: Who = Who {
    name: "Yuki Sato",
    agent: false,
};
const EMPTY: Node = n(
    "",
    "",
    Who {
        name: "",
        agent: false,
    },
    None,
    0,
    None,
    0,
    0,
    0,
    "",
    &[],
);

const PDF_MAIN: &[Node] = &[
    n(
        "d7a90c4e",
        "Render line items as a PDF table",
        CLAUDE,
        None,
        41,
        None,
        4,
        286,
        22,
        "Columns size to the longest amount; long descriptions wrap inside their cell.",
        &[],
    ),
    n(
        "53f1b8a0",
        "Embed fonts in invoice exports",
        TOMAS,
        Some(CLAUDE),
        43,
        None,
        3,
        98,
        31,
        "",
        &[],
    ),
    n(
        "2c81e4d9",
        "Add the PDF route in `routes.ts`",
        TOMAS,
        None,
        46,
        None,
        2,
        41,
        0,
        "",
        &[],
    ),
];
const PDF_BRANCH: &[Node] = &[
    n(
        "d7a90c4e",
        "Render line items as a PDF table",
        CLAUDE,
        None,
        41,
        None,
        4,
        286,
        22,
        "",
        &[],
    ),
    n(
        "53f1b8a0",
        "Embed fonts in invoice exports",
        TOMAS,
        Some(CLAUDE),
        43,
        None,
        3,
        98,
        31,
        "",
        &[],
    ),
    n(
        "2c81e4d9",
        "Add the PDF route in `routes.ts`",
        TOMAS,
        None,
        46,
        None,
        2,
        41,
        0,
        "",
        &[],
    ),
];
const TAX_KIDS: &[Node] = &[
    n(
        "1f9d3a6c",
        "Cache tax rates per region",
        CLAUDE,
        None,
        51,
        None,
        3,
        121,
        17,
        "",
        &[],
    ),
    n(
        "c3a5e912",
        "Look up VAT by billing address",
        YUKI,
        None,
        56,
        None,
        4,
        164,
        8,
        "",
        &[],
    ),
];
const MAIN: &[Node] = &[
    n(
        "a41c7e2b",
        "Bump version in `package.json`",
        MARA,
        None,
        26,
        Some(Kind::Release),
        2,
        14,
        3,
        "Bumps the version and closes the 3.1 milestone.",
        &[],
    ),
    n(
        PDF,
        "Merge `invoice-pdf` into `main`",
        TOMAS,
        None,
        38,
        None,
        0,
        0,
        0,
        "",
        PDF_MAIN,
    ),
    n(
        "e02c6d97",
        "Fix rounding in `proration.ts`",
        KAI,
        None,
        44,
        Some(Kind::Fix),
        2,
        18,
        9,
        "Prorations now round half to even, so a mid-month upgrade never charges a cent too much.",
        &[],
    ),
    n(
        TAX,
        "Merge `tax-rates` into `main`",
        YUKI,
        None,
        48,
        None,
        0,
        0,
        0,
        "",
        TAX_KIDS,
    ),
];
const WEBHOOK: Node = n("0e8f2ad5", "Retry failed webhooks in `queue.ts`", CLAUDE, None, 11, Some(Kind::Fix), 3, 72, 11, "Up to five tries, 2s to 32s apart with a little jitter, then the event goes to the dead-letter queue.", &[]);
const IDEMPOTENCY: Node = n(
    "4ab73c19",
    "Add idempotency keys to refunds",
    INES,
    Some(CLAUDE),
    11,
    Some(Kind::Feat),
    4,
    58,
    6,
    "",
    &[],
);

#[derive(Clone, Copy)]
struct Slot {
    node: &'static Node,
    pending: bool,
    mins: u16,
    live: bool,
}

struct Scene {
    n: usize,
    slots: [Slot; 8],
}

impl Scene {
    fn empty() -> Self {
        Self {
            n: 0,
            slots: [Slot {
                node: &EMPTY,
                pending: false,
                mins: 0,
                live: false,
            }; 8],
        }
    }

    fn push(&mut self, node: &'static Node, pending: bool, mins: u16, live: bool) {
        if self.n < self.slots.len() {
            self.slots[self.n] = Slot {
                node,
                pending,
                mins,
                live,
            };
            self.n += 1;
        }
    }

    fn get(&self) -> &[Slot] {
        &self.slots[..self.n]
    }
}

pub(super) struct CommitTrailState {
    pub(super) auto: bool,
    clock: f32,
    origin: i64,
    step: usize,
    step_prev: usize,
    step_at: f32,
    run: u32,
    nav: u32,
    branch: u8,
    menu: bool,
    menu_from: f32,
    menu_at: f32,
    menu_n: u32,
    open: Option<&'static str>,
    open_prev: Option<&'static str>,
    open_at: f32,
    pdf_open: bool,
    pdf_from: f32,
    pdf_at: f32,
    tax_open: bool,
    tax_from: f32,
    tax_at: f32,
    copied: Option<&'static str>,
    copied_at: f32,
    hover: Option<(&'static str, &'static str)>,
    hover_at: f32,
    tip: Option<(&'static str, &'static str)>,
    tip_at: f32,
}

impl CommitTrailState {
    pub(super) fn new() -> Self {
        Self {
            auto: true,
            clock: 0.,
            origin: now_ms(),
            step: 0,
            step_prev: 0,
            step_at: 0.,
            run: 0,
            nav: 0,
            branch: 0,
            menu: false,
            menu_from: 0.,
            menu_at: -1.,
            menu_n: 0,
            open: None,
            open_prev: None,
            open_at: -1.,
            pdf_open: true,
            pdf_from: 1.,
            pdf_at: -1.,
            tax_open: false,
            tax_from: 0.,
            tax_at: -1.,
            copied: None,
            copied_at: -1.,
            hover: None,
            hover_at: 0.,
            tip: None,
            tip_at: 0.,
        }
    }

    pub(super) fn tick(&mut self) {
        self.clock += 50.;
        if self.copied.is_some() && self.clock - self.copied_at >= 1_600. {
            self.copied = None;
        }
        if let Some(key) = self.hover {
            if self.tip != Some(key) && self.clock - self.hover_at >= 400. {
                self.tip = Some(key);
                self.tip_at = self.clock;
            }
        }
        if !self.auto || self.branch != 0 || self.open.is_some() || self.menu {
            return;
        }
        if self.clock - self.step_at < STEPS[self.step].2 {
            return;
        }
        if self.step + 1 >= STEPS.len() {
            self.replay();
            return;
        }
        self.step_prev = self.step;
        self.step += 1;
        self.step_at = self.clock;
    }

    fn replay(&mut self) {
        self.run = self.run.wrapping_add(1);
        self.step_prev = self.step;
        self.step = 0;
        self.step_at = self.clock;
        self.open = None;
        self.open_prev = None;
        self.open_at = -1.;
        self.pdf_open = true;
        self.pdf_from = 1.;
        self.pdf_at = -1.;
        self.tax_open = false;
        self.tax_from = 0.;
        self.tax_at = -1.;
        self.hover = None;
        self.tip = None;
    }

    fn toggle_menu(&mut self, clean: bool) {
        self.auto = false;
        self.menu_from = menu_amt(self, clean);
        self.menu = !self.menu;
        self.menu_at = self.clock;
        if self.menu {
            self.menu_n = self.menu_n.wrapping_add(1);
        }
    }

    fn close_menu(&mut self, clean: bool) {
        if self.menu {
            self.toggle_menu(clean);
        }
    }

    fn pick(&mut self, branch: u8, clean: bool) {
        self.auto = false;
        let shown = menu_amt(self, clean);
        self.branch = branch;
        self.nav = self.nav.wrapping_add(1);
        self.step = if branch == 0 { 0 } else { STEPS.len() - 1 };
        self.step_prev = self.step;
        self.step_at = self.clock;
        self.open_prev = self.open;
        self.open = None;
        self.open_at = self.clock;
        self.menu_from = shown;
        self.menu = false;
        self.menu_at = self.clock;
        self.hover = None;
        self.tip = None;
    }

    fn activate(&mut self, id: &'static str, merge: bool, clean: bool) {
        self.auto = false;
        if self.menu {
            self.menu_from = menu_amt(self, clean);
            self.menu = false;
            self.menu_at = self.clock;
        }
        if merge {
            self.flip_merge(id, clean);
        } else {
            self.toggle_open(id);
        }
    }

    fn flip_merge(&mut self, id: &'static str, clean: bool) {
        if id == PDF {
            self.pdf_from = merge_amt(self, id, 420., clean, true);
            self.pdf_open = !self.pdf_open;
            self.pdf_at = self.clock;
        } else if id == TAX {
            self.tax_from = merge_amt(self, id, 420., clean, true);
            self.tax_open = !self.tax_open;
            self.tax_at = self.clock;
        }
    }

    fn toggle_open(&mut self, id: &'static str) {
        self.open_prev = self.open;
        self.open = if self.open == Some(id) {
            None
        } else {
            Some(id)
        };
        self.open_at = self.clock;
    }

    fn copy(&mut self, id: &'static str) {
        self.auto = false;
        self.copied = Some(id);
        self.copied_at = self.clock;
    }

    fn point(&mut self, on: bool, commit: &'static str, name: &'static str) {
        let key = (commit, name);
        if on {
            if self.hover != Some(key) {
                self.hover = Some(key);
                self.hover_at = self.clock;
                if self.tip != Some(key) {
                    self.tip = None;
                }
            }
        } else if self.hover == Some(key) {
            self.hover = None;
            self.tip = None;
        }
    }
}

pub(super) fn commit_trail_view(
    state: &CommitTrailState,
    look: Look,
    cx: &mut Context<Gallery>,
) -> AnyElement {
    let skin = skin(look);
    let now = scene(state.step, state.branch);
    let prev = scene(state.step_prev, state.branch);
    let count = commit_count(&now);
    let mut list = div().pt(px(2.)).pb(px(14.)).flex().flex_col();
    if now.n == 0 {
        list = list.child(
            div()
                .px(px(10.))
                .pt(px(8.))
                .pb(px(if skin.clean { 6. } else { 8. }))
                .text_size(px(if skin.clean { 12. } else { 13. }))
                .line_height(px(16.))
                .text_color(skin.muted)
                .child("No commits yet"),
        );
    }
    for i in 0..now.n {
        list = list.child(item_el(state, &now, &prev, i, &skin, cx));
    }
    let mut face = div()
        .relative()
        .w_full()
        .child(head_el(state, count, &skin, cx))
        .child(list);
    if state.menu {
        face = face.child(menu_layer(state, &skin, cx));
    }
    let root = if skin.clean {
        div()
            .w(px(skin.width))
            .pt(px(4.))
            .px(px(8.))
            .pb(px(10.))
            .rounded(px(skin.radius))
            .bg(skin.card)
            .shadow(skin.shadow.clone())
            .child(face)
    } else {
        div()
            .w(px(skin.width))
            .p(px(4.))
            .rounded(px(skin.radius))
            .bg(skin.tray)
            .child(
                div()
                    .w_full()
                    .pt(px(6.))
                    .px(px(4.))
                    .pb(px(6.))
                    .rounded(px(12.))
                    .bg(skin.card)
                    .shadow(skin.shadow.clone())
                    .child(face),
            )
    };
    root.id("commit-trail")
        .font_family("Inter")
        .text_size(px(skin.font))
        .line_height(px(20.))
        .font_weight(FontWeight::NORMAL)
        .text_color(skin.ink)
        .into_any_element()
}

fn head_el(
    state: &CommitTrailState,
    count: usize,
    skin: &Skin,
    cx: &mut Context<Gallery>,
) -> AnyElement {
    let clean = skin.clean;
    let mut bar = div().h(px(36.)).flex().items_center().gap(px(12.));
    bar = if clean {
        bar.ml(px(-8.)).mr(px(-8.)).px(px(16.))
    } else {
        bar.px(px(12.)).pb(px(2.))
    };
    let angle = PI * menu_amt(state, clean);
    let button = div()
        .id("cmt-branch")
        .group("cmt-branch")
        .min_w(px(0.))
        .flex()
        .items_center()
        .gap(px(4.))
        .cursor_pointer()
        .on_click(cx.listener(move |g, _, _, cx| {
            g.commit_trail.toggle_menu(clean);
            cx.notify();
        }))
        .child(
            div()
                .min_w(px(0.))
                .overflow_hidden()
                .text_ellipsis()
                .whitespace_nowrap()
                .font_weight(FontWeight::MEDIUM)
                .text_color(skin.strong)
                .child(branch_name(state.branch)),
        )
        .child(chevron_pair(angle, state.menu, skin));
    bar.child(div().relative().flex_1().min_w(px(0.)).child(button))
        .child(
            div()
                .flex_shrink_0()
                .text_size(px(skin.count_font))
                .line_height(px(16.))
                .text_color(skin.muted)
                .font_features(nums())
                .child(count_label(count)),
        )
        .into_any_element()
}

fn chevron_pair(angle: f32, open: bool, skin: &Skin) -> AnyElement {
    div()
        .relative()
        .size(px(12.))
        .flex_shrink_0()
        .child(chevron(angle, 12., skin.faint))
        .child(
            div()
                .absolute()
                .inset_0()
                .opacity(if open { 1. } else { 0. })
                .group_hover("cmt-branch", |el| el.opacity(1.))
                .child(chevron(angle, 12., skin.text)),
        )
        .into_any_element()
}

fn menu_layer(state: &CommitTrailState, skin: &Skin, cx: &mut Context<Gallery>) -> AnyElement {
    let clean = skin.clean;
    let left = if clean { 8. } else { 12. };
    div()
        .id("cmt-dismiss")
        .absolute()
        .inset_0()
        .occlude()
        .on_mouse_down(
            MouseButton::Left,
            cx.listener(move |g, _, _, cx| {
                g.commit_trail.close_menu(clean);
                cx.notify();
            }),
        )
        .child(menu_panel(state, left, skin, cx))
        .into_any_element()
}

fn menu_panel(
    state: &CommitTrailState,
    left: f32,
    skin: &Skin,
    cx: &mut Context<Gallery>,
) -> AnyElement {
    let clean = skin.clean;
    let names = ["main", "invoice-pdf", "tax-rates"];
    let mut list = div()
        .id("cmt-menu")
        .absolute()
        .left(px(left))
        .w(px(180.))
        .p(px(4.))
        .rounded(px(12.))
        .bg(skin.card)
        .shadow(skin.menu_shadow.clone())
        .flex()
        .flex_col()
        .on_mouse_down(
            MouseButton::Left,
            cx.listener(|_, _, _, cx| cx.stop_propagation()),
        );
    for (i, name) in names.iter().enumerate() {
        let branch = i as u8;
        let picked = state.branch == branch;
        let hover = skin.hover;
        let mut opt = div()
            .id(format!("cmt-branch-{name}"))
            .h(px(30.))
            .px(px(8.))
            .rounded(px(6.))
            .flex()
            .items_center()
            .gap(px(8.))
            .cursor_pointer()
            .text_color(skin.ink)
            .hover(move |el| el.bg(hover))
            .on_click(cx.listener(move |g, _, _, cx| {
                g.commit_trail.pick(branch, clean);
                cx.stop_propagation();
                cx.notify();
            }))
            .child(
                div()
                    .flex_1()
                    .min_w(px(0.))
                    .overflow_hidden()
                    .text_ellipsis()
                    .whitespace_nowrap()
                    .child(*name),
            );
        if picked {
            opt = opt.child(icon(Glyph::Check, 14., skin.accent));
        }
        list = list.child(opt);
    }
    list.with_animation(
        format!("cmt-menu-{}", state.menu_n),
        Animation::new(Duration::from_millis(180)).with_easing(move |t| ease(clean, t)),
        |el, t| el.opacity(t.max(0.001)).top(px(30. + 2. * t)),
    )
    .into_any_element()
}

fn item_el(
    state: &CommitTrailState,
    now: &Scene,
    prev: &Scene,
    index: usize,
    skin: &Skin,
    cx: &mut Context<Gallery>,
) -> AnyElement {
    let slot = now.slots[index];
    let node = slot.node;
    let clean = skin.clean;
    let merge = !node.kids.is_empty();
    let expand = if merge {
        merge_amt(state, node.id, 420., clean, true)
    } else {
        0.
    };
    let open_p = if !merge && !slot.pending {
        open_amt(state, node.id, 360., clean, true)
    } else {
        0.
    };
    let subs_h = if merge {
        subs_inner(state, node, clean) * expand
    } else {
        0.
    };
    let details_h = if !merge && !slot.pending {
        info_h(node) * open_p
    } else {
        0.
    };
    let body = ROW + subs_h + details_h;
    let last = index + 1 == now.n;
    let out_h = body - 24. + if last && expand < 0.02 { 14. } else { 0. };
    let below = if index + 1 < now.n {
        Some(now.slots[index + 1].node.id)
    } else {
        None
    };
    let out_amt = boundary(now, prev, state, node.id, below);
    let mut host = div().relative().flex().flex_col().w_full();
    if index > 0 {
        let above = now.slots[index - 1].node.id;
        host = host.child(bar(
            0.,
            8.,
            boundary(now, prev, state, above, Some(node.id)),
            false,
            1.,
            skin,
        ));
    }
    if out_h > 1. {
        host = host.child(bar(
            24.,
            out_h,
            out_amt,
            last,
            (1. - expand).clamp(0., 1.),
            skin,
        ));
    }
    if slot.pending && index + 1 < now.n {
        host = host.child(div().absolute().left(px(8.)).top(px(24.)).child(spark(
            24.,
            skin.accent,
            format!("cmt-spark-{}-{}", state.run, node.id),
        )));
    }
    if merge && expand > 0.01 {
        host = host.child(
            div()
                .absolute()
                .left(px(8.))
                .top(px(24.))
                .opacity(expand)
                .child(wire(8. + subs_h, skin.accent)),
        );
    }
    host = host.child(row_el(state, slot, index, now.n, skin, cx));
    if merge && (expand > 0.01 || merge_open(state, node.id)) {
        host = host.child(subs_el(state, node, skin, cx));
    } else if !slot.pending && showing_open(state, node.id) {
        host = host.child(details_el(
            state, node, slot.mins, slot.live, false, skin, cx,
        ));
    }
    if let Some(tip) = place_tip(
        state,
        node.id,
        node.message,
        false,
        index,
        skin.font,
        0.,
        skin,
    ) {
        host = host.child(tip);
    }
    if merge && expand > 0.85 {
        let mut y = ROW + 2.;
        for (i, kid) in node.kids.iter().enumerate() {
            if let Some(tip) =
                place_tip(state, kid.id, kid.message, true, i, skin.sub_font, y, skin)
            {
                host = host.child(tip);
            }
            y += 24. + info_h(kid) * open_amt(state, kid.id, 360., clean, true);
        }
    }
    host.into_any_element()
}

fn row_el(
    state: &CommitTrailState,
    slot: Slot,
    index: usize,
    total: usize,
    skin: &Skin,
    cx: &mut Context<Gallery>,
) -> AnyElement {
    let node = slot.node;
    let clean = skin.clean;
    let merge = !node.kids.is_empty();
    let group = format!("cmt-g-{}-{}-{}", state.run, state.nav, node.id);
    let open_p = if !merge && !slot.pending {
        open_amt(state, node.id, 360., clean, true)
    } else {
        0.
    };
    let mut row = div()
        .id(format!("cmt-row-{}-{}-{}", state.run, state.nav, node.id))
        .group(group.clone())
        .relative()
        .h(px(ROW))
        .w_full()
        .px(px(8.))
        .flex()
        .items_center()
        .rounded(px(6.));
    if open_p > 0.02 {
        row = row.bg(skin.hover);
    }
    if !slot.pending {
        let hover = skin.hover;
        let id = node.id;
        row = row
            .cursor_pointer()
            .hover(move |el| el.bg(hover))
            .on_click(cx.listener(move |g, _, _, cx| {
                g.commit_trail.activate(id, merge, clean);
                cx.notify();
            }));
    }
    let key = format!("{}-{}", state.run, node.id);
    let mark = if slot.pending {
        marker_run(&key, index + 1 < total, skin.card, skin.wash, skin.accent)
    } else {
        marker_done(&key, clean, skin.wash, skin.accent)
    };
    row = row.child(
        div()
            .w(px(18.))
            .h(px(16.))
            .mr(px(14.))
            .flex_shrink_0()
            .relative()
            .child(div().absolute().left(px(1.)).child(mark)),
    );
    let dim = dim_of(state, node.id);
    let color = if slot.pending || open_p > 0.5 {
        skin.ink
    } else {
        skin.text
    };
    let mut cluster = div()
        .flex_1()
        .min_w(px(0.))
        .flex()
        .items_center()
        .opacity(dim);
    cluster = cluster.child(
        div()
            .min_w(px(0.))
            .flex_shrink_1()
            .mr(px(16.))
            .overflow_hidden()
            .child(message_el(
                state,
                node.id,
                node.message,
                slot.pending,
                color,
                skin.font,
                11.,
                skin,
                cx,
            )),
    );
    if merge {
        let angle = -PI / 2. * (1. - merge_amt(state, node.id, 200., clean, true));
        cluster = cluster.child(
            div()
                .ml(px(4.))
                .flex_shrink_0()
                .opacity(0.)
                .group_hover(group, |el| el.opacity(1.))
                .child(chevron(angle, 12., skin.faint)),
        );
    }
    if let Some(kind) = node.kind.filter(|_| !slot.pending) {
        cluster = cluster.child(kind_chip(kind).ml_auto());
        cluster = cluster.child(time_el(
            ago_label(age_ms(state, slot.mins, slot.live)),
            12.,
            10.,
            false,
            skin,
        ));
    } else if slot.pending {
        cluster = cluster.child(div().ml_auto().pl(px(12.)).child(shine(
            "Committing".into(),
            skin.accent,
            format!("cmt-shine-{}-{}", state.run, node.id),
        )));
    } else {
        cluster = cluster.child(time_el(
            ago_label(age_ms(state, slot.mins, slot.live)),
            12.,
            12.,
            true,
            skin,
        ));
    }
    row = row.child(cluster);
    if slot.live {
        enter(row, format!("cmt-in-{}-{}", state.run, node.id), clean)
    } else {
        rise(
            row,
            format!("cmt-up-{}-{}-{}", state.run, state.nav, node.id),
            rise_delay(node.id),
            clean,
        )
    }
}

fn subs_el(
    state: &CommitTrailState,
    node: &Node,
    skin: &Skin,
    cx: &mut Context<Gallery>,
) -> AnyElement {
    let clean = skin.clean;
    let expand = merge_amt(state, node.id, 420., clean, true);
    let fade = merge_amt(state, node.id, 260., clean, false);
    let slide = merge_amt(state, node.id, 360., clean, true);
    let mut rows = div().pt(px(2.)).pb(px(14.)).flex().flex_col();
    for kid in node.kids {
        let mut block = div()
            .opacity(fade)
            .top(px(-4. * (1. - slide)))
            .child(sub_row(state, kid, skin, cx));
        if showing_open(state, kid.id) {
            block = block.child(details_el(state, kid, kid.mins, false, true, skin, cx));
        }
        rows = rows.child(block);
    }
    div()
        .h(px(subs_inner(state, node, clean) * expand))
        .overflow_hidden()
        .child(rows)
        .into_any_element()
}

fn sub_row(
    state: &CommitTrailState,
    node: &Node,
    skin: &Skin,
    cx: &mut Context<Gallery>,
) -> AnyElement {
    let clean = skin.clean;
    let open_p = open_amt(state, node.id, 360., clean, true);
    let id = node.id;
    let hover = skin.hover;
    let mut row = div()
        .id(format!("cmt-sub-{}-{}", state.run, node.id))
        .relative()
        .h(px(24.))
        .w_full()
        .pl(px(26.5))
        .pr(px(8.))
        .flex()
        .items_center()
        .gap(px(12.))
        .rounded(px(6.))
        .text_size(px(skin.sub_font))
        .line_height(px(16.))
        .cursor_pointer()
        .on_click(cx.listener(move |g, _, _, cx| {
            g.commit_trail.activate(id, false, clean);
            cx.notify();
        }));
    if open_p > 0.02 {
        row = row.bg(skin.hover);
    }
    row = row.hover(move |el| el.bg(hover));
    let color = if open_p > 0.5 { skin.ink } else { skin.muted };
    row.child(
        div()
            .size(px(5.))
            .mr(px(2.5))
            .flex_shrink_0()
            .rounded_full()
            .bg(skin.accent),
    )
    .child(
        div()
            .flex_1()
            .min_w(px(0.))
            .flex()
            .items_center()
            .gap(px(12.))
            .opacity(dim_of(state, node.id))
            .child(
                div()
                    .min_w(px(0.))
                    .flex_shrink_1()
                    .mr(px(16.))
                    .overflow_hidden()
                    .child(message_el(
                        state,
                        node.id,
                        node.message,
                        false,
                        color,
                        skin.sub_font,
                        10.5,
                        skin,
                        cx,
                    )),
            )
            .child(time_el(
                ago_label(age_ms(state, node.mins, false)),
                11.,
                0.,
                true,
                skin,
            )),
    )
    .into_any_element()
}

fn details_el(
    state: &CommitTrailState,
    node: &Node,
    mins: u16,
    live: bool,
    nested: bool,
    skin: &Skin,
    cx: &mut Context<Gallery>,
) -> AnyElement {
    let clean = skin.clean;
    let p = open_amt(state, node.id, 360., clean, true);
    let fade = open_amt(state, node.id, 220., clean, false);
    let slide = open_amt(state, node.id, 320., clean, true);
    let when = when_ms(state, mins, live);
    let mut info = div()
        .pt(px(2.))
        .pr(px(10.))
        .pb(px(10.))
        .pl(px(if nested { 46. } else { 40. }))
        .flex()
        .flex_col()
        .gap(px(2.))
        .opacity(fade)
        .top(px(-3. * (1. - slide)))
        .text_size(px(skin.info_font))
        .line_height(px(16.))
        .text_color(skin.muted);
    let mut by = div()
        .min_w(px(0.))
        .flex()
        .items_center()
        .overflow_hidden()
        .child(who_el(node.author, skin));
    if let Some(co) = node.co {
        by = by
            .child(div().flex_shrink_0().text_color(skin.faint).child(" with "))
            .child(who_el(co, skin));
    }
    info = info.child(
        div()
            .h(px(24.))
            .flex()
            .items_center()
            .gap(px(6.))
            .overflow_hidden()
            .child(by)
            .child(div().flex_shrink_0().text_color(skin.faint).child("·"))
            .child(
                div()
                    .min_w(px(0.))
                    .flex_shrink_1()
                    .overflow_hidden()
                    .text_ellipsis()
                    .whitespace_nowrap()
                    .child(full_date(when)),
            ),
    );
    let mut meta = div()
        .h(px(24.))
        .flex()
        .items_center()
        .gap(px(6.))
        .overflow_hidden()
        .child(
            div()
                .flex_shrink_0()
                .font_family("Menlo")
                .text_size(px(skin.hash_font))
                .text_color(skin.text)
                .child(short_hash(node.id)),
        )
        .child(copy_btn(state, node.id, skin, cx));
    if node.files > 0 {
        meta = meta
            .child(div().flex_shrink_0().text_color(skin.faint).child("·"))
            .child(
                div()
                    .flex_shrink_0()
                    .font_features(nums())
                    .child(files_label(node.files)),
            );
        meta = meta.child(
            div()
                .ml(px(2.))
                .flex_shrink_0()
                .flex()
                .items_center()
                .gap(px(6.))
                .font_features(nums())
                .child(
                    div()
                        .text_color(skin.green)
                        .child(format!("+{}", node.added)),
                )
                .child(
                    div()
                        .text_color(skin.red)
                        .child(format!("−{}", node.removed)),
                ),
        );
    }
    info = info.child(meta);
    if !node.body.is_empty() {
        info = info.child(
            div()
                .mt(px(4.))
                .line_height(px(18.))
                .text_color(skin.text)
                .whitespace_normal()
                .child(node.body),
        );
    }
    div()
        .h(px(info_h(node) * p))
        .overflow_hidden()
        .child(info)
        .into_any_element()
}

fn copy_btn(
    state: &CommitTrailState,
    id: &'static str,
    skin: &Skin,
    cx: &mut Context<Gallery>,
) -> AnyElement {
    let done = state.copied == Some(id);
    let clean = skin.clean;
    let group = format!("cmt-copy-{id}");
    let mut btn = div()
        .id(format!("cmt-copy-{id}"))
        .group(group.clone())
        .size(px(24.))
        .ml(px(-4.))
        .mr(px(-2.))
        .rounded(px(6.))
        .flex()
        .items_center()
        .justify_center()
        .cursor_pointer()
        .on_click(cx.listener(move |g, _, _, cx| {
            g.commit_trail.copy(id);
            cx.write_to_clipboard(ClipboardItem::new_string(id.to_string()));
            cx.stop_propagation();
            cx.notify();
        }));
    if done {
        let key = format!("cmt-ok-{id}-{}", state.copied_at as u32);
        let green = skin.green;
        btn = btn.child(div().size(px(13.)).with_animation(
            key,
            Animation::new(Duration::from_millis(320)),
            move |el, t| el.child(scaled_check(t, clean, green)),
        ));
    } else {
        let hover = skin.hover;
        let faint = skin.faint;
        let ink = skin.ink;
        btn = btn.hover(move |el| el.bg(hover)).child(
            div()
                .relative()
                .size(px(13.))
                .child(icon(Glyph::Copy, 13., faint))
                .child(
                    div()
                        .absolute()
                        .inset_0()
                        .opacity(0.)
                        .group_hover(group, |el| el.opacity(1.))
                        .child(icon(Glyph::Copy, 13., ink)),
                ),
        );
    }
    btn.into_any_element()
}

fn who_el(who: Who, skin: &Skin) -> AnyElement {
    let mut row = div().flex().items_center().gap(px(5.)).flex_shrink_0();
    if who.agent {
        row = row.child(pixels(who.name, skin.mark));
    }
    row.child(
        div()
            .text_color(skin.text)
            .whitespace_nowrap()
            .child(who.name),
    )
    .into_any_element()
}

fn pixels(name: &str, color: Hsla) -> AnyElement {
    let bits = mark_bits(name);
    let mut grid = div().relative().w(px(10.)).h(px(10.)).flex_shrink_0();
    for i in 0..9 {
        if !bits[i] {
            continue;
        }
        let x = 0.25 + (i % 3) as f32 * 3.5;
        let y = 0.25 + (i / 3) as f32 * 3.5;
        grid = grid.child(
            div()
                .absolute()
                .left(px(x))
                .top(px(y))
                .size(px(2.5))
                .rounded(px(0.75))
                .bg(color),
        );
    }
    grid.into_any_element()
}

fn message_el(
    state: &CommitTrailState,
    commit: &'static str,
    message: &'static str,
    pending: bool,
    color: Hsla,
    font: f32,
    chip_font: f32,
    skin: &Skin,
    cx: &mut Context<Gallery>,
) -> AnyElement {
    if message.is_empty() {
        return div()
            .text_size(px(font))
            .text_color(skin.faint)
            .child(if pending { "Committing" } else { "No message" })
            .into_any_element();
    }
    let parts = split_ticks(message);
    if parts.iter().all(|part| !part.1) {
        return div()
            .min_w(px(0.))
            .overflow_hidden()
            .text_ellipsis()
            .whitespace_nowrap()
            .text_size(px(font))
            .text_color(color)
            .child(message.to_string())
            .into_any_element();
    }
    let mut row = div()
        .min_w(px(0.))
        .flex()
        .items_center()
        .overflow_hidden()
        .text_size(px(font));
    for (text, tick) in parts {
        if tick {
            row = row.child(chip(state, commit, text, chip_font, skin, cx));
        } else if !text.is_empty() {
            row = row.child(
                div()
                    .flex_shrink_0()
                    .whitespace_nowrap()
                    .text_color(color)
                    .child(text.to_string()),
            );
        }
    }
    row.into_any_element()
}

fn chip(
    state: &CommitTrailState,
    commit: &'static str,
    name: &'static str,
    font: f32,
    skin: &Skin,
    cx: &mut Context<Gallery>,
) -> AnyElement {
    let hot = state.hover == Some((commit, name));
    let file = is_file(name);
    div()
        .id(format!("cmt-chip-{commit}-{name}"))
        .mx(px(1.))
        .h(px(if font < 11. { 18. } else { 20. }))
        .pl(px(4.))
        .pr(px(5.))
        .flex_shrink_0()
        .flex()
        .items_center()
        .gap(px(3.))
        .rounded(px(6.))
        .bg(if hot { skin.chip_hot } else { skin.hover })
        .shadow(if hot {
            skin.chip_hot_shadow.clone()
        } else {
            skin.chip_shadow.clone()
        })
        .text_size(px(font))
        .line_height(px(16.))
        .text_color(skin.text)
        .font_family("Menlo")
        .on_hover(cx.listener(move |g, on: &bool, _, cx| {
            g.commit_trail.point(*on, commit, name);
            cx.notify();
        }))
        .child(icon(
            if file { Glyph::File } else { Glyph::Branch },
            11.,
            skin.faint,
        ))
        .child(name.to_string())
        .into_any_element()
}

fn place_tip(
    state: &CommitTrailState,
    id: &'static str,
    message: &'static str,
    nested: bool,
    index: usize,
    font: f32,
    anchor: f32,
    skin: &Skin,
) -> Option<AnyElement> {
    let (commit, name) = state.tip?;
    if commit != id {
        return None;
    }
    let token = format!("`{name}`");
    let prefix = message.split_once(&token)?.0;
    let x = if nested { 46. } else { 40. } + prefix.chars().count() as f32 * font * 0.5;
    let below = index == 0 && !nested;
    Some(tip_bubble(
        name,
        x,
        below,
        anchor,
        format!("cmt-tip-{name}-{}", state.tip_at as u32),
        skin.clean,
        skin,
    ))
}

fn tip_bubble(
    name: &str,
    x: f32,
    below: bool,
    anchor: f32,
    key: String,
    clean: bool,
    skin: &Skin,
) -> AnyElement {
    let file = is_file(name);
    let detail = match ref_detail(name) {
        "" if file => "File",
        "" => "Branch",
        text => text,
    };
    let top = anchor + if below { 28. } else { -30. };
    let shift = if below { -3. } else { 3. };
    div()
        .absolute()
        .left(px(x))
        .h(px(24.))
        .pl(px(7.))
        .pr(px(8.))
        .flex()
        .items_center()
        .gap(px(5.))
        .rounded(px(7.))
        .bg(skin.tip)
        .shadow(skin.tip_shadow.clone())
        .text_size(px(11.))
        .line_height(px(16.))
        .text_color(skin.tip_ink)
        .child(icon(
            if file { Glyph::File } else { Glyph::Branch },
            12.,
            skin.tip_icon,
        ))
        .child(
            div()
                .font_family("Menlo")
                .font_weight(FontWeight::MEDIUM)
                .child(name.to_string()),
        )
        .child(div().text_color(skin.tip_detail).child(detail.to_string()))
        .with_animation(
            key,
            Animation::new(Duration::from_millis(140)).with_easing(move |t| ease(clean, t)),
            move |el, t| el.opacity(t.max(0.001)).top(px(top + shift * (1. - t))),
        )
        .into_any_element()
}

fn kind_chip(kind: Kind) -> Div {
    div()
        .h(px(20.))
        .px(px(7.))
        .flex_shrink_0()
        .flex()
        .items_center()
        .rounded(px(6.))
        .bg(kind_bg(kind))
        .text_size(px(11.))
        .line_height(px(20.))
        .font_weight(FontWeight::MEDIUM)
        .text_color(kind_fg(kind))
        .child(kind_label(kind))
}

fn time_el(label: String, font: f32, pad: f32, auto: bool, skin: &Skin) -> Div {
    let mut el = div()
        .w(px(30. + pad))
        .pl(px(pad))
        .flex_shrink_0()
        .text_align(TextAlign::Right)
        .text_size(px(font))
        .line_height(px(16.))
        .text_color(skin.faint)
        .font_features(nums());
    if auto {
        el = el.ml_auto();
    }
    el.child(label)
}

fn bar(top: f32, h: f32, accent: f32, fade: bool, opacity: f32, skin: &Skin) -> AnyElement {
    let mut el = div()
        .absolute()
        .left(px(16.25))
        .top(px(top))
        .w(px(1.5))
        .h(px(h.max(1.)))
        .opacity(opacity.clamp(0., 1.));
    if fade {
        let hold = ((h - 24.) / h).clamp(0., 1.);
        el = el.bg(linear_gradient(
            180.,
            stop(skin.line, hold),
            stop(skin.line.opacity(0.), 1.),
        ));
        if accent > 0.02 {
            el = el.child(
                div()
                    .absolute()
                    .inset_0()
                    .opacity(accent)
                    .bg(linear_gradient(
                        180.,
                        stop(skin.accent, hold),
                        stop(skin.accent.opacity(0.), 1.),
                    )),
            );
        }
    } else {
        el = el.bg(skin.line);
        if accent > 0.02 {
            el = el.child(div().absolute().inset_0().bg(skin.accent).opacity(accent));
        }
    }
    el.into_any_element()
}

fn stop(color: Hsla, percentage: f32) -> LinearColorStop {
    LinearColorStop { color, percentage }
}

fn enter<E>(el: E, id: String, clean: bool) -> AnyElement
where
    E: Styled + IntoElement + 'static,
{
    el.overflow_hidden()
        .with_animation(
            id,
            Animation::new(Duration::from_millis(520)),
            move |el, t| {
                let opacity = if t < 0.4 {
                    0.001
                } else {
                    ease(clean, ((t - 0.4) / 0.6).clamp(0., 1.))
                };
                el.h(px((ROW * ease(clean, t)).max(0.001)))
                    .opacity(opacity.max(0.001))
            },
        )
        .into_any_element()
}

fn rise<E>(el: E, id: String, delay: u64, clean: bool) -> AnyElement
where
    E: Styled + IntoElement + 'static,
{
    if delay == 0 {
        return el
            .with_animation(
                id,
                Animation::new(Duration::from_millis(520)).with_easing(move |t| ease(clean, t)),
                |el, t| el.opacity(t.max(0.001)).top(px(4. * (1. - t))),
            )
            .into_any_element();
    }
    el.opacity(0.001)
        .top(px(4.))
        .with_animations(
            id,
            vec![
                Animation::new(Duration::from_millis(delay)),
                Animation::new(Duration::from_millis(520)).with_easing(move |t| ease(clean, t)),
            ],
            |el, ix, t| {
                if ix == 0 {
                    el.opacity(0.001).top(px(4.))
                } else {
                    el.opacity(t.max(0.001)).top(px(4. * (1. - t)))
                }
            },
        )
        .into_any_element()
}

fn scene(step: usize, branch: u8) -> Scene {
    let mut built = Scene::empty();
    let (count, pending, _) = STEPS[step.min(STEPS.len() - 1)];
    if branch == 0 {
        if count >= 2 {
            built.push(&IDEMPOTENCY, pending, 11, true);
            built.push(&WEBHOOK, false, 14, true);
        } else if count == 1 {
            built.push(&WEBHOOK, pending, 11, true);
        }
        for node in MAIN {
            built.push(node, false, node.mins, false);
        }
    } else if branch == 1 {
        for node in PDF_BRANCH {
            built.push(node, false, node.mins, false);
        }
    } else {
        for node in TAX_KIDS {
            built.push(node, false, node.mins, false);
        }
    }
    built
}

fn commit_count(scene: &Scene) -> usize {
    let mut n = 0;
    for slot in scene.get() {
        if !slot.pending {
            n += 1;
        }
        n += slot.node.kids.len();
    }
    n
}

fn boundary(
    now: &Scene,
    prev: &Scene,
    state: &CommitTrailState,
    above: &str,
    below: Option<&str>,
) -> f32 {
    let Some(to) = edge_on(now, above, below) else {
        return 1.;
    };
    match edge_on(prev, above, below) {
        Some(from) => sweep(
            state.clock,
            state.step_at,
            if from { 1. } else { 0. },
            if to { 1. } else { 0. },
            400.,
            ease_std,
        ),
        None => {
            if to {
                1.
            } else {
                0.
            }
        }
    }
}

fn edge_on(scene: &Scene, above: &str, below: Option<&str>) -> Option<bool> {
    let slots = scene.get();
    let i = slots.iter().position(|slot| slot.node.id == above)?;
    if let Some(below) = below {
        if slots.get(i + 1).map(|slot| slot.node.id) != Some(below) {
            return None;
        }
    } else if i + 1 != slots.len() {
        return None;
    }
    let next_pending = slots.get(i + 1).is_some_and(|slot| slot.pending);
    Some(!slots[i].pending && !next_pending && !spark_here(slots, i))
}

fn spark_here(slots: &[Slot], index: usize) -> bool {
    let Some(start) = slots.iter().position(|slot| slot.pending) else {
        return false;
    };
    let rows = usize::from(start + 1 < slots.len());
    index >= start && index < start + rows
}

fn menu_amt(state: &CommitTrailState, clean: bool) -> f32 {
    sweep(
        state.clock,
        state.menu_at,
        state.menu_from,
        if state.menu { 1. } else { 0. },
        180.,
        |t| ease(clean, t),
    )
}

fn merge_amt(state: &CommitTrailState, id: &str, ms: f32, clean: bool, custom: bool) -> f32 {
    let (open, from, at) = if id == PDF {
        (state.pdf_open, state.pdf_from, state.pdf_at)
    } else if id == TAX {
        (state.tax_open, state.tax_from, state.tax_at)
    } else {
        return 0.;
    };
    sweep(state.clock, at, from, if open { 1. } else { 0. }, ms, |t| {
        if custom {
            ease(clean, t)
        } else {
            ease_std(t)
        }
    })
}

fn merge_open(state: &CommitTrailState, id: &str) -> bool {
    (id == PDF && state.pdf_open) || (id == TAX && state.tax_open)
}

fn open_amt(state: &CommitTrailState, id: &str, ms: f32, clean: bool, custom: bool) -> f32 {
    let now = state.open == Some(id);
    let was = state.open_prev == Some(id);
    if !now && !was {
        return 0.;
    }
    sweep(
        state.clock,
        state.open_at,
        if was { 1. } else { 0. },
        if now { 1. } else { 0. },
        ms,
        |t| if custom { ease(clean, t) } else { ease_std(t) },
    )
}

fn showing_open(state: &CommitTrailState, id: &str) -> bool {
    state.open == Some(id)
        || (state.open_prev == Some(id)
            && state.open_at >= 0.
            && state.clock - state.open_at < 400.)
}

fn dim_of(state: &CommitTrailState, id: &str) -> f32 {
    let to = if state.open.is_some() && state.open != Some(id) {
        0.4
    } else {
        1.
    };
    let from = if state.open_prev.is_some() && state.open_prev != Some(id) {
        0.4
    } else {
        1.
    };
    sweep(state.clock, state.open_at, from, to, 260., ease_std)
}

fn subs_inner(state: &CommitTrailState, node: &Node, clean: bool) -> f32 {
    let mut h = 16.;
    for kid in node.kids {
        h += 24.;
        h += info_h(kid) * open_amt(state, kid.id, 360., clean, true);
    }
    h
}

fn info_h(node: &Node) -> f32 {
    let lines = if node.body.is_empty() {
        0.
    } else {
        (node.body.chars().count() as f32 / 56.).ceil().max(1.)
    };
    62. + if lines > 0. { 6. + 18. * lines } else { 0. }
}

fn sweep(clock: f32, at: f32, from: f32, to: f32, ms: f32, ease_fn: impl Fn(f32) -> f32) -> f32 {
    if at < 0. {
        return to;
    }
    from + (to - from) * ease_fn(((clock - at) / ms.max(1.)).clamp(0., 1.))
}

fn rise_delay(id: &str) -> u64 {
    let index = match id {
        "a41c7e2b" | "d7a90c4e" | "1f9d3a6c" => 0,
        "9be20f11" | "53f1b8a0" | "c3a5e912" => 1,
        "e02c6d97" | "2c81e4d9" => 2,
        "7c4be5f3" => 3,
        _ => 0,
    };
    index * 35
}

fn age_ms(state: &CommitTrailState, mins: u16, live: bool) -> f32 {
    let base = mins as f32 * 60_000.;
    if live {
        base
    } else {
        base + state.clock
    }
}

fn when_ms(state: &CommitTrailState, mins: u16, live: bool) -> i64 {
    let base = mins as i64 * 60_000;
    if live {
        state.origin + state.clock as i64 - base
    } else {
        state.origin - base
    }
}

fn ago_label(ms: f32) -> String {
    let secs = (ms / 1000.).max(0.);
    if secs < 45. {
        return "now".into();
    }
    let mins = (secs / 60.).round() as i32;
    if mins < 60 {
        return format!("{}m", mins.max(1));
    }
    let hours = mins / 60;
    if hours < 24 {
        return format!("{hours}h");
    }
    let days = hours / 24;
    if days < 7 {
        return format!("{days}d");
    }
    if days < 30 {
        return format!("{}w", days / 7);
    }
    if days < 365 {
        return format!("{}mo", days / 30);
    }
    format!("{}y", days / 365)
}

fn count_label(n: usize) -> String {
    if n == 1 {
        "1 commit".into()
    } else {
        format!("{n} commits")
    }
}

fn files_label(n: u16) -> String {
    if n == 1 {
        "1 file".into()
    } else {
        format!("{n} files")
    }
}

fn branch_name(branch: u8) -> &'static str {
    match branch {
        1 => "invoice-pdf",
        2 => "tax-rates",
        _ => "main",
    }
}

fn kind_label(kind: Kind) -> &'static str {
    match kind {
        Kind::Feat => "Feature",
        Kind::Fix => "Fix",
        Kind::Release => "Release",
    }
}

fn kind_fg(kind: Kind) -> Hsla {
    hue(match kind {
        Kind::Feat => 0x12a150ff,
        Kind::Fix => 0xe8730cff,
        Kind::Release => 0xe0388fff,
    })
}

fn kind_bg(kind: Kind) -> Hsla {
    hue(match kind {
        Kind::Feat => 0x12a1501f,
        Kind::Fix => 0xe8730c1f,
        Kind::Release => 0xe0388f1f,
    })
}

fn short_hash(id: &str) -> &str {
    &id[..id.len().min(7)]
}

fn split_ticks(message: &'static str) -> Vec<(&'static str, bool)> {
    let mut out = Vec::new();
    let mut tick = false;
    for part in message.split('`') {
        out.push((part, tick));
        tick = !tick;
    }
    out
}

fn is_file(name: &str) -> bool {
    let Some(ext) = name.rsplit_once('.').map(|(_, ext)| ext) else {
        return false;
    };
    (1..=6).contains(&ext.len()) && ext.chars().all(|ch| ch.is_ascii_alphanumeric())
}

fn ref_detail(name: &str) -> &'static str {
    match name {
        "queue.ts" => "src/webhooks/queue.ts",
        "package.json" => "3.0.4 → 3.1.0",
        "invoice-pdf" => "3 commits, merged by Tomás Reyes",
        "tax-rates" => "2 commits, merged by Yuki Sato",
        "main" => "the default branch",
        "proration.ts" => "src/billing/proration.ts",
        "routes.ts" => "src/api/routes.ts",
        _ => "",
    }
}

fn nums() -> FontFeatures {
    FontFeatures(Arc::new(vec![("tnum".into(), 1)]))
}

fn now_ms() -> i64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_millis() as i64)
        .unwrap_or(0)
}

fn full_date(ms: i64) -> String {
    let secs = ms.div_euclid(1000);
    let mut tm = Tm {
        sec: 0,
        min: 0,
        hour: 0,
        mday: 1,
        mon: 0,
        year: 0,
        wday: 0,
        yday: 0,
        isdst: 0,
        gmtoff: 0,
        zone: std::ptr::null(),
    };
    if unsafe { localtime_r(&secs, &mut tm) }.is_null() {
        return String::new();
    }
    let mon = [
        "Jan", "Feb", "Mar", "Apr", "May", "Jun", "Jul", "Aug", "Sep", "Oct", "Nov", "Dec",
    ][tm.mon.clamp(0, 11) as usize];
    let (h12, am) = match tm.hour {
        0 => (12, "AM"),
        1..=11 => (tm.hour, "AM"),
        12 => (12, "PM"),
        hour => (hour - 12, "PM"),
    };
    format!(
        "{mon} {}, {}, {}:{:02} {am}",
        tm.mday,
        1900 + tm.year,
        h12,
        tm.min
    )
}

fn mark_bits(name: &str) -> [bool; 9] {
    let mut hash = 0u32;
    for ch in name.chars() {
        hash = hash.wrapping_mul(31).wrapping_add(ch as u32);
    }
    for step in 0..64u32 {
        let n = ((hash as i32) >> (step % 26)) as u32 & 63;
        let mut bits = [false; 9];
        let mut on = 0u32;
        for i in 0..3u32 {
            let left = (n >> (i * 2)) & 1 == 1;
            let mid = (n >> (i * 2 + 1)) & 1 == 1;
            bits[(i * 3) as usize] = left;
            bits[(i * 3 + 1) as usize] = mid;
            bits[(i * 3 + 2) as usize] = left;
            on += u32::from(left) * 2 + u32::from(mid);
        }
        if on >= 5 {
            return bits;
        }
        hash = hash.wrapping_mul(1_103_515_245).wrapping_add(12_345);
    }
    [true, false, true, false, true, false, true, false, true]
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
    zone: *const u8,
}

unsafe extern "C" {
    fn localtime_r(time: *const i64, out: *mut Tm) -> *mut Tm;
}
