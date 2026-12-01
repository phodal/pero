//! A controlled presentation for a decision and its available answers.

use std::{
    rc::Rc,
    sync::Arc,
    time::{Duration, Instant},
};

use gpui_kit::prelude::*;
use gpui_kit::*;

use crate::{components::TextChip, look::Look};

#[derive(Clone, Copy, PartialEq, Eq)]
pub(crate) enum DecisionKind {
    Choice,
    Pick,
    Approval,
}

#[derive(Clone, Copy)]
pub(crate) struct DecisionBlock {
    pub x: f32,
    pub y: f32,
    pub w: f32,
    pub h: f32,
    pub r: f32,
    pub tone: u8,
}

#[derive(Clone)]
pub(crate) struct DecisionOption {
    pub title: SharedString,
    pub summary: SharedString,
    pub recommended: bool,
    pub blocks: Arc<[DecisionBlock]>,
}

#[derive(Clone)]
pub(crate) struct DecisionContent {
    pub task: SharedString,
    pub question: SharedString,
    pub kind: DecisionKind,
    pub options: Arc<[DecisionOption]>,
    pub facts: Arc<[(SharedString, SharedString)]>,
}

pub(crate) struct DecisionCopy {
    pub waiting: &'static str,
    pub later: &'static str,
    pub show: &'static str,
    pub recommended: &'static str,
    pub placeholder: &'static str,
}

pub(crate) struct DecisionIcons {
    pub previous: &'static str,
    pub next: &'static str,
    pub send: &'static str,
}

pub(crate) struct DecisionPagination {
    pub label: SharedString,
    pub widest: usize,
}

pub(crate) struct ShownDecision {
    pub id: u8,
    pub title: SharedString,
    pub content: DecisionContent,
    pub folded: bool,
    pub pagination: Option<DecisionPagination>,
    pub selected: Option<usize>,
    pub editing: bool,
    pub draft: String,
    pub play: u32,
    pub send_visible: bool,
    pub send_animation: u8,
}

pub(crate) struct DecisionSnapshot {
    pub card: Option<ShownDecision>,
    pub focus: Option<FocusHandle>,
    pub shell: u32,
    pub leaving: bool,
    pub pulse: Option<(u32, Instant)>,
    pub copy: DecisionCopy,
    pub icons: DecisionIcons,
}

pub(crate) enum DecisionEvent {
    Pick { card: u8, option: usize },
    Page { next: bool },
    Later,
    Show,
    EditDraft,
    SendDraft,
    KeyDown(KeyDownEvent),
}

type EventHandler = Rc<dyn Fn(&DecisionEvent, &mut Window, &mut App)>;

#[derive(gpui_kit::IntoElement)]
pub(crate) struct DecisionCard {
    snapshot: DecisionSnapshot,
    look: Look,
    on_event: Option<EventHandler>,
}

impl DecisionCard {
    pub(crate) fn new(snapshot: DecisionSnapshot, look: Look) -> Self {
        Self { snapshot, look, on_event: None }
    }

    pub(crate) fn on_event(
        mut self,
        listener: impl Fn(&DecisionEvent, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_event = Some(Rc::new(listener));
        self
    }

    fn click(&self, event: DecisionEvent) -> impl Fn(&ClickEvent, &mut Window, &mut App) + 'static {
        let listener = self.on_event.clone();
        move |_, window, cx| {
            if let Some(listener) = &listener {
                listener(&event, window, cx);
            }
        }
    }
}

impl RenderOnce for DecisionCard {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let sk = skin(self.look);
        let snap = &self.snapshot;
        let mut column = div()
            .id("decision-card")
            .w_full()
            .flex()
            .flex_col()
            .gap(px(8.))
            .font_family("Inter")
            .text_size(px(13.))
            .line_height(px(20.))
            .text_color(hue(sk.text));
        if let Some(focus) = &snap.focus {
            let click_focus = focus.clone();
            column = column
                .track_focus(focus)
                .tab_index(-1)
                .on_mouse_down(MouseButton::Left, move |_, window, cx| {
                    click_focus.focus(window, cx)
                });
        }
        if let Some(listener) = self.on_event.clone() {
            column = column.on_key_down(move |event, window, cx| {
                listener(&DecisionEvent::KeyDown(event.clone()), window, cx);
            });
        }
        if let Some(shown) = &snap.card {
            let height = tall(shown.content.kind, shown.folded, sk.clean);
            column = column.child(clip(self.card(shown, &sk), height, snap.shell, snap.leaving));
        }
        column
    }
}

