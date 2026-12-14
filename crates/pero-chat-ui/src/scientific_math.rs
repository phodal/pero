//! LaTeX presentation values. Typesetting is never a scientific validity check.
use latex_rust::{MathFont, MathStyle, SvgOptions, layout, parse, render_svg};
use sha2::{Digest, Sha256};
use std::sync::OnceLock;

/// Identity of the formula source. Display position and numbering are not part of it.
pub fn formula_citation(source: &str) -> String {
    format!("formula:{:x}", Sha256::digest(source.as_bytes()))
}

/// A prepared formula retains its source even when the renderer cannot handle it.
#[derive(Clone, Debug)]
pub struct Formula {
    pub source: String,
    pub display: Result<FormulaDisplay, String>,
}

#[derive(Clone, Debug)]
pub struct FormulaDisplay {
    pub svg: String,
    pub width_em: f32,
    pub height_em: f32,
    pub baseline_em: f32,
}

impl Formula {
    pub fn prepare(source: &str, block: bool) -> Self {
        static FONT: OnceLock<Result<MathFont, String>> = OnceLock::new();
        let display = (|| {
            if source.len() > 16 * 1024 {
                return Err("Formula exceeds 16 KiB; split it into smaller expressions".into());
            }
            let font = FONT
                .get_or_init(|| MathFont::stix_two_math().map_err(|e| e.to_string()))
                .as_ref()
                .map_err(Clone::clone)?;
            let ast = parse(source).map_err(|e| e.to_string())?;
            let tree = layout(
                &ast,
                font,
                if block {
                    MathStyle::Display
                } else {
                    MathStyle::Text
                },
            )
            .map_err(|e| e.to_string())?;
            let svg = render_svg(&tree, font, &SvgOptions::new()).map_err(|e| e.to_string())?;
            Ok(FormulaDisplay {
                svg,
                width_em: f32::from_bits(tree.width.to_ieee32_bits()),
                height_em: f32::from_bits((&tree.height + &tree.depth).to_ieee32_bits()),
                baseline_em: f32::from_bits(tree.height.to_ieee32_bits()),
            })
        })();
        Self {
            source: source.into(),
            display,
        }
    }
}

#[cfg(any(target_family = "wasm", feature = "native"))]
pub mod view {
    use super::{formula_citation, Formula};
    use gpui_kit::{
        base::text::{
            InlineElement, InlineRenderContext, MarkdownNode, MarkdownParseContext, MarkdownPlugin,
        },
        component::ActiveTheme as _,
        prelude::*,
        *,
    };
    use markdown::mdast::Node;

    pub struct MathPlugin {
        pub block: bool,
        pub actions: bool,
    }

    impl MarkdownPlugin for MathPlugin {
        fn name(&self) -> &str {
            if self.block {
                "pero-equation"
            } else {
                "pero-inline-math"
            }
        }
        fn is_block(&self) -> bool {
            self.block
        }

        fn parse(&self, node: &Node, cx: &MarkdownParseContext<'_>) -> Option<MarkdownNode> {
            let source = match node {
                Node::Math(math) if self.block => &math.value,
                Node::InlineMath(math) if !self.block => &math.value,
                _ => return None,
            };
            // Dollar prices remain prose. Explicit mathematical content uses the
            // parser's normal code/escape boundaries; never rewrite the source.
            if !self.block
                && source.starts_with(|c: char| c.is_ascii_digit())
                && source.contains(" and ")
            {
                return None;
            }
            Some(
                MarkdownNode::new(self.name(), Formula::prepare(source, self.block))
                    .text(source.clone())
                    .markdown(cx.node_source(node).unwrap_or(source).to_owned()),
            )
        }

