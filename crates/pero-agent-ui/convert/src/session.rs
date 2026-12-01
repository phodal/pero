//! Evaluate the captured program using an in-memory module loader and a host
//! for the React primitives used by compiled previews.

use std::cell::{Cell, RefCell};
use std::rc::Rc;
use std::time::{Duration, Instant};

use rquickjs::loader::{BuiltinLoader, BuiltinResolver};
use rquickjs::{CatchResultExt, Context, Function, Module, Object, Runtime, Value};
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

use crate::program::ViewInput;

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Scene {
    pub tree: Vec<Node>,
    pub focus: Option<String>,
    pub scroll: Vec<ScrollRequest>,
    pub warnings: Vec<String>,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(untagged, from = "WireNode")]
pub enum Node {
    Element(Box<Element>),
    Text { id: String, text: String },
}

// The VM tags each node so decoding a subtree takes one pass. Snapshots keep
// the flat node representation used by existing CLI consumers.
#[derive(Deserialize)]
#[serde(rename_all = "lowercase")]
enum WireNode {
    Element(Box<Element>),
    Text { id: String, text: String },
}

impl From<WireNode> for Node {
    fn from(node: WireNode) -> Self {
        match node {
            WireNode::Element(element) => Self::Element(element),
            WireNode::Text { id, text } => Self::Text { id, text },
        }
    }
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Element {
    pub id: String,
    pub tag: String,
    pub attrs: BTreeMap<String, Scalar>,
    pub style: BTreeMap<String, Scalar>,
    pub events: Vec<String>,
    pub children: Vec<Node>,
    pub motion: Vec<WebAnimation>,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct WebAnimation {
    pub frames: Vec<WebFrame>,
    pub duration: Option<f64>,
    pub delay: Option<f64>,
    pub started: f64,
    pub iterations: Scalar,
    pub easing: Option<String>,
    pub fill: Option<String>,
    pub direction: Option<String>,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct WebFrame {
    pub offset: f64,
    pub style: BTreeMap<String, Scalar>,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct ScrollRequest {
    pub id: String,
    pub left: Option<f32>,
    pub top: Option<f32>,
}

#[derive(Clone, Copy, Debug, Default, Serialize)]
pub struct Bounds {
    pub x: f32,
    pub y: f32,
    pub width: f32,
    pub height: f32,
    pub scroll_left: f32,
    pub scroll_top: f32,
    pub scroll_width: f32,
    pub scroll_height: f32,
}

#[derive(Clone, Copy)]
pub struct Layout<'a> {
    pub width: f32,
    pub height: f32,
    pub bounds: &'a BTreeMap<String, Bounds>,
    pub computed: &'a Rc<ComputedStyles>,
    pub dark: bool,
    pub reduced_motion: bool,
}

pub type ComputedStyles = BTreeMap<String, BTreeMap<String, String>>;

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(untagged)]
pub enum Scalar {
    Text(String),
    Number(f64),
    Bool(bool),
}

#[cfg(feature = "gpui-preview")]
impl Scalar {
    pub fn text(&self) -> String {
        match self {
            Self::Text(value) => value.clone(),
            Self::Number(value) => value.to_string(),
            Self::Bool(value) => value.to_string(),
        }
    }
}

pub struct Session {
    context: Context,
    deadline: Rc<Cell<Instant>>,
    computed: Rc<RefCell<Rc<ComputedStyles>>>,
    #[cfg(feature = "gpui-preview")]
    pub look: String,
}

const REACT: &str = r#"
const react = globalThis.__pero.react;
const {createElement, Fragment, Children, isValidElement, cloneElement, useState, useRef,
       useId, useMemo, useCallback, useEffect, useLayoutEffect, useImperativeHandle, memo, forwardRef} = react;
export {createElement, Fragment, Children, isValidElement, cloneElement, useState, useRef,
        useId, useMemo, useCallback, useEffect, useLayoutEffect, useImperativeHandle, memo, forwardRef};
export const t = () => react;
export default react;
"#;

const JSX: &str = r#"
const runtime = globalThis.__pero.jsxRuntime;
export const {jsx, jsxs, jsxDEV, Fragment} = runtime;
export const t = () => runtime;
export default runtime;
"#;

impl Session {
    pub fn new(input: &ViewInput, look: Option<&str>) -> Result<Self, String> {
        let entry = input.program.entry(look).ok_or_else(|| {
            format!(
                "{} has no default preview export for {}",
                input.slug,
                look.unwrap_or("the captured look")
            )
        })?;
        let runtime = Runtime::new().map_err(|err| err.to_string())?;
        runtime.set_max_stack_size(2 * 1024 * 1024);
        runtime.set_memory_limit(64 * 1024 * 1024);
        let deadline = Rc::new(Cell::new(Instant::now() + Duration::from_secs(1)));
        let interrupt = deadline.clone();
        runtime.set_interrupt_handler(Some(Box::new(move || Instant::now() >= interrupt.get())));
        let mut resolver = BuiltinResolver::default();
        let mut loader = BuiltinLoader::default();
        let mut add = |path: String, contents: &str| {
            resolver.add_module(path.clone());
            loader.add_module(path, contents.as_bytes());
        };
        for script in input
            .program
            .scripts
            .iter()
            .filter(|file| file.look == entry.look)
        {
            add(script.path.clone(), &script.source);
            for name in &script.imports {
                let name = name.source.as_str();
                let file = name.strip_prefix("./");
                let shim = match (name, file) {
                    ("react", _) => REACT,
                    ("react/jsx-runtime" | "react/jsx-dev-runtime", _) => JSX,
                    (_, Some(name)) if !name.contains('/') && name.ends_with(".css") => "",
                    (_, Some(name))
                        if !name.contains('/')
                            && name.starts_with("jsx-runtime-")
                            && name.ends_with(".js") =>
                    {
                        JSX
                    }
                    (_, Some(name))
                        if !name.contains('/')
                            && name.starts_with("react-")
                            && name.ends_with(".js") =>
                    {
                        REACT
                    }
                    _ => continue,
                };
                let path =
                    file.map_or_else(|| name.to_owned(), |file| format!("{}/{file}", script.look));
                add(path, shim);
            }
        }
        runtime.set_loader(resolver, loader);
        let context = Context::full(&runtime).map_err(|err| err.to_string())?;
        let computed = Rc::new(RefCell::new(Rc::<ComputedStyles>::default()));
        let read_styles = computed.clone();
        context.with(|ctx| {
            let load = || -> rquickjs::Result<()> {
                let supports_css = Function::new(ctx.clone(), |name: String, value: String| {
                    use lightningcss::properties::{Property, PropertyId};
                    use lightningcss::stylesheet::ParserOptions;
                    matches!(
                        Property::parse_string(PropertyId::from(name.as_str()), &value, ParserOptions::default()),
                        Ok(property) if !matches!(property, Property::Unparsed(_) | Property::Custom(_))
                    )
                })?;
                ctx.globals().set("__supportsCss", supports_css)?;
                ctx.globals().set("__svgPathLength", Function::new(ctx.clone(), svg_path_length)?)?;
                ctx.globals().set("__readComputedStyle", Function::new(ctx.clone(), move |id: String| {
                    serde_json::to_string(&read_styles.borrow().get(&id)).expect("serialize computed style")
                })?)?;
                ctx.eval::<(), _>(include_str!("preview_intl.js"))?;
                ctx.eval::<(), _>(include_str!("react_preview.js"))?;
                let export: Object = Module::import(&ctx, entry.path.as_bytes())?.finish()?;
                let value: Value = export.get("default")?;
                let host: Object = ctx.globals().get("__pero")?;
                let start: Function = host.get("start")?;
                start.call::<_, ()>((value,))?;
                Ok(())
            };
            load()
                .catch(&ctx)
                .map_err(|err| format!("{}: {err}", entry.path))
        })?;
        Ok(Self {
            context,
            deadline,
            computed,
            #[cfg(feature = "gpui-preview")]
            look: entry.look.clone(),
        })
    }

    pub fn snapshot(&mut self, time_ms: f64, layout: Layout<'_>) -> Result<Scene, String> {
        *self.computed.borrow_mut() = layout.computed.clone();
        self.deadline
            .set(Instant::now() + Duration::from_millis(200));
        let json = self.context.with(|ctx| {
            let render = || -> rquickjs::Result<String> {
                for _ in 0..64 {
                    if !ctx.execute_pending_job() {
                        break;
                    }
                }
                let host: Object = ctx.globals().get("__pero")?;
                let snapshot: Function = host.get("snapshot")?;
                let geometry =
                    serde_json::to_string(layout.bounds).expect("serialize native bounds");
                snapshot.call((
                    time_ms,
                    layout.width,
                    layout.height,
                    ctx.json_parse(geometry)?,
                    layout.dark,
                    layout.reduced_motion,
                ))
            };
            render().catch(&ctx).map_err(|err| format!("render: {err}"))
        })?;
        serde_json::from_str(&json).map_err(|err| format!("rendered scene: {err}"))
    }

    #[cfg(any(feature = "gpui-preview", test))]
    pub fn dispatch(
        &mut self,
        id: &str,
        event: &str,
        input: &serde_json::Value,
    ) -> Result<bool, String> {
        self.deadline
            .set(Instant::now() + Duration::from_millis(200));
        self.context.with(|ctx| {
            let send = || -> rquickjs::Result<bool> {
                let host: Object = ctx.globals().get("__pero")?;
                let dispatch: Function = host.get("dispatch")?;
                dispatch.call((id, event, ctx.json_parse(input.to_string())?))
            };
            send().catch(&ctx).map_err(|err| format!("{event}: {err}"))
        })
    }
}

fn svg_path_length(path: String) -> f64 {
    use kurbo::{CubicBez, ParamCurveArclen, Point, QuadBez};
    use svgtypes::SimplePathSegment::*;
    let mut current = Point::ZERO;
    let mut start = Point::ZERO;
    let mut distance = 0.;
    for part in svgtypes::SimplifyingPathParser::from(path.as_str()).map_while(Result::ok) {
        match part {
            MoveTo { x, y } => {
                current = Point::new(x, y);
                start = current;
            }
            LineTo { x, y } => {
                let end = Point::new(x, y);
                distance += current.distance(end);
                current = end;
            }
            CurveTo {
                x1,
                y1,
                x2,
                y2,
                x,
                y,
            } => {
                let end = Point::new(x, y);
                distance += CubicBez::new(current, Point::new(x1, y1), Point::new(x2, y2), end)
                    .arclen(0.01);
                current = end;
            }
            Quadratic { x1, y1, x, y } => {
                let end = Point::new(x, y);
                distance += QuadBez::new(current, Point::new(x1, y1), end).arclen(0.01);
                current = end;
            }
            ClosePath => {
                distance += current.distance(start);
                current = start;
            }
        }
    }
    distance
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::program::{Import, Program, Script};

    #[test]
    fn component_state_effects_and_events_reach_the_resolved_tree() {
        let dep = Script {
            path: "clean/component.js".to_owned(), look: "clean".to_owned(), role: "component".to_owned(),
            source: "import { jsx } from 'react/jsx-runtime'; export const Button = props => jsx('button', {...props});".to_owned(),
            imports: vec![Import { source: "react/jsx-runtime".to_owned(), names: vec!["jsx".to_owned()] }],
            default_export: false,
        };
        let demo = Script {
            path: "clean/demo.js".to_owned(),
            look: "clean".to_owned(),
            role: "demo".to_owned(),
            source: r#"
                import {useEffect, useState} from 'react';
                import {jsx} from 'react/jsx-runtime';
                import {Button} from './component.js';
                export default function Example() {
                    const [count, set] = useState(0);
                    useEffect(() => {
                        const id = setTimeout(() => set(value => value + 2), 40);
                        const frame = requestAnimationFrame(() => set(value => value + 4));
                        return () => { clearTimeout(id); cancelAnimationFrame(frame); };
                    }, []);
                    return jsx('section', {onClick: () => set(value => value + 100),
                        onPointerDownCapture: event => {
                            if (event.nativeEvent.isTrusted) set(value => value + 8);
                        },
                        children: jsx(Button, {
                            onClick: event => {event.stopPropagation(); set(value => value + 1)},
                            onKeyDown: event => {if (event.key === 'Escape') set(0)},
                            children: count ? 'Updated ' + count : 'Ready',
                        })
                    });
                }
            "#
            .to_owned(),
            imports: ["react", "react/jsx-runtime", "./component.js"]
                .into_iter()
                .map(|source| Import {
                    source: source.to_owned(),
                    names: Vec::new(),
                })
                .collect(),
            default_export: true,
        };
        let input = ViewInput {
            slug: "fixture".to_owned(),
            program: Program {
                scripts: vec![dep, demo],
            },
            #[cfg(feature = "gpui-preview")]
            structure: crate::program::ViewStructure {
                stylesheets: Vec::new(),
            },
        };
        let mut session = Session::new(&input, None).unwrap();
        let bounds = BTreeMap::new();
        let layout = Layout {
            width: 800.,
            height: 600.,
            bounds: &bounds,
            computed: &Default::default(),
            dark: false,
            reduced_motion: false,
        };
        let inspect = |scene: Scene, expected: &str| {
            assert!(scene.warnings.is_empty(), "{:?}", scene.warnings);
            let Node::Element(section) = &scene.tree[0] else {
                panic!("section")
            };
            let Node::Element(button) = &section.children[0] else {
                panic!("button")
            };
            assert_eq!(button.tag, "button");
            assert!(matches!(&button.children[0], Node::Text {text, ..} if text == expected));
            button.id.clone()
        };
        let id = inspect(session.snapshot(0., layout).unwrap(), "Ready");
        inspect(session.snapshot(8.3, layout).unwrap(), "Updated 4");
        session
            .dispatch(
                &id,
                "onPointerDown",
                &serde_json::json!({"isTrusted": true}),
            )
            .unwrap();
        session
            .dispatch(&id, "onClick", &serde_json::json!({}))
            .unwrap();
        inspect(session.snapshot(20., layout).unwrap(), "Updated 13");
        inspect(session.snapshot(41., layout).unwrap(), "Updated 15");
        session
            .dispatch(&id, "onKeyDown", &serde_json::json!({"key":"Escape"}))
            .unwrap();
        inspect(session.snapshot(42., layout).unwrap(), "Ready");
    }
}