struct Skin {
    clean: bool,
    sheet: u32,
    card: u32,
    ink: u32,
    text: u32,
    muted: u32,
    line: u32,
    fill: u32,
    well: u32,
    wait_bg: u32,
    wait_fg: u32,
    wire_ink: u32,
    wire_mid: u32,
    wire_soft: u32,
    solid: u32,
    on_solid: u32,
    placeholder: u32,
    pulse: u32,
    box_r: f32,
    box_pad: f32,
    head_h: f32,
    head_pl: f32,
    head_pr: f32,
    frame_h: f32,
    scale: f32,
    inset: f32,
    span: f32,
    gap: f32,
}

fn skin(look: Look) -> Skin {
    let clean = look == Look::Clean;
    let wire_ink = 0x0000006b;
    let wire_mid = 0x00000029;
    let wire_soft = 0x00000012;
    let frame_w = if clean { 556.0_f32 / 3. } else { 548.0_f32 / 3. };
    let frame_h = frame_w * 2. / 3.;
    let content_w = frame_w - 12.;
    let content_h = frame_h - 12.;
    let span = ((content_h * 1.5) / content_w).min(1.0_f32);
    let shared = (frame_h, content_h / 80., (1. - span) * 0.5, span);
    if clean {
        Skin {
            clean,
            sheet: 0xffffffff,
            card: 0xffffffff,
            ink: 0x000000e0,
            text: 0x0000009c,
            muted: 0x00000073,
            line: 0x0000000f,
            fill: 0x0000000d,
            well: 0x00000006,
            wait_bg: 0xff9c0029,
            wait_fg: 0xb25e00ff,
            wire_ink,
            wire_mid,
            wire_soft,
            solid: 0x000000e0,
            on_solid: 0xfcfcfcff,
            placeholder: 0x0000005c,
            pulse: 0xf4f4f4ff,
            box_r: 14.,
            box_pad: 6.,
            head_h: 28.,
            head_pl: 6.,
            head_pr: 2.,
            frame_h: shared.0,
            scale: shared.1,
            inset: shared.2,
            span: shared.3,
            gap: 2.,
        }
    } else {
        Skin {
            clean,
            sheet: 0xf0f0f0ff,
            card: 0xffffffff,
            ink: 0x171717ff,
            text: 0x6b6b6bff,
            muted: 0x8a8a8aff,
            line: 0xecececff,
            fill: 0xf2f2f2ff,
            well: 0xf7f7f7ff,
            wait_bg: 0xfff1e0ff,
            wait_fg: 0xb25e00ff,
            wire_ink,
            wire_mid,
            wire_soft,
            solid: 0x171717ff,
            on_solid: 0xffffffff,
            placeholder: 0xa3a3a3ff,
            pulse: 0xe4e4e4ff,
            box_r: 18.,
            box_pad: 4.,
            head_h: 32.,
            head_pl: 8.,
            head_pr: 4.,
            frame_h: shared.0,
            scale: shared.1,
            inset: shared.2,
            span: shared.3,
            gap: 0.,
        }
    }
}

fn tall(kind: DecisionKind, folded: bool, clean: bool) -> f32 {
    if folded {
        return 40.;
    }
    match kind {
        DecisionKind::Choice => {
            if clean {
                288.
            } else {
                298.
            }
        }
        DecisionKind::Pick => {
            if clean {
                271.6
            } else {
                279.8
            }
        }
        DecisionKind::Approval => {
            if clean {
                258.
            } else {
                268.
            }
        }
    }
}

fn css_ease(t: f32) -> f32 {
    curve(t, 0.25, 0.1, 0.25, 1.)
}
fn pop_ease(t: f32) -> f32 {
    curve(t, 0.23, 1., 0.32, 1.)
}

fn curve(x: f32, x1: f32, y1: f32, x2: f32, y2: f32) -> f32 {
    let x = x.clamp(0., 1.);
    let mut lo = 0.;
    let mut hi = 1.;
    for _ in 0..16 {
        let mid = (lo + hi) * 0.5;
        if spline(mid, x1, x2) < x {
            lo = mid;
        } else {
            hi = mid;
        }
    }
    spline((lo + hi) * 0.5, y1, y2)
}

