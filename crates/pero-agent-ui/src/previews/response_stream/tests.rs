use super::*;

fn at(ms: f32) -> ResponseStreamState {
    let mut state = ResponseStreamState::new();
    let steps = (ms / 50.).round() as i32;
    for _ in 0..steps {
        state.tick();
    }
    state
}

#[test]
fn demo_clock_matches_the_web_script() {
    assert_eq!(LEAD.len(), BEND_AT);
    assert_eq!(words().len(), 83);
    assert_eq!(lead_count(), 55);
    assert_eq!(gates(83, 55), (33, 43, 55, 61, 71));
    assert_eq!(
        mark_bits("atlas"),
        [false, false, false, true, false, true, true, true, true]
    );
    assert_eq!(meta_line(), "6.4s \u{00b7} 182 tokens");

    let thinking = at(50.);
    assert_eq!(thinking.pos, 0);
    assert_eq!(thinking.phase, Phase::Streaming);

    let first = at(100.);
    assert_eq!(first.pos, 1);
    assert!(prefix(first.pos).starts_with("Roll "));

    let stopped = at(3_000.);
    assert_eq!(stopped.phase, Phase::Stopped);
    assert_eq!(stopped.pos, 33);
    assert!(prefix(stopped.pos).ends_with("payment. "));
    assert!(!stopped.steer);

    let resumed = at(4_900.);
    assert_eq!(resumed.phase, Phase::Streaming);
    assert_eq!(resumed.pos, 33);

    let steered = at(5_800.);
    assert!(steered.steer);
    assert!(!steered.queue);
    assert!(prefix(steered.pos).ends_with("keeping "));

    let bent = at(6_900.);
    assert!(bent.bend);
    assert!(bent.steer);
    assert_eq!(prefix(bent.pos).len(), BEND_AT);
    assert!(head_end(bent.pos, bent.bend).is_none());

    let queued = at(7_450.);
    assert!(queued.steer && queued.queue);
    assert!(head_end(queued.pos, queued.bend).is_some());

    let steered_off = at(7_800.);
    assert!(!steered_off.steer);
    assert!(steered_off.queue);
    assert_eq!(steered_off.pos, 65);

    let failed = at(8_350.);
    assert_eq!(failed.phase, Phase::Failed);
    assert_eq!(failed.pos, 71);
    assert!(failed.queue);

    let retried = at(10_950.);
    assert_eq!(retried.phase, Phase::Streaming);
    assert_eq!(retried.pos, 71);

    let done = at(12_050.);
    assert_eq!(done.phase, Phase::Done);
    assert_eq!(done.pos, 83);
    assert!(prefix(done.pos).ends_with("next."));
    assert!(done.queue);
    assert!(done.bend);

    let reset = at(17_250.);
    assert_eq!(reset.pos, 0);
    assert_eq!(reset.phase, Phase::Streaming);
    assert!(!reset.steer && !reset.queue && !reset.bend);

    let mut paused = at(1_000.);
    let pos = paused.pos;
    let motion = paused.motion;
    paused.apply(&ResponseStreamEvent::Pause);
    paused.tick();
    assert_eq!(paused.pos, pos);
    assert_eq!(paused.motion, motion);
}
