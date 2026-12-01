//! Agent Overlap Map — the affectUI preview, Clean and Default.
//!
//! Chips and badges sit where the web layout seats them. Curves, pixels, and
//! the badge pulse keep moving; a highlight walks the badges until a click.

use std::sync::{Arc, OnceLock};
use std::time::Duration;

use gpui_kit::prelude::*;
use gpui_kit::*;

use super::agent_org_chart::{ease_bez, ease_io, ease_std};
use super::agent_overlap_map_model::*;
use super::gallery::Gallery;
use crate::look::Look;

const CARD_W: f32 = 680.;
const PX_DELAY: [f32; 9] = [0., 120., 240., 120., 240., 360., 240., 360., 480.];
const FULL: [u8; 9] = [1; 9];
const INTRO_MS: f32 = 1_200.;
const STEP_MS: f32 = 1_700.;
const REST_MS: f32 = 1_000.;

#[derive(Clone, Copy)]
struct Line {
    x0: f32,
    y0: f32,
    x1: f32,
    y1: f32,
    color: u32,
    low: bool,
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Sel {
    Agent(usize),
    Conflict(usize),
}

#[derive(Clone, Copy)]
enum Hot {
    None,
    Agent(usize),
    Conflict(usize),
}

struct PopAt {
    left: f32,
    top: f32,
    up: bool,
    w: f32,
}

pub(super) struct AgentOverlapMapState {
    pub(super) auto: bool,
    ms: f32,
    hover_agent: Option<usize>,
    hover_conflict: Option<usize>,
    open: Option<Sel>,
    open_n: u32,
}

impl AgentOverlapMapState {
    pub(super) fn new() -> Self {
        Self {
            auto: true,
            ms: 0.,
            hover_agent: None,
            hover_conflict: None,
            open: None,
            open_n: 0,
        }
    }

    pub(super) fn tick(&mut self) {
        self.ms += 50.;
    }

    fn press(&mut self, sel: Sel) {
        let next = if self.open == Some(sel) {
            None
        } else {
            Some(sel)
        };
        if next.is_some() && self.open != next {
            self.open_n = self.open_n.wrapping_add(1);
        }
        self.auto = false;
        self.open = next;
    }

    fn point_agent(&mut self, index: usize, on: bool) {
        if on {
            self.hover_agent = Some(index);
            self.hover_conflict = None;
        } else if self.hover_agent == Some(index) {
            self.hover_agent = None;
        }
    }

    fn point_conflict(&mut self, index: usize, on: bool) {
        if on {
            self.hover_conflict = Some(index);
            self.hover_agent = None;
        } else if self.hover_conflict == Some(index) {
            self.hover_conflict = None;
        }
    }

    fn dismiss(&mut self) {
        self.auto = false;
        self.open = None;
    }
}

fn hue(color: u32) -> Hsla {
    rgba(color).into()
}

fn ease_look(clean: bool, t: f32) -> f32 {
    if clean {
        ease_bez(0.32, 0.72, 0.24, 1., t)
    } else {
        ease_bez(0.22, 1., 0.36, 1., t)
    }
}

fn emphasis(clean: bool) -> FontWeight {
    if clean {
        FontWeight::MEDIUM
    } else {
        FontWeight::SEMIBOLD
    }
}

fn nums() -> FontFeatures {
    FontFeatures(Arc::new(vec![("tnum".into(), 1)]))
}

fn shade(y: f32, blur: f32, spread: f32, color: u32) -> BoxShadow {
    BoxShadow::new(px(0.), px(y), hue(color))
        .blur_radius(px(blur))
        .spread_radius(px(spread))
}

struct Skin {
    clean: bool,
    card: Hsla,
    strong: Hsla,
    ink: Hsla,
    text: Hsla,
    muted: Hsla,
    line: Hsla,
    fill: Hsla,
    lift: Hsla,
    rest: Vec<BoxShadow>,
    on: Vec<BoxShadow>,
    pop: Vec<BoxShadow>,
    font: f32,
    radius: f32,
    pad_t: f32,
    pad_x: f32,
    pad_b: f32,
}

fn skin(look: Look) -> Skin {
    let clean = look == Look::Clean;
    let (rest, on, pop) = if clean {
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
                shade(2., 6., -1., 0x0000000f),
                shade(14., 32., -8., 0x0000002e),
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
        fill: hue(if clean { 0x0000000a } else { 0xf3f3f3ff }),
        lift: hue(0xf6f6f6ff),
        rest,
        on,
        pop,
        font: if clean { 13. } else { 14. },
        radius: if clean { 14. } else { 16. },
        pad_t: if clean { 16. } else { 18. },
        pad_x: if clean { 18. } else { 20. },
        pad_b: if clean { 14. } else { 16. },
    }
}

fn tone(sev: Sev) -> u32 {
    match sev {
        Sev::High => 0xe5484dff,
        Sev::Medium => 0xe8a200ff,
        Sev::Low => 0x0000004d,
    }
}

fn tone_fg(sev: Sev) -> u32 {
    match sev {
        Sev::High => 0xd72400da,
        Sev::Medium => 0xb25e00ff,
        Sev::Low => 0x0000009c,
    }
}

fn badge_bg(sev: Sev, lit: bool) -> u32 {
    match (sev, lit) {
        (Sev::High, true) => 0xf9d7d8ff,
        (Sev::Medium, true) => 0xfaebc7ff,
        (Sev::Low, true) => 0xeeeeeeff,
        (Sev::High, false) => 0xfeebe7ff,
        (Sev::Medium, false) => 0xffefd6ff,
        (Sev::Low, false) => 0xf2f2f2ff,
    }
}

fn ring_color(sev: Sev, lit: bool, expanded: bool) -> Option<u32> {
    if expanded {
        Some(tone(sev))
    } else if lit {
        Some(match sev {
            Sev::High => 0xe5484d99,
            Sev::Medium => 0xe8a20099,
            Sev::Low => 0x0000002e,
        })
    } else {
        None
    }
}

fn stroke_color(sev: Sev, lit: bool) -> u32 {
    if lit {
        tone(sev)
    } else {
        match sev {
            Sev::High => 0xe5484d52,
            Sev::Medium => 0xe8a20052,
            Sev::Low => 0x00000018,
        }
    }
}

fn sev_word(sev: Sev) -> &'static str {
    match sev {
        Sev::High => "Needs a decision",
        Sev::Medium => "Heads-up",
        Sev::Low => "Minor",
    }
}

