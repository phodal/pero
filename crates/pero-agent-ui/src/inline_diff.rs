//! Inline Diff — struck/added words, accept/reject popover, footer layers (Clean `ui-dfc` / Default `ui-df`).
//!
//! Gallery clicks (via `cx.listener`) mutate **`Gallery::inline_diff`**:
//! - `auto` — pointer interaction pauses the scripted demo (`demo_*` fields)
//! - `highlight` — pinned suggestion (change chip, prev/next, popover actions)
//! - `hover` — hot change under the pointer (drives popover unless pinned)
//! - `verdicts` — per-suggestion `Pending` / `Accepted` / `Rejected`
//! - `history` — batches for Undo
//! - `settle` — eased hide of struck/added spans after a verdict (updated in `tick`)
//! - `done_since` — footer “All changes reviewed” crossfade timing
//! - `demo_tick` / `demo_index` / `demo_step` — autoplay: highlight → decide → reset (50 ms `tick`)

use std::time::Duration;

use gpui_kit::prelude::*;
use gpui_kit::*;

use super::gallery::Gallery;
use super::lanes::Look;

const CHANGES: usize = 4;
const LABEL: &str = "Suggested by AI · Make it shorter";
const HIGHLIGHT_TICKS: u32 = 24;
const ACT_TICKS: u32 = 9;
const PAUSE_TICKS: u32 = 56;
const LOOP_TICKS: u32 = 18;

#[derive(Clone, Copy, PartialEq, Eq, Default)]
pub(super) enum Verdict {
    #[default]
    Pending,
    Accepted,
    Rejected,
}

#[derive(Clone, Copy)]
struct Change {
    remove: &'static str,
    insert: &'static str,
}

#[derive(Clone, Copy)]
enum Piece {
    Text(&'static str),
    Change(u8),
}

const SCRIPT: [Verdict; CHANGES] = [
    Verdict::Accepted,
    Verdict::Rejected,
    Verdict::Accepted,
    Verdict::Accepted,
];

const BODY: [Piece; 9] = [
    Piece::Text("Hi everyone, "),
    Piece::Change(0),
    Piece::Text("the new dashboard is now "),
    Piece::Change(1),
    Piece::Text(" for all users. It loads "),
    Piece::Change(2),
    Piece::Text(", and you can now export any report to CSV "),
    Piece::Change(3),
    Piece::Text(". Let us know what you think!"),
];

const CHG: [Change; CHANGES] = [
    Change {
        remove: "we are very excited to announce that ",
        insert: "",
    },
    Change {
        remove: "available",
        insert: "live",
    },
    Change {
        remove: "a lot faster than before",
        insert: "twice as fast",
    },
    Change {
        remove: "with just a single click",
        insert: "in one click",
    },
];

#[derive(Clone, Copy, PartialEq, Eq)]
enum DemoStep {
    Boot,
    Hold,
    Decide,
    Rest,
}

pub(super) struct InlineDiffState {
    pub(super) verdicts: [Verdict; CHANGES],
    pub(super) history: Vec<[usize; CHANGES]>,
    pub(super) highlight: Option<usize>,
    pub(super) hover: Option<usize>,
    pub(super) auto: bool,
    settle: [f32; CHANGES],
    demo_tick: u32,
    demo_index: usize,
    demo_step: DemoStep,
    done_since: u32,
}

impl InlineDiffState {
    pub(super) fn new() -> Self {
        Self {
            verdicts: [Verdict::Pending; CHANGES],
            history: Vec::new(),
            highlight: None,
            hover: None,
            auto: true,
            settle: [1.; CHANGES],
            demo_tick: 0,
            demo_index: 0,
            demo_step: DemoStep::Boot,
            done_since: 0,
        }
    }

