use super::*;

fn steps(state: &mut PermissionRequestState, n: u32) {
    for _ in 0..n {
        state.tick();
    }
}

fn noon() -> Civil {
    Civil {
        year: 2026,
        month: 12,
        day: 1,
        hour: 15,
        min: 5,
        wday: 2,
    }
}

#[test]
fn script_clock_matches_the_demo() {
    let mut state = PermissionRequestState::at(1_000_000);
    steps(&mut state, 29);
    assert_eq!(state.runs[0].scope, Scope::Once);
    assert!(state.runs[0].decision.is_none());
    state.tick();
    assert_eq!(state.runs[0].scope, Scope::Timed);
    assert!(state.runs[0].decision.is_none());
    steps(&mut state, 28);
    let decision = state.runs[0].decision.unwrap();
    assert!(decision.allow);
    assert_eq!(decision.scope, Scope::Timed);
    assert_eq!(decision.until.unwrap() - decision.at, HOUR);
    assert_eq!(state.runs.len(), 1);
    steps(&mut state, 36);
    assert_eq!(state.runs.len(), 2);
    assert_eq!(state.runs[1].req, 1);
    assert_eq!(state.runs[1].scope, Scope::Once);
    assert_eq!(
        state.runs[0].decision.unwrap().until.unwrap() - state.shown,
        2_520_000
    );
    steps(&mut state, 58);
    assert!(!state.runs[1].decision.unwrap().allow);
    assert!(state.runs[0].decision.unwrap().until.unwrap() > state.shown);
    steps(&mut state, 26);
    assert!(state.shown >= state.runs[0].decision.unwrap().until.unwrap());
    assert_eq!(state.runs.len(), 2);
    steps(&mut state, 10);
    assert_eq!(state.runs[0].req, 1);
    assert_eq!(state.runs[1].req, 2);
    assert!(state.runs[1].decision.is_none());
    steps(&mut state, 58);
    assert!(state.runs[1].decision.unwrap().allow);
    assert_eq!(state.runs[1].decision.unwrap().scope, Scope::Once);
    steps(&mut state, 36);
    assert_eq!(state.runs.len(), 1);
    assert_eq!(state.runs[0].req, 0);
    assert_eq!(state.runs[0].scope, Scope::Once);
    assert!(state.runs[0].decision.is_none());
    assert_eq!(state.shown, state.real);
}

#[test]
fn click_stops_the_script_and_a_timed_grant_keeps_running() {
    let mut state = PermissionRequestState::at(0);
    steps(&mut state, 10);
    state.apply(&PermissionRequestEvent::Halt);
    steps(&mut state, 100);
    assert_eq!(state.runs.len(), 1);
    assert_eq!(state.runs[0].scope, Scope::Once);
    assert!(state.runs[0].decision.is_none());

    let mut state = PermissionRequestState::at(0);
    steps(&mut state, 58);
    state.apply(&PermissionRequestEvent::Halt);
    let shown = state.shown;
    state.tick();
    assert_eq!(state.shown, shown + STEP * SPEED);
    steps(&mut state, 40);
    assert_eq!(state.runs.len(), 1);
    assert!(state.runs[0].decision.unwrap().allow);
}