fn spline(u: f32, a: f32, b: f32) -> f32 {
    let v = 1. - u;
    3. * v * v * u * a + 3. * v * u * u * b + u * u * u
}

fn pulse_amt(ms: f32) -> f32 {
    if ms < 400. {
        css_ease(ms / 400.)
    } else if ms < 700. {
        1.
    } else if ms < 1_100. {
        1. - css_ease(((ms - 700.) / 400.).min(1.))
    } else {
        0.
    }
}

fn hue(color: u32) -> Hsla {
    rgba(color).into()
}

fn mix(a: u32, b: u32, t: f32) -> Hsla {
    let t = t.clamp(0., 1.);
    let ch = |shift: u32| {
        let av = ((a >> shift) & 0xff) as f32;
        let bv = ((b >> shift) & 0xff) as f32;
        (av + (bv - av) * t).round() as u32
    };
    hue((ch(24) << 24) | (ch(16) << 16) | (ch(8) << 8) | ch(0))
}

fn nums() -> FontFeatures {
    FontFeatures(Arc::new(vec![("tnum".into(), 1)]))
}

fn shade(x: f32, y: f32, blur: f32, spread: f32, color: u32) -> BoxShadow {
    BoxShadow::new(px(x), px(y), hue(color)).blur_radius(px(blur)).spread_radius(px(spread))
}

fn inset(spread: f32, color: u32) -> BoxShadow {
    BoxShadow::new(px(0.), px(0.), hue(color)).spread_radius(px(spread)).inset()
}

fn lift_shadow(clean: bool) -> Vec<BoxShadow> {
    if clean {
        vec![
            shade(0., 0., 0., 0.5, 0x0000000f),
            shade(0., 1., 1., -1., 0x0000001a),
            shade(0., 1., 2., 0., 0x0000000d),
        ]
    } else {
        vec![shade(0., 0., 0., 1., 0xecececff), shade(0., 1., 2., 0., 0x0000000a)]
    }
}

fn float_shadow() -> Vec<BoxShadow> {
    vec![
        shade(0., 0., 0., 0.5, 0x00000012),
        shade(0., 1., 2., 0., 0x0000000d),
        shade(0., 10., 28., -12., 0x00000029),
    ]
}

fn glyph(data: &str, size: f32, color: u32) -> AnyElement {
    svg()
        .data(data.as_bytes())
        .size(px(size))
        .flex_shrink_0()
        .text_color(hue(color))
        .into_any_element()
}

fn clip(card: AnyElement, h: f32, shell: u32, leaving: bool) -> AnyElement {
    if shell == 0 {
        return card;
    }
    div()
        .w_full()
        .with_animation(
            format!("dc-shell-{shell}"),
            Animation::new(Duration::from_millis(420)),
            move |el, t| {
                if t >= 1. {
                    return if leaving {
                        el.h(px(0.)).min_h(px(0.)).opacity(0.001).overflow_hidden()
                    } else {
                        el.opacity(1.)
                    };
                }
                let travel = pop_ease(t);
                let fade = css_ease((t * (420. / 260.)).min(1.));
                let (height, op) =
                    if leaving { (h * (1. - travel), 1. - fade) } else { (h * travel, fade) };
                el.h(px(height.max(0.))).min_h(px(0.)).opacity(op.max(0.001)).overflow_hidden()
            },
        )
        .child(card)
        .into_any_element()
}

fn arrive(child: AnyElement, play: u32, folded: bool) -> AnyElement {
    let ms = if folded { 200 } else { 260 };
    div()
        .w_full()
        .with_animation(
            format!("dc-in-{play}"),
            Animation::new(Duration::from_millis(ms)),
            |el, t| el.opacity(css_ease(t).max(0.001)),
        )
        .child(child)
        .into_any_element()
}

fn pulsed(el: Div, pulse: Option<(u32, Instant)>, base: u32, hot: u32) -> AnyElement {
    let Some((generation, start)) = pulse.filter(|(_, start)| start.elapsed().as_millis() < 1_100)
    else {
        return el.bg(hue(base)).into_any_element();
    };
    el.with_animation(
        format!("dc-pulse-{generation}"),
        Animation::new(Duration::from_millis(1_100)),
        move |el, _| el.bg(mix(base, hot, pulse_amt(start.elapsed().as_secs_f32() * 1_000.))),
    )
    .into_any_element()
}