fn pixels(key: &str) -> [u8; 9] {
    let mut hash: u32 = 0;
    for ch in key.chars() {
        hash = hash.wrapping_mul(31).wrapping_add(ch as u32);
    }
    for step in 0..64u32 {
        let n = (hash >> (step % 26)) & 63;
        let mut cells = [0u8; 9];
        let mut ones = 0u8;
        for row in 0..3u32 {
            let bit = ((n >> (row * 2)) & 1) as u8;
            let next = ((n >> (row * 2 + 1)) & 1) as u8;
            let i = row as usize * 3;
            cells[i] = bit;
            cells[i + 1] = next;
            cells[i + 2] = bit;
            ones += bit + next + bit;
        }
        if ones >= 5 {
            return cells;
        }
        hash = hash.wrapping_mul(1_103_515_245).wrapping_add(12_345);
    }
    [1, 0, 1, 0, 1, 0, 1, 0, 1]
}

fn tour_ms(ms: f32) -> f32 {
    static ORIGIN: OnceLock<f32> = OnceLock::new();
    let origin = *ORIGIN.get_or_init(|| ms);
    (ms - origin).max(0.)
}

fn scripted(ms: f32, n: usize) -> Option<usize> {
    if n == 0 {
        return None;
    }
    let cycle = INTRO_MS + n as f32 * STEP_MS + REST_MS;
    let t = tour_ms(ms).rem_euclid(cycle);
    if t < INTRO_MS {
        return None;
    }
    let index = ((t - INTRO_MS) / STEP_MS) as usize;
    if index < n {
        Some(index)
    } else {
        None
    }
}

fn hot(state: &AgentOverlapMapState, geom: &Geom) -> Hot {
    if let Some(agent) = state.hover_agent {
        return Hot::Agent(agent);
    }
    if let Some(conflict) = state.hover_conflict {
        return Hot::Conflict(conflict);
    }
    if state.auto {
        if let Some(slot) = scripted(state.ms, geom.badges.len()) {
            return Hot::Conflict(geom.badges[slot].conflict);
        }
    }
    Hot::None
}

fn conflict_lit(hot: Hot, agents: &[Agent], conflict: usize) -> bool {
    match hot {
        Hot::Conflict(id) => id == conflict,
        Hot::Agent(id) => agents
            .get(id)
            .is_some_and(|agent| agent.conflicts.contains(&conflict)),
        Hot::None => false,
    }
}

fn agent_lit(hot: Hot, agent: &Agent, index: usize) -> bool {
    match hot {
        Hot::Conflict(id) => agent.conflicts.contains(&id),
        Hot::Agent(id) => id == index,
        Hot::None => false,
    }
}

fn agent_near(hot: Hot, agents: &[Agent], agent: &Agent) -> bool {
    agent
        .conflicts
        .iter()
        .any(|id| conflict_lit(hot, agents, *id))
}

fn first_name(name: &str) -> &str {
    name.split_whitespace()
        .find(|word| word.chars().any(|ch| ch.is_alphabetic()))
        .unwrap_or(name)
}

fn resting(agents: &[Agent]) -> Vec<&'static str> {
    let mut seen = [false; PEOPLE.len()];
    for agent in agents {
        if agent.person < seen.len() {
            seen[agent.person] = true;
        }
    }
    PEOPLE
        .iter()
        .enumerate()
        .filter(|(i, _)| !seen[*i])
        .map(|(_, person)| first_name(person.name))
        .collect()
}

fn join_and(names: &[&str]) -> String {
    match names.len() {
        0 => String::new(),
        1 => names[0].to_string(),
        2 => format!("{} and {}", names[0], names[1]),
        n => {
            let mut line = names[..n - 1].join(", ");
            line.push_str(", and ");
            line.push_str(names[n - 1]);
            line
        }
    }
}

fn sync_line(names: &[&str]) -> String {
    let list = if names.len() > 3 {
        format!("{} and {} more", join_and(&names[..2]), names.len() - 2)
    } else {
        join_and(names)
    };
    let verb = if names.len() == 1 { "is" } else { "are" };
    format!("{list} {verb} in sync")
}

fn label_w(label: &str, clean: bool) -> f32 {
    let (cw, pad) = if clean { (7.15, 16.) } else { (7.45, 20.) };
    label.chars().count() as f32 * cw + pad
}

fn text_lines(text: &str, width: f32, char_w: f32) -> f32 {
    let chars = text.chars().count().max(1) as f32;
    (chars * char_w / width.max(1.)).ceil().max(1.)
}

fn find_agent(agents: &[Agent], person: usize, name: &str) -> Option<usize> {
    agents
        .iter()
        .position(|agent| agent.person == person && agent.agent == name)
}

pub(super) fn agent_overlap_map_view(
    state: &AgentOverlapMapState,
    look: Look,
    cx: &mut Context<Gallery>,
) -> AnyElement {
    let skin = skin(look);
    let agents = model();
    let geom = layout(&agents, CARD_W - skin.pad_x * 2.);
    let focus = hot(state, &geom);
    let open = if state.auto { None } else { state.open };
    let mut card = div()
        .id("agent-overlap-map")
        .flex_shrink_0()
        .w(px(CARD_W))
        .pt(px(skin.pad_t))
        .px(px(skin.pad_x))
        .pb(px(skin.pad_b))
        .rounded(px(skin.radius))
        .bg(skin.card)
        .shadow(skin.rest.clone())
        .font_family("Inter")
        .text_size(px(skin.font))
        .line_height(px(20.))
        .text_color(skin.text)
        .flex()
        .flex_col()
        .gap(px(4.))
        .child(header(geom.badges.len(), &skin))
        .child(stage(state, &agents, &geom, focus, open, &skin, cx));
    let names = resting(&agents);
    if !names.is_empty() && !geom.badges.is_empty() {
        card = card.child(sync_row(&names, &skin));
    }
    card.into_any_element()
}

