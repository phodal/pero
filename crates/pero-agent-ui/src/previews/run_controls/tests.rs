use super::copy::{AGENT_ID, format_clock, pixel_bits, word_like};
use super::*;

fn pump(ms: f32) -> RunControlsState {
    let mut run = RunControlsState::new();
    for _ in 0..(ms / TICK_MS).round() as i32 {
        run.tick();
    }
    run
}

#[test]
fn the_preview_clock_steers_then_drains_the_queue() {
    assert_eq!(PROMPT.chars().count(), 82);
    assert_eq!(PLAN.chars().count(), 629);
    assert_eq!(THREE.chars().count(), 323);
    assert_eq!(PACK.chars().count(), 283);
    assert_eq!(tokenize(PLAN).len(), 124);
    assert_eq!(tokenize(THREE).len(), 64);
    assert_eq!(tokenize(PACK).len(), 57);
    assert_eq!(tokenize(PLAN).into_iter().collect::<String>(), PLAN);

    let early = pump(850.);
    assert!(early.answer.is_empty() && early.phase == Phase::Running);
    assert!(pump(900.).answer.starts_with("Day "));

    let steered = pump(2_550.);
    assert_eq!(steered.steers.len(), 1);
    assert_eq!(steered.steers[0].text, STEER);
    assert!(steered.answer.ends_with("\n\n"));
    assert_eq!(steered.answer.chars().count(), 170);
    assert_eq!(word_like(&steered.answer), 33);
    assert!(!steered.answer.contains("Three"));
    assert_eq!(steered.tokens.into_iter().collect::<String>(), THREE);
    assert!(pump(2_600.).answer.contains("Three"));
    assert_eq!(pump(5_750.).phase, Phase::Running);

    let done = pump(5_800.);
    assert_eq!(done.phase, Phase::Done);
    assert_eq!(format_clock(done.took.unwrap()), "0:06");
    assert_eq!(done.queue.len(), 1);
    assert_eq!(pump(6_850.).phase, Phase::Done);

    let packed = pump(6_900.);
    assert_eq!(packed.phase, Phase::Running);
    assert_eq!(packed.prompt.as_deref(), Some(PACK_ASK));
    assert!(packed.answer.is_empty() && packed.queue.is_empty());
    assert!(pump(7_800.).answer.starts_with("March"));
    assert_eq!(format_clock(3.75), "0:04");
    assert_eq!(format_clock(7.1), "0:07");
    assert_eq!(format_clock(3_661.), "1:01:01");
    assert_eq!(
        pixel_bits(AGENT_ID),
        [true, false, true, true, false, true, false, true, false]
    );
}

#[test]
fn a_click_skips_the_scripted_steer_and_the_queue_still_drains() {
    let mut run = RunControlsState::new();
    run.nudge();
    for _ in 0..141 {
        run.tick();
    }
    assert_eq!(run.answer, PLAN);
    assert!(run.steers.is_empty() && run.phase == Phase::Running);
    run.tick();
    assert_eq!(run.phase, Phase::Done);
    assert_eq!(format_clock(run.took.unwrap()), "0:07");
    for _ in 0..22 {
        run.tick();
    }
    assert_eq!(run.phase, Phase::Running);
    assert_eq!(run.prompt.as_deref(), Some(PACK_ASK));
    assert!(run.answer.is_empty());
}

#[test]
fn controls_stop_resume_steer_and_dismiss() {
    let mut run = pump(1_000.);
    let frozen = run.answer.clone();
    let left = run.tokens.len();
    run.stop_run();
    run.tick();
    assert_eq!(run.phase, Phase::Stopped);
    assert_eq!(run.answer, frozen);
    assert_eq!(run.tokens.len(), left);
    run.resume_run();
    run.tick();
    assert_eq!(run.phase, Phase::Running);
    assert!(run.answer.len() > frozen.len());

    let mut run = RunControlsState::new();
    run.stop_run();
    run.resume_run();
    for _ in 0..17 {
        run.tick();
    }
    assert!(run.answer.is_empty());
    run.tick();
    assert!(run.answer.starts_with("Day "));

    let mut run = pump(900.);
    let rest: String = run.tokens.iter().cloned().collect();
    assert!(run.apply(RunAction::Steer, "Make it cheaper!"));
    assert!(!run.auto);
    assert_eq!(run.steers[0].text, "Make it cheaper!");
    let steered: String = run.tokens.iter().cloned().collect();
    assert_eq!(steered, format!(" Noted – make it cheaper. {rest}"));
    assert!(!run.apply(RunAction::Queue, "   "));
    assert!(run.apply(RunAction::Queue, "  bring a coat  "));
    assert_eq!(
        run.queue.back().map(|item| item.text.as_str()),
        Some("bring a coat")
    );

    let mut run = RunControlsState::new();
    run.nudge();
    for _ in 0..142 {
        run.tick();
    }
    assert_eq!(run.phase, Phase::Done);
    run.unqueue(1);
    assert!(run.queue.is_empty() && run.queue_left < 0.);
    run.tick();
    assert_eq!(run.phase, Phase::Done);
    run.apply(RunAction::Retry, "");
    assert_eq!(run.phase, Phase::Running);
    assert!(run.answer.is_empty() && run.plan);
    assert_eq!(run.prompt.as_deref(), Some(PROMPT));

    assert!(run.apply(RunAction::Queue, "bring a coat"));
    run.dismiss();
    assert_eq!(run.phase, Phase::Idle);
    assert!(run.prompt.is_none() && run.answer.is_empty());
    assert_eq!(run.queue.len(), 1);
    assert_eq!(
        run.queue.front().map(|item| item.text.as_str()),
        Some("bring a coat")
    );
    assert!(run.apply(RunAction::Steer, "Hello"));
    let script: String = run.tokens.iter().cloned().collect();
    assert!(script.starts_with("Here's a first pass at “Hello”."));

    let mut run = RunControlsState::new();
    run.set_mode(Mode::Chat);
    run.set_perm(Perm::Full);
    assert_eq!(run.perm, Perm::Ask);
    assert!((context_ratio("") - 0.34).abs() < 1e-6);
    assert!(context_ratio(&"w ".repeat(220)) >= 0.8);
    assert!((context_ratio(&"w ".repeat(400)) - 0.96).abs() < 1e-4);
}

#[test]
fn permission_menu_consumes_keys_before_the_run_shortcuts() {
    let mut run = RunControlsState::new();
    run.toggle_menu();

    assert!(matches!(
        run.key_down(RunControlsKey::End),
        KeyEffect::Consume
    ));
    assert!(matches!(
        run.key_down(RunControlsKey::Enter { alt: true }),
        KeyEffect::Consume
    ));
    assert_eq!(run.perm, Perm::Full);
    assert!(!run.menu);
    assert!(matches!(
        run.key_down(RunControlsKey::Enter { alt: true }),
        KeyEffect::Queue
    ));

    run.toggle_menu();
    assert!(matches!(
        run.key_down(RunControlsKey::Escape),
        KeyEffect::Consume
    ));
    assert!(!run.menu);
    assert_eq!(run.phase, Phase::Running);
    assert!(matches!(
        run.key_down(RunControlsKey::Escape),
        KeyEffect::Consume
    ));
    assert_eq!(run.phase, Phase::Stopped);
}
