use gpui_kit::{KeyDownEvent, Keystroke};

use super::{AgentPlanEvent, AgentPlanState, Mode, Phase};
use crate::look::Look;

fn key(name: &str, character: Option<&str>) -> KeyDownEvent {
    KeyDownEvent {
        keystroke: Keystroke {
            modifiers: Default::default(),
            key: name.into(),
            key_char: character.map(str::to_owned),
        },
        is_held: false,
        prefer_character_input: false,
    }
}

fn advance(state: &mut AgentPlanState, millis: u64) {
    for _ in 0..millis / 50 {
        state.tick();
    }
}

#[test]
fn manual_rename_stops_autoplay_and_keeps_only_committed_text() {
    let mut plan = AgentPlanState::new();
    let look = Look::Clean;

    for (id, replacement, finish) in [(1, "R", "enter"), (2, "L", "escape")] {
        plan.apply(&AgentPlanEvent::NameDown { id, clicks: 2 }, look);
        plan.apply(&AgentPlanEvent::RowKey { id, key: key(replacement, Some(replacement)) }, look);
        plan.apply(&AgentPlanEvent::RowKey { id, key: key(finish, None) }, look);
    }

    advance(&mut plan, 4_000);
    assert!(plan.mode == Mode::Draft);
    assert_eq!(plan.steps[0].title, "R");
    assert_eq!(plan.steps[1].title, "Summarize product launches");
    assert_eq!(plan.steps[2].id, 3);
}

#[test]
fn draft_steps_can_be_added_removed_and_reordered_by_drag() {
    for look in [Look::Clean, Look::Default] {
        let mut plan = AgentPlanState::new();
        plan.apply(&AgentPlanEvent::AddDown, look);
        plan.apply(&AgentPlanEvent::AddKey(key("X", Some("X"))), look);
        plan.apply(&AgentPlanEvent::AddKey(key("enter", None)), look);
        assert_eq!(plan.steps.last().map(|step| step.title.as_str()), Some("X"));

        plan.apply(&AgentPlanEvent::Remove(2), look);
        advance(&mut plan, 300);
        plan.apply(&AgentPlanEvent::GripDown { id: 1, y: 120. }, look);
        plan.apply(&AgentPlanEvent::DragMove(190.), look);
        plan.apply(&AgentPlanEvent::DragEnd, look);

        let order: Vec<_> = plan.snapshot(look).rows.iter().map(|step| step.id).collect();
        assert_eq!(order, [3, 1, 4, 5, 6]);
    }
}

#[test]
fn autoplay_retries_the_failed_step_then_restarts_the_plan() {
    let mut plan = AgentPlanState::new();

    advance(&mut plan, 1_500);
    assert_eq!(plan.steps[2].id, 4);
    advance(&mut plan, 6_900);
    assert!(plan.mode == Mode::Running);
    assert!(matches!(plan.steps[3].phase, Phase::Failed));
    assert_eq!(plan.steps[3].id, 3);

    advance(&mut plan, 1_650);
    assert!(matches!(plan.steps[3].phase, Phase::Failed));
    advance(&mut plan, 300);
    assert!(matches!(plan.steps[3].phase, Phase::Active));
    assert!(plan.steps[..3].iter().all(|step| step.phase == Phase::Done));

    advance(&mut plan, 2_300);
    assert!(plan.mode == Mode::Done);
    advance(&mut plan, 3_550);
    assert!(plan.mode == Mode::Done);
    plan.tick();
    assert!(plan.mode == Mode::Draft);
    let order: Vec<_> = plan.steps.iter().map(|step| step.id).collect();
    assert_eq!(order, [1, 2, 3, 4, 5]);
    assert!(plan.steps.iter().all(|step| step.phase == Phase::Pending));
}

#[test]
fn manual_run_requires_retry_and_preserves_earlier_completed_steps() {
    let mut plan = AgentPlanState::new();
    let look = Look::Default;
    plan.apply(&AgentPlanEvent::TakeOver, look);
    plan.apply(&AgentPlanEvent::Run, look);

    advance(&mut plan, 4_150);
    assert!(matches!(plan.steps[2].phase, Phase::Failed));
    advance(&mut plan, 10_000);
    assert!(plan.mode == Mode::Running);
    assert!(matches!(plan.steps[2].phase, Phase::Failed));
    assert!(matches!(plan.steps[3].phase, Phase::Pending));

    plan.apply(&AgentPlanEvent::Retry(3), look);
    advance(&mut plan, 250);
    assert!(matches!(plan.steps[2].phase, Phase::Active));
    assert!(plan.steps[..2].iter().all(|step| step.phase == Phase::Done));

    advance(&mut plan, 3_550);
    assert!(plan.mode == Mode::Done);
    assert!(plan.steps.iter().all(|step| step.phase == Phase::Done));
}
