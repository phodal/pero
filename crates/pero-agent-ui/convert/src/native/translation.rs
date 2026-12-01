//! Apply CSS translations to painting and hit testing without changing flow layout.

use gpui_kit::*;
use lightningcss::{
    properties::transform::{Transform, TransformList, Translate},
    traits::Parse,
    values::{
        calc::{Calc, MathFunction},
        length::LengthPercentage,
    },
};

use super::styles::Properties;

#[derive(Clone, Copy, Default)]
struct Distance {
    ratio: f32,
    pixels: f32,
}

impl Distance {
    fn at(self, extent: Pixels) -> Pixels {
        extent * self.ratio + px(self.pixels)
    }

    fn read(value: &LengthPercentage) -> Option<Self> {
        match value {
            LengthPercentage::Dimension(px) => Some(Self {
                pixels: px.to_px()?,
                ratio: 0.0,
            }),
            LengthPercentage::Percentage(pct) => Some(Self {
                ratio: pct.0,
                pixels: 0.0,
            }),
            LengthPercentage::Calc(expr) => Self::evaluate(expr),
        }
    }

    fn evaluate(expr: &Calc<LengthPercentage>) -> Option<Self> {
        match expr {
            Calc::Value(value) => Self::read(value),
            Calc::Sum(a, b) => Some(Self::evaluate(a)?.add(Self::evaluate(b)?)),
            Calc::Product(scale, value) => Some(Self::evaluate(value)?.scale(*scale)),
            Calc::Function(function) => match function.as_ref() {
                MathFunction::Calc(value) => Self::evaluate(value),
                _ => None,
            },
            _ => None,
        }
    }

    fn add(self, other: Self) -> Self {
        Self {
            ratio: self.ratio + other.ratio,
            pixels: self.pixels + other.pixels,
        }
    }

    fn scale(self, factor: f32) -> Self {
        Self {
            ratio: self.ratio * factor,
            pixels: self.pixels * factor,
        }
    }

    fn css(self) -> String {
        if self.ratio == 0.0 {
            format!("{}px", self.pixels)
        } else if self.pixels == 0.0 {
            format!("{}%", self.ratio * 100.0)
        } else {
            let sign = if self.pixels < 0.0 { "-" } else { "+" };
            format!(
                "calc({}% {sign} {}px)",
                self.ratio * 100.0,
                self.pixels.abs()
            )
        }
    }
}

#[derive(Clone, Copy, Default)]
pub(super) struct Translation {
    x: Distance,
    y: Distance,
}

impl Translation {
    pub fn read(style: &Properties) -> Self {
        let translate = style
            .get("translate")
            .and_then(|value| Self::individual(value));
        let transform = style
            .get("transform")
            .and_then(|value| Self::transform(value));
        translate
            .unwrap_or_default()
            .add(transform.unwrap_or_default())
    }

    pub fn offset(self, size: Size<Pixels>) -> Point<Pixels> {
        point(self.x.at(size.width), self.y.at(size.height))
    }

    fn individual(value: &str) -> Option<Self> {
        match Translate::parse_string(value).ok()? {
            Translate::None => Some(Self::default()),
            Translate::XYZ { x, y, z } if z.to_px() == Some(0.0) => Some(Self {
                x: Distance::read(&x)?,
                y: Distance::read(&y)?,
            }),
            _ => None,
        }
    }

    fn transform(value: &str) -> Option<Self> {
        let mut offset = Self::default();
        for transform in TransformList::parse_string(value).ok()?.0 {
            match transform {
                Transform::Translate(x, y) => {
                    offset.x = offset.x.add(Distance::read(&x)?);
                    offset.y = offset.y.add(Distance::read(&y)?);
                }
                Transform::TranslateX(x) => offset.x = offset.x.add(Distance::read(&x)?),
                Transform::TranslateY(y) => offset.y = offset.y.add(Distance::read(&y)?),
                _ => return None,
            }
        }
        Some(offset)
    }

    fn add(self, other: Self) -> Self {
        Self {
            x: self.x.add(other.x),
            y: self.y.add(other.y),
        }
    }
}

pub(super) fn interpolate(name: &str, left: &str, right: &str, t: f64) -> Option<String> {
    let read = match name {
        "transform" => Translation::transform,
        "translate" => Translation::individual,
        _ => return None,
    };
    let t = t as f32;
    let a = read(left)?;
    let b = read(right)?;
    let x = a.x.scale(1.0 - t).add(b.x.scale(t)).css();
    let y = a.y.scale(1.0 - t).add(b.y.scale(t)).css();
    Some(if name == "transform" {
        format!("translate({x}, {y})")
    } else {
        format!("{x} {y}")
    })
}

#[cfg(test)]
mod tests {
    use super::{Translation, interpolate};
    use gpui_kit::px;

    #[test]
    fn interpolates_translations_against_the_element_size() {
        let value = interpolate(
            "transform",
            "translateY(calc(-100% + 3px))",
            "translateY(-100%)",
            0.5,
        )
        .unwrap();
        let transform = Translation::transform(&value).unwrap();
        let individual = Translation::individual("-50% 0").unwrap();
        let offset = individual.add(transform);
        assert_eq!(offset.x.at(px(200.)), px(-100.));
        assert_eq!(offset.y.at(px(40.)), px(-38.5));
    }
}