fn header(count: usize, skin: &Skin) -> AnyElement {
    let mut title = div().flex().items_center().gap(px(8.)).min_w(px(0.));
    title = title.child(
        div()
            .min_w(px(0.))
            .overflow_hidden()
            .text_ellipsis()
            .whitespace_nowrap()
            .font_weight(emphasis(skin.clean))
            .text_color(skin.strong)
            .child("Agent overlaps"),
    );
    if count > 0 {
        let mut pill = div()
            .h(px(18.))
            .min_w(px(18.))
            .px(px(if skin.clean { 5. } else { 7. }))
            .flex()
            .items_center()
            .justify_center()
            .bg(skin.fill)
            .text_size(px(11.))
            .line_height(px(18.))
            .font_weight(FontWeight::MEDIUM)
            .text_color(skin.text)
            .font_features(nums())
            .child(count.to_string());
        pill = if skin.clean {
            pill.rounded(px(4.))
        } else {
            pill.rounded_full()
        };
        title = title.child(pill);
    }
    let mut legend = div()
        .flex()
        .flex_wrap()
        .items_center()
        .gap_x(px(12.))
        .gap_y(px(2.))
        .text_size(px(12.))
        .line_height(px(16.))
        .text_color(skin.muted);
    if count > 0 {
        for sev in [Sev::High, Sev::Medium, Sev::Low] {
            legend = legend.child(
                div()
                    .flex()
                    .items_center()
                    .gap(px(6.))
                    .whitespace_nowrap()
                    .child(
                        div()
                            .size(px(6.))
                            .rounded_full()
                            .bg(hue(tone(sev)))
                            .flex_shrink_0(),
                    )
                    .child(sev_word(sev)),
            );
        }
    }
    div()
        .flex()
        .flex_wrap()
        .items_center()
        .justify_between()
        .gap_x(px(16.))
        .gap_y(px(4.))
        .child(title)
        .child(legend)
        .into_any_element()
}

fn sync_row(names: &[&str], skin: &Skin) -> AnyElement {
    div()
        .flex()
        .items_center()
        .gap(px(8.))
        .min_w(px(0.))
        .pt(px(10.))
        .border_t(px(0.5))
        .border_color(skin.line)
        .text_size(px(12.))
        .line_height(px(16.))
        .text_color(skin.muted)
        .child(
            div()
                .opacity(0.4)
                .child(mark(&FULL, skin.ink, false, "sync")),
        )
        .child(
            div()
                .min_w(px(0.))
                .overflow_hidden()
                .text_ellipsis()
                .whitespace_nowrap()
                .child(sync_line(names)),
        )
        .into_any_element()
}

fn stage(
    state: &AgentOverlapMapState,
    agents: &[Agent],
    geom: &Geom,
    focus: Hot,
    open: Option<Sel>,
    skin: &Skin,
    cx: &mut Context<Gallery>,
) -> AnyElement {
    if geom.badges.is_empty() {
        return div()
            .w(px(geom.map_w))
            .px(px(12.))
            .pt(px(28.))
            .pb(px(18.))
            .text_size(px(13.))
            .text_color(skin.muted)
            .text_center()
            .child("No overlaps right now – everyone’s agents are in sync.")
            .into_any_element();
    }
    let lit = !matches!(focus, Hot::None);
    let mut map = div()
        .relative()
        .w(px(geom.map_w))
        .h(px(geom.h))
        .child(line_layer(curve_lines(agents, geom, focus), skin.clean))
        .child(dismiss(cx));
    for (order, place) in geom.placed.iter().enumerate() {
        map = map.child(agent_node(
            order, *place, agents, focus, lit, open, geom, skin, cx,
        ));
    }
    for (order, badge) in geom.badges.iter().enumerate() {
        map = map.child(badge_node(
            order, *badge, agents, focus, lit, open, geom, skin, cx,
        ));
    }
    if let Some(sel) = open {
        map = map.child(popover(sel, state.open_n, agents, geom, skin, cx));
    }
    map.into_any_element()
}

fn dismiss(cx: &mut Context<Gallery>) -> AnyElement {
    div()
        .id("aom-dismiss")
        .absolute()
        .inset_0()
        .on_click(cx.listener(|gallery, _, _, cx| {
            gallery.agent_overlap_map.dismiss();
            cx.notify();
        }))
        .into_any_element()
}

fn curve_lines(agents: &[Agent], geom: &Geom, focus: Hot) -> Vec<Line> {
    let mut lines = Vec::new();
    for badge in &geom.badges {
        let conflict = &CONFLICTS[badge.conflict];
        let lit = conflict_lit(focus, agents, badge.conflict);
        for side in conflict.sides {
            let Some(place) = geom.placed.iter().find(|place| {
                let agent = &agents[place.agent];
                agent.person == side.person && agent.agent == side.agent
            }) else {
                continue;
            };
            let x0 = if place.left {
                place.x + geom.node_w
            } else {
                place.x
            };
            lines.push(Line {
                x0,
                y0: place.y,
                x1: badge.x,
                y1: badge.y,
                color: stroke_color(conflict.severity, lit),
                low: conflict.severity == Sev::Low,
            });
        }
    }
    lines
}

fn line_layer(lines: Vec<Line>, clean: bool) -> AnyElement {
    div()
        .absolute()
        .inset_0()
        .with_animation(
            "aom-draw",
            Animation::new(Duration::from_millis(2000)),
            move |el, t| {
                let ms = t * 2000.;
                let lines = lines.clone();
                el.child(
                    canvas(
                        |_, _, _| {},
                        move |bounds, _, window, _| paint_lines(bounds, &lines, ms, clean, window),
                    )
                    .absolute()
                    .inset_0(),
                )
            },
        )
        .into_any_element()
}