    pub(super) fn tick(&mut self) {
        for slot in &mut self.settle {
            if *slot < 1. {
                *slot = (*slot + 0.12).min(1.);
            }
        }
        self.done_since = if self.all_done() {
            self.done_since.saturating_add(1)
        } else {
            0
        };
        if !self.auto {
            return;
        }
        self.demo_tick = self.demo_tick.saturating_add(1);
        match self.demo_step {
            DemoStep::Boot if self.demo_tick >= LOOP_TICKS => {
                self.demo_tick = 0;
                self.demo_step = DemoStep::Hold;
                self.highlight = Some(self.demo_index);
            }
            DemoStep::Hold if self.demo_tick >= HIGHLIGHT_TICKS => {
                self.demo_tick = 0;
                self.demo_step = DemoStep::Decide;
            }
            DemoStep::Decide if self.demo_tick >= ACT_TICKS => {
                self.decide(&[self.demo_index], SCRIPT[self.demo_index]);
                self.demo_tick = 0;
                self.demo_index += 1;
                if self.demo_index >= CHANGES {
                    self.demo_step = DemoStep::Rest;
                    self.highlight = None;
                } else {
                    self.demo_step = DemoStep::Hold;
                    self.highlight = Some(self.demo_index);
                }
            }
            DemoStep::Rest if self.demo_tick >= PAUSE_TICKS => {
                self.reset();
                self.demo_tick = 0;
                self.demo_index = 0;
                self.demo_step = DemoStep::Boot;
            }
            _ => {}
        }
    }

    pub(super) fn pending_indices(&self) -> Vec<usize> {
        (0..CHANGES)
            .filter(|i| self.verdicts[*i] == Verdict::Pending)
            .collect()
    }

    pub(super) fn all_done(&self) -> bool {
        self.pending_indices().is_empty()
    }

    fn active(&self) -> Option<usize> {
        [self.hover, self.highlight]
            .into_iter()
            .flatten()
            .find(|i| self.verdicts[*i] == Verdict::Pending)
    }

    pub(super) fn decide(&mut self, indices: &[usize], verdict: Verdict) {
        let mut batch = [usize::MAX; CHANGES];
        let mut n = 0usize;
        for index in indices {
            if *index >= CHANGES || self.verdicts[*index] != Verdict::Pending {
                continue;
            }
            self.verdicts[*index] = verdict;
            self.settle[*index] = 0.;
            batch[n] = *index;
            n += 1;
        }
        if n == 0 {
            return;
        }
        self.history.push(batch);
        self.highlight = None;
    }

    pub(super) fn undo(&mut self) {
        let Some(batch) = self.history.pop() else {
            return;
        };
        for index in batch {
            if index < CHANGES {
                self.verdicts[index] = Verdict::Pending;
                self.settle[index] = 0.;
            }
        }
    }

    fn reset(&mut self) {
        self.verdicts = [Verdict::Pending; CHANGES];
        self.history.clear();
        self.highlight = None;
        self.hover = None;
        self.settle = [1.; CHANGES];
    }

