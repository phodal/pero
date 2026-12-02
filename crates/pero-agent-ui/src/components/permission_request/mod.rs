//! Controlled permission request and decision receipt.

use std::rc::Rc;
use std::time::Duration;

use gpui_kit::base::animation::{EffectTransition, cubic_bezier};
use gpui_kit::prelude::*;
use gpui_kit::*;

use crate::look::Look;

mod answer;
mod prompt;
mod result;
mod skin;

use skin::{Skin, skin, soft_shadow};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Scope {
    Once,
    Timed,
    Always,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Risk {
    Risky,
    Destructive,
}

pub(crate) struct PermissionRun {
    pub(crate) id: u32,
    pub(crate) stamp: u32,
    pub(crate) panel: PermissionPanel,
}

pub(crate) enum PermissionPanel {
    Pending(PermissionPrompt),
    Resolved(PermissionResult),
}

pub(crate) struct PermissionPrompt {
    pub(crate) heading: PermissionHeading,
    pub(crate) reason: String,
    pub(crate) items: PermissionItems,
    pub(crate) answer: PermissionAnswer,
}

pub(crate) struct PermissionHeading {
    pub(crate) name: String,
    pub(crate) action: String,
    pub(crate) title_link: String,
    pub(crate) detail: String,
    pub(crate) risk: Risk,
    pub(crate) risk_label: String,
    pub(crate) avatar: AnyElement,
    pub(crate) tool: AnyElement,
    pub(crate) badge: AnyElement,
}

pub(crate) struct PermissionItems {
    pub(crate) heading: String,
    pub(crate) total: usize,
    pub(crate) rows: Vec<PermissionRow>,
    pub(crate) expanded: bool,
    pub(crate) disclosure: Option<String>,
}

pub(crate) struct PermissionRow {
    pub(crate) label: String,
    pub(crate) meta: PermissionMetadata,
    pub(crate) icon: AnyElement,
}

pub(crate) enum PermissionMetadata {
    None,
    Text(String),
    Diff { add: u16, del: u16 },
}

pub(crate) struct PermissionScope {
    pub(crate) scope: Scope,
    pub(crate) label: String,
}

pub(crate) struct PermissionAnswer {
    pub(crate) selected: Scope,
    pub(crate) scopes: Vec<PermissionScope>,
    pub(crate) hint: Option<String>,
    pub(crate) risk: Risk,
    pub(crate) deny: PermissionActionLabel,
    pub(crate) allow: PermissionActionLabel,
}

pub(crate) struct PermissionActionLabel {
    pub(crate) text: String,
    pub(crate) shortcut: String,
}

pub(crate) struct PermissionResult {
    pub(crate) icon: AnyElement,
    pub(crate) head: String,
    pub(crate) action_suffix: String,
    pub(crate) note: String,
    pub(crate) button: String,
    pub(crate) drain: Option<f32>,
}

pub(crate) struct PermissionRequestSnapshot {
    pub(crate) runs: Vec<PermissionRun>,
}

pub(crate) struct PermissionArtworkPalette {
    pub(crate) logo: f32,
    pub(crate) strong: Hsla,
    pub(crate) row: Hsla,
    pub(crate) warning: Hsla,
    pub(crate) danger: Hsla,
    pub(crate) ok: Hsla,
    pub(crate) muted: Hsla,
}

pub(crate) fn permission_artwork_palette(look: Look) -> PermissionArtworkPalette {
    let sk = skin(look);
    PermissionArtworkPalette {
        logo: sk.logo,
        strong: sk.strong,
        row: sk.icon,
        warning: sk.warn_fg,
        danger: sk.danger_fg,
        ok: sk.ok,
        muted: sk.muted,
    }
}

#[derive(Clone, Copy)]
pub(crate) enum PermissionRequestEvent {
    Halt,
    Choose { id: u32, scope: Scope },
    ToggleDetails(u32),
    Allow(u32),
    Deny(u32),
    Clear(u32),
}

type PermissionRequestHandler = Rc<dyn Fn(&PermissionRequestEvent, &mut Window, &mut App)>;

#[derive(gpui_kit::IntoElement)]
pub(crate) struct PermissionRequestCard {
    snapshot: PermissionRequestSnapshot,
    look: Look,
    on_event: Option<PermissionRequestHandler>,
}

impl PermissionRequestCard {
    pub(crate) fn new(snapshot: PermissionRequestSnapshot, look: Look) -> Self {
        Self {
            snapshot,
            look,
            on_event: None,
        }
    }

    pub(crate) fn on_event(
        mut self,
        listener: impl Fn(&PermissionRequestEvent, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_event = Some(Rc::new(listener));
        self
    }
}

impl RenderOnce for PermissionRequestCard {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let skin = skin(self.look);
        let on_event = self.on_event;
        let cards = self
            .snapshot
            .runs
            .into_iter()
            .map(|run| run_card(run, &skin, &on_event));
        div()
            .id("pr-demo")
            .w(px(420.))
            .flex()
            .flex_col()
            .items_center()
            .gap(px(10.))
            .font_family("Inter")
            .text_size(px(skin.font))
            .line_height(px(20.))
            .text_color(skin.text)
            .on_click(click(&on_event, PermissionRequestEvent::Halt))
            .children(cards)
    }
}

fn click(
    on_event: &Option<PermissionRequestHandler>,
    event: PermissionRequestEvent,
) -> impl Fn(&ClickEvent, &mut Window, &mut App) + 'static {
    let listener = on_event.clone();
    move |_, window, cx| {
        if let Some(listener) = &listener {
            listener(&event, window, cx);
        }
    }
}