fn paint_lines(bounds: Bounds<Pixels>, lines: &[Line], ms: f32, clean: bool, window: &mut Window) {
    let origin = bounds.origin;
    for line in lines {
        let reveal = if line.low {
            fade_reveal(ms)
        } else {
            draw_reveal(ms, clean)
        };
        if reveal < 0.02 {
            continue;
        }
        let color = if line.low {
            scale_alpha(line.color, reveal)
        } else {
            line.color
        };
        let pull = (line.x1 - line.x0) * 0.55;
        let at = |x: f32, y: f32| point(origin.x + px(x), origin.y + px(y));
        let mut path = stroke(1.25);
        path.move_to(at(line.x0, line.y0));
        path.cubic_bezier_to(
            at(line.x1, line.y1),
            at(line.x0 + pull, line.y0),
            at(line.x1 - pull, line.y1),
        );
        if line.low {
            path = path.dash_array(&[px(3.), px(4.)]);
        } else if reveal < 0.985 {
            let len = cubic_len(
                line.x0,
                line.y0,
                line.x0 + pull,
                line.y0,
                line.x1 - pull,
                line.y1,
                line.x1,
                line.y1,
            )
            .max(1.);
            path = path.dash_array(&[px((len * reveal).max(0.4)), px(len + 4.)]);
        }
        paint_path(path, hue(color), window);
    }
}

fn draw_reveal(ms: f32, clean: bool) -> f32 {
    if ms < 120. {
        0.
    } else {
        ease_look(clean, ((ms - 120.) / 720.).min(1.))
    }
}

fn fade_reveal(ms: f32) -> f32 {
    if ms < 200. {
        0.
    } else {
        ease_std(((ms - 200.) / 480.).min(1.))
    }
}

fn scale_alpha(color: u32, factor: f32) -> u32 {
    let alpha = ((color & 0xff) as f32 * factor.clamp(0., 1.)).round() as u32;
    (color & 0xffff_ff00) | alpha.min(255)
}

fn cubic_len(x0: f32, y0: f32, c1x: f32, c1y: f32, c2x: f32, c2y: f32, x1: f32, y1: f32) -> f32 {
    let at = |t: f32| {
        let u = 1. - t;
        (
            u * u * u * x0 + 3. * u * u * t * c1x + 3. * u * t * t * c2x + t * t * t * x1,
            u * u * u * y0 + 3. * u * u * t * c1y + 3. * u * t * t * c2y + t * t * t * y1,
        )
    };
    let mut len = 0.;
    let mut prev = (x0, y0);
    for i in 1..=12 {
        let next = at(i as f32 / 12.);
        let dx = next.0 - prev.0;
        let dy = next.1 - prev.1;
        len += (dx * dx + dy * dy).sqrt();
        prev = next;
    }
    len
}

fn stroke(width: f32) -> PathBuilder {
    let mut path = PathBuilder::stroke(px(width));
    if let PathStyle::Stroke(opt) = &mut path.style {
        opt.line_cap = LineCap::Round;
        opt.line_join = LineJoin::Round;
    }
    path
}

fn paint_path(path: PathBuilder, color: Hsla, window: &mut Window) {
    if let Ok(path) = path.build() {
        window.paint_path(path, color);
    }
}

fn agent_node(
    order: usize,
    place: Place,
    agents: &[Agent],
    focus: Hot,
    map_lit: bool,
    open: Option<Sel>,
    geom: &Geom,
    skin: &Skin,
    cx: &mut Context<Gallery>,
) -> AnyElement {
    let agent = &agents[place.agent];
    let person = &PEOPLE[agent.person];
    let lit = agent_lit(focus, agent, place.agent);
    let near = agent_near(focus, agents, agent);
    let dim = if map_lit && !near { 0.4 } else { 1. };
    let expanded = open == Some(Sel::Agent(place.agent));
    let h = if skin.clean { 32. } else { 34. };
    let cap = (geom.node_w - if skin.clean { 18. } else { 22. }) * 0.5;
    let index = place.agent;
    let delay = order as f32 * 40.;
    let total = delay + 360.;
    let mut node = div()
        .id(format!("aom-a-{index}"))
        .absolute()
        .left(px(place.x))
        .top(px(place.y - h / 2.))
        .w(px(geom.node_w))
        .h(px(h))
        .pl(px(if skin.clean { 8. } else { 10. }))
        .pr(px(if skin.clean { 10. } else { 12. }))
        .flex()
        .items_center()
        .gap(px(8.))
        .bg(if expanded { skin.lift } else { skin.card })
        .shadow(if lit {
            skin.on.clone()
        } else {
            skin.rest.clone()
        })
        .text_size(px(skin.font))
        .line_height(px(h))
        .cursor_pointer()
        .on_hover(cx.listener(move |gallery, on: &bool, _, cx| {
            gallery.agent_overlap_map.point_agent(index, *on);
            cx.notify();
        }))
        .on_click(cx.listener(move |gallery, _, _, cx| {
            cx.stop_propagation();
            gallery.agent_overlap_map.press(Sel::Agent(index));
            cx.notify();
        }))
        .child(mark(
            &pixels(&format!("{}\0{}", person.id, agent.agent)),
            hue(agent.color),
            lit,
            &format!("a{index}"),
        ))
        .child(
            div()
                .max_w(px(cap))
                .flex_shrink_0()
                .overflow_hidden()
                .text_ellipsis()
                .whitespace_nowrap()
                .font_weight(emphasis(skin.clean))
                .text_color(skin.ink)
                .child(first_name(person.name).to_string()),
        )
        .child(
            div()
                .flex_1()
                .min_w(px(0.))
                .flex()
                .items_center()
                .gap(px(5.))
                .text_color(skin.muted)
                .child(glyph(agent.logo, skin.clean))
                .child(
                    div()
                        .min_w(px(0.))
                        .overflow_hidden()
                        .text_ellipsis()
                        .whitespace_nowrap()
                        .child(agent.agent.to_string()),
                ),
        );
    node = if skin.clean {
        node.rounded(px(8.))
    } else {
        node.rounded_full()
    };
    node.with_animation(
        format!("aom-fade-{index}"),
        Animation::new(Duration::from_millis(total as u64)),
        move |el, t| {
            let elapsed = t * total;
            let p = if elapsed < delay {
                0.
            } else {
                ease_std(((elapsed - delay) / 360.).min(1.))
            };
            el.opacity(p * dim)
        },
    )
    .into_any_element()
}