    pub(super) fn nav(&mut self, dir: i8) {
        let pending = self.pending_indices();
        if pending.is_empty() {
            return;
        }
        let cur = self.active().or(self.highlight);
        let next = match (cur, dir) {
            (None, _) => pending[0],
            (Some(c), 1) => pending
                .iter()
                .copied()
                .find(|i| *i > c)
                .unwrap_or(pending[0]),
            (Some(c), _) => pending
                .iter()
                .copied()
                .rev()
                .find(|i| *i < c)
                .unwrap_or(*pending.last().unwrap()),
        };
        self.highlight = Some(next);
    }
}

fn hue(c: u32) -> Hsla {
    rgba(c).into()
}

struct Palette {
    clean: bool,
    tray: Hsla,
    card: Hsla,
    line: Hsla,
    ink: Hsla,
    text: Hsla,
    muted: Hsla,
    add: Hsla,
    add_s: Hsla,
    ins_ink: Hsla,
    del: Hsla,
    del_s: Hsla,
    del_ink: Hsla,
    fill: Hsla,
    soft: Hsla,
    primary: Hsla,
    on_primary: Hsla,
    pop_bg: Hsla,
    pop_ink: Hsla,
    pop_soft: Hsla,
    kbd: Hsla,
    kbd_ink: Hsla,
    ok: Hsla,
    hover: Hsla,
    accent: Hsla,
}

fn palette(clean: bool) -> Palette {
    if clean {
        Palette {
            clean: true,
            tray: hue(0x00000000),
            card: hue(0xffffffff),
            line: hue(0x0000000f),
            ink: hue(0x000000e0),
            text: hue(0x0000009c),
            muted: hue(0x00000073),
            add: hue(0x5fc88a1a),
            add_s: hue(0x5fc88a29),
            ins_ink: hue(0x000000e0),
            del: hue(0xf0443814),
            del_s: hue(0xf0443824),
            del_ink: hue(0x00000073),
            fill: hue(0x0000000f),
            soft: hue(0xfafafaff),
            primary: hue(0x000000e0),
            on_primary: hue(0xfcfcfcff),
            pop_bg: hue(0xffffffff),
            pop_ink: hue(0x000000e0),
            pop_soft: hue(0x0000000f),
            kbd: hue(0x0000000f),
            kbd_ink: hue(0x00000073),
            ok: hue(0x1e8a4fff),
            hover: hue(0xfafafaff),
            accent: hue(0x0060e2c3),
        }
    } else {
        Palette {
            clean: false,
            tray: hue(0xf0f0f0ff),
            card: hue(0xffffffff),
            line: hue(0xecececff),
            ink: hue(0x171717ff),
            text: hue(0x525252ff),
            muted: hue(0x8a8a8aff),
            add: hue(0x5fc88a1a),
            add_s: hue(0x5fc88a2e),
            ins_ink: hue(0x1e8a4fff),
            del: hue(0xf0443814),
            del_s: hue(0xf0443826),
            del_ink: hue(0xc4320aff),
            fill: hue(0x5fc88a1a),
            soft: hue(0xf5f5f5ff),
            primary: hue(0x171717ff),
            on_primary: hue(0xffffffff),
            pop_bg: hue(0x171717ff),
            pop_ink: hue(0xffffffff),
            pop_soft: hue(0xffffff24),
            kbd: hue(0xffffff24),
            kbd_ink: hue(0xffffff8c),
            ok: hue(0x1e8a4fff),
            hover: hue(0xf5f5f5ff),
            accent: hue(0x8a8a8aff),
        }
    }
}

fn card_shadow() -> Vec<BoxShadow> {
    vec![
        BoxShadow::new(px(0.), px(1.), hue(0x0000000d)).blur_radius(px(2.)),
        BoxShadow::new(px(0.), px(1.), hue(0x1a000000)).blur_radius(px(1.)),
    ]
}

pub(super) fn inline_diff_view(
    state: &InlineDiffState,
    look: Look,
    cx: &mut Context<Gallery>,
) -> AnyElement {
    let clean = look == Look::Clean;
    let p = palette(clean);
    let card = div()
        .relative()
        .rounded(px(if clean { 10. } else { 16. }))
        .bg(p.card)
        .when(!clean, |el| el.border_1().border_color(p.line))
        .when(clean, |el| el.shadow(card_shadow()))
        .when(!clean, |el| {
            el.shadow(vec![
                BoxShadow::new(px(0.), px(1.), hue(0x0a000000)).blur_radius(px(2.))
            ])
        })
        .when(!clean, |el| el.child(bar(state, &p, cx)))
        .child(body_block(state, &p, cx))
        .when(clean, |el| el.child(bar(state, &p, cx).into_any_element()))
        .child(popover(state, &p, cx));
    let root = div()
        .id(if clean {
            "inline-diff-clean"
        } else {
            "inline-diff-default"
        })
        .w(px(520.))
        .font_family("Inter")
        .text_color(p.ink)
        .text_size(px(13.))
        .when(!clean, |el| el.p(px(4.)).rounded(px(20.)).bg(p.tray))
        .when(!clean, |el| {
            el.child(
                div()
                    .px(px(8.))
                    .pt(px(6.))
                    .pb(px(4.))
                    .flex()
                    .items_center()
                    .gap(px(6.))
                    .text_size(px(12.5))
                    .text_color(p.muted)
                    .child(div().size(px(13.)).text_size(px(10.)).child("✦"))
                    .child(LABEL),
            )
        })
        .child(card);
    root.into_any_element()
}

fn bar(state: &InlineDiffState, p: &Palette, cx: &mut Context<Gallery>) -> impl IntoElement {
    let done = state.all_done();
    let pending = state.pending_indices().len();
    let show_pending = !done;
    let pending_layer = animated_layer(
        show_pending,
        "inline-diff-pending",
        320,
        div()
            .absolute()
            .inset_0()
            .flex()
            .items_center()
            .justify_between()
            .gap(px(8.))
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap(px(if p.clean { 8. } else { 7. }))
                    .text_color(if p.clean { p.text } else { p.ink })
                    .child(
                        div()
                            .min_w(px(20.))
                            .h(px(20.))
                            .px(px(6.))
                            .rounded(px(if p.clean { 5. } else { 10. }))
                            .bg(p.fill)
                            .text_size(px(12.))
                            .font_weight(FontWeight::MEDIUM)
                            .flex()
                            .items_center()
                            .justify_center()
                            .text_color(if p.clean { p.ink } else { p.ins_ink })
                            .child(pending.to_string()),
                    )
                    .child(if pending == 1 {
                        "suggestion"
                    } else {
                        "suggestions"
                    }),
            )
            .child(toolbar(state, p, cx)),
    );
    let check = {
        let mark = div()
            .size(px(16.))
            .text_size(px(11.))
            .text_color(p.ok)
            .child("✓");
        if done {
            mark.with_animation(
                "inline-diff-check",
                Animation::new(Duration::from_millis(420)),
                |el, delta| el.opacity(0.15 + 0.85 * delta),
            )
            .into_any_element()
        } else {
            mark.into_any_element()
        }
    };
    let done_layer = animated_layer(
        done,
        "inline-diff-done",
        320 + state.done_since.min(12) as u64 * 50,
        div()
            .absolute()
            .inset_0()
            .flex()
            .items_center()
            .justify_between()
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap(px(6.))
                    .font_weight(FontWeight::MEDIUM)
                    .text_color(p.ink)
                    .child(check)
                    .child("All changes reviewed"),
            )
            .child(text_btn(
                "inline-diff-undo",
                "Undo",
                p.ink,
                p.hover,
                state.history.is_empty(),
                p.clean,
                cx,
                |this, _, _, cx| {
                    this.inline_diff.undo();
                    cx.notify();
                },
            )),
    );
    div()
        .relative()
        .min_h(px(if p.clean { 44. } else { 30. }))
        .when(p.clean, |el| {
            el.px(px(16.)).py(px(8.)).border_t_1().border_color(p.line)
        })
        .when(!p.clean, |el| {
            el.px(px(16.)).py(px(10.)).border_b_1().border_color(p.line)
        })
        .child(pending_layer)
        .child(done_layer)
}