fn run_card(
    run: PermissionRun,
    skin: &Skin,
    on_event: &Option<PermissionRequestHandler>,
) -> AnyElement {
    let PermissionRun { id, stamp, panel } = run;
    let ease = ease_of(skin.clean);
    let inner = match panel {
        PermissionPanel::Resolved(verdict) => rise(
            result::result_row(id, stamp, verdict, skin, on_event),
            format!("pr-result-{id}-{stamp}"),
            300,
            3.,
            ease,
        ),
        PermissionPanel::Pending(request) => rise(
            prompt::ask_panel(id, stamp, request, skin, on_event),
            format!("pr-ask-{id}-{stamp}"),
            260,
            3.,
            ease,
        ),
    };
    rise(
        frame(skin, id, inner, on_event),
        format!("pr-run-{id}"),
        320,
        6.,
        ease_demo,
    )
}

fn frame(
    skin: &Skin,
    id: u32,
    body: AnyElement,
    on_event: &Option<PermissionRequestHandler>,
) -> Stateful<Div> {
    let card = div()
        .id(format!("pr-card-{id}"))
        .w(px(skin.width))
        .on_click(click(on_event, PermissionRequestEvent::Halt));
    if skin.clean {
        card.rounded(px(skin.card_r))
            .bg(skin.card)
            .overflow_hidden()
            .shadow(soft_shadow(true))
            .child(body)
    } else {
        card.p(px(4.))
            .rounded(px(skin.outer_r))
            .bg(skin.tray)
            .overflow_hidden()
            .child(div().rounded(px(skin.card_r)).overflow_hidden().child(body))
    }
}

fn rise<E: IntoElement + Styled + 'static>(
    el: E,
    id: impl Into<ElementId>,
    ms: u64,
    dy: f32,
    ease: fn(f32) -> f32,
) -> AnyElement {
    EffectTransition::new(Duration::from_millis(ms))
        .ease(ease)
        .slide_y(px(dy), px(0.))
        .fade(0., 1.)
        .apply(el.relative(), id)
        .into_any_element()
}

fn rise_later<E: IntoElement + Styled + 'static>(
    el: E,
    id: String,
    ms: u64,
    delay: u64,
    dy: f32,
    ease: fn(f32) -> f32,
) -> AnyElement {
    if delay == 0 {
        return rise(el, id, ms, dy, ease);
    }
    el.relative()
        .with_animations(
            id,
            vec![
                Animation::new(Duration::from_millis(delay)),
                Animation::new(Duration::from_millis(ms)).with_easing(ease),
            ],
            move |el, ix, t| {
                let u = if ix == 0 { 0. } else { t };
                el.top(px(dy * (1. - u))).opacity(u.max(0.001))
            },
        )
        .into_any_element()
}

fn ease_demo(t: f32) -> f32 {
    cubic_bezier(0.32, 0.72, 0.24, 1.)(t)
}
fn ease_clean(t: f32) -> f32 {
    ease_demo(t)
}
fn ease_soft(t: f32) -> f32 {
    cubic_bezier(0.22, 1., 0.36, 1.)(t)
}

fn ease_of(clean: bool) -> fn(f32) -> f32 {
    if clean { ease_clean } else { ease_soft }
}
