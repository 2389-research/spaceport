// ABOUTME: Pins MT-02's governor diagnostic (issue #1850): what it records, what it drops, what it keeps silent about.
// ABOUTME: The frames are handed in, so a forced heavy run never sleeps and no clock is read.
use crate::identity::degrade::{FRAMES, Governor, HEAVY, LIGHT, Level, Sample};
use crate::identity::trace::{LOG, Trace};
use std::time::{Duration, Instant};

/// The instant a graded run starts from.
fn start() -> Instant {
    Instant::now()
}

/// One frame after `at`, `wait` asked for and `cost` beyond it, as the window
/// hands it over: the governor times it and the record keeps what came back.
fn frame(
    load: &mut Governor,
    trace: &mut Trace,
    at: Instant,
    wait: Duration,
    cost: Duration,
) -> Instant {
    let now = at + wait + cost;
    if let Some(sample) = load.observe(now, wait) {
        trace.note(sample, now);
    }
    now
}

/// `count` frames at `cost` beyond `wait`, answering the instant the last one
/// was drawn at.
fn run(
    load: &mut Governor,
    trace: &mut Trace,
    at: Instant,
    wait: Duration,
    cost: Duration,
    count: u32,
) -> Instant {
    let mut at = at;
    for _ in 0..=count {
        at = frame(load, trace, at, wait, cost);
    }
    at
}

/// The rungs the record names, in order.
fn rungs(trace: &Trace) -> Vec<Level> {
    trace.records().map(|change| change.level).collect()
}

#[test]
fn a_forced_heavy_run_records_each_rung_it_sheds_and_the_frames_before_it() {
    let mut load = Governor::default();
    let mut trace = Trace::new(true);
    let at = start();
    // The wait the corner asked for is the full cadence; 40 ms and 60 ms of
    // load are heavy for the first two rungs and nothing for the third.
    let at = run(
        &mut load,
        &mut trace,
        at,
        FRAMES,
        Duration::from_millis(40),
        HEAVY,
    );
    assert_eq!(rungs(&trace), vec![Level::NoTrail], "the trail goes first");
    let at = run(
        &mut load,
        &mut trace,
        at,
        FRAMES,
        Duration::from_millis(60),
        HEAVY,
    );
    assert_eq!(load.level(), Level::SlowCadence);
    let _ = run(
        &mut load,
        &mut trace,
        at,
        FRAMES,
        Duration::from_millis(120),
        HEAVY,
    );
    assert_eq!(load.level(), Level::Frozen);
    assert_eq!(
        rungs(&trace),
        vec![Level::NoTrail, Level::SlowCadence, Level::Frozen],
        "one change per rung, in MT-02's order"
    );
    let recorded: Vec<_> = trace.records().copied().collect();
    // Each change carries the cost of the frame that made it, which is heavy
    // for the rung it moved to, and the frames the rung before it drew.
    assert!(
        recorded
            .iter()
            .all(|change| change.cost >= crate::identity::degrade::budget(change.level)),
        "a change is made by a frame heavy for its new rung: {recorded:?}"
    );
    assert!(
        recorded.iter().all(|change| change.frames >= 1),
        "the rung before every change drew frames: {recorded:?}"
    );
    assert!(
        recorded.windows(2).all(|pair| pair[1].at > pair[0].at),
        "the record is in the order the frames were drawn: {recorded:?}"
    );
}

#[test]
fn a_light_run_records_the_rung_it_reclaims() {
    let mut load = Governor::default();
    let mut trace = Trace::new(true);
    let at = start();
    let at = run(
        &mut load,
        &mut trace,
        at,
        FRAMES,
        Duration::from_millis(40),
        HEAVY,
    );
    assert_eq!(load.level(), Level::NoTrail);
    let _ = run(&mut load, &mut trace, at, FRAMES, Duration::ZERO, LIGHT);
    assert_eq!(load.level(), Level::Full, "a light run reclaims the rung");
    assert_eq!(
        rungs(&trace),
        vec![Level::NoTrail, Level::Full],
        "the record names the reclaim as well as the shed"
    );
}

