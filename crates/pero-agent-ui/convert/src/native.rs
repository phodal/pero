//! Native preview for an arbitrary captured program.

mod dom;
mod grid;
mod layout;
mod styles;
mod svg;
mod transitions;
mod translation;

use std::collections::{BTreeMap, HashMap};
use std::rc::Rc;
use std::time::Instant;

use gpui_kit::Element as _;
use gpui_kit::component::input::{Input, InputEvent, InputState};
use gpui_kit::prelude::*;
use gpui_kit::*;
use serde_json::{Value, json};

use crate::program::ViewInput;
use crate::session::{ComputedStyles, Element, Node, Scalar, Scene, Session};

use dom::Interaction;
use grid::GridColumns;
use layout::{MeasuredElement, Measurements, layout, length};
use styles::{Cascade, Environment, Properties};
use svg::svg_image;
use transitions::Transitions;

pub fn computed_styles(
    input: &ViewInput,
    look: &str,
    scene: &Scene,
) -> BTreeMap<String, Properties> {
    Cascade::new(&input.structure.stylesheets, look).compute(
        &scene.tree,
        &Interaction::default(),
        Environment {
            width: 1000.,
            height: 750.,
            dark: false,
            reduced_motion: false,
        },
    )
}

pub fn open(input: ViewInput, look: Option<&str>) -> Result<(), String> {
    let session = Session::new(&input, look)?;
    let cascade = Cascade::new(&input.structure.stylesheets, &session.look);
    let title = input.slug;
    gpui_kit::application().run(move |cx| {
        gpui_kit::init(cx);
        let options = WindowOptions {
            window_bounds: Some(WindowBounds::Windowed(Bounds::centered(
                None,
                size(px(1100.), px(780.)),
                cx,
            ))),
            ..Default::default()
        };
        let result = gpui_kit::open_window(options, cx, move |window, cx| {
            window.set_window_title(&title);
            cx.new(|_| Preview {
                session,
                cascade,
                start: Instant::now(),
                interaction: Interaction::default(),
                focus: HashMap::new(),
                bounds: Rc::default(),
                computed: Rc::default(),
                scroll: HashMap::new(),
                inputs: HashMap::new(),
                motions: HashMap::new(),
                error: None,
            })
        });
        if let Err(error) = result {
            eprintln!("open GPUI preview: {error}");
            cx.quit();
        }
    });
    Ok(())
}

struct Preview {
    session: Session,
    cascade: Cascade,
    start: Instant,
    interaction: Interaction,
    focus: HashMap<String, FocusHandle>,
    bounds: Measurements,
    computed: Rc<ComputedStyles>,
    scroll: HashMap<String, ScrollHandle>,
    inputs: HashMap<String, TextField>,
    motions: HashMap<String, Motion>,
    error: Option<String>,
}

struct TextField {
    state: Entity<InputState>,
    _subscription: Subscription,
}

struct Motion {
    animation: (Option<String>, Option<String>),
    started: f64,
    transitions: Transitions,
}

impl Preview {
    fn dispatch(&mut self, id: &str, name: &str, input: Value, cx: &mut Context<Self>) -> bool {
        let prevented = match self.session.dispatch(id, name, &input) {
            Ok(prevented) => prevented,
            Err(error) => {
                self.error = Some(error);
                false
            }
        };
        cx.notify();
        prevented
    }