#[test]
fn copy_matches_the_web_script() {
    assert_eq!(duration_text(60), "1 hour");
    assert_eq!(duration_text(120), "2 hours");
    assert_eq!(duration_text(1440), "1 day");
    assert_eq!(duration_text(2880), "2 days");
    assert_eq!(duration_text(45), "45 min");
    assert_eq!(duration_text(90), "90 min");
    assert_eq!(remaining_text(0), "0 min left");
    assert_eq!(remaining_text(1), "1 min left");
    assert_eq!(remaining_text(60_000), "1 min left");
    assert_eq!(remaining_text(60_001), "2 min left");
    assert_eq!(remaining_text(3_600_000), "1 h left");
    assert_eq!(remaining_text(3_540_000), "59 min left");
    assert_eq!(remaining_text(5_400_000), "1 h 30 min left");
    assert_eq!(remaining_text(1440 * 60_000), "1 d left");
    assert_eq!(remaining_text((1440 + 120) * 60_000), "1 d 2 h left");
    assert_eq!(scope_text(Scope::Once), "Just once");
    assert_eq!(scope_text(Scope::Timed), "1 hour");
    assert_eq!(scope_text(Scope::Always), "Always");
    assert_eq!(allow_text(Scope::Once), "Allow once");
    assert_eq!(allow_text(Scope::Timed), "Allow for 1 hour");
    assert_eq!(allow_text(Scope::Always), "Always allow");
    assert_eq!(choices(Risk::Destructive), &[Scope::Once, Scope::Timed]);
    assert_eq!(shown_scope(Scope::Always, Risk::Destructive), Scope::Once);
    assert_eq!(
        clock_text(Civil {
            hour: 0,
            min: 7,
            ..noon()
        }),
        "12:07 AM"
    );
    assert_eq!(
        clock_text(Civil {
            hour: 9,
            min: 7,
            ..noon()
        }),
        "09:07 AM"
    );
    assert_eq!(clock_text(noon()), "03:05 PM");
    assert_eq!(
        clock_text(Civil {
            hour: 12,
            min: 0,
            ..noon()
        }),
        "12:00 PM"
    );
    let next = Civil {
        day: 2,
        wday: 3,
        ..noon()
    };
    assert_eq!(when_text(next, noon(), 86_400_000, 0), "Wed 03:05 PM");
    let far = Civil {
        day: 20,
        wday: 0,
        ..noon()
    };
    assert_eq!(
        when_text(far, noon(), 19 * 86_400_000, 0),
        "Dec 20 03:05 PM"
    );

    let at = noon();
    let later = Civil {
        hour: 16,
        min: 5,
        ..at
    };
    let timed = describe(
        &ASKS[0],
        Decision {
            allow: true,
            scope: Scope::Timed,
            at: 0,
            until: Some(HOUR),
        },
        0,
        at,
        Some(later),
        at,
    );
    assert_eq!(timed.kind, VerdictKind::Allowed);
    assert_eq!(timed.head, "Allowed for 1 hour");
    assert_eq!(timed.note, "1 h left · until 04:05 PM");
    assert_eq!(timed.button, "Revoke");
    assert!((timed.drain.unwrap() - 1.).abs() < f32::EPSILON);

    let expired = describe(
        &ASKS[0],
        Decision {
            allow: true,
            scope: Scope::Timed,
            at: 0,
            until: Some(HOUR),
        },
        HOUR,
        at,
        Some(later),
        later,
    );
    assert_eq!(expired.kind, VerdictKind::Expired);
    assert_eq!(expired.head, "Access expired");
    assert_eq!(expired.note, "Coder will ask again");
    assert_eq!(expired.button, "Ask again");
    assert!(expired.drain.is_none());

    let denied = describe(
        &ASKS[1],
        Decision {
            allow: false,
            scope: Scope::Once,
            at: 0,
            until: None,
        },
        0,
        at,
        None,
        at,
    );
    assert_eq!(denied.head, "Denied");
    assert_eq!(denied.note, "Sales agent was told and won't do it");
    assert_eq!(denied.button, "Change");

    let once = describe(
        &ASKS[2],
        Decision {
            allow: true,
            scope: Scope::Once,
            at: 0,
            until: None,
        },
        0,
        at,
        None,
        at,
    );
    assert_eq!(once.head, "Allowed once");
    assert_eq!(once.note, "At 03:05 PM · it won't carry over");
    assert_eq!(once.button, "Change");

    let always = describe(
        &ASKS[0],
        Decision {
            allow: true,
            scope: Scope::Always,
            at: 0,
            until: None,
        },
        0,
        at,
        None,
        at,
    );
    assert_eq!(always.head, "Always allowed");
    assert_eq!(always.note, "Coder won't ask for this again");
    assert_eq!(always.button, "Revoke");

    assert_eq!(ASKS[0].action, "push to main");
    assert_eq!(ASKS[0].target, "acme/web");
    assert_eq!(ASKS[0].title, "What will happen");
    assert_eq!(ASKS[0].rows[0].label, "src/checkout/cart.ts");
    assert_eq!(ASKS[1].name, "Sales agent");
    assert_eq!(ASKS[1].action, "send 40 emails");
    assert_eq!(ASKS[1].title, "Recipients");
    assert_eq!(ASKS[1].extra, 37);
    assert_eq!(ASKS[1].rows[1].meta, Meta::Text("Trial ends Sat"));
    assert_eq!(preview_total(&ASKS[1]), 40);
    assert_eq!(ASKS[2].action, "refund $240");
    assert_eq!(ASKS[2].title, "Refunds");
    assert_eq!(ASKS[2].rows[1].label, "Order #4822 · Tom Okafor");
    assert_eq!(
        DESTRUCTIVE_HINT,
        "Destructive actions can't be allowed for always"
    );
}