fn animated_layer(show: bool, key: &'static str, ms: u64, inner: Div) -> AnyElement {
    if show {
        inner
            .with_animation(
                key,
                Animation::new(Duration::from_millis(ms)),
                |el, delta| el.opacity(delta),
            )
            .into_any_element()
    } else {
        inner.opacity(0.).into_any_element()
    }
}

fn toolbar(state: &InlineDiffState, p: &Palette, cx: &mut Context<Gallery>) -> impl IntoElement {
    let empty = state.pending_indices().is_empty();
    div()
        .flex()
        .items_center()
        .gap(px(if p.clean { 8. } else { 6. }))
        .child(
            div()
                .flex()
                .gap(px(2.))
                .child(icon_btn(
                    "inline-diff-prev",
                    "‹",
                    empty,
                    p.muted,
                    p.hover,
                    cx,
                    -1,
                ))
                .child(icon_btn(
                    "inline-diff-next",
                    "›",
                    empty,
                    p.muted,
                    p.hover,
                    cx,
                    1,
                )),
        )
        .child(text_btn(
            "inline-diff-reject-all",
            "Reject all",
            p.ink,
            p.hover,
            empty,
            p.clean,
            cx,
            |this, _, _, cx| {
                this.inline_diff.auto = false;
                let ids = this.inline_diff.pending_indices();
                this.inline_diff.decide(&ids, Verdict::Rejected);
                cx.notify();
            },
        ))
        .child(filled_btn(
            "inline-diff-accept-all",
            "Accept all",
            empty,
            p.primary,
            p.on_primary,
            cx,
            |this, _, _, cx| {
                this.inline_diff.auto = false;
                let ids = this.inline_diff.pending_indices();
                this.inline_diff.decide(&ids, Verdict::Accepted);
                cx.notify();
            },
        ))
}

