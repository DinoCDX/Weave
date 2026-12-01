use weave_heart::{FixedClock, NoListener, Runtime};

#[test]
fn advance_runs_the_fixed_steps_the_clock_is_owed_and_nothing_more() {
    let mut rt = Runtime::new();
    rt.spawn(None, "one").expect("spawns");
    let mut clock = FixedClock::new(1.0 / 60.0, 8).expect("valid");
    let first = rt.advance(&mut clock, 0.05, &mut NoListener);
    assert_eq!(first.steps, 3);
    assert_eq!(rt.tick_count(), 3);
    let second = rt.advance(&mut clock, 0.0, &mut NoListener);
    assert_eq!(second.steps, 0);
    assert_eq!(rt.tick_count(), 3);
    assert!((0.0..1.0).contains(&second.alpha));
}

#[test]
fn advance_reports_the_issues_of_every_step_it_ran() {
    let mut rt = Runtime::new();
    let mut clock = FixedClock::new(0.1, 8).expect("valid");
    let result = rt.advance(&mut clock, 0.3, &mut NoListener);
    assert_eq!(
        result.steps, 2,
        "a 0.3 second frame is clamped to the 0.25 second default"
    );
    assert_eq!(result.issues, 0);
}

#[test]
fn a_hitch_is_clamped_so_the_tick_count_stays_bounded() {
    let mut rt = Runtime::new();
    let mut clock = FixedClock::new(1.0 / 60.0, 8).expect("valid");
    let result = rt.advance(&mut clock, 30.0, &mut NoListener);
    assert_eq!(result.steps, 8);
    assert_eq!(rt.tick_count(), 8);
}

#[test]
fn two_runtimes_fed_the_same_frames_end_in_the_same_state() {
    let frames = [0.016, 0.033, 0.0, 0.2, 0.007, 0.1];
    let run = || {
        let mut rt = Runtime::new();
        rt.spawn(None, "one").expect("spawns");
        let mut clock = FixedClock::new(1.0 / 60.0, 8).expect("valid");
        for f in frames {
            rt.advance(&mut clock, f, &mut NoListener);
        }
        rt.state_hash()
    };
    assert_eq!(run(), run());
}