impl DecisionCard {
    fn card(&self, snap: &ShownDecision, sk: &Skin) -> AnyElement {
        let mut sheet = div()
            .w_full()
            .min_w_0()
            .p(px(sk.box_pad))
            .rounded(px(sk.box_r))
            .flex()
            .flex_col()
            .gap(px(sk.gap))
            .child(self.head(snap, sk));
        if sk.clean {
            sheet = sheet.shadow(float_shadow());
        }
        if !snap.folded {
            sheet = sheet.child(self.body(snap, sk));
        }
        let sheet = pulsed(sheet, self.snapshot.pulse, sk.sheet, sk.pulse);
        arrive(sheet, snap.play, snap.folded)
    }

    fn head(&self, snap: &ShownDecision, sk: &Skin) -> AnyElement {
        let mut row = div()
            .h(px(sk.head_h))
            .pl(px(sk.head_pl))
            .pr(px(sk.head_pr))
            .flex()
            .items_center()
            .gap(px(8.))
            .child(TextChip::new(
                self.snapshot.copy.waiting,
                self.look,
                hue(sk.wait_bg),
                hue(sk.wait_fg),
            ))
            .child(
                div()
                    .flex_1()
                    .min_w_0()
                    .overflow_hidden()
                    .whitespace_nowrap()
                    .text_ellipsis()
                    .text_size(px(12.))
                    .line_height(px(20.))
                    .text_color(hue(sk.muted))
                    .when(snap.folded, |el| el.font_features(nums()))
                    .child(snap.title.clone()),
            );
        if snap.folded {
            row = row.child(self.link("dc-show", self.snapshot.copy.show, sk, DecisionEvent::Show));
        } else {
            row = row.child(self.tools(snap, sk));
        }
        row.into_any_element()
    }

    fn tools(&self, snap: &ShownDecision, sk: &Skin) -> AnyElement {
        let mut row = div().flex().items_center().gap(px(4.)).flex_shrink_0();
        if let Some(page) = &snap.pagination {
            // Reserve the width of the widest label using Inter's 0 at 12px.
            let min = page.widest as f32 * (12. * 1292. / 2048.);
            row = row.child(
                div()
                    .flex()
                    .items_center()
                    .gap(px(2.))
                    .child(self.page_btn(false, sk))
                    .child(
                        div()
                            .min_w(px(min))
                            .h(px(22.))
                            .flex()
                            .items_center()
                            .justify_center()
                            .text_size(px(12.))
                            .line_height(px(20.))
                            .text_color(hue(sk.muted))
                            .font_features(nums())
                            .child(page.label.clone()),
                    )
                    .child(self.page_btn(true, sk)),
            );
        }
        row.child(self.link("dc-later", self.snapshot.copy.later, sk, DecisionEvent::Later))
            .into_any_element()
    }

    fn page_btn(&self, next: bool, sk: &Skin) -> AnyElement {
        let ink = hue(sk.ink);
        let hover_bg = hue(if sk.clean { sk.fill } else { sk.card });
        let icons = &self.snapshot.icons;
        div()
            .id(if next { "dc-next" } else { "dc-prev" })
            .size(px(22.))
            .rounded(px(6.))
            .flex()
            .items_center()
            .justify_center()
            .cursor_pointer()
            .group("decision-page")
            .hover(move |el| el.bg(hover_bg))
            .on_click(self.click(DecisionEvent::Page { next }))
            .child(
                svg()
                    .data((if next { icons.next } else { icons.previous }).as_bytes())
                    .size(px(12.))
                    .flex_shrink_0()
                    .text_color(hue(sk.muted))
                    .group_hover("decision-page", move |el| el.text_color(ink)),
            )
            .into_any_element()
    }

    fn link(
        &self,
        id: &'static str,
        label: &'static str,
        sk: &Skin,
        event: DecisionEvent,
    ) -> AnyElement {
        let ink = hue(sk.ink);
        let hover_bg = hue(if sk.clean { sk.fill } else { sk.card });
        div()
            .id(id)
            .h(px(24.))
            .px(px(8.))
            .rounded(px(6.))
            .flex()
            .items_center()
            .justify_center()
            .cursor_pointer()
            .text_size(px(12.))
            .line_height(px(20.))
            .font_weight(FontWeight::MEDIUM)
            .text_color(hue(sk.text))
            .whitespace_nowrap()
            .hover(move |el| el.bg(hover_bg).text_color(ink))
            .on_click(self.click(event))
            .child(label)
            .into_any_element()
    }