fn badge_node(
    order: usize,
    badge: Badge,
    agents: &[Agent],
    focus: Hot,
    map_lit: bool,
    open: Option<Sel>,
    geom: &Geom,
    skin: &Skin,
    cx: &mut Context<Gallery>,
) -> AnyElement {
    let conflict = &CONFLICTS[badge.conflict];
    let lit = conflict_lit(focus, agents, badge.conflict);
    let expanded = open == Some(Sel::Conflict(badge.conflict));
    let dim = if map_lit && !lit { 0.4 } else { 1. };
    let full_h = if skin.clean { 22. } else { 24. };
    let pad = if skin.clean { 8. } else { 10. };
    let full_w = label_w(conflict.label, skin.clean)
        .min(geom.badge_max)
        .max(pad * 2. + 8.);
    let delay = 160. + order as f32 * 50.;
    let total = delay + 360.;
    let index = badge.conflict;
    let wide = geom.wide;
    let map_w = geom.map_w;
    let x = badge.x;
    let y = badge.y;
    let clean = skin.clean;
    let mut button = div()
        .id(format!("aom-c-{index}"))
        .absolute()
        .inset_0()
        .flex()
        .items_center()
        .justify_center()
        .px(px(pad))
        .overflow_hidden()
        .bg(hue(badge_bg(conflict.severity, lit)))
        .text_size(px(12.))
        .line_height(px(full_h))
        .font_weight(emphasis(clean))
        .text_color(hue(tone_fg(conflict.severity)))
        .cursor_pointer()
        .on_hover(cx.listener(move |gallery, on: &bool, _, cx| {
            gallery.agent_overlap_map.point_conflict(index, *on);
            cx.notify();
        }))
        .on_click(cx.listener(move |gallery, _, _, cx| {
            cx.stop_propagation();
            gallery.agent_overlap_map.press(Sel::Conflict(index));
            cx.notify();
        }))
        .child(
            div()
                .min_w(px(0.))
                .overflow_hidden()
                .text_ellipsis()
                .whitespace_nowrap()
                .child(conflict.label.to_string()),
        );
    button = if clean {
        button.rounded(px(6.))
    } else {
        button.rounded_full()
    };
    if let Some(color) = ring_color(conflict.severity, lit, expanded) {
        button = button.shadow(vec![BoxShadow::new(px(0.), px(0.), hue(color))
            .blur_radius(px(0.))
            .spread_radius(px(1.))
            .inset()]);
    }
    let mut shell = div()
        .absolute()
        .left(px(if wide {
            x - full_w / 2.
        } else {
            map_w - full_w
        }))
        .top(px(y - full_h / 2.))
        .w(px(full_w))
        .h(px(full_h));
    if conflict.severity == Sev::High {
        shell = shell.child(pulse(index, clean));
    }
    shell = shell.child(button);
    shell
        .with_animation(
            format!("aom-in-{index}"),
            Animation::new(Duration::from_millis(total as u64)),
            move |el, t| {
                let elapsed = t * total;
                let p = if elapsed < delay {
                    0.
                } else {
                    ease_look(clean, ((elapsed - delay) / 360.).min(1.))
                };
                let s = 0.9 + 0.1 * p;
                let w = full_w * s;
                let h = full_h * s;
                let left = if wide { x - w / 2. } else { map_w - w };
                el.left(px(left))
                    .top(px(y - h / 2.))
                    .w(px(w))
                    .h(px(h))
                    .opacity(p * dim)
            },
        )
        .into_any_element()
}

fn pulse(index: usize, clean: bool) -> AnyElement {
    let mut ring = div().absolute().inset_0();
    ring = if clean {
        ring.rounded(px(6.))
    } else {
        ring.rounded_full()
    };
    ring.with_animation(
        format!("aom-pulse-{index}"),
        Animation::new(Duration::from_millis(2400)).repeat(),
        |el, t| {
            let u = pulse_u(t);
            let alpha = (102. * (1. - u)).round() as u32;
            el.shadow(vec![BoxShadow::new(
                px(0.),
                px(0.),
                hue(0xe5484d00 | alpha.min(255)),
            )
            .blur_radius(px(0.))
            .spread_radius(px(4. * u))])
        },
    )
    .into_any_element()
}

fn pulse_u(t: f32) -> f32 {
    let t = t.rem_euclid(1.);
    if t < 0.5 {
        ease_io(t / 0.5)
    } else {
        1. - ease_io((t - 0.5) / 0.5)
    }
}

fn pixel_opacity(phase: f32) -> f32 {
    let phase = phase.rem_euclid(1.);
    if phase < 0.5 {
        1. - 0.8 * ease_io(phase / 0.5)
    } else {
        0.2 + 0.8 * ease_io((phase - 0.5) / 0.5)
    }
}

fn mark(cells: &[u8; 9], color: Hsla, busy: bool, site: &str) -> AnyElement {
    let mut grid = div().relative().size(px(16.)).flex_shrink_0();
    for i in 0..9 {
        let on = cells[i] == 1;
        if !on && !busy {
            continue;
        }
        let col = (i % 3) as f32;
        let row = (i / 3) as f32;
        let bit = div()
            .absolute()
            .left(px(2. + col * 4.5))
            .top(px(2. + row * 4.5))
            .size(px(3.))
            .rounded(px(0.75))
            .bg(color);
        let bit = if busy {
            let delay = PX_DELAY[i];
            bit.with_animation(
                format!("aom-px-{site}-{i}"),
                Animation::new(Duration::from_millis(1200)).repeat(),
                move |el, t| el.opacity(pixel_opacity((t - delay / 1200.).rem_euclid(1.))),
            )
            .into_any_element()
        } else {
            bit.into_any_element()
        };
        grid = grid.child(bit);
    }
    grid.into_any_element()
}

fn glyph(logo: Logo, clean: bool) -> AnyElement {
    let src = match logo {
        Logo::Claude => CLAUDE.to_string(),
        Logo::Gemini => GEMINI.to_string(),
        Logo::Codex => format!(
            "<svg viewBox=\"0 0 24 24\"><path fill=\"{}\" d=\"{CODEX}\"/></svg>",
            if clean { "#000000" } else { "#171717" }
        ),
    };
    svg()
        .data(src.as_bytes())
        .size(px(14.))
        .flex_shrink_0()
        .into_any_element()
}

fn clip(text: &str, size: f32, lh: f32, weight: FontWeight, color: Hsla) -> AnyElement {
    div()
        .min_w(px(0.))
        .overflow_hidden()
        .text_ellipsis()
        .whitespace_nowrap()
        .text_size(px(size))
        .line_height(px(lh))
        .font_weight(weight)
        .text_color(color)
        .child(text.to_string())
        .into_any_element()
}