    fn paint_tree(
        &mut self,
        scene: Scene,
        time: f64,
        env: Environment,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let mut style = self.cascade.compute(&scene.tree, &self.interaction, env);
        self.focus.retain(|id, _| style.contains_key(id));
        self.interaction.hovered.retain(|id| style.contains_key(id));
        self.inputs.retain(|id, _| style.contains_key(id));
        self.motions.retain(|id, _| style.contains_key(id));
        self.scroll.retain(|id, _| style.contains_key(id));
        for (id, values) in &mut style {
            let animation = (
                styles::animation_text(values),
                values.get("animation-name").cloned(),
            );
            if animation.0.is_none() && !values.contains_key("transition") {
                self.motions.remove(id);
                continue;
            }
            let motion = self.motions.entry(id.clone()).or_insert_with(|| Motion {
                animation: animation.clone(),
                started: time,
                transitions: Transitions::new(values.clone()),
            });
            if motion.animation != animation {
                motion.animation = animation;
                motion.started = time;
            }
            motion.transitions.sample(values, time, env.reduced_motion);
            self.cascade.sample(values, time - motion.started, env);
        }
        for node in &scene.tree {
            styles::sample_web(node, &mut style, time, env.reduced_motion);
        }
        let root = div()
            .id("native-preview")
            .size_full()
            .overflow_y_scroll()
            .bg(rgb(if env.dark { 0x171719 } else { 0xf8f8fa }))
            .text_color(rgb(if env.dark { 0xf8f8fa } else { 0x202124 }))
            .flex()
            .flex_col()
            .gap(px(12.))
            .p(px(24.))
            .children(
                self.error
                    .as_ref()
                    .or_else(|| scene.warnings.first())
                    .map(|message| {
                        div()
                            .text_sm()
                            .text_color(rgb(if env.dark { 0xffae9f } else { 0x9a2a17 }))
                            .child(message.clone())
                    }),
            )
            .children(
                scene
                    .tree
                    .iter()
                    .map(|node| self.node(node, &style, None, window, cx)),
            )
            .into_any_element();
        if let Some(id) = scene.focus {
            let focus = self.focus.get(&id).cloned().or_else(|| {
                self.inputs
                    .get(&id)
                    .map(|input| input.state.read(cx).focus_handle(cx))
            });
            if let Some(focus) = focus {
                focus.focus(window, cx);
                self.set_focus(&id, cx);
            }
        }
        for request in scene.scroll {
            if let Some(scroll) = self.scroll.get(&request.id) {
                let offset = scroll.offset();
                let max = scroll.max_offset();
                let x = request.left.map_or(offset.x, |left| {
                    -px(left.clamp(0.0, f32::from(max.x).abs()))
                });
                let y = request
                    .top
                    .map_or(offset.y, |top| -px(top.clamp(0.0, f32::from(max.y).abs())));
                scroll.set_offset(point(x, y));
            }
        }
        self.computed = Rc::new(style);
        root
    }

    fn node(
        &mut self,
        node: &Node,
        styles: &BTreeMap<String, Properties>,
        focus_parent: Option<&str>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        match node {
            Node::Text { text, .. } => div().min_w_0().child(text.clone()).into_any_element(),
            Node::Element(element) => {
                let rendered = self.element(element, styles, focus_parent, window, cx);
                MeasuredElement::new(
                    rendered,
                    &styles[&element.id],
                    element.id.clone(),
                    self.bounds.clone(),
                    self.scroll.get(&element.id).cloned(),
                )
                .into_any()
            }
        }
    }