    fn body(&self, snap: &ShownDecision, sk: &Skin) -> AnyElement {
        let card = &snap.content;
        let mut column = div().flex().flex_col().gap(px(4.)).min_w_0().w_full();
        if !sk.clean {
            column = column.p(px(6.)).rounded(px(14.)).bg(hue(sk.card)).shadow(lift_shadow(false));
        }
        column = column.child(
            div()
                .px(px(6.))
                .pt(px(4.))
                .pb(px(2.))
                .text_size(px(14.))
                .line_height(px(20.))
                .font_weight(FontWeight::MEDIUM)
                .text_color(hue(sk.ink))
                .whitespace_normal()
                .child(card.question.clone()),
        );
        if !card.facts.is_empty() {
            column = column.child(Self::facts(&card.facts, sk));
        }
        if card.kind == DecisionKind::Pick {
            column = column.child(self.tiles(snap, sk));
        } else {
            column = column.child(self.rows(snap, sk));
        }
        column.child(self.own_row(snap, sk)).into_any_element()
    }

    fn facts(rows: &[(SharedString, SharedString)], sk: &Skin) -> AnyElement {
        let mut column = div().flex().flex_col().gap(px(2.)).px(px(6.)).pt(px(2.)).pb(px(4.));
        for (label, value) in rows {
            column = column.child(
                div()
                    .flex()
                    .gap(px(12.))
                    .items_start()
                    .child(
                        div()
                            .w(px(56.))
                            .flex_shrink_0()
                            .overflow_hidden()
                            .whitespace_nowrap()
                            .text_ellipsis()
                            .text_size(px(13.))
                            .line_height(px(20.))
                            .text_color(hue(sk.muted))
                            .child(label.clone()),
                    )
                    .child(
                        div()
                            .flex_1()
                            .min_w_0()
                            .text_size(px(13.))
                            .line_height(px(20.))
                            .text_color(hue(sk.ink))
                            .whitespace_normal()
                            .line_clamp(2)
                            .overflow_hidden()
                            .child(value.clone()),
                    ),
            );
        }
        column.into_any_element()
    }

    fn rows(&self, snap: &ShownDecision, sk: &Skin) -> AnyElement {
        let mut column = div().flex().flex_col().w_full();
        for index in 0..snap.content.options.len() {
            column = column.child(self.option_row(snap, index, sk));
        }
        column.into_any_element()
    }

    fn option_row(&self, snap: &ShownDecision, index: usize, sk: &Skin) -> AnyElement {
        let id = snap.id;
        let on = snap.selected == Some(index);
        let opt = &snap.content.options[index];
        let fill = hue(sk.fill);
        let row = div()
            .id(format!("dc-opt-{id}-{index}"))
            .min_h(px(36.))
            .py(px(4.))
            .pl(px(6.))
            .pr(px(8.))
            .rounded(px(8.))
            .flex()
            .items_center()
            .gap(px(10.))
            .cursor_pointer()
            .group("decision-option")
            .hover(move |el| el.bg(fill))
            .on_click(self.click(DecisionEvent::Pick { card: id, option: index }))
            .when(on, |el| el.bg(fill));
        row.child(key_cap(index + 1, 22., 12., on, true, sk))
            .child(
                div()
                    .flex_1()
                    .min_w_0()
                    .flex()
                    .flex_col()
                    .child(
                        div()
                            .text_size(px(13.))
                            .line_height(px(20.))
                            .font_weight(FontWeight::MEDIUM)
                            .text_color(hue(sk.ink))
                            .whitespace_normal()
                            .line_clamp(2)
                            .overflow_hidden()
                            .child(opt.title.clone()),
                    )
                    .when(!opt.summary.is_empty(), |el| {
                        el.child(
                            div()
                                .overflow_hidden()
                                .whitespace_nowrap()
                                .text_ellipsis()
                                .text_size(px(12.))
                                .line_height(px(16.))
                                .text_color(hue(sk.muted))
                                .child(opt.summary.clone()),
                        )
                    }),
            )
            .when(opt.recommended, |el| {
                el.child(tag(self.snapshot.copy.recommended, on, false, sk))
            })
            .into_any_element()
    }