fn sev_chip(label: &str, sev: Sev, skin: &Skin) -> AnyElement {
    let mut chip = div()
        .h(px(18.))
        .px(px(if skin.clean { 6. } else { 7. }))
        .flex_shrink_0()
        .flex()
        .items_center()
        .bg(hue(badge_bg(sev, false)))
        .text_size(px(11.))
        .line_height(px(18.))
        .font_weight(emphasis(skin.clean))
        .text_color(hue(tone_fg(sev)))
        .whitespace_nowrap()
        .child(label.to_string());
    chip = if skin.clean {
        chip.rounded(px(4.))
    } else {
        chip.rounded_full()
    };
    chip.into_any_element()
}

fn popover(
    sel: Sel,
    open_n: u32,
    agents: &[Agent],
    geom: &Geom,
    skin: &Skin,
    cx: &mut Context<Gallery>,
) -> AnyElement {
    let pop_w = 272_f32.min(geom.map_w);
    let inner = pop_w - if skin.clean { 24. } else { 28. };
    let (at, body) = match sel {
        Sel::Agent(index) => {
            let Some(place) = geom.placed.iter().find(|place| place.agent == index) else {
                return div().into_any_element();
            };
            let agent = &agents[index];
            let person = &PEOPLE[agent.person];
            let h = agent_card_h(
                skin.clean,
                !person.note.is_empty(),
                agent.conflicts.len(),
                inner,
            ) + 16.;
            let x = if place.left {
                place.x
            } else {
                place.x + geom.node_w - pop_w
            };
            (
                place_pop(x, place.y, 22., h, geom.map_w, geom.h),
                agent_card(agent, person, skin),
            )
        }
        Sel::Conflict(index) => {
            let Some(badge) = geom.badges.iter().find(|badge| badge.conflict == index) else {
                return div().into_any_element();
            };
            let conflict = &CONFLICTS[index];
            let h = conflict_card_h(skin.clean, conflict.title, conflict.sides.len(), inner) + 16.;
            let x = if geom.wide {
                badge.x - pop_w / 2.
            } else {
                geom.map_w - pop_w
            };
            (
                place_pop(x, badge.y, 17., h, geom.map_w, geom.h),
                conflict_card(index, agents, inner * 0.4, skin),
            )
        }
    };
    pop_frame(open_n, at, skin, cx, body)
}

fn agent_card_h(clean: bool, note: bool, n: usize, inner: f32) -> f32 {
    let head = if clean { 36. } else { 38. };
    let note_h = if note {
        text_lines("note", inner, 6.3) * 16.
    } else {
        0.
    };
    let rows = if n == 0 {
        0.
    } else {
        n as f32 * 32. + (n - 1) as f32 * 6.
    };
    let pt = if clean { 10. } else { 12. };
    let pb = if clean { 12. } else { 14. };
    pt + head + (if note { 8. + note_h } else { 0. }) + (if n == 0 { 0. } else { 16. + rows }) + pb
}

fn conflict_card_h(clean: bool, title: &str, sides: usize, inner: f32) -> f32 {
    let title_h = text_lines(title, inner, 6.6) * 18.;
    let rows = if sides == 0 {
        0.
    } else {
        sides as f32 * 20. + (sides - 1) as f32 * 6.
    };
    let pt = if clean { 10. } else { 12. };
    let pb = if clean { 12. } else { 14. };
    pt + 18. + 8. + title_h + (if sides == 0 { 0. } else { 16. + rows }) + pb
}

fn place_pop(x: f32, y: f32, gap: f32, h: f32, map_w: f32, map_h: f32) -> PopAt {
    let w = 272_f32.min(map_w);
    let below = y + gap + h <= map_h + 40.;
    let above = y - gap - h >= -34.;
    let up = !below && (above || y > map_h / 2.);
    PopAt {
        left: x.clamp(0., (map_w - w).max(0.)),
        top: if up { y - gap - h } else { y + gap },
        up,
        w,
    }
}

fn agent_card(agent: &Agent, person: &Person, skin: &Skin) -> AnyElement {
    let mut body = div().flex().flex_col().gap(px(8.)).child(
        div()
            .flex()
            .items_center()
            .gap(px(8.))
            .min_w(px(0.))
            .child(mark(
                &pixels(&format!("{}\0{}", person.id, agent.agent)),
                hue(agent.color),
                false,
                &format!("p{}", agent.person),
            ))
            .child(
                div()
                    .min_w(px(0.))
                    .flex()
                    .flex_col()
                    .child(clip(
                        person.name,
                        if skin.clean { 13. } else { 14. },
                        18.,
                        emphasis(skin.clean),
                        skin.strong,
                    ))
                    .child(
                        div()
                            .flex()
                            .items_center()
                            .gap(px(5.))
                            .min_w(px(0.))
                            .text_color(skin.muted)
                            .child(glyph(agent.logo, skin.clean))
                            .child(clip(agent.agent, 12., 16., FontWeight::NORMAL, skin.muted)),
                    ),
            ),
    );
    if !person.note.is_empty() {
        body = body.child(
            div()
                .whitespace_normal()
                .text_size(px(12.))
                .line_height(px(16.))
                .text_color(skin.text)
                .child(person.note.to_string()),
        );
    }
    let mut list = div()
        .pt(px(8.))
        .border_t(px(0.5))
        .border_color(skin.line)
        .flex()
        .flex_col()
        .gap(px(6.));
    for &ci in &agent.conflicts {
        let conflict = &CONFLICTS[ci];
        list = list.child(
            div()
                .flex()
                .items_start()
                .gap(px(8.))
                .min_w(px(0.))
                .child(sev_chip(conflict.label, conflict.severity, skin))
                .child(
                    div()
                        .flex_1()
                        .min_w(px(0.))
                        .whitespace_normal()
                        .line_clamp(2)
                        .text_size(px(12.))
                        .line_height(px(16.))
                        .text_color(skin.text)
                        .child(conflict.title.to_string()),
                ),
        );
    }
    body.child(list).into_any_element()
}