#[test]
fn frames_at_one_rung_are_counted_and_never_recorded_alone() {
    let mut load = Governor::default();
    let mut trace = Trace::new(true);
    let at = start();
    // A gap between the rungs: too light to shed the trail, under its budget.
    let at = run(
        &mut load,
        &mut trace,
        at,
        FRAMES,
        Duration::from_millis(10),
        8,
    );
    assert_eq!(load.level(), Level::Full);
    assert_eq!(
        trace.records().count(),
        0,
        "a run that shed nothing records nothing"
    );
    // The frames still counted toward the next rung, and the next rung's own
    // record carries them and the heaviest of them.
    let _ = run(
        &mut load,
        &mut trace,
        at,
        FRAMES,
        Duration::from_millis(40),
        HEAVY,
    );
    let change = trace.records().next().copied().expect("the trail went");
    assert_eq!(change.level, Level::NoTrail);
    assert!(
        change.worst >= Duration::from_millis(10),
        "the rung's heaviest frame is kept: {change:?}"
    );
}

#[test]
fn the_record_keeps_only_its_newest_changes() {
    let mut load = Governor::default();
    let mut trace = Trace::new(true);
    let mut at = start();
    // Shed the trail and reclaim it again, more times than the ring holds.
    for _ in 0..(LOG as u32 / 2 + 4) {
        at = run(
            &mut load,
            &mut trace,
            at,
            FRAMES,
            Duration::from_millis(40),
            HEAVY,
        );
        at = run(&mut load, &mut trace, at, FRAMES, Duration::ZERO, LIGHT);
    }
    assert_eq!(trace.records().count(), LOG, "the ring is bounded at {LOG}");
    let recorded: Vec<_> = trace.records().copied().collect();
    assert!(
        recorded.windows(2).all(|pair| pair[1].at > pair[0].at),
        "the oldest changes are the ones dropped: {recorded:?}"
    );
    assert_eq!(
        recorded.last().map(|change| change.level),
        Some(Level::Full),
        "the newest change is the last one made"
    );
}

#[test]
fn a_record_that_is_off_keeps_nothing() {
    let mut load = Governor::default();
    let mut trace = Trace::new(false);
    let at = start();
    let _ = run(
        &mut load,
        &mut trace,
        at,
        FRAMES,
        Duration::from_millis(400),
        HEAVY * 8,
    );
    assert_eq!(load.level(), Level::Opaque, "the governor still sheds");
    assert_eq!(trace.records().count(), 0, "an off record keeps nothing");
}

#[test]
fn a_build_without_the_integration_fixture_never_records_from_the_environment() {
    // The environment is read in every build; only an `integration-test` build
    // lets it turn the record on, and the unit suite is not one.
    #[cfg(not(feature = "integration-test"))]
    assert!(!Trace::from_env().is_on());
    // A window made by the fixture is off for the same reason.
    assert!(!Trace::new(false).is_on());
    assert!(Trace::new(true).is_on());
}

#[test]
fn a_frame_the_governor_did_not_time_is_not_recorded() {
    let mut load = Governor::default();
    let mut trace = Trace::new(true);
    let at = start();
    // The first frame of a travel times nothing, and two frames at one instant
    // are one frame's work: neither answers a sample, so neither is recorded.
    assert_eq!(
        load.observe(at, FRAMES),
        None,
        "the first frame times nothing"
    );
    assert_eq!(
        load.observe(at, FRAMES),
        None,
        "two frames at one instant are one frame"
    );
    assert_eq!(trace.records().count(), 0);
    let sample = load
        .observe(at + Duration::from_millis(60), FRAMES)
        .expect("a frame after a gap is timed");
    assert_eq!(
        sample,
        Sample {
            cost: Duration::from_millis(60) - FRAMES,
            level: Level::Full,
            changed: false,
        }
    );
    trace.note(sample, at + Duration::from_millis(60));
    assert_eq!(
        trace.records().count(),
        0,
        "a frame that changed nothing is counted, not recorded"
    );
}
