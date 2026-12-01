use super::lanes::{tasks_at, tick_agos, x_px, Status, MINUTE, SPAN};

#[test]
fn thirty_minute_ticks_land_on_five_minute_marks() {
    let ago = tick_agos(SPAN);
    let minutes: Vec<_> = ago.iter().map(|ms| (ms / MINUTE).round() as i64).collect();
    assert_eq!(minutes, vec![25, 20, 15, 10, 5]);
}

#[test]
fn now_sits_on_the_right_edge() {
    assert!((x_px(1_000., 1_000., 300.) - 300.).abs() < 0.01);
    assert!(x_px(1_000. - SPAN, 1_000., 300.).abs() < 0.01);
    assert!((x_px(1_000. - 25. * MINUTE, 1_000., 300.) - 50.).abs() < 0.01);
}

#[test]
fn demo_clock_matches_the_preview_script() {
    let origin = 10_000_000.;
    let at = |minutes| tasks_at(origin, origin + minutes * MINUTE, true, &[]);
    let start = at(0.);
    assert!(start.iter().all(|task| task.id != "v2"));
    assert_eq!(
        start.iter().find(|task| task.id == "w1").unwrap().status,
        Status::Running
    );
    assert_eq!(
        start.iter().find(|task| task.id == "o2").unwrap().status,
        Status::Waiting
    );
    assert_eq!(
        start
            .iter()
            .filter(|task| task.status == Status::Running)
            .count(),
        2
    );

    let later = at(5.);
    assert_eq!(
        later.iter().find(|task| task.id == "w1").unwrap().status,
        Status::Done
    );
    assert_eq!(
        later.iter().find(|task| task.id == "v2").unwrap().status,
        Status::Running
    );
    assert_eq!(
        later.iter().find(|task| task.id == "o2").unwrap().status,
        Status::Waiting
    );

    assert_eq!(
        at(10.).iter().find(|task| task.id == "o2").unwrap().status,
        Status::Running
    );
    assert_eq!(
        tasks_at(origin, origin + 10. * MINUTE, false, &[])
            .iter()
            .find(|task| task.id == "o2")
            .unwrap()
            .status,
        Status::Waiting
    );
    assert_eq!(
        at(14.).iter().find(|task| task.id == "r2").unwrap().status,
        Status::Done
    );
}