fn conflict_card(index: usize, agents: &[Agent], name_w: f32, skin: &Skin) -> AnyElement {
    let conflict = &CONFLICTS[index];
    let mut list = div()
        .pt(px(8.))
        .border_t(px(0.5))
        .border_color(skin.line)
        .flex()
        .flex_col()
        .gap(px(6.));
    for side in conflict.sides {
        let Some(ai) = find_agent(agents, side.person, side.agent) else {
            continue;
        };
        let agent = &agents[ai];
        let person = &PEOPLE[agent.person];
        list = list.child(
            div()
                .flex()
                .items_center()
                .gap(px(8.))
                .min_w(px(0.))
                .text_size(px(13.))
                .line_height(px(18.))
                .child(mark(
                    &pixels(&format!("{}\0{}", person.id, agent.agent)),
                    hue(agent.color),
                    false,
                    &format!("c{index}-{ai}"),
                ))
                .child(
                    div()
                        .max_w(px(name_w))
                        .flex_shrink_0()
                        .overflow_hidden()
                        .text_ellipsis()
                        .whitespace_nowrap()
                        .font_weight(emphasis(skin.clean))
                        .text_color(skin.strong)
                        .child(first_name(person.name).to_string()),
                )
                .child(
                    div()
                        .flex_1()
                        .min_w(px(0.))
                        .flex()
                        .items_center()
                        .gap(px(5.))
                        .text_color(skin.muted)
                        .child(glyph(agent.logo, skin.clean))
                        .child(clip(agent.agent, 13., 18., FontWeight::NORMAL, skin.muted)),
                ),
        );
    }
    div()
        .flex()
        .flex_col()
        .gap(px(8.))
        .child(
            div()
                .flex()
                .items_center()
                .gap(px(8.))
                .min_w(px(0.))
                .child(sev_chip(conflict.label, conflict.severity, skin))
                .child(
                    div()
                        .ml_auto()
                        .flex_shrink_0()
                        .whitespace_nowrap()
                        .text_size(px(12.))
                        .line_height(px(16.))
                        .text_color(skin.muted)
                        .child(sev_word(conflict.severity)),
                ),
        )
        .child(
            div()
                .whitespace_normal()
                .text_size(px(13.))
                .line_height(px(18.))
                .text_color(skin.ink)
                .child(conflict.title.to_string()),
        )
        .child(list)
        .into_any_element()
}

fn pop_frame(
    open_n: u32,
    at: PopAt,
    skin: &Skin,
    cx: &mut Context<Gallery>,
    body: AnyElement,
) -> AnyElement {
    let clean = skin.clean;
    let up = at.up;
    let left = at.left;
    let top = at.top;
    let w = at.w;
    let mut frame = div()
        .id(format!("aom-pop-{open_n}"))
        .absolute()
        .left(px(left))
        .top(px(top))
        .w(px(w))
        .bg(skin.card)
        .shadow(skin.pop.clone())
        .pt(px(if clean { 10. } else { 12. }))
        .px(px(if clean { 12. } else { 14. }))
        .pb(px(if clean { 12. } else { 14. }))
        .text_size(px(12.))
        .line_height(px(16.))
        .text_color(skin.text)
        .on_click(cx.listener(|_, _, _, cx| cx.stop_propagation()))
        .child(body);
    frame = if clean {
        frame.rounded(px(10.))
    } else {
        frame.rounded(px(14.))
    };
    frame
        .with_animation(
            format!("aom-pop-motion-{open_n}"),
            Animation::new(Duration::from_millis(200)),
            move |el, t| {
                let p = ease_look(clean, t);
                let width = w * (0.98 + 0.02 * p);
                let dy = if up { 4. * (1. - p) } else { -4. * (1. - p) };
                el.left(px(left + (w - width) / 2.))
                    .top(px(top + dy))
                    .w(px(width))
                    .opacity(p)
            },
        )
        .into_any_element()
}

