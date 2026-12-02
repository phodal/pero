//! Decision Table — a refund request checked row by row until First hits.
//!
//! The gallery ticks every 50ms. While `auto` is on, each person is checked
//! and then held for 3.2s. A click stops the script. Rustfmt is skipped so the
//! builder chains stay in this one file.

use std::sync::Arc;
use std::time::Duration;

use gpui_kit::prelude::*;
use gpui_kit::*;

use super::decision_table_mark as marks;
use super::gallery::Gallery;
use crate::look::Look;
use marks::Logo;

const PACE: f32 = 420.;
const LEAD: f32 = 260.;
const HOLD: f32 = 3200.;
const COL_H: f32 = 48.;
const ROW_H: f32 = 44.;
const CARD_W: f32 = 868.;

const IN_LABEL: [&str; 4] = ["Amount", "Tier", "Reason", "Days"];
const IN_KIND: [&str; 4] = ["number", "string", "string", "number"];
const IN_GROW: [f32; 4] = [1., 1.4, 1.35, 0.75];
const IN_MIN: [f32; 4] = [106., 148., 143., 80.];
const OUT_LABEL: [&str; 2] = ["Decision", "Next step"];
const OUT_GROW: [f32; 2] = [1., 1.2];
const OUT_MIN: [f32; 2] = [92., 110.];
const PIXEL_DELAY: [f32; 9] = [0., 120., 240., 120., 240., 360., 240., 360., 480.];

#[derive(Clone, Copy, PartialEq, Eq)]
enum Tone { Ok, Warn, Bad }

#[derive(Clone, Copy, PartialEq, Eq)]
enum Verdict { Yes, No, Unknown }

#[derive(Clone, Copy, PartialEq, Eq)]
enum Kind { Wait, Now, Miss, Skip, Hit }