fn icon_btn(
    id: &'static str,
    glyph: &'static str,
    disabled: bool,
    ink: Hsla,
    hover: Hsla,
    cx: &mut Context<Gallery>,
    dir: i8,
) -> impl IntoElement {
    div()
        .id(id)
        .size(px(28.))
        .rounded(px(6.))
        .flex()
        .items_center()
        .justify_center()
        .text_color(ink)
        .when(!disabled, |el| {
            el.cursor_pointer().hover(move |h| h.bg(hover))
        })
        .when(disabled, |el| el.opacity(0.4))
        .on_click(cx.listener(move |this, _, _, cx| {
            this.inline_diff.auto = false;
            this.inline_diff.nav(dir);
            cx.notify();
        }))
        .child(glyph)
}

fn text_btn(
    id: &'static str,
    label: &'static str,
    ink: Hsla,
    hover: Hsla,
    disabled: bool,
    clean: bool,
    cx: &mut Context<Gallery>,
    on_click: impl Fn(&mut Gallery, &ClickEvent, &mut Window, &mut Context<Gallery>) + 'static,
) -> impl IntoElement {
    div()
        .id(id)
        .h(px(if clean { 28. } else { 30. }))
        .px(px(10.))
        .rounded(px(6.))
        .flex()
        .items_center()
        .text_size(px(13.))
        .font_weight(FontWeight::MEDIUM)
        .text_color(ink)
        .when(!clean, |el| el.border_1().border_color(hue(0xecececff)))
        .when(clean, |el| el.bg(hue(0xffffffff)).shadow(card_shadow()))
        .when(!disabled, |el| {
            el.cursor_pointer().hover(move |h| h.bg(hover))
        })
        .when(disabled, |el| el.opacity(0.4))
        .on_click(cx.listener(on_click))
        .child(label)
}

fn filled_btn(
    id: &'static str,
    label: &'static str,
    disabled: bool,
    bg: Hsla,
    ink: Hsla,
    cx: &mut Context<Gallery>,
    on_click: impl Fn(&mut Gallery, &ClickEvent, &mut Window, &mut Context<Gallery>) + 'static,
) -> impl IntoElement {
    div()
        .id(id)
        .h(px(28.))
        .px(px(10.))
        .rounded(px(6.))
        .flex()
        .items_center()
        .text_size(px(13.))
        .font_weight(FontWeight::MEDIUM)
        .bg(bg)
        .text_color(ink)
        .when(!disabled, |el| el.cursor_pointer())
        .when(disabled, |el| el.opacity(0.4))
        .on_click(cx.listener(on_click))
        .child(label)
}