        fn render(
            &self,
            node: &MarkdownNode,
            _window: &mut Window,
            cx: &mut App,
        ) -> impl IntoElement {
            let formula = node.data::<Formula>().expect("prepared formula");
            let font = pero_theme::UiAppearance::global(cx).typography.chat * 1.2;
            if !self.actions {
                return match &formula.display {
                    Ok(display) => div().w_full().min_w_0().child(
                        div()
                            .id("formula-scroll")
                            .flex_1()
                            .min_w_0()
                            .overflow_x_scroll()
                            .child(svg().data(display.svg.as_bytes()).w(px(display.width_em * font)).h(px(display.height_em * font)).text_color(cx.theme().foreground)),
                    ),
                    Err(_) => div().child(node.as_markdown().to_owned()),
                }
                .into_any_element();
            }
            let chrome = pero_theme::Chrome::from_app(cx);
            let source = formula.source.clone();
            let citation = formula_citation(&formula.source);
            let identity = node.source_range().map(|r| r.start).unwrap_or_default();
            div()
                .id(SharedString::from(format!("equation-{identity}")))
                .w_full()
                .min_w_0()
                .flex()
                .items_start()
                .gap_2()
                .my_2()
                .p_4()
                .rounded_lg()
                .bg(chrome.palette.surface_muted)
                .child(match &formula.display {
                    Ok(display) => div()
                        .id("formula-scroll")
                        .flex_1()
                        .min_w_0()
                        .overflow_x_scroll()
                        .child(
                            div()
                                .flex()
                                .justify_center()
                                .min_w(px(display.width_em * font))
                                .child(
                                    svg()
                                        .data(display.svg.as_bytes())
                                        .w(px(display.width_em * font))
                                        .h(px(display.height_em * font))
                                        .text_color(cx.theme().foreground),
                                ),
                        )
                        .into_any_element(),
                    Err(error) => div()
                        .flex_1()
                        .min_w_0()
                        .flex()
                        .flex_col()
                        .gap_1()
                        .child(formula.source.clone())
                        .child(
                            div()
                                .text_sm()
                                .text_color(cx.theme().danger)
                                .child(format!("Cannot display formula: {error}")),
                        )
                        .into_any_element(),
                })
                .child(
                    div()
                        .flex()
                        .flex_col()
                        .gap_1()
                        .child(
                            pero_theme::ghost_icon_button("copy-equation", chrome, cx)
                                .flex_shrink_0()
                                .accessibility_label("Copy formula source")
                                .tooltip("Copy formula source")
                                .icon(gpui_kit::component::IconName::Copy)
                                .on_click(move |_, _, cx| {
                                    cx.write_to_clipboard(ClipboardItem::new_string(source.clone()))
                                }),
                        )
                        .child(
                            pero_theme::action_button(
                                SharedString::from(format!("cite-equation-{identity}")),
                                "Cite",
                                pero_theme::ActionKind::Ghost,
                                chrome,
                                cx,
                            )
                            .flex_shrink_0()
                            .accessibility_label("Copy stable formula reference")
                            .tooltip("Copy stable formula reference")
                            .on_click(move |_, _, cx| {
                                cx.write_to_clipboard(ClipboardItem::new_string(citation.clone()))
                            }),
                        ),
                )
                .into_any_element()
        }

        fn render_inline(
            &self,
            node: &MarkdownNode,
            context: &InlineRenderContext,
            _window: &mut Window,
            _cx: &mut App,
        ) -> Option<InlineElement> {
            let formula = node.data::<Formula>()?;
            match &formula.display {
                Ok(display) => Some(
                    InlineElement::new(
                        svg()
                            .data(display.svg.as_bytes())
                            .w(context.font_size() * display.width_em)
                            .h(context.font_size() * display.height_em)
                            .text_color(context.text_style().color),
                    )
                    .with_baseline(context.font_size() * display.baseline_em),
                ),
                // Preserve original delimiters for unsupported inline syntax.
                Err(_) => Some(InlineElement::new(
                    div().child(node.as_markdown().to_owned()),
                )),
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn scientific_expressions_preserve_source_and_report_local_failures() {
        for (source, valid) in [
            (
                r"\rho\left(\frac{\partial\mathbf{u}}{\partial t}+\mathbf{u}\cdot\nabla\mathbf{u}\right)=-\nabla p+\mu\nabla^2\mathbf{u}+\mathbf{f}",
                true,
            ),
            (
                r"\begin{aligned}\min_{\mathbf{u}_{0:T-1}}\quad&\sum_{t=0}^{T-1}\left(\mathbf{x}_t^\top Q\mathbf{x}_t+\mathbf{u}_t^\top R\mathbf{u}_t\right)\\\mathrm{s.t.}\quad&\mathbf{x}_{t+1}=A\mathbf{x}_t+B\mathbf{u}_t\end{aligned}",
                true,
            ),
            (r"\begin{bmatrix}1&2\\3&4\end{bmatrix}", true),
            (r"X_{ij}\sim\operatorname{NB}(\mu_{ij},\theta_j)", true),
            (r"\mathrm{2H_2+O_2\longrightarrow 2H_2O}", true),
            (r"\frac{1}{", false),
            (r"\notACommand{x}", false),
        ] {
            for block in [false, true] {
                let formula = Formula::prepare(source, block);
                assert_eq!(formula.source, source);
                assert_eq!(formula_citation(source), formula_citation(source));
                assert_ne!(formula_citation(source), formula_citation(&(source.to_owned() + "x")));
                assert_eq!(
                    formula.display.is_ok(),
                    valid,
                    "{source}: {:?}",
                    formula.display
                );
                if let Ok(display) = formula.display {
                    assert!(display.width_em > 0. && display.height_em > 0.);
                    assert!(display.svg.contains("<path"));
                    assert!(
                        !display.svg.contains("<text"),
                        "fonts must be self contained"
                    );
                }
            }
        }
    }
}