#[derive(Clone, Copy)]
enum Val { Num(f32), Text(&'static str) }

#[derive(Clone, Copy)]
struct Piece { text: &'static str, tone: Option<Tone>, logo: Option<Logo> }

struct Rule { when: [&'static str; 4], decision: Piece, route: Piece, note: &'static str }

struct Person {
    name: &'static str, source: &'static str, logo: Logo, detail: &'static str,
    amount: i32, tier: &'static str, reason: &'static str, days: i32,
}

const APPROVE: Piece = Piece { text: "Approve", tone: Some(Tone::Ok), logo: None };
const REVIEW: Piece = Piece { text: "Review", tone: Some(Tone::Warn), logo: None };
const REJECT: Piece = Piece { text: "Reject", tone: Some(Tone::Bad), logo: None };
const REFUND: Piece = Piece { text: "Refund", tone: None, logo: Some(Logo::Stripe) };
const REPLY: Piece = Piece { text: "Reply", tone: None, logo: Some(Logo::Gmail) };

const RULES: [Rule; 7] = [
    Rule { when: ["> 500", "-", "-", "-"], decision: REVIEW, route: Piece { text: "#refunds", tone: None, logo: Some(Logo::Slack) }, note: "Large refunds need a manager" },
    Rule { when: ["<= 50", "-", "-", "<= 30"], decision: APPROVE, route: REFUND, note: "Small and recent" },
    Rule { when: ["[50..500]", "\"Gold\", \"Platinum\"", "-", "<= 60"], decision: APPROVE, route: REFUND, note: "Loyal customers" },
    Rule { when: ["-", "-", "\"Damaged\", \"Lost\"", "<= 30"], decision: APPROVE, route: REFUND, note: "Ask for a photo if damaged" },
    Rule { when: ["-", "-", "\"Changed mind\"", "> 14"], decision: REJECT, route: REPLY, note: "Outside the 14-day window" },
    Rule { when: ["-", "-", "-", "> 60"], decision: REJECT, route: REPLY, note: "Too late for a refund" },
    Rule { when: ["-", "-", "-", "-"], decision: REVIEW, route: Piece { text: "Ticket", tone: None, logo: Some(Logo::Linear) }, note: "Anything else" },
];

const PEOPLE: [Person; 4] = [
    Person { name: "Lena Hoffmann", source: "Intercom", logo: Logo::Intercom, detail: "Order #4821", amount: 240, tier: "Gold", reason: "Damaged", days: 12 },
    Person { name: "Noah Bennett", source: "Gmail", logo: Logo::Gmail, detail: "Order #4790", amount: 820, tier: "Silver", reason: "Lost", days: 5 },
    Person { name: "Sofia Marín", source: "Intercom", logo: Logo::Intercom, detail: "Order #4655", amount: 120, tier: "Basic", reason: "Changed mind", days: 20 },
    Person { name: "Theo Laurent", source: "Slack", logo: Logo::Slack, detail: "Order #4702", amount: 300, tier: "Silver", reason: "Wrong size", days: 9 },
];

struct Readout { matrix: [[Verdict; 4]; 7], stop: usize, done_at: f32, row: i32, cell: i32, done: bool }

#[derive(Clone, Copy)]
struct Spec {
    pad: f32, head: f32, head_pt: f32, head_pl: f32, head_pr: f32,
    req_mt: f32, req_h: f32, req_mx: f32, frame_mt: f32, frame_mx: f32, frame_r: f32, foot_mt: f32,
    radius: f32, font: f32,
}

#[derive(Clone, Copy)]
struct Skin {
    clean: bool, card: Hsla, strong: Hsla, ink: Hsla, text: Hsla, muted: Hsla, faint: Hsla,
    line: Hsla, rule: Hsla, fill: Hsla, hover: Hsla, tag: Hsla, blue: Hsla, blue_fg: Hsla, blue_bg: Hsla,
    ok: Hsla, ok_bg: Hsla, warn: Hsla, warn_bg: Hsla, bad: Hsla, bad_bg: Hsla, tray: Hsla, head_bg: Hsla,
    live_ring: Hsla, live_chip: Hsla, sweep: Hsla, white: Hsla,
}

pub(super) struct DecisionTableState {
    pub(super) auto: bool,
    clock: f32,
    index: usize,
    open: Option<usize>,
    hover_row: Option<usize>,
    hover_face: Option<usize>,
    playing: bool,
    epoch: u32,
}

impl DecisionTableState {
    pub(super) fn new() -> Self {
        Self { auto: true, clock: 0., index: 0, open: None, hover_row: None, hover_face: None, playing: false, epoch: 0 }
    }

    pub(super) fn tick(&mut self) {
        if !self.auto && !self.playing { return; }
        self.clock += 50.;
        let end = walk(self.index, 0.).done_at;
        if self.auto {
            if self.clock >= end + HOLD {
                self.clock = 0.;
                self.index = (self.index + 1) % PEOPLE.len();
                self.open = None;
                self.epoch = self.epoch.wrapping_add(1);
            }
        } else if self.clock >= end {
            self.clock = end;
            self.playing = false;
        }
    }

    fn choose(&mut self, index: usize) {
        self.auto = false;
        self.open = None;
        if self.index != index {
            self.index = index;
            self.clock = 0.;
            self.playing = true;
            self.epoch = self.epoch.wrapping_add(1);
        } else if self.clock < walk(index, 0.).done_at {
            self.playing = true;
        }
    }

    fn open_row(&mut self, row: usize) {
        self.auto = false;
        self.playing = false;
        self.open = if self.open == Some(row) { None } else { Some(row) };
    }

    fn dismiss(&mut self) {
        if self.open.take().is_some() {
            self.auto = false;
            self.playing = false;
        }
    }
}

pub(super) fn decision_table_view(state: &DecisionTableState, look: Look, cx: &mut Context<Gallery>) -> AnyElement {
    let sk = skin(look == Look::Clean);
    let spec = spec_for(sk.clean);
    let read = walk(state.index, state.clock);
    let mut card = div().id("decision-table").relative().w(px(CARD_W)).flex_shrink_0().rounded(px(spec.radius))
        .bg(if sk.clean { sk.card } else { sk.tray }).text_size(px(spec.font)).line_height(px(20.)).text_color(sk.text).font_features(nums())
        .on_mouse_down(MouseButton::Left, cx.listener(|g, _, _, cx| { g.decision_table.dismiss(); cx.notify(); }));
    card = if sk.clean { card.shadow(card_shadow()) } else { card.p(px(spec.pad)) };
    card = card.child(head(&read, state.epoch, &spec, &sk)).child(request(state, &read, &spec, &sk)).child(frame(state, &read, &spec, &sk, cx)).child(foot(state, &read, &spec, &sk, cx));
    if state.open.is_some() { card = card.child(popup(state, &read, &spec, &sk)); }
    card.into_any_element()
}

fn head(read: &Readout, epoch: u32, spec: &Spec, sk: &Skin) -> Div {
    let letter = div().size(px(18.)).flex().items_center().justify_center().text_size(px(11.)).font_weight(FontWeight::SEMIBOLD).child("F");
    let letter = if sk.clean { letter.rounded(px(5.)).bg(sk.strong).text_color(sk.card) } else { letter.rounded_full().bg(sk.blue_fg).text_color(sk.white) };
    let mut policy = div().h(px(if sk.clean { 24. } else { 26. })).pl(px(if sk.clean { 3. } else { 4. })).pr(px(8.)).flex().flex_shrink_0().items_center().gap(px(6.)).text_size(px(12.)).text_color(sk.text).shadow(lift()).child(letter).child("First");
    policy = if sk.clean { policy.rounded(px(7.)) } else { policy.rounded_full().bg(sk.card).font_weight(FontWeight::MEDIUM) };
    let ver = div().h(px(20.)).px(px(6.)).flex_shrink_0().flex().items_center().text_size(px(11.5)).line_height(px(20.)).text_color(sk.text).child("v3");
    let ver = if sk.clean { ver.rounded(px(5.)).bg(sk.tag) } else { ver.rounded_full().bg(sk.card).shadow(lift()).font_weight(FontWeight::MEDIUM) };
    div().h(px(spec.head)).pt(px(spec.head_pt)).pl(px(spec.head_pl)).pr(px(spec.head_pr)).flex().items_center().gap(px(8.)).min_w_0()
        .child(pixels(epoch, !read.done, sk.blue))
        .child(div().min_w_0().flex_shrink(1.).overflow_hidden().text_ellipsis().whitespace_nowrap().font_weight(head_w(sk.clean)).text_color(sk.strong).child("Refund approval"))
        .child(ver)
        .child(div().ml_auto().flex_shrink_0().text_size(px(12.)).text_color(sk.muted).whitespace_nowrap().child(format!("{} rules", RULES.len())))
        .child(policy)
}

fn request(state: &DecisionTableState, read: &Readout, spec: &Spec, sk: &Skin) -> Div {
    let person = &PEOPLE[state.index];
    let who = rise(
        div().flex().flex_shrink(1.).items_center().gap(px(10.)).min_w_0().child(avatar(person.name, false, false, sk)).child(who_text(person, sk)),
        format!("dt-who-{}", state.epoch), 0,
    );
    let mut vals = div().flex().flex_1().flex_wrap().justify_end().gap(px(6.)).min_w_0();
    for col in 0..4 { vals = vals.child(value_chip(col, person, read, sk)); }
    let vals = rise(vals, format!("dt-vals-{}", state.epoch), 80);
    let bar = div().mt(px(spec.req_mt)).mx(px(spec.req_mx)).h(px(spec.req_h)).flex().items_center().flex_wrap().gap_x(px(16.)).gap_y(px(10.)).child(who).child(vals);
    if sk.clean {
        bar.px(px(12.)).py(px(10.)).rounded(px(12.)).bg(sk.fill).shadow(vec![BoxShadow::new(px(0.), px(0.), sk.line).spread_radius(px(0.5)).inset()])
    } else {
        bar.pt(px(4.)).pb(px(8.)).px(px(10.))
    }
}

fn who_text(person: &Person, sk: &Skin) -> Div {
    div().flex().flex_col().min_w_0().line_height(px(16.))
        .child(div().overflow_hidden().text_ellipsis().whitespace_nowrap().font_weight(head_w(sk.clean)).text_color(sk.strong).child(person.name))
        .child(div().flex().items_center().gap(px(8.)).min_w_0().text_size(px(12.)).text_color(sk.muted)
            .child(div().flex().flex_shrink_0().items_center().gap(px(5.)).child(marks::logo(person.logo, 13.)).child(person.source))
            .child(div().overflow_hidden().text_ellipsis().whitespace_nowrap().child(person.detail)))
}

fn value_chip(col: usize, person: &Person, read: &Readout, sk: &Skin) -> Div {
    let live = !read.done && read.cell == col as i32;
    let mut chip = div().h(px(26.)).px(px(9.)).flex().items_center().gap(px(6.)).text_size(px(12.)).line_height(px(26.)).whitespace_nowrap().bg(if live { sk.blue_bg } else { sk.card });
    chip = if sk.clean { chip.rounded(px(7.)) } else { chip.rounded_full() };
    chip = if live { chip.shadow(vec![BoxShadow::new(px(0.), px(0.), sk.live_chip).spread_radius(px(1.))]) } else { chip.shadow(lift()) };
    chip.child(div().flex_shrink_0().text_color(sk.muted).child(IN_LABEL[col]))
        .child(div().font_weight(head_w(sk.clean)).text_color(sk.strong).font_features(nums()).child(value_text(person, col)))
}

fn frame(state: &DecisionTableState, read: &Readout, spec: &Spec, sk: &Skin, cx: &mut Context<Gallery>) -> Div {
    let mut body = div().w_full().flex().flex_col().child(header(read, state.epoch, sk));
    for row in 0..RULES.len() { body = body.child(rule_row(state, read, row, sk, cx)); }
    div().mt(px(spec.frame_mt)).mx(px(spec.frame_mx)).rounded(px(spec.frame_r)).bg(sk.card).shadow(lift()).overflow_hidden().child(body)
}

fn header(read: &Readout, epoch: u32, sk: &Skin) -> Div {
    let corner = div().w(px(34.)).flex_shrink_0().flex().items_center().justify_center().text_size(px(11.5))
        .font_weight(if sk.clean { FontWeight::MEDIUM } else { FontWeight::BOLD }).text_color(if sk.clean { sk.muted } else { sk.blue_fg }).child("F");
    let mut row = div().h(px(COL_H)).w_full().flex().items_stretch().bg(sk.head_bg).border_b(px(0.5)).border_color(sk.line).child(corner);
    for col in 0..4 {
        let live = !read.done && read.cell == col as i32;
        let mut cell = slot(IN_GROW[col], IN_MIN[col], Side::Open, true, sk).child(head_label(IN_LABEL[col], live, sk)).child(div().text_size(px(11.)).text_color(sk.muted).child(IN_KIND[col]));
        if live { cell = cell.child(underline(epoch, col, sk.blue)); }
        row = row.child(cell);
    }
    for col in 0..2 {
        row = row.child(slot(OUT_GROW[col], OUT_MIN[col], if col == 0 { Side::Rule } else { Side::Open }, true, sk).child(head_label(OUT_LABEL[col], false, sk)));
    }
    row.child(slot(1.1, 120., Side::Line, true, sk).child(head_label(if sk.clean { "Note" } else { "NOTE" }, false, sk)))
}

fn head_label(text: &str, live: bool, sk: &Skin) -> Div {
    let shown = if sk.clean || text == "NOTE" || text == "Note" { text.to_string() } else { text.to_uppercase() };
    div().max_w_full().overflow_hidden().text_ellipsis().whitespace_nowrap().text_size(px(if sk.clean { 12.5 } else { 12. }))
        .font_weight(head_w(sk.clean)).text_color(if live { sk.blue_fg } else { sk.strong }).child(shown)
}

fn rule_row(state: &DecisionTableState, read: &Readout, row: usize, sk: &Skin, cx: &mut Context<Gallery>) -> AnyElement {
    let kind = kind_of(read, row);
    let dim = kind == Kind::Miss;
    let mut line = div().id(format!("dt-row-{row}")).relative().h(px(ROW_H)).w_full().flex().items_stretch().overflow_hidden().cursor_pointer()
        .on_hover(cx.listener(move |g, on: &bool, _, cx| {
            let next = if *on { Some(row) } else if g.decision_table.hover_row == Some(row) { None } else { g.decision_table.hover_row };
            if g.decision_table.hover_row != next { g.decision_table.hover_row = next; cx.notify(); }
        }))
        .on_mouse_down(MouseButton::Left, cx.listener(move |g, _, _, cx| {
            g.decision_table.open_row(row);
            cx.stop_propagation();
            cx.notify();
        }));
    if row > 0 { line = line.border_t(px(0.5)).border_color(sk.line); }
    if kind == Kind::Skip { line = line.opacity(0.4); }
    if let Some(bg) = row_bg(kind, state.hover_row == Some(row), state.open == Some(row), sk) { line = line.bg(bg); }
    if !sk.clean && (kind == Kind::Now || kind == Kind::Hit) {
        let color = if kind == Kind::Hit { sk.ok } else { sk.blue };
        line = line.rounded(px(10.)).shadow(vec![BoxShadow::new(px(0.), px(0.), color).spread_radius(px(1.5)).inset()]);
    }
    if sk.clean && (kind == Kind::Now || kind == Kind::Hit) {
        line = line.child(div().absolute().top(px(6.)).left(px(0.)).w(px(2.)).h(px(32.)).rounded(px(2.)).bg(if kind == Kind::Hit { sk.ok } else { sk.blue }));
    }
    line = line.child(div().w(px(34.)).h_full().flex_shrink_0().flex().items_center().justify_center().text_size(px(12.))
        .font_weight(if kind == Kind::Hit { FontWeight::SEMIBOLD } else { FontWeight::NORMAL })
        .text_color(if kind == Kind::Hit { sk.ok } else { sk.muted }).child(format!("{}", row + 1)));
    let visible = shown(read, row);
    for col in 0..4 {
        let verdict = if (col as i32) < visible { Some(read.matrix[row][col]) } else { None };
        let mut cell = slot(IN_GROW[col], IN_MIN[col], Side::Open, false, sk).opacity(if dim { 0.55 } else { 1. });
        cell = cell.child(condition(RULES[row].when[col], verdict == Some(Verdict::No), sk));
        if let Some(verdict) = verdict { cell = cell.child(bubble(verdict, sk, Some(format!("dt-res-{}-{row}-{col}", state.epoch)))); }
        if kind == Kind::Now && read.cell == col as i32 { cell = cell.child(live_ring(state.epoch, row, col, sk.live_ring)); }
        line = line.child(cell);
    }
    for col in 0..2 {
        let piece = if col == 0 { RULES[row].decision } else { RULES[row].route };
        let key = format!("dt-out-{}-{row}-{col}", state.epoch);
        line = line.child(slot(OUT_GROW[col], OUT_MIN[col], if col == 0 { Side::Rule } else { Side::Open }, false, sk).opacity(if dim { 0.55 } else { 1. }).child(badge(piece, sk, kind == Kind::Hit, &key)));
    }
    line = line.child(slot(1.1, 120., Side::Line, false, sk).opacity(if dim { 0.55 } else { 1. })
        .child(div().text_size(px(12.)).line_height(px(16.)).max_h(px(32.)).text_color(sk.muted).overflow_hidden().child(RULES[row].note)));
    if kind == Kind::Hit { line = line.child(sweep(state.epoch, row, sk.sweep)); }
    line.into_any_element()
}

fn foot(state: &DecisionTableState, read: &Readout, spec: &Spec, sk: &Skin, cx: &mut Context<Gallery>) -> Div {
    let bar = div().mt(px(spec.foot_mt)).flex().items_center().justify_between().flex_wrap().gap_x(px(12.)).gap_y(px(8.))
        .child(div().flex_1().min_w_0().child(result_line(state, read, sk))).child(history(state, sk, cx));
    if sk.clean { bar.min_h(px(56.)).pt(px(8.)).pb(px(8.)).pl(px(18.)).pr(px(14.)).border_t(px(0.5)).border_color(sk.line) } else { bar.pt(px(8.)).pb(px(4.)).pl(px(12.)).pr(px(6.)) }
}

fn result_line(state: &DecisionTableState, read: &Readout, sk: &Skin) -> AnyElement {
    if !read.done {
        return quiet(sk, &format!("Checking rule {} of {}…", (read.row + 1).max(1), RULES.len())).into_any_element();
    }
    let rule = &RULES[read.stop];
    rise(
        div().flex().items_center().flex_wrap().gap(px(8.)).min_w_0()
            .child(quiet(sk, &format!("Rule {}", read.stop + 1)))
            .child(div().text_color(sk.faint).child("→"))
            .child(badge(rule.decision, sk, false, ""))
            .child(badge(rule.route, sk, false, "")),
        format!("dt-decided-{}", state.epoch), 0,
    )
}

fn history(state: &DecisionTableState, sk: &Skin, cx: &mut Context<Gallery>) -> Div {
    let mut row = div().flex().flex_shrink_0().items_center().gap(px(6.)).child(quiet(sk, "Recent"));
    for i in 0..PEOPLE.len() {
        let hot = i == state.index || state.hover_face == Some(i);
        row = row.child(div().id(format!("dt-face-{i}")).opacity(if hot { 1. } else { 0.55 }).cursor_pointer()
            .on_hover(cx.listener(move |g, over: &bool, _, cx| {
                let next = if *over { Some(i) } else if g.decision_table.hover_face == Some(i) { None } else { g.decision_table.hover_face };
                if g.decision_table.hover_face != next { g.decision_table.hover_face = next; cx.notify(); }
            }))
            .on_mouse_down(MouseButton::Left, cx.listener(move |g, _, _, cx| {
                g.decision_table.choose(i);
                cx.stop_propagation();
                cx.notify();
            }))
            .child(avatar(PEOPLE[i].name, true, i == state.index, sk)));
    }
    row
}

fn popup(state: &DecisionTableState, read: &Readout, spec: &Spec, sk: &Skin) -> AnyElement {
    let row = state.open.unwrap_or(0);
    let matched = read.matrix[row].iter().all(|cell| *cell == Verdict::Yes);
    let top = spec.pad + spec.head + spec.req_mt + spec.req_h + spec.frame_mt + COL_H + (row as f32 + 1.) * ROW_H + 6.;
    let left = (spec.pad + spec.frame_mx + 40.).max(8.);
    let person = &PEOPLE[state.index];
    let mut why = div().px(px(10.)).py(px(4.)).rounded(px(8.)).bg(sk.fill).shadow(vec![BoxShadow::new(px(0.), px(0.), sk.line).spread_radius(px(0.5)).inset()]).flex().flex_col();
    for col in 0..4 { why = why.child(why_line(col, row, person, read.matrix[row][col], sk)); }
    let mut tag = div().h(px(20.)).px(px(7.)).flex().items_center().text_size(px(11.5)).font_weight(FontWeight::MEDIUM).line_height(px(20.));
    tag = if sk.clean { tag.rounded(px(5.)) } else { tag.rounded_full() };
    tag = if matched { tag.bg(sk.ok_bg).text_color(sk.ok).child("Matches") } else { tag.bg(sk.tag).text_color(sk.text).child("Doesn't match") };
    let card = div().absolute().left(px(left)).top(px(top - 4.)).w(px(330.)).opacity(0.).p(px(12.)).rounded(px(12.)).bg(sk.card).shadow(pop_shadow()).flex().flex_col().gap(px(8.))
        .child(div().flex().items_center().justify_between().gap(px(8.)).child(div().font_weight(FontWeight::MEDIUM).text_color(sk.strong).child(format!("Rule {}", row + 1))).child(tag))
        .child(why)
        .child(div().text_size(px(12.)).line_height(px(18.)).text_color(sk.text).child(RULES[row].note));
    card.with_animation(format!("dt-pop-{}-{row}", state.epoch), Animation::new(Duration::from_millis(180)).with_easing(ease_ui), move |el, t| {
        el.opacity(t).top(px(top - 4. * (1. - t))).w(px(330. + 10. * t))
    }).into_any_element()
}

fn why_line(col: usize, row: usize, person: &Person, verdict: Verdict, sk: &Skin) -> Div {
    let raw = RULES[row].when[col].trim();
    let any = raw.is_empty() || raw == "-";
    let value = div().flex().flex_shrink_0().items_center().max_w(relative(0.58)).overflow_hidden()
        .child(div().font_weight(FontWeight::MEDIUM).text_color(sk.strong).overflow_hidden().text_ellipsis().whitespace_nowrap().child(value_text(person, col)))
        .child(div().flex_shrink_0().text_color(sk.muted).child(if any { " –" } else { " in" }));
    let test = if any { div().text_color(sk.faint).child("any").into_any_element() } else { condition(raw, false, sk) };
    div().min_h(px(28.)).flex().items_center().gap(px(10.)).text_size(px(12.)).min_w_0()
        .child(div().w(px(92.)).flex_shrink_0().overflow_hidden().text_ellipsis().whitespace_nowrap().text_color(sk.muted).child(IN_LABEL[col]))
        .child(div().flex_1().min_w_0().flex().items_center().gap(px(8.)).child(value).child(test))
        .child(bubble(verdict, sk, None))
}

fn avatar(name: &str, small: bool, on: bool, sk: &Skin) -> Div {
    let letter = name.chars().next().unwrap_or('?').to_ascii_uppercase();
    let face = div().size(px(if small { 22. } else { 32. })).rounded_full().flex_shrink_0().flex().items_center().justify_center().overflow_hidden()
        .bg(sk.tag).text_size(px(if small { 10. } else { 13. })).font_weight(FontWeight::MEDIUM).text_color(sk.text).child(letter.to_string());
    if on {
        face.shadow(vec![BoxShadow::new(px(0.), px(0.), sk.card).spread_radius(px(1.5)), BoxShadow::new(px(0.), px(0.), sk.blue).spread_radius(px(3.))])
    } else {
        face.shadow(vec![BoxShadow::new(px(0.), px(0.), hue(0x00000014)).spread_radius(px(0.5))])
    }
}

fn condition(raw: &str, faded: bool, sk: &Skin) -> AnyElement {
    let text = raw.trim();
    let body = if text.is_empty() || text == "-" {
        div().text_color(sk.faint).child("–").into_any_element()
    } else {
        let parts = split_csv(text);
        if parts.len() > 1 && parts.iter().all(|part| is_quoted(part)) {
            let mut chips = div().flex().flex_wrap().gap(px(3.)).min_w_0();
            for part in &parts { chips = chips.child(chip(unquote(part), sk)); }
            chips.into_any_element()
        } else if is_quoted(text) {
            chip(unquote(text), sk).into_any_element()
        } else {
            div().min_w_0().overflow_hidden().text_ellipsis().whitespace_nowrap().text_color(sk.ink).font_features(nums()).child(symbols(text)).into_any_element()
        }
    };
    div().min_w_0().overflow_hidden().opacity(if faded { 0.5 } else { 1. }).child(body).into_any_element()
}

fn chip(text: &str, sk: &Skin) -> Div {
    let el = div().px(px(5.)).bg(sk.tag).text_size(px(11.5)).line_height(px(20.)).text_color(sk.ink).overflow_hidden().whitespace_nowrap().child(text.to_string());
    if sk.clean { el.rounded(px(5.)) } else { el.rounded_full() }
}

fn badge(piece: Piece, sk: &Skin, pop: bool, key: &str) -> AnyElement {
    let mut el = div().h(px(24.)).max_w_full().flex().items_center().gap(px(6.)).flex_shrink_0().overflow_hidden().text_size(px(12.)).whitespace_nowrap();
    if let Some(tone) = piece.tone {
        let (fg, bg) = tone_colors(sk, tone);
        el = el.px(px(8.)).bg(bg).text_color(fg).font_weight(if sk.clean { FontWeight::MEDIUM } else { FontWeight::SEMIBOLD });
        el = if sk.clean { el.rounded(px(6.)) } else { el.rounded_full() };
    } else {
        el = el.pl(px(3.)).pr(px(8.)).text_color(sk.ink).font_weight(if sk.clean { FontWeight::NORMAL } else { FontWeight::MEDIUM });
        el = if sk.clean { el.rounded(px(6.)) } else { el.rounded_full() };
    }
    if let Some(logo) = piece.logo {
        el = el.child(div().size(px(20.)).rounded(px(6.)).flex_shrink_0().flex().items_center().justify_center().bg(sk.white).shadow(logo_shadow()).child(marks::logo(logo, 12.)));
    }
    el = el.child(div().min_w_0().overflow_hidden().text_ellipsis().whitespace_nowrap().child(piece.text));
    if pop {
        let radius = if sk.clean { 6. } else { 999. };
        el.opacity(0.).with_animations(key.to_string(), vec![Animation::new(Duration::from_millis(160)), Animation::new(Duration::from_millis(420)).with_easing(ease_ui)], move |el, ix, t| {
            let u = if ix == 0 { 0. } else { t };
            let s = 0.6 + 0.4 * u;
            el.opacity(u).h(px(24. * s)).text_size(px(12. * s)).rounded(px((radius * s).max(1.)))
        }).into_any_element()
    } else {
        el.into_any_element()
    }
}

fn bubble(verdict: Verdict, sk: &Skin, key: Option<String>) -> AnyElement {
    let (bg, fg) = match verdict {
        Verdict::Yes => (sk.ok_bg, sk.ok),
        Verdict::No => (sk.bad_bg, sk.bad),
        Verdict::Unknown => (sk.warn_bg, sk.warn),
    };
    let icon = match verdict {
        Verdict::Yes => marks::check_icon(fg, 10.),
        Verdict::No => marks::cross_icon(fg, 9.),
        Verdict::Unknown => div().text_size(px(10.)).font_weight(FontWeight::SEMIBOLD).text_color(fg).child("?").into_any_element(),
    };
    let el = div().ml(px(2.)).flex_shrink_0().size(px(16.)).rounded_full().overflow_hidden().flex().items_center().justify_center().bg(bg).child(icon);
    if let Some(key) = key {
        el.opacity(0.).with_animation(key, Animation::new(Duration::from_millis(260)).with_easing(ease_ui), |el, t| {
            el.opacity(t).size(px(16. * (0.6 + 0.4 * t)))
        }).into_any_element()
    } else {
        el.into_any_element()
    }
}

fn pixels(epoch: u32, busy: bool, color: Hsla) -> AnyElement {
    let bits = mark_bits("refunds");
    let mut grid = div().relative().flex_shrink_0().size(px(16.));
    for i in 0..9 {
        let on = bits[i] == 1;
        if !on && !busy { continue; }
        let dot = div().absolute().left(px(2. + (i % 3) as f32 * 4.5)).top(px(2. + (i / 3) as f32 * 4.5)).size(px(3.)).rounded(px(0.75)).bg(color);
        let drawn = if busy && on {
            let delay = PIXEL_DELAY[i];
            dot.with_animation(format!("dt-px-{epoch}-{i}"), Animation::new(Duration::from_millis(1200)).repeat(), move |el, t| el.opacity(pixel_wave(t, delay))).into_any_element()
        } else if busy {
            dot.opacity(0.16).into_any_element()
        } else {
            dot.into_any_element()
        };
        grid = grid.child(drawn);
    }
    grid.into_any_element()
}

fn underline(epoch: u32, col: usize, color: Hsla) -> AnyElement {
    div().absolute().bottom(px(-0.5)).h(px(2.)).rounded(px(2.)).bg(color).opacity(0.)
        .with_animation(format!("dt-line-{epoch}-{col}"), Animation::new(Duration::from_millis(260)).with_easing(ease_ui), |el, t| el.left(px(28. - 18. * t)).right(px(28. - 18. * t)).opacity(t))
        .into_any_element()
}

fn live_ring(epoch: u32, row: usize, col: usize, color: Hsla) -> AnyElement {
    div().absolute().top(px(4.)).bottom(px(4.)).left(px(3.)).right(px(3.)).rounded(px(7.)).shadow(vec![BoxShadow::new(px(0.), px(0.), color).spread_radius(px(1.))]).opacity(0.)
        .with_animation(format!("dt-ring-{epoch}-{row}-{col}"), Animation::new(Duration::from_millis(160)).with_easing(ease_css), |el, t| el.opacity(t))
        .into_any_element()
}

fn sweep(epoch: u32, row: usize, color: Hsla) -> AnyElement {
    div().absolute().top(px(0.)).h(px(ROW_H)).w(px(280.)).bg(color)
        .with_animation(format!("dt-sweep-{epoch}-{row}"), Animation::new(Duration::from_millis(900)).with_easing(ease_ui), |el, t| el.left(px(-280. + t * (CARD_W + 280.))))
        .into_any_element()
}

fn rise(el: Div, id: String, delay: u64) -> AnyElement {
    let el = el.relative().opacity(0.);
    if delay == 0 {
        el.with_animation(id, Animation::new(Duration::from_millis(360)).with_easing(ease_ui), |el, t| el.opacity(t).top(px(-4. * (1. - t)))).into_any_element()
    } else {
        el.with_animations(id, vec![Animation::new(Duration::from_millis(delay)), Animation::new(Duration::from_millis(360)).with_easing(ease_ui)], |el, ix, t| {
            let u = if ix == 0 { 0. } else { t };
            el.opacity(u).top(px(-4. * (1. - u)))
        }).into_any_element()
    }
}

fn quiet(sk: &Skin, text: &str) -> Div {
    div().text_size(px(12.5)).text_color(sk.muted).whitespace_nowrap().font_features(nums()).child(text.to_string())
}

#[derive(Clone, Copy)]
enum Side { Open, Rule, Line }

fn slot(grow: f32, min: f32, side: Side, head: bool, sk: &Skin) -> Div {
    let mut el = div().flex_grow(grow).flex_shrink(1.).min_w(px(min)).h_full().relative().px(px(10.)).py(px(6.)).overflow_hidden();
    el = if head { el.flex().flex_col().items_start().justify_center().line_height(px(16.)) } else { el.flex().items_center().gap(px(6.)) };
    match side {
        Side::Rule => el.border_l(px(0.5)).border_color(sk.rule),
        Side::Line => el.border_l(px(0.5)).border_color(sk.line),
        Side::Open => el,
    }
}

fn row_bg(kind: Kind, hot: bool, open: bool, sk: &Skin) -> Option<Hsla> {
    if hot { return Some(sk.hover); }
    if open && kind != Kind::Now && kind != Kind::Hit { return Some(sk.hover); }
    match kind { Kind::Now => Some(sk.blue_bg), Kind::Hit => Some(sk.ok_bg), _ => None }
}

fn tone_colors(sk: &Skin, tone: Tone) -> (Hsla, Hsla) {
    let (fg, bg) = match tone { Tone::Ok => (sk.ok, sk.ok_bg), Tone::Warn => (sk.warn, sk.warn_bg), Tone::Bad => (sk.bad, sk.bad_bg) };
    if sk.clean { (fg, bg) } else { (sk.white, fg) }
}

fn head_w(clean: bool) -> FontWeight { if clean { FontWeight::MEDIUM } else { FontWeight::SEMIBOLD } }

fn walk(index: usize, clock: f32) -> Readout {
    let matrix = matrix_for(index);
    let stop = matrix.iter().position(|row| row.iter().all(|cell| *cell == Verdict::Yes)).unwrap_or(RULES.len() - 1);
    let step = (PACE * 0.7 / 4.).min(110.);
    let mut time = LEAD;
    let mut row_at = -1i32;
    let mut cell_at = -1i32;
    for row in 0..=stop {
        let mut col = 0i32;
        loop {
            if clock >= time { row_at = row as i32; cell_at = col; }
            let fail = col < 4 && matrix[row][col as usize] != Verdict::Yes;
            time += step;
            if fail {
                if clock >= time { row_at = row as i32; cell_at = 4; }
                break;
            }
            if col >= 4 { break; }
            col += 1;
        }
        time += PACE - step * 4. * 0.5;
    }
    Readout { matrix, stop, done_at: time, row: row_at, cell: cell_at, done: clock >= time }
}

fn shown(read: &Readout, row: usize) -> i32 {
    let cap = read.matrix[row].iter().position(|cell| *cell != Verdict::Yes).map(|i| i as i32 + 1).unwrap_or(4);
    if read.done && row > read.stop { return 0; }
    if read.done || (row as i32) < read.row { return cap; }
    if row as i32 == read.row { read.cell.min(cap) } else { 0 }
}

fn kind_of(read: &Readout, row: usize) -> Kind {
    if read.done {
        if row == read.stop { Kind::Hit } else if row < read.stop { Kind::Miss } else { Kind::Skip }
    } else if read.row >= 0 && (row as i32) < read.row {
        Kind::Miss
    } else if row as i32 == read.row {
        Kind::Now
    } else {
        Kind::Wait
    }
}

fn matrix_for(index: usize) -> [[Verdict; 4]; 7] {
    let person = &PEOPLE[index];
    let values = [Val::Num(person.amount as f32), Val::Text(person.tier), Val::Text(person.reason), Val::Num(person.days as f32)];
    let mut matrix = [[Verdict::Yes; 4]; 7];
    for (row, rule) in RULES.iter().enumerate() {
        for col in 0..4 { matrix[row][col] = holds(rule.when[col], values[col]); }
    }
    matrix
}

fn holds(cond: &str, val: Val) -> Verdict {
    let cond = cond.trim();
    if cond.is_empty() || cond == "-" { return Verdict::Yes; }
    let parts = split_csv(cond);
    if parts.len() > 1 {
        let found: Vec<Verdict> = parts.iter().map(|part| holds(part, val)).collect();
        if found.iter().any(|item| *item == Verdict::Yes) { return Verdict::Yes; }
        if found.iter().all(|item| *item == Verdict::Unknown) { return Verdict::Unknown; }
        return Verdict::No;
    }
    if let Some((lo_in, lo, hi, hi_in)) = range_of(cond) {
        let Val::Num(n) = val else { return Verdict::Unknown };
        let ok = (if lo_in { n >= lo } else { n > lo }) && (if hi_in { n <= hi } else { n < hi });
        return if ok { Verdict::Yes } else { Verdict::No };
    }
    if let Some((op, rhs)) = compare_of(cond) {
        if let Ok(rhs_n) = rhs.parse::<f32>() {
            let Val::Num(n) = val else { return Verdict::Unknown };
            let ok = match op {
                "<" => n < rhs_n, "<=" => n <= rhs_n, ">" => n > rhs_n, ">=" => n >= rhs_n,
                "=" => (n - rhs_n).abs() < 0.0001, _ => (n - rhs_n).abs() >= 0.0001,
            };
            return if ok { Verdict::Yes } else { Verdict::No };
        }
        let Val::Text(text) = val else { return Verdict::Unknown };
        let same = text.eq_ignore_ascii_case(unquote(rhs));
        return match op { "=" => if same { Verdict::Yes } else { Verdict::No }, "!=" => if same { Verdict::No } else { Verdict::Yes }, _ => Verdict::Unknown };
    }
    match val {
        Val::Num(n) => match cond.parse::<f32>() {
            Ok(parsed) if (n - parsed).abs() < 0.0001 => Verdict::Yes,
            Ok(_) => Verdict::No,
            Err(_) => Verdict::Unknown,
        },
        Val::Text(text) => if text.eq_ignore_ascii_case(unquote(cond)) { Verdict::Yes } else { Verdict::No },
    }
}

fn range_of(text: &str) -> Option<(bool, f32, f32, bool)> {
    let bytes = text.as_bytes();
    if bytes.len() < 5 { return None; }
    let lo_in = match bytes[0] { b'[' => true, b'(' => false, _ => return None };
    let hi_in = match bytes[bytes.len() - 1] { b']' => true, b')' => false, _ => return None };
    let mid = text.find("..")?;
    Some((lo_in, text[1..mid].trim().parse().ok()?, text[mid + 2..text.len() - 1].trim().parse().ok()?, hi_in))
}

fn compare_of(text: &str) -> Option<(&'static str, &str)> {
    for op in ["<=", ">=", "!=", "<", ">", "="] {
        if let Some(rest) = text.trim().strip_prefix(op) { return Some((op, rest.trim())); }
    }
    None
}

fn split_csv(text: &str) -> Vec<String> {
    let mut out = Vec::new();
    let mut cur = String::new();
    let mut depth = 0i32;
    let mut quote = false;
    for ch in text.chars() {
        if ch == '"' { quote = !quote; }
        if !quote && (ch == '[' || ch == '(') { depth += 1; }
        if !quote && (ch == ']' || ch == ')') { depth -= 1; }
        if ch == ',' && !quote && depth <= 0 {
            let trimmed = cur.trim();
            if !trimmed.is_empty() { out.push(trimmed.to_string()); }
            cur.clear();
        } else {
            cur.push(ch);
        }
    }
    let trimmed = cur.trim();
    if !trimmed.is_empty() { out.push(trimmed.to_string()); }
    out
}

fn is_quoted(text: &str) -> bool {
    let text = text.trim();
    text.len() >= 2 && text.starts_with('"') && text.ends_with('"')
}

fn unquote(text: &str) -> &str {
    let text = text.trim();
    if is_quoted(text) { &text[1..text.len() - 1] } else { text }
}

fn symbols(text: &str) -> String { text.replace("<=", "≤").replace(">=", "≥").replace("!=", "≠") }

fn value_text(person: &Person, col: usize) -> String {
    match col { 0 => money(person.amount), 1 => person.tier.to_string(), 2 => person.reason.to_string(), _ => days_label(person.days) }
}

fn money(amount: i32) -> String {
    let raw = amount.abs().to_string();
    let mut out = String::new();
    for (i, ch) in raw.chars().enumerate() {
        if i > 0 && (raw.len() - i) % 3 == 0 { out.push(','); }
        out.push(ch);
    }
    if amount < 0 { format!("-${out}") } else { format!("${out}") }
}

fn days_label(days: i32) -> String { if days == 1 { "1 day".to_string() } else { format!("{days} days") } }

fn mark_bits(id: &str) -> [u8; 9] {
    let mut hash: u32 = 0;
    for byte in id.bytes() { hash = hash.wrapping_mul(31).wrapping_add(u32::from(byte)); }
    for step in 0..64u32 {
        let n = (hash >> (step % 26)) & 63;
        let mut cells = [0u8; 9];
        let mut on = 0u8;
        for i in 0..3u32 {
            let low = ((n >> (i * 2)) & 1) as u8;
            let high = ((n >> (i * 2 + 1)) & 1) as u8;
            let at = (i as usize) * 3;
            cells[at] = low;
            cells[at + 1] = high;
            cells[at + 2] = low;
            on += low + high + low;
        }
        if on >= 5 { return cells; }
        hash = hash.wrapping_mul(1_103_515_245).wrapping_add(12_345);
    }
    [1, 0, 1, 0, 1, 0, 1, 0, 1]
}

fn pixel_wave(t: f32, delay: f32) -> f32 {
    let phase = (t - delay / 1200.).rem_euclid(1.);
    let (from, to, u) = if phase < 0.5 { (1., 0.2, ease_io(phase * 2.)) } else { (0.2, 1., ease_io((phase - 0.5) * 2.)) };
    from + (to - from) * u
}

fn spec_for(clean: bool) -> Spec {
    if clean {
        Spec { pad: 0., head: 38., head_pt: 14., head_pl: 18., head_pr: 16., req_mt: 12., req_h: 64., req_mx: 14., frame_mt: 12., frame_mx: 14., frame_r: 12., foot_mt: 12., radius: 16., font: 13. }
    } else {
        Spec { pad: 4., head: 36., head_pt: 10., head_pl: 14., head_pr: 10., req_mt: 10., req_h: 44., req_mx: 4., frame_mt: 6., frame_mx: 0., frame_r: 16., foot_mt: 4., radius: 20., font: 13.5 }
    }
}

fn skin(clean: bool) -> Skin {
    Skin {
        clean, card: hue(0xffffffff), strong: hue(0x000000ff), ink: hue(0x000000e0), text: hue(0x0000009c), muted: hue(0x00000073), faint: hue(0x00000047),
        line: hue(0x00000012), rule: hue(0x00000029), fill: hue(0x00000006), hover: hue(0x00000009), tag: hue(0x0000000d), blue: hue(0x0060e2c7), blue_fg: hue(0x0060e2ff), blue_bg: hue(0x0060e212),
        ok: hue(0x377450ff), ok_bg: hue(0x5fc88a29), warn: hue(0x906d00ff), warn_bg: hue(0xe8b00029), bad: hue(0xbc3b3fff), bad_bg: hue(0xe5484d1c), tray: hue(0xf0f0f2ff),
        head_bg: hue(if clean { 0xffffffff } else { 0x00000008 }), live_ring: hue(0x0060e26d), live_chip: hue(0x0060e25a), sweep: hue(0x5fc88a4d), white: hue(0xffffffff),
    }
}

fn hue(color: u32) -> Hsla { rgba(color).into() }
fn nums() -> FontFeatures { FontFeatures(Arc::new(vec![("tnum".into(), 1)])) }
fn hair(color: u32, spread: f32) -> BoxShadow { BoxShadow::new(px(0.), px(0.), hue(color)).spread_radius(px(spread)) }
fn shade(y: f32, blur: f32, spread: f32, color: u32) -> BoxShadow { BoxShadow::new(px(0.), px(y), hue(color)).blur_radius(px(blur)).spread_radius(px(spread)) }
fn lift() -> Vec<BoxShadow> { vec![hair(0x0000000f, 0.5), shade(1., 1., -1., 0x0000001a), shade(1., 2., 0., 0x0000000d)] }
fn card_shadow() -> Vec<BoxShadow> { vec![hair(0x0000000f, 0.5), shade(1., 2., -1., 0x0000000f), shade(6., 20., -6., 0x00000014)] }
fn pop_shadow() -> Vec<BoxShadow> { vec![hair(0x00000014, 0.5), shade(2., 6., -1., 0x0000000f), shade(14., 32., -8., 0x0000002e)] }
fn logo_shadow() -> Vec<BoxShadow> { vec![hair(0x00000014, 0.5), shade(1., 2., 0., 0x0000000f)] }

fn bezier(x: f32, x1: f32, y1: f32, x2: f32, y2: f32) -> f32 {
    let x = x.clamp(0., 1.);
    let mut t = x;
    for _ in 0..6 {
        let u = 1. - t;
        let xt = 3. * u * u * t * x1 + 3. * u * t * t * x2 + t * t * t;
        let dx = 3. * u * u * x1 + 6. * u * t * (x2 - x1) + 3. * t * t * (1. - x2);
        if dx.abs() < 1e-4 { break; }
        t = (t - (xt - x) / dx).clamp(0., 1.);
    }
    let u = 1. - t;
    3. * u * u * t * y1 + 3. * u * t * t * y2 + t * t * t
}

fn ease_ui(t: f32) -> f32 { bezier(t, 0.32, 0.72, 0.24, 1.) }
fn ease_io(t: f32) -> f32 { bezier(t, 0.42, 0., 0.58, 1.) }
fn ease_css(t: f32) -> f32 { bezier(t, 0.25, 0.1, 0.25, 1.) }