const CLAUDE: &str = r##"<svg viewBox="0 0 1200 1200"><path fill="#D97757" d="M 233.959793 800.214905 L 468.644287 668.536987 L 472.590637 657.100647 L 468.644287 650.738403 L 457.208069 650.738403 L 417.986633 648.322144 L 283.892639 644.69812 L 167.597321 639.865845 L 54.926208 633.825623 L 26.577238 627.785339 L 3.3e-05 592.751709 L 2.73832 575.27533 L 26.577238 559.248352 L 60.724873 562.228149 L 136.187973 567.382629 L 249.422867 575.194763 L 331.570496 580.026978 L 453.261841 592.671082 L 472.590637 592.671082 L 475.328857 584.859009 L 468.724915 580.026978 L 463.570557 575.194763 L 346.389313 495.785217 L 219.543671 411.865906 L 153.100723 363.543762 L 117.181267 339.060425 L 99.060455 316.107361 L 91.248367 266.01355 L 123.865784 230.093994 L 167.677887 233.073853 L 178.872513 236.053772 L 223.248367 270.201477 L 318.040283 343.570496 L 441.825592 434.738342 L 459.946411 449.798706 L 467.194672 444.64447 L 468.080597 441.020203 L 459.946411 427.409485 L 392.617493 305.718323 L 320.778564 181.932983 L 288.80542 130.630859 L 280.348999 99.865845 C 277.369171 87.221436 275.194641 76.590698 275.194641 63.624268 L 312.322174 13.20813 L 332.8591 6.604126 L 382.389313 13.20813 L 403.248352 31.328979 L 434.013519 101.71814 L 483.865753 212.537048 L 561.181274 363.221497 L 583.812134 407.919434 L 595.892639 449.315491 L 600.40271 461.959839 L 608.214783 461.959839 L 608.214783 454.711609 L 614.577271 369.825623 L 626.335632 265.61084 L 637.771851 131.516846 L 641.718201 93.745117 L 660.402832 48.483276 L 697.530334 24.000122 L 726.52356 37.852417 L 750.362549 72 L 747.060486 94.067139 L 732.886047 186.201416 L 705.100708 330.52356 L 686.979919 427.167847 L 697.530334 427.167847 L 709.61084 415.087341 L 758.496704 350.174561 L 840.644348 247.490051 L 876.885925 206.738342 L 919.167847 161.71814 L 946.308838 140.29541 L 997.61084 140.29541 L 1035.38269 196.429626 L 1018.469849 254.416199 L 965.637634 321.422852 L 921.825562 378.201538 L 859.006714 462.765259 L 819.785278 530.41626 L 823.409424 535.812073 L 832.75177 534.92627 L 974.657776 504.724915 L 1051.328979 490.872559 L 1142.818848 475.167786 L 1184.214844 494.496582 L 1188.724854 514.147644 L 1172.456421 554.335693 L 1074.604126 578.496765 L 959.838989 601.449829 L 788.939636 641.879272 L 786.845764 643.409485 L 789.261841 646.389343 L 866.255127 653.637634 L 899.194702 655.409424 L 979.812134 655.409424 L 1129.932861 666.604187 L 1169.154419 692.537109 L 1192.671265 724.268677 L 1188.724854 748.429688 L 1128.322144 779.194641 L 1046.818848 759.865845 L 856.590759 714.604126 L 791.355774 698.335754 L 782.335693 698.335754 L 782.335693 703.731567 L 836.69812 756.885986 L 936.322205 846.845581 L 1061.073975 962.81897 L 1067.436279 991.490112 L 1051.409424 1014.120911 L 1034.496704 1011.704712 L 924.885986 929.234924 L 882.604126 892.107544 L 786.845764 811.48999 L 780.483276 811.48999 L 780.483276 819.946289 L 802.550415 852.241699 L 919.087341 1027.409424 L 925.127625 1081.127686 L 916.671204 1098.604126 L 886.469849 1109.154419 L 853.288696 1103.114136 L 785.073914 1007.355835 L 714.684631 899.516785 L 657.906067 802.872498 L 650.979858 806.81897 L 617.476624 1167.704834 L 601.771851 1186.147705 L 565.530212 1200 L 535.328857 1177.046997 L 519.302124 1139.919556 L 535.328857 1066.550537 L 554.657776 970.792053 L 570.362488 894.68457 L 584.536926 800.134277 L 592.993347 768.724976 L 592.429626 766.630859 L 585.503479 767.516968 L 514.22821 865.369263 L 405.825531 1011.865906 L 320.053711 1103.677979 L 299.516815 1111.812256 L 263.919525 1093.369263 L 267.221497 1060.429688 L 287.114136 1031.114136 L 405.825531 880.107361 L 477.422913 786.52356 L 523.651062 732.483276 L 523.328918 724.671265 L 520.590698 724.671265 L 205.288605 929.395935 L 149.154434 936.644409 L 124.993355 914.01355 L 127.973183 876.885986 L 139.409409 864.80542 L 234.201385 799.570435 L 233.879227 799.8927 Z"/></svg>"##;
const CODEX: &str = r##"M22.2819 9.8211a5.9847 5.9847 0 0 0-.5157-4.9108 6.0462 6.0462 0 0 0-6.5098-2.9A6.0651 6.0651 0 0 0 4.9807 4.1818a5.9847 5.9847 0 0 0-3.9977 2.9 6.0462 6.0462 0 0 0 .7427 7.0966 5.98 5.98 0 0 0 .511 4.9107 6.051 6.051 0 0 0 6.5146 2.9001A5.9847 5.9847 0 0 0 13.2599 24a6.0557 6.0557 0 0 0 5.7718-4.2058 5.9894 5.9894 0 0 0 3.9977-2.9001 6.0557 6.0557 0 0 0-.7475-7.0729zm-9.022 12.6081a4.4755 4.4755 0 0 1-2.8764-1.0408l.1419-.0804 4.7783-2.7582a.7948.7948 0 0 0 .3927-.6813v-6.7369l2.02 1.1686a.071.071 0 0 1 .038.052v5.5826a4.504 4.504 0 0 1-4.4945 4.4944zm-9.6607-4.1254a4.4708 4.4708 0 0 1-.5346-3.0137l.142.0852 4.783 2.7582a.7712.7712 0 0 0 .7806 0l5.8428-3.3685v2.3324a.0804.0804 0 0 1-.0332.0615L9.74 19.9502a4.4992 4.4992 0 0 1-6.1408-1.6464zM2.3408 7.8956a4.485 4.485 0 0 1 2.3655-1.9728V11.6a.7664.7664 0 0 0 .3879.6765l5.8144 3.3543-2.0201 1.1685a.0757.0757 0 0 1-.071 0l-4.8303-2.7865A4.504 4.504 0 0 1 2.3408 7.872zm16.5963 3.8558L13.1038 8.364 15.1192 7.2a.0757.0757 0 0 1 .071 0l4.8303 2.7913a4.4944 4.4944 0 0 1-.6765 8.1042v-5.6772a.79.79 0 0 0-.407-.667zm2.0107-3.0231l-.142-.0852-4.7735-2.7818a.7759.7759 0 0 0-.7854 0L9.409 9.2297V6.8974a.0662.0662 0 0 1 .0284-.0615l4.8303-2.7866a4.4992 4.4992 0 0 1 6.6802 4.66zM8.3065 12.863l-2.02-1.1638a.0804.0804 0 0 1-.038-.0567V6.0742a4.4992 4.4992 0 0 1 7.3757-3.4537l-.142.0805L8.704 5.459a.7948.7948 0 0 0-.3927.6813zm1.0976-2.3654l2.602-1.4998 2.6069 1.4998v2.9994l-2.5974 1.4997-2.6067-1.4997Z"##;
const GEMINI: &str = r##"<svg viewBox="0 0 24 24"><defs><linearGradient id="aomgm" x1="0" y1="24" x2="24" y2="0" gradientUnits="userSpaceOnUse"><stop stop-color="#1C7DFF"/><stop offset="0.52" stop-color="#1C69FF"/><stop offset="1" stop-color="#B04DFF"/></linearGradient></defs><path fill="url(#aomgm)" d="M11.04 19.32Q12 21.51 12 24q0-2.49.93-4.68.96-2.19 2.58-3.81t3.81-2.55Q21.51 12 24 12q-2.49 0-4.68-.93a12.3 12.3 0 0 1-3.81-2.58 12.3 12.3 0 0 1-2.58-3.81Q12 2.49 12 0q0 2.49-.96 4.68-.93 2.19-2.55 3.81a12.3 12.3 0 0 1-3.81 2.58Q2.49 12 0 12q2.49 0 4.68.96 2.19.93 3.81 2.55t2.55 3.81"/></svg>"##;