fn body_block(state: &InlineDiffState, p: &Palette, cx: &mut Context<Gallery>) -> impl IntoElement {
    div()
        .p(px(16.))
        .when(p.clean, |el| {
            el.child(
                div()
                    .mb(px(8.))
                    .flex()
                    .items_center()
                    .gap(px(6.))
                    .text_size(px(12.))
                    .text_color(p.text)
                    .child(div().size(px(16.)).text_color(p.accent).child("✦"))
                    .child(LABEL),
            )
        })
        .child(prose(state, p, cx))
}

fn prose(state: &InlineDiffState, p: &Palette, cx: &mut Context<Gallery>) -> impl IntoElement {
    let active = state.active();
    let body_sz = if p.clean { 13. } else { 15. };
    let lh = if p.clean { 22. } else { 24. };
    let mut children = Vec::new();
    for piece in BODY {
        match piece {
            Piece::Text(text) => {
                children.push(
                    div()
                        .text_color(p.text)
                        .text_size(px(body_sz))
                        .line_height(px(lh))
                        .child(text)
                        .into_any_element(),
                );
            }
            Piece::Change(index) => {
                let index = index as usize;
                children.push(
                    change_span(state, index, CHG[index], active == Some(index), p, cx)
                        .into_any_element(),
                );
            }
        }
    }
    div()
        .flex()
        .flex_row()
        .flex_wrap()
        .items_start()
        .line_height(px(lh))
        .text_size(px(body_sz))
        .children(children)
}

fn change_span(
    state: &InlineDiffState,
    index: usize,
    change: Change,
    on: bool,
    p: &Palette,
    cx: &mut Context<Gallery>,
) -> impl IntoElement {
    let verdict = state.verdicts[index];
    let settle = state.settle[index];
    let hide_del = verdict == Verdict::Accepted;
    let hide_ins = verdict == Verdict::Rejected;
    div()
        .id(format!("inline-diff-chg-{index}"))
        .rounded(px(4.))
        .cursor_pointer()
        .on_click(cx.listener(move |this, _, _, cx| {
            this.inline_diff.auto = false;
            this.inline_diff.highlight = Some(index);
            cx.notify();
        }))
        .on_hover(cx.listener(move |this, hovered, _, cx| {
            if *hovered {
                this.inline_diff.hover = Some(index);
            } else if this.inline_diff.hover == Some(index) {
                this.inline_diff.hover = None;
            }
            cx.notify();
        }))
        .children(span_words(
            change, on, hide_del, hide_ins, settle, p.del, p.del_s, p.del_ink, p.add, p.add_s,
            p.ins_ink,
        ))
}

fn span_words(
    change: Change,
    on: bool,
    hide_del: bool,
    hide_ins: bool,
    settle: f32,
    del: Hsla,
    del_s: Hsla,
    del_ink: Hsla,
    add: Hsla,
    add_s: Hsla,
    ins_ink: Hsla,
) -> Vec<AnyElement> {
    let ghost = 1. - settle;
    let mut parts = Vec::new();
    if !change.remove.is_empty() {
        parts.push(
            div()
                .px(px(2.))
                .py(px(1.))
                .rounded(px(4.))
                .bg(if hide_del {
                    hue(0x00000000)
                } else if on {
                    del_s
                } else {
                    del
                })
                .text_color(if hide_del { ins_ink } else { del_ink })
                .opacity(if hide_del { ghost } else { 1. })
                .when(!hide_del, |e| e.line_through())
                .child(change.remove)
                .into_any_element(),
        );
    }
    if !change.insert.is_empty() {
        parts.push(
            div()
                .ml(px(if change.remove.is_empty() { 0. } else { 3. }))
                .px(px(2.))
                .py(px(1.))
                .rounded(px(4.))
                .bg(if hide_ins {
                    hue(0x00000000)
                } else if on {
                    add_s
                } else {
                    add
                })
                .text_color(ins_ink)
                .opacity(if hide_ins { ghost } else { 1. })
                .child(change.insert)
                .into_any_element(),
        );
    }
    parts
}

