//! Motion and lift for surfaces that change form above the Workbench.
use crate::{MOTION_SPRING_DAMPING, MOTION_SURFACE_MS};
use std::time::Duration;

pub fn surface_motion() -> Duration {
    Duration::from_millis(MOTION_SURFACE_MS as u64)
}

/// Unit step response of a damped spring. It overshoots slightly and settles
/// at the end of [`surface_motion`], matching `--pero-motion-spring`.
pub fn spring(t: f32) -> f32 {
    if t >= 1. {
        return 1.;
    }
    let t = t.max(0.);
    let damping = MOTION_SPRING_DAMPING;
    let omega = 6.2 / damping;
    let damped = omega * (1. - damping * damping).sqrt();
    let decay = (-damping * omega * t).exp();
    1. - decay * ((damped * t).cos() + (damping * omega / damped) * (damped * t).sin())
}

/// A neutral ambient shadow under a faint transmission in the cool focus tone.
#[cfg(any(target_family = "wasm", feature = "native"))]
pub fn floating_shadow(cool: gpui_kit::Hsla, dark: bool) -> Vec<gpui_kit::BoxShadow> {
    use gpui_kit::{BoxShadow, hsla, px};
    vec![
        BoxShadow::new(px(0.), px(8.), hsla(0., 0., 0., if dark { 0.42 } else { 0.12 }))
            .blur_radius(px(24.))
            .spread_radius(px(-4.)),
        BoxShadow::new(px(0.), px(1.), cool.opacity(if dark { 0.18 } else { 0.1 }))
            .blur_radius(px(3.)),
    ]
}

#[cfg(test)]
mod tests {
    use super::spring;

    #[test]
    fn the_spring_starts_at_rest_overshoots_slightly_and_settles() {
        let samples: Vec<f32> = (0..=64).map(|step| spring(step as f32 / 64.)).collect();
        let peak = samples.iter().copied().fold(0., f32::max);
        assert_eq!(samples[0], 0.);
        assert_eq!(samples[64], 1.);
        assert!(peak > 1. && peak < 1.05, "peak {peak}");
        assert!((spring(0.999) - 1.).abs() < 0.01);
        assert!(samples.windows(2).take(16).all(|pair| pair[1] > pair[0]), "the rise is monotonic");
    }
}