    fn tiles(&self, snap: &ShownDecision, sk: &Skin) -> AnyElement {
        let mut row = div().flex().gap(px(4.)).w_full();
        for index in 0..snap.content.options.len() {
            row = row.child(self.tile(snap, index, sk));
        }
        row.into_any_element()
    }

    fn tile(&self, snap: &ShownDecision, index: usize, sk: &Skin) -> AnyElement {
        let id = snap.id;
        let on = snap.selected == Some(index);
        let opt = &snap.content.options[index];
        let fill = hue(sk.fill);
        let tile = div()
            .id(format!("dc-tile-{id}-{index}"))
            .flex_1()
            .min_w_0()
            .relative()
            .p(px(4.))
            .rounded(px(10.))
            .flex()
            .flex_col()
            .gap(px(6.))
            .cursor_pointer()
            .group("decision-option")
            .hover(move |el| el.bg(fill))
            .on_click(self.click(DecisionEvent::Pick { card: id, option: index }))
            .when(on, |el| el.bg(fill));
        let mut tile = tile.child(frame(&opt.blocks, sk)).child(
            div()
                .flex()
                .items_start()
                .gap(px(8.))
                .px(px(2.))
                .pb(px(2.))
                .child(key_cap(index + 1, 20., 11., on, true, sk))
                .child(
                    div()
                        .flex_1()
                        .min_w_0()
                        .text_size(px(13.))
                        .line_height(px(20.))
                        .font_weight(FontWeight::MEDIUM)
                        .text_color(hue(sk.ink))
                        .whitespace_normal()
                        .line_clamp(2)
                        .overflow_hidden()
                        .child(opt.title.clone()),
                ),
        );
        if opt.recommended {
            tile = tile.child(div().absolute().top(px(10.)).right(px(10.)).child(tag(
                self.snapshot.copy.recommended,
                true,
                true,
                sk,
            )));
        }
        tile.into_any_element()
    }
}

fn frame(blocks: &[DecisionBlock], sk: &Skin) -> AnyElement {
    div()
        .w_full()
        .h(px(sk.frame_h))
        .rounded(px(7.))
        .bg(hue(sk.well))
        .shadow(vec![inset(1., sk.line)])
        .p(px(6.))
        .overflow_hidden()
        .child(wire(blocks, sk))
        .into_any_element()
}

fn wire(blocks: &[DecisionBlock], sk: &Skin) -> AnyElement {
    let mut view =
        div().absolute().top_0().bottom_0().left(relative(sk.inset)).w(relative(sk.span)).child(
            div()
                .absolute()
                .left(relative(0.5 / 120.))
                .top(relative(0.5 / 80.))
                .w(relative(119. / 120.))
                .h(relative(79. / 80.))
                .rounded(px((6. * sk.scale).max(1.)))
                .bg(hue(sk.card)),
        );
    for block in blocks {
        let color = match block.tone {
            2 => sk.wire_ink,
            1 => sk.wire_mid,
            _ => sk.wire_soft,
        };
        view = view.child(
            div()
                .absolute()
                .left(relative(block.x / 120.))
                .top(relative(block.y / 80.))
                .w(relative(block.w / 120.))
                .h(relative(block.h / 80.))
                .rounded(px((block.r * sk.scale).max(1.)))
                .bg(hue(color)),
        );
    }
    div().relative().w_full().h(px(sk.frame_h - 12.)).child(view).into_any_element()
}

fn key_cap(n: usize, size: f32, font: f32, lifted: bool, option: bool, sk: &Skin) -> AnyElement {
    let mut cap = div()
        .size(px(size))
        .rounded(px(6.))
        .flex()
        .items_center()
        .justify_center()
        .flex_shrink_0()
        .bg(hue(if lifted { sk.card } else { sk.fill }))
        .text_size(px(font))
        .line_height(px(16.))
        .font_weight(FontWeight::MEDIUM)
        .text_color(hue(sk.muted))
        .font_features(nums())
        .child(n.to_string());
    if lifted {
        cap = cap.shadow(lift_shadow(sk.clean));
    } else if option {
        let bg = hue(sk.card);
        let shadow = lift_shadow(sk.clean);
        cap = cap.group_hover("decision-option", |el| el.bg(bg).shadow(shadow));
    }
    cap.into_any_element()
}

