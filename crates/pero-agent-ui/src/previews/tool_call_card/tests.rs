use super::*;

fn at(ms: f32) -> ToolCallCardState {
    let mut state = ToolCallCardState::new();
    let steps = (ms / 50.) as i32;
    for _ in 0..steps {
        state.tick();
    }
    state
}

#[test]
fn steps_land_on_the_demo_marks() {
    assert_eq!(step_of(0.), 0);
    assert_eq!(step_of(1_499.), 0);
    assert_eq!(step_of(1_500.), 1);
    assert_eq!(step_of(2_699.), 1);
    assert_eq!(step_of(2_700.), 2);
    assert_eq!(step_of(4_299.), 2);
    assert_eq!(step_of(4_300.), 3);
    assert_eq!(step_of(5_399.), 3);
    assert_eq!(step_of(5_400.), 4);
    assert_eq!(step_of(6_699.), 4);
    assert_eq!(step_of(6_700.), 5);
    assert_eq!(step_of(7_999.), 5);
    assert_eq!(step_of(8_000.), 6);
}

#[test]
fn statuses_and_copy_follow_the_script() {
    assert_eq!(phase(CallId::Search, 0), ToolCallStatus::Running);
    assert_eq!(
        summary_of(CallId::Search, 0),
        "Searching the web for 'CRM pricing 2026'"
    );
    assert_eq!(phase(CallId::Search, 1), ToolCallStatus::Success);
    assert_eq!(
        summary_of(CallId::Search, 1),
        "Searched the web for 'CRM pricing 2026'"
    );
    assert_eq!(phase(CallId::Fetch, 1), ToolCallStatus::Running);
    assert_eq!(summary_of(CallId::Fetch, 2), "Reading hubspot.com/pricing");
    assert_eq!(phase(CallId::Fetch, 2), ToolCallStatus::Error);
    assert_eq!(phase(CallId::Fetch, 3), ToolCallStatus::Running);
    assert_eq!(phase(CallId::Fetch, 4), ToolCallStatus::Success);
    assert_eq!(summary_of(CallId::Fetch, 4), "Read hubspot.com/pricing");
    assert_eq!(phase(CallId::Deals, 4), ToolCallStatus::Running);
    assert_eq!(summary_of(CallId::Deals, 4), "Looking up open deals");
    assert_eq!(phase(CallId::Deals, 5), ToolCallStatus::Success);
    assert_eq!(
        summary_of(CallId::Deals, 5),
        "Found 4 open deals in negotiation"
    );
    assert!(busy(0) && busy(1) && !busy(2) && busy(3) && busy(4) && !busy(5));
    assert_eq!(failed_count(2), 1);
    assert_eq!(failed_count(5), 0);
    assert_eq!(used_label(2), "Used 2 tools");
    assert_eq!(used_label(5), "Used 3 tools");
    assert!(result_of(CallId::Search, 0).is_none());
    assert!(
        result_of(CallId::Search, 1)
            .unwrap()
            .contains("HubSpot Sales Hub pricing")
    );
    assert!(args_of(CallId::Fetch).contains("timeout_ms"));
}

#[test]
fn stopwatch_matches_the_running_stretches() {
    assert_eq!(card_ms(CallId::Search, 1_450.), (1_450, true));
    assert_eq!(card_ms(CallId::Search, 1_500.), (1_500, false));
    assert_eq!(card_ms(CallId::Fetch, 2_700.), (1_200, false));
    assert_eq!(card_ms(CallId::Fetch, 4_300.), (0, true));
    assert_eq!(card_ms(CallId::Fetch, 5_400.), (1_100, false));
    assert_eq!(card_ms(CallId::Deals, 6_700.), (1_300, false));
    assert_eq!(group_ms(0.), (0, true));
    assert_eq!(group_ms(2_700.), (2_700, false));
    assert_eq!(group_ms(4_300.), (2_700, true));
    assert_eq!(group_ms(6_700.), (5_100, false));
}

#[test]
fn error_opens_then_retry_closes_and_a_click_freezes() {
    let mut state = at(2_700.);
    assert_eq!(state.clock, 2_700.);
    assert!(state.cards[1].to > 0.5);
    assert!(state.group.to > 0.5);
    state.apply(&ToolCallEvent::Retry("1".into()));
    assert!(!state.auto);
    assert_eq!(state.clock, 4_300.);
    assert_eq!(
        phase(CallId::Fetch, step_of(state.clock)),
        ToolCallStatus::Running
    );
    assert!(state.cards[1].to < 0.5);
    let clock = state.clock;
    let motion = state.motion;
    state.tick();
    assert_eq!(state.clock, clock);
    assert_eq!(state.motion, motion + 50.);
}

#[test]
fn the_group_folds_at_eight_seconds_and_the_run_restarts() {
    let state = at(8_000.);
    assert!(state.group.to < 0.5);
    assert!(state.auto);
    let state = at(11_500.);
    assert_eq!(state.clock, 0.);
    assert!(state.group.to > 0.5);
    assert_eq!(step_of(state.clock), 0);
    let mut state = at(1_000.);
    state.apply(&ToolCallEvent::ToggleGroup);
    assert!(!state.auto);
    let clock = state.clock;
    state.tick();
    assert_eq!(state.clock, clock);
    assert!(state.group.to < 0.5);
}

#[test]
fn panes_expand_independently_and_report_copy_until_the_feedback_expires() {
    let mut state = at(1_500.);
    let id = "0".into();
    state.apply(&ToolCallEvent::ToggleMore {
        id,
        pane: ToolCallPane::Args,
    });
    let first = state.snapshot().calls.into_iter().next().unwrap();
    let arguments = first.arguments.unwrap();
    assert!(arguments.expanded);
    assert!(!first.result.unwrap().expanded);
    let event = ToolCallEvent::Copy {
        id: first.id,
        pane: ToolCallPane::Args,
        text: arguments.text,
    };
    state.apply(&event);
    let args = state
        .snapshot()
        .calls
        .into_iter()
        .next()
        .unwrap()
        .arguments
        .unwrap();
    assert_eq!(args.copied_age_ms, Some(0.));
    assert_eq!(args.text.as_ref(), args_of(CallId::Search));
    for _ in 0..28 {
        state.tick();
    }
    let args = state
        .snapshot()
        .calls
        .into_iter()
        .next()
        .unwrap()
        .arguments
        .unwrap();
    assert_eq!(args.copied_age_ms, None);
    assert_eq!(state.clock, 1_500.);
}