    fn element(
        &mut self,
        node: &Element,
        styles: &BTreeMap<String, Properties>,
        focus_parent: Option<&str>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let properties = &styles[&node.id];
        let grid = GridColumns::read(properties);
        let mut element = layout(
            div().id(node.id.clone()),
            &node.tag,
            properties,
            grid.is_some(),
        );
        let editable = matches!(node.tag.as_str(), "input" | "textarea")
            && !matches!(node.attrs.get("type"), Some(Scalar::Text(ty)) if matches!(ty.as_str(), "checkbox" | "radio" | "range"));
        let disabled = matches!(node.attrs.get("disabled"), Some(Scalar::Bool(true)));
        let accepts_pointer = !disabled
            && properties
                .get("pointer-events")
                .is_none_or(|value| value != "none");
        let has_pointer = node
            .events
            .iter()
            .any(|name| name.starts_with("onPointer") || name.starts_with("onMouse"));
        let focusable = !disabled
            && !editable
            && (matches!(node.tag.as_str(), "button" | "a" | "input")
                || node.attrs.contains_key("tabIndex")
                || node.events.iter().any(|name| name.starts_with("onKey")));
        if focusable {
            let focus = self
                .focus
                .entry(node.id.clone())
                .or_insert_with(|| cx.focus_handle())
                .clone();
            element = element.track_focus(&focus);
            let index = match node.attrs.get("tabIndex") {
                Some(Scalar::Number(index)) => *index as isize,
                _ => 0,
            };
            if index >= 0 {
                element = element.tab_index(index);
            }
        }
        let tag = node.tag.clone();
        if ["overflow", "overflow-x", "overflow-y"]
            .into_iter()
            .any(|key| {
                properties
                    .get(key)
                    .is_some_and(|value| matches!(value.as_str(), "auto" | "scroll"))
            })
        {
            let scroll = self
                .scroll
                .entry(node.id.clone())
                .or_insert_with(ScrollHandle::new);
            element = element.track_scroll(scroll);
        }
        let is_button = matches!(tag.as_str(), "button" | "a")
            || matches!(node.attrs.get("role"), Some(Scalar::Text(role)) if role == "button");
        let click_focus = focusable.then_some(node.id.as_str()).or(focus_parent);
        if !disabled && !editable {
            if accepts_pointer {
                let focus = click_focus.and_then(|id| {
                    self.focus
                        .get(id)
                        .cloned()
                        .map(|focus| (id.to_owned(), focus))
                });
                let id = node.id.clone();
                let checked = matches!(node.attrs.get("checked"), Some(Scalar::Bool(true)));
                let selectable = node.tag == "input";
                element = element.on_click(cx.listener(move |this, _, window, cx| {
                    if let Some((focus_id, focus)) = &focus {
                        focus.focus(window, cx);
                        this.set_focus(focus_id, cx);
                    }
                    this.dispatch(&id, "onClick", json!({"button": 0}), cx);
                    if selectable {
                        this.dispatch(&id, "onChange", json!({"checked": !checked}), cx);
                    }
                    cx.stop_propagation();
                }));
            }
            if focusable {
                let id = node.id.clone();
                element =
                    element.on_key_down(cx.listener(move |this, event: &KeyDownEvent, _, cx| {
                        this.set_focus(&id, cx);
                        let key =
                            browser_key(&event.keystroke.key, event.keystroke.key_char.as_deref());
                        let modifiers = event.keystroke.modifiers;
                        let prevented = this.dispatch(
                            &id,
                            "onKeyDown",
                            json!({
                                "key": key, "shiftKey": modifiers.shift, "altKey": modifiers.alt,
                                "ctrlKey": modifiers.control, "metaKey": modifiers.platform,
                                "isTrusted": true,
                            }),
                            cx,
                        );
                        if is_button && !prevented && matches!(key.as_str(), "Enter" | " ") {
                            this.dispatch(&id, "onClick", json!({"button": 0}), cx);
                        }
                        if prevented || key != "Tab" {
                            cx.stop_propagation();
                        }
                    }));
            }
        }
        // Hover and active state also drive stylesheet selectors.
        if accepts_pointer {
            let id = node.id.clone();
            element = element.on_hover(cx.listener(move |this, entered, _, cx| {
                if *entered {
                    this.interaction.hovered.insert(id.clone());
                } else {
                    this.interaction.hovered.remove(&id);
                }
                if has_pointer {
                    this.dispatch(
                        &id,
                        if *entered {
                            "onPointerEnter"
                        } else {
                            "onPointerLeave"
                        },
                        json!({}),
                        cx,
                    );
                    this.dispatch(
                        &id,
                        if *entered {
                            "onMouseEnter"
                        } else {
                            "onMouseLeave"
                        },
                        json!({}),
                        cx,
                    );
                } else {
                    cx.notify();
                }
            }));
        }
        if accepts_pointer {
            let id = node.id.clone();
            element = element.on_mouse_down(
                MouseButton::Left,
                cx.listener(move |this, event: &MouseDownEvent, _, cx| {
                    this.interaction.pressed = Some(id.clone());
                    let input = pointer(event.position, 0);
                    this.dispatch(&id, "onPointerDown", input.clone(), cx);
                    this.dispatch(&id, "onMouseDown", input, cx);
                    cx.stop_propagation();
                }),
            );
            let id = node.id.clone();
            element = element.on_mouse_up(
                MouseButton::Left,
                cx.listener(move |this, event: &MouseUpEvent, _, cx| {
                    this.interaction.pressed = None;
                    let input = pointer(event.position, 0);
                    this.dispatch(&id, "onPointerUp", input.clone(), cx);
                    this.dispatch(&id, "onMouseUp", input, cx);
                    cx.stop_propagation();
                }),
            );
            if has_pointer
                && node
                    .events
                    .iter()
                    .any(|name| matches!(name.as_str(), "onPointerMove" | "onMouseMove"))
            {
                let id = node.id.clone();
                element = element.on_mouse_move(cx.listener(
                    move |this, event: &MouseMoveEvent, _, cx| {
                        let input = pointer(event.position, 0);
                        this.dispatch(&id, "onPointerMove", input.clone(), cx);
                        this.dispatch(&id, "onMouseMove", input, cx);
                    },
                ));
            }
        }

        if editable {
            let id = node.id.clone();
            let field = self.inputs.entry(id.clone()).or_insert_with(|| {
                let placeholder = node
                    .attrs
                    .get("placeholder")
                    .map(Scalar::text)
                    .unwrap_or_default();
                let initial = node
                    .attrs
                    .get("value")
                    .or_else(|| node.attrs.get("defaultValue"))
                    .map(Scalar::text)
                    .unwrap_or_default();
                let state = cx.new(|cx| {
                    InputState::new(window, cx)
                        .placeholder(placeholder)
                        .default_value(initial)
                });
                let subscription = cx.subscribe_in(
                    &state,
                    window,
                    move |this, input, event: &InputEvent, _, cx| match event {
                        InputEvent::Change => {
                            let value = input.read(cx).value();
                            let payload = json!({"value": value.as_ref()});
                            this.dispatch(&id, "onInput", payload.clone(), cx);
                            this.dispatch(&id, "onChange", payload, cx);
                        }
                        InputEvent::Focus => this.set_focus(&id, cx),
                        InputEvent::Blur => {
                            if this.interaction.focused.as_deref() == Some(&id) {
                                this.interaction.focused = None;
                                this.dispatch(&id, "onBlur", json!({}), cx);
                            }
                        }
                        InputEvent::PressEnter { secondary, shift } => {
                            this.dispatch(
                                &id,
                                "onKeyDown",
                                json!({"key":"Enter", "metaKey": secondary, "shiftKey": shift}),
                                cx,
                            );
                        }
                    },
                );
                TextField {
                    state,
                    _subscription: subscription,
                }
            });
            if let Some(expected) = node.attrs.get("value").map(Scalar::text) {
                if field.state.read(cx).value().as_ref() != expected {
                    field
                        .state
                        .update(cx, |state, cx| state.set_value(expected, window, cx));
                }
            }
            return element
                .child(Input::new(&field.state).disabled(disabled))
                .into_any_element();
        }
        if node.tag == "svg" {
            let width = properties
                .get("width")
                .map(String::as_str)
                .and_then(length)
                .or_else(|| {
                    node.attrs
                        .get("width")
                        .and_then(|value| length(&value.text()))
                });
            let height = properties
                .get("height")
                .map(String::as_str)
                .and_then(length)
                .or_else(|| {
                    node.attrs
                        .get("height")
                        .and_then(|value| length(&value.text()))
                });
            let mut image = img(svg_image(node, styles));
            if let Some(width) = width {
                image = image.w(width);
            }
            if let Some(height) = height {
                image = image.h(height);
            }
            return element.child(image).into_any_element();
        }
        let children = grid::rendered_children(&node.children, styles);
        if let Some(grid) = grid {
            element = element.children(grid.rows(&children, |child| {
                self.node(child, styles, click_focus, window, cx)
            }));
        } else {
            element = element.children(
                children
                    .into_iter()
                    .map(|child| self.node(child, styles, click_focus, window, cx)),
            );
        }
        element.into_any_element()
    }

