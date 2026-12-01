//! Token Flow — sources, models, and outcomes for one refund answer.
//!
//! The gallery ticks every 50ms. `tick` always advances the wave, pixel, and
//! number clocks. The script advances only while `auto` is set; a click clears it.

use gpui_kit::prelude::*;
use gpui_kit::*;

use super::gallery::Gallery;
use super::lanes::Look;
use super::token_flow_draw::*;

const DT: f32 = 0.05;
const HOLD0: f32 = 0.7;
const HOLD: f32 = 1.05;
const HOLD_END: f32 = 9.;
const FADE: f32 = 0.42;
const STEPS: i32 = 22;
const REACH: f32 = HOLD0 + 21. * HOLD;
const FADE_AT: f32 = REACH + HOLD_END;
const CYCLE: f32 = FADE_AT + FADE;
const PREV_TOKENS: f32 = 381_000.;
const PREV_COST: f32 = 1.82;
const FLOW_MS: f32 = 1_000.;
const MIX_MS: f32 = 260.;
const NUM_MS: f32 = 900.;

pub(super) struct TokenFlowState {
    pub(super) auto: bool,
    clock: f32,
    script: f32,
    fade_in: f32,
    opacity: f32,
    unit_cost: bool,
    mix: f32,
    tok: [f32; 24],
    usd: [f32; 24],
    ntok: [f32; 24],
    nusd: [f32; 24],
    rtok: f32,
    rusd: f32,
    born: [f32; 24],
    hover: Option<u8>,
    hover_at: f32,
    open: Option<u8>,
    opened_at: f32,
    wave_live: bool,
    wave_at: f32,
    busy_at: f32,
    flat_badge: bool,
    badge_at: f32,
}

impl TokenFlowState {
    pub(super) fn new() -> Self {
        Self {
            auto: true,
            clock: 0.,
            script: 0.,
            fade_in: 0.,
            opacity: 1.,
            unit_cost: false,
            mix: 0.,
            tok: [0.; 24],
            usd: [0.; 24],
            ntok: [0.; 24],
            nusd: [0.; 24],
            rtok: PREV_TOKENS,
            rusd: PREV_COST,
            born: [-1.; 24],
            hover: None,
            hover_at: 0.,
            open: None,
            opened_at: 0.,
            wave_live: true,
            wave_at: 0.,
            busy_at: 0.,
            flat_badge: true,
            badge_at: 0.,
        }
    }

    pub(super) fn tick(&mut self) {
        self.clock += DT;
        if self.auto {
            self.advance();
        }
        self.lerp();
        self.sync();
    }

    fn advance(&mut self) {
        self.script += DT;
        if self.script >= CYCLE {
            self.script = 0.;
            self.fade_in = 0.4;
        }
        if self.fade_in > 0. {
            let t = 1. - self.fade_in / 0.4;
            self.opacity = ease(t, 0.25, 0.1, 0.25, 1.);
            self.fade_in = (self.fade_in - DT).max(0.);
        } else if self.script >= FADE_AT {
            let t = ((self.script - FADE_AT) / 0.4).clamp(0., 1.);
            self.opacity = 1. - ease(t, 0.25, 0.1, 0.25, 1.);
        } else {
            self.opacity = 1.;
        }
    }

    fn lerp(&mut self) {
        let (tok, usd) = targets(self.progress());
        let streaming = self.streaming();
        let ref_tok = side_max(&tok).max(if streaming { PREV_TOKENS } else { 0. });
        let ref_usd = side_max(&usd).max(if streaming { PREV_COST } else { 0. });
        let eps_t = (tok.iter().sum::<f32>() * 2e-4).max(1e-6);
        let eps_u = (usd.iter().sum::<f32>() * 2e-4).max(1e-6);
        let flow = 1. - (-(DT * 1000.) / FLOW_MS).exp();
        let mix_rate = 1. - (-(DT * 1000.) / MIX_MS).exp();
        let num_rate = 1. - (-(DT * 1000.) / NUM_MS).exp();
        approach(&mut self.rtok, ref_tok, flow, eps_t, false);
        approach(&mut self.rusd, ref_usd, flow, eps_u, false);
        for i in 0..24 {
            approach(&mut self.tok[i], tok[i], flow, eps_t, false);
            approach(&mut self.usd[i], usd[i], flow, eps_u, false);
            approach(&mut self.ntok[i], tok[i], num_rate, eps_t, true);
            approach(&mut self.nusd[i], usd[i], num_rate, eps_u, true);
            if self.tok[i] > 1. || tok[i] > 1. {
                if self.born[i] < 0. {
                    self.born[i] = self.clock;
                }
            } else {
                self.born[i] = -1.;
            }
        }
        let mix_to = if self.unit_cost { 1. } else { 0. };
        approach(&mut self.mix, mix_to, mix_rate, 0.004, false);
    }

    fn sync(&mut self) {
        let streaming = self.streaming();
        if streaming {
            if self.busy_at < 0. {
                self.busy_at = self.clock;
            }
        } else {
            self.busy_at = -1.;
        }
        if streaming != self.wave_live {
            self.wave_live = streaming;
            self.wave_at = self.clock;
        }
        if streaming != self.flat_badge {
            self.flat_badge = streaming;
            self.badge_at = self.clock;
        }
    }

    fn step(&self) -> i32 {
        if self.script < HOLD0 { 0 } else { (((self.script - HOLD0) / HOLD).floor() as i32 + 1).min(STEPS) }
    }

    fn progress(&self) -> f32 {
        self.step() as f32 / STEPS as f32
    }

    fn streaming(&self) -> bool {
        self.step() < STEPS
    }

    fn elapsed(&self) -> f32 {
        if self.busy_at < 0. { 0. } else { (self.clock - self.busy_at) * 1_000. }
    }
}

fn approach(cur: &mut f32, to: f32, rate: f32, eps: f32, snap_down: bool) {
    if (to - *cur).abs() <= eps || (snap_down && to < *cur) {
        *cur = to;
    } else {
        *cur += (to - *cur) * rate;
    }
}

#[path = "token_flow_view.rs"]
mod view;

pub(super) use view::token_flow_view;
