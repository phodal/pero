use super::{AgentPlanState, Drag, Phase, Step, ease_css, ease_out};

pub(super) fn pad_top(clean: bool) -> f32 {
    if clean { 0. } else { 2. }
}

fn row_base(step: &Step, clean: bool) -> f32 {
    let bare = step.detail.is_empty() && step.tool.is_empty();
    if clean {
        if bare { 36. } else { 54. }
    } else if bare {
        40.
    } else {
        60.
    }
}

fn phase_h(step: &Step, phase: Phase, clean: bool) -> f32 {
    let extra = if phase == Phase::Failed { if clean { 58. } else { 60. } } else { 0. };
    row_base(step, clean) + extra
}

pub(super) fn shown_h(step: &Step, clock: f32, clean: bool, draft_t: f32) -> f32 {
    let now = phase_h(step, step.phase, clean);
    let prev = phase_h(step, step.prev_phase, clean);
    let grown = if step.phase_at < 0. {
        now
    } else {
        let t = ease_out(((clock - step.phase_at) / 260.).clamp(0., 1.));
        prev + (now - prev) * t
    };
    // Default's remove control is 24px tall with margin-top -2px, so a bare
    // draft row is 2px taller than the 20px title line.
    let bare = step.detail.is_empty() && step.tool.is_empty();
    let full = grown + if !clean && bare { 2. * draft_t } else { 0. };
    if step.dying_at < 0. {
        return full;
    }
    full * (1. - ease_out(((clock - step.dying_at) / 260.).clamp(0., 1.)))
}

pub(super) fn dying_opacity(step: &Step, clock: f32) -> f32 {
    if step.dying_at < 0. {
        1.
    } else {
        1. - ease_css(((clock - step.dying_at) / 180.).clamp(0., 1.))
    }
}

fn nudge_off(step: &Step, clock: f32) -> f32 {
    if step.nudge_at < 0. {
        return 0.;
    }
    step.nudge * (1. - ease_out(((clock - step.nudge_at) / 420.).clamp(0., 1.)))
}

fn order_off(state: &AgentPlanState, id: u32, clean: bool) -> f32 {
    if state.prev_at < 0. {
        return 0.;
    }
    let t = ease_out(((state.clock - state.prev_at) / 420.).clamp(0., 1.));
    if t >= 1. {
        return 0.;
    }
    let Some(old) = state.prev.iter().position(|item| *item == id) else {
        return 0.;
    };
    let Some(new) = state.steps.iter().position(|step| step.id == id) else {
        return 0.;
    };
    (y_of(&state.prev, old, state, clean) - y_of_now(new, state, clean)) * (1. - t)
}

fn y_of(order: &[u32], index: usize, state: &AgentPlanState, clean: bool) -> f32 {
    order
        .iter()
        .take(index)
        .filter_map(|id| state.steps.iter().find(|step| step.id == *id))
        .map(|step| shown_h(step, state.clock, clean, state.inset.get(state.clock)))
        .sum()
}

fn y_of_now(index: usize, state: &AgentPlanState, clean: bool) -> f32 {
    state
        .steps
        .iter()
        .take(index)
        .map(|step| shown_h(step, state.clock, clean, state.inset.get(state.clock)))
        .sum()
}

pub(super) fn drag_shift(drag: &Drag, index: usize) -> f32 {
    if index == drag.from {
        return drag.dy;
    }
    let h = drag.heights.get(drag.from).copied().unwrap_or(0.);
    if drag.from < drag.to && index > drag.from && index <= drag.to {
        -h
    } else if drag.to < drag.from && index >= drag.to && index < drag.from {
        h
    } else {
        0.
    }
}

pub(super) fn row_top(state: &AgentPlanState, index: usize, clean: bool) -> f32 {
    if let Some(drag) = &state.drag {
        return drag.tops.get(index).copied().unwrap_or(0.) + drag_shift(drag, index);
    }
    let step = &state.steps[index];
    pad_top(clean)
        + y_of_now(index, state, clean)
        + order_off(state, step.id, clean)
        + nudge_off(step, state.clock)
}