    fn set_focus(&mut self, id: &str, cx: &mut Context<Self>) {
        if self.interaction.focused.as_deref() == Some(id) {
            return;
        }
        if let Some(previous) = self.interaction.focused.replace(id.to_owned()) {
            self.dispatch(&previous, "onBlur", json!({}), cx);
        }
        self.dispatch(id, "onFocus", json!({}), cx);
    }
}

impl Render for Preview {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        window.request_animation_frame();
        let time = self.start.elapsed().as_secs_f64() * 1000.0;
        let size = window.viewport_size();
        let env = Environment {
            width: f32::from(size.width),
            height: f32::from(size.height),
            dark: matches!(
                window.appearance(),
                WindowAppearance::Dark | WindowAppearance::VibrantDark
            ),
            reduced_motion: cx.reduce_motion(),
        };
        if let Some(id) = self
            .focus
            .iter()
            .find(|(_, handle)| handle.is_focused(window))
            .map(|(id, _)| id.clone())
        {
            self.set_focus(&id, cx);
        }
        let scene = {
            let bounds = self.bounds.borrow();
            self.session.snapshot(
                time,
                crate::session::Layout {
                    width: env.width,
                    height: env.height,
                    bounds: &bounds,
                    computed: &self.computed,
                    dark: env.dark,
                    reduced_motion: env.reduced_motion,
                },
            )
        };
        self.bounds.borrow_mut().clear();
        match scene {
            Ok(scene) => self.paint_tree(scene, time, env, window, cx),
            Err(error) => div().p(px(24.)).child(error).into_any_element(),
        }
    }
}

fn pointer(position: Point<Pixels>, button: u8) -> Value {
    json!({"clientX": f32::from(position.x), "clientY": f32::from(position.y), "button": button, "isTrusted": true})
}

fn browser_key(key: &str, character: Option<&str>) -> String {
    match key {
        "enter" => "Enter",
        "escape" => "Escape",
        "space" => " ",
        "backspace" => "Backspace",
        "delete" => "Delete",
        "tab" => "Tab",
        "up" => "ArrowUp",
        "down" => "ArrowDown",
        "left" => "ArrowLeft",
        "right" => "ArrowRight",
        _ => character.unwrap_or(key),
    }
    .to_owned()
}