fn tag(label: &'static str, lifted: bool, floating: bool, sk: &Skin) -> AnyElement {
    let raised = lifted || floating;
    let mut chip = div()
        .h(px(18.))
        .px(px(6.))
        .rounded(px(5.))
        .flex()
        .items_center()
        .justify_center()
        .flex_shrink_0()
        .bg(hue(if raised { sk.card } else { sk.fill }))
        .text_size(px(11.))
        .line_height(px(18.))
        .font_weight(FontWeight::MEDIUM)
        .text_color(hue(sk.muted))
        .whitespace_nowrap()
        .child(label);
    if raised {
        chip = chip.shadow(lift_shadow(sk.clean));
    } else {
        let bg = hue(sk.card);
        let shadow = lift_shadow(sk.clean);
        chip = chip.group_hover("decision-option", |el| el.bg(bg).shadow(shadow));
    }
    chip.into_any_element()
}

impl DecisionCard {
    fn own_row(&self, snap: &ShownDecision, sk: &Skin) -> AnyElement {
        let id = snap.id;
        let empty = snap.draft.trim().is_empty();
        let mut row = div()
            .min_h(px(36.))
            .py(px(4.))
            .px(px(6.))
            .rounded(px(8.))
            .flex()
            .items_center()
            .gap(px(10.))
            .child(key_cap(snap.content.options.len() + 1, 22., 12., false, false, sk))
            .child(
                div()
                    .id(format!("dc-own-{id}"))
                    .flex_1()
                    .min_w_0()
                    .h(px(28.))
                    .flex()
                    .items_center()
                    .gap(px(1.))
                    .cursor_pointer()
                    .on_click(self.click(DecisionEvent::EditDraft))
                    .child(
                        div()
                            .overflow_hidden()
                            .whitespace_nowrap()
                            .text_ellipsis()
                            .text_size(px(13.))
                            .line_height(px(20.))
                            .text_color(hue(if empty { sk.placeholder } else { sk.ink }))
                            .child(if empty {
                                self.snapshot.copy.placeholder.to_string()
                            } else {
                                snap.draft.clone()
                            }),
                    )
                    .when(snap.editing, |el| {
                        el.child(div().w(px(1.)).h(px(14.)).flex_shrink_0().bg(hue(sk.ink)))
                    }),
            );
        let well = sk.well;
        let line = sk.line;
        if snap.editing {
            row = row.bg(hue(well)).shadow(vec![inset(1., line)]);
        } else {
            row = row.hover(move |el| el.bg(hue(well)));
        }
        row.child(self.send_btn(snap, sk)).into_any_element()
    }

    fn send_btn(&self, snap: &ShownDecision, sk: &Skin) -> AnyElement {
        let id = snap.id;
        let solid = sk.solid;
        let ink = sk.on_solid;
        let mut slot = div()
            .id(format!("dc-send-{id}"))
            .size(px(24.))
            .flex()
            .items_center()
            .justify_center()
            .flex_shrink_0();
        if snap.send_visible {
            slot = slot.cursor_pointer().on_click(self.click(DecisionEvent::SendDraft));
        }
        slot.child(bubble(
            id,
            snap.send_visible,
            snap.send_animation,
            solid,
            ink,
            self.snapshot.icons.send,
        ))
        .into_any_element()
    }
}

fn bubble(id: u8, shown: bool, n: u8, solid: u32, ink: u32, send: &'static str) -> AnyElement {
    let circle = div()
        .rounded_full()
        .flex()
        .items_center()
        .justify_center()
        .bg(hue(solid))
        .child(glyph(send, 14., ink));
    if n == 0 {
        return circle.size(px(19.2)).opacity(0.001).into_any_element();
    }
    circle
        .with_animation(
            format!("dc-pop-{id}-{n}"),
            Animation::new(Duration::from_millis(180)),
            move |el, t| {
                let grow = if shown { pop_ease(t) } else { 1. - pop_ease(t) };
                let fade = css_ease((t * (180. / 140.)).min(1.));
                let op = if shown { fade } else { 1. - fade };
                el.size(px(19.2 + 4.8 * grow)).opacity(op.max(0.001))
            },
        )
        .into_any_element()
}