fn popover(state: &InlineDiffState, p: &Palette, cx: &mut Context<Gallery>) -> AnyElement {
    let active = state.active();
    let open = active.is_some();
    let tops = [px(56.), px(92.), px(128.), px(164.)];
    let top = active.map(|i| tops[i]).unwrap_or(px(72.));
    let mut pop = div()
        .id("inline-diff-pop")
        .absolute()
        .left(px(96.))
        .top(top)
        .flex()
        .items_center()
        .gap(px(if p.clean { 4. } else { 2. }))
        .p(px(if p.clean { 4. } else { 3. }))
        .rounded(px(10.))
        .bg(p.pop_bg)
        .shadow(if p.clean {
            vec![
                BoxShadow::new(px(0.), px(12.), hue(0x29000000)).blur_radius(px(28.)),
                BoxShadow::new(px(0.), px(1.), hue(0x0d000000)).blur_radius(px(2.)),
            ]
        } else {
            vec![
                BoxShadow::new(px(0.), px(6.), hue(0x59000000)).blur_radius(px(20.)),
                BoxShadow::new(px(0.), px(1.), hue(0x33000000)).blur_radius(px(2.)),
            ]
        });
    let mut items = Vec::new();
    if let Some(index) = active {
        items.push(pop_action(true, index, p, cx).into_any_element());
        if !p.clean {
            items.push(div().w(px(1.)).h(px(16.)).bg(p.pop_soft).into_any_element());
        }
        items.push(pop_action(false, index, p, cx).into_any_element());
    }
    pop = pop.children(items);
    if open {
        pop.with_animation(
            "inline-diff-pop-open",
            Animation::new(Duration::from_millis(if p.clean { 280 } else { 300 })),
            |el, delta| el.opacity(delta),
        )
        .into_any_element()
    } else {
        pop.opacity(0.).into_any_element()
    }
}

fn pop_action(
    accept: bool,
    index: usize,
    p: &Palette,
    cx: &mut Context<Gallery>,
) -> impl IntoElement {
    let (label, key, glyph) = if accept {
        ("Accept", "Y", "✓")
    } else {
        ("Reject", "N", "×")
    };
    let ink = if accept && p.clean {
        p.on_primary
    } else if accept {
        p.pop_ink
    } else if p.clean {
        p.primary
    } else {
        p.pop_ink
    };
    div()
        .id(if accept {
            "inline-diff-pop-accept"
        } else {
            "inline-diff-pop-reject"
        })
        .h(px(28.))
        .px(px(8.))
        .rounded(px(6.))
        .flex()
        .items_center()
        .gap(px(6.))
        .text_size(px(13.))
        .font_weight(FontWeight::MEDIUM)
        .text_color(ink)
        .when(accept && p.clean, |el| el.bg(p.primary))
        .when(!accept && p.clean, |el| {
            el.bg(hue(0xffffffff)).shadow(card_shadow())
        })
        .cursor_pointer()
        .hover(|el| {
            el.bg(if accept && p.clean {
                p.primary
            } else {
                p.pop_soft
            })
        })
        .on_click(cx.listener(move |this, _, _, cx| {
            this.inline_diff.auto = false;
            this.inline_diff.decide(
                &[index],
                if accept {
                    Verdict::Accepted
                } else {
                    Verdict::Rejected
                },
            );
            cx.notify();
        }))
        .child(glyph)
        .child(label)
        .child(
            div()
                .min_w(px(16.))
                .h(px(16.))
                .px(px(4.))
                .rounded(px(4.))
                .bg(if accept && p.clean {
                    hue(0xffffff29)
                } else {
                    p.kbd
                })
                .text_size(px(10.))
                .font_weight(FontWeight::MEDIUM)
                .text_color(if accept && p.clean {
                    hue(0xffffffa8)
                } else {
                    p.kbd_ink
                })
                .flex()
                .items_center()
                .justify_center()
                .child(key),
        )
}
