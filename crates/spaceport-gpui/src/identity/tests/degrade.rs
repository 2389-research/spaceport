// ABOUTME: Pins MT-02's order: the trail, the cadence, the motion, then the material.
// ABOUTME: The load is a frame's own cost handed in, so a forced heavy run never sleeps.

// The module under test shares this file's name, so the path names the crate's.
use crate::identity::degrade::{
    CADENCE_GAP, FRAMES, Governor, HEAVY, LIGHT, Level, SLOW_FRAMES, SPIN_FRAMES, TRAIL, TRAIL_GAP,
};
use std::time::{Duration, Instant};

/// The instant a graded run starts from.
fn start() -> Instant {
    Instant::now()
}

/// `count` frames' worth of gaps after `now`, with no wait asked for before
/// any of them, answering the level the last one left. The frame before the
/// first gap only starts the clock, as the first frame of a travel does.
fn frames(load: &mut Governor, now: Instant, gap: Duration, count: u32) -> (Instant, Level) {
    let mut at = now;
    for _ in 0..=count {
        at += gap;
        load.observe(at, Duration::ZERO);
    }
    (at, load.level())
}

/// `count` frames that each waited `wait` and took `cost` after it.
fn waited(
    load: &mut Governor,
    now: Instant,
    wait: Duration,
    cost: Duration,
    count: u32,
) -> (Instant, Level) {
    let mut at = now;
    for _ in 0..=count {
        at += wait + cost;
        load.observe(at, wait);
    }
    (at, load.level())
}

#[test]
fn a_heavy_load_sheds_the_trail_then_the_cadence_then_the_motion_then_the_material() {
    let mut load = Governor::default();
    let at = start();
    assert_eq!(load.level(), Level::Full);
    // One heavy frame is not a load: the corner asks for the next frame and
    // finds out then. Three in a row are.
    let (at, _) = frames(&mut load, at, TRAIL_GAP, HEAVY - 1);
    assert_eq!(load.level(), Level::Full, "a hitch sheds nothing");
    let (at, level) = frames(&mut load, at, TRAIL_GAP, 1);
    assert_eq!(level, Level::NoTrail, "the trail goes first");
    // A gap between the rungs holds the level where it is.
    let (at, level) = frames(&mut load, at, Duration::from_millis(25), 9);
    assert_eq!(level, Level::NoTrail, "a gap between two rungs held");
    let (at, level) = frames(&mut load, at, CADENCE_GAP, HEAVY);
    assert_eq!(level, Level::SlowCadence, "the cadence goes next");
    let (at, level) = frames(&mut load, at, Duration::from_millis(120), HEAVY);
    assert_eq!(level, Level::Frozen, "then the motion");
    let (_, level) = frames(&mut load, at, Duration::from_millis(300), HEAVY);
    assert_eq!(level, Level::Opaque, "and the material last");
}

#[test]
fn a_long_heavy_run_sheds_one_rung_at_a_time() {
    // Three frames costing 25 ms take the trail; the next nine do not take the
    // cadence with it, because 25 ms is still under the cadence's own budget.
    let mut load = Governor::default();
    let (_, level) = frames(&mut load, start(), Duration::from_millis(25), HEAVY * 4);
    assert_eq!(level, Level::NoTrail);
    // A run heavy enough for every rung still steps once per HEAVY frames.
    let mut load = Governor::default();
    let mut at = start();
    let mut seen = vec![Level::Full];
    for _ in 0..(HEAVY * 4) {
        let (next, level) = frames(&mut load, at, Duration::from_millis(400), 1);
        at = next;
        if seen.last() != Some(&level) {
            seen.push(level);
        }
    }
    assert_eq!(
        seen,
        vec![
            Level::Full,
            Level::NoTrail,
            Level::SlowCadence,
            Level::Frozen,
            Level::Opaque
        ],
        "the order is the one MT-02 states"
    );
}

#[test]
fn light_frames_reclaim_one_rung_at_a_time() {
    let mut load = Governor::default();
    let mut at = start();
    // Force the corner to the last rung, then give it quiet frames.
    for _ in 0..LIGHT {
        let (next, _) = frames(&mut load, at, Duration::from_millis(400), HEAVY);
        at = next;
    }
    assert_eq!(load.level(), Level::Opaque);
    let (at, level) = frames(&mut load, at, FRAMES, 1);
    assert_eq!(level, Level::Opaque, "one quiet frame reclaims nothing");
    let (at, level) = frames(&mut load, at, FRAMES, LIGHT - 1);
    assert_eq!(level, Level::Frozen, "the material comes back first");
    let (_, level) = frames(&mut load, at, FRAMES, LIGHT);
    assert_eq!(level, Level::SlowCadence);
}

#[test]
fn every_rung_names_only_decoration() {
    assert_eq!(Level::Full.trail(), TRAIL);
    for level in [
        Level::NoTrail,
        Level::SlowCadence,
        Level::Frozen,
        Level::Opaque,
    ] {
        assert_eq!(level.trail(), 0, "{level:?} kept a trail");
    }
    assert_eq!(Level::Full.interval(), FRAMES);
    assert_eq!(Level::NoTrail.interval(), FRAMES);
    for level in [Level::SlowCadence, Level::Frozen, Level::Opaque] {
        assert_eq!(level.interval(), SLOW_FRAMES, "{level:?}");
    }
    assert!(Level::Full.animates());
    assert!(Level::NoTrail.animates());
    assert!(Level::SlowCadence.animates());
    assert!(!Level::Frozen.animates());
    assert!(!Level::Opaque.animates());
    for level in [
        Level::Full,
        Level::NoTrail,
        Level::SlowCadence,
        Level::Frozen,
    ] {
        assert!(!level.opaque(), "{level:?} gave up its material");
    }
    assert!(Level::Opaque.opaque());
}

#[test]
fn a_settled_corner_starts_its_next_travel_untimed() {
    let mut load = Governor::default();
    let (at, level) = frames(&mut load, start(), Duration::from_millis(400), HEAVY);
    assert_eq!(level, Level::NoTrail);
    load.settle();
    // The first frame of the next travel has no frame before it in that travel,
    // so it reads no gap and cannot shed a second rung on its own.
    load.observe(at + Duration::from_secs(5), Duration::ZERO);
    assert_eq!(
        load.level(),
        Level::NoTrail,
        "the level stands until reclaimed"
    );
    let (_, level) = frames(
        &mut load,
        at + Duration::from_secs(5),
        Duration::from_millis(400),
        HEAVY,
    );
    assert_eq!(level, Level::SlowCadence);
}

#[test]
fn the_wait_the_corner_asked_for_is_never_read_as_load() {
    // A plate that only spins asks for a frame every SPIN_FRAMES: a frame that
    // arrives on schedule took almost nothing.
    let mut load = Governor::default();
    let (at, level) = waited(
        &mut load,
        start(),
        SPIN_FRAMES,
        Duration::from_millis(2),
        LIGHT * 2,
    );
    assert_eq!(level, Level::Full, "an on-schedule spin shed nothing");
    // A frame that took past the rung's budget still sheds, in the same order.
    let (at, level) = waited(&mut load, at, SPIN_FRAMES, Duration::from_millis(25), HEAVY);
    assert_eq!(
        level,
        Level::NoTrail,
        "a 25 ms frame past the wait takes the trail"
    );
    let (at, level) = waited(&mut load, at, SPIN_FRAMES, Duration::from_millis(40), HEAVY);
    assert_eq!(level, Level::SlowCadence);
    let (_, level) = waited(
        &mut load,
        at,
        SPIN_FRAMES,
        Duration::from_millis(100),
        HEAVY,
    );
    assert_eq!(level, Level::Frozen, "a 100 ms frame freezes the motion");
}

#[test]
fn a_reduced_cadence_reclaims_its_rung_again() {
    let mut load = Governor::default();
    let mut at = start();
    for _ in 0..LIGHT {
        let (next, _) = frames(&mut load, at, Duration::from_millis(400), HEAVY);
        at = next;
    }
    assert_eq!(load.level(), Level::Opaque);
    // The reduced cadence's own wait is SLOW_FRAMES: frames that arrive on
    // schedule for it are light, and the rungs come back one at a time.
    for expected in [
        Level::Frozen,
        Level::SlowCadence,
        Level::NoTrail,
        Level::Full,
    ] {
        let (next, level) = waited(&mut load, at, SLOW_FRAMES, Duration::from_millis(2), LIGHT);
        at = next;
        assert_eq!(level, expected);
    }
}

#[test]
fn a_wait_in_the_motion_clock_is_not_load_and_a_heavy_frame_still_sheds() {
    // The wait the corner asked for is passed to the governor in the motion
    // clock's own units: under Slow Animations a raw wait of FRAMES spans a
    // tenth of it (spaceport_motion::ticks, pinned in the motion crate's own
    // tests — the slow switch is process-wide and this binary must not flip
    // it). Here `asked` is that tenth by hand: a frame that costs 2 ms holds
    // at Full, and one that costs 50 ms of the same clock is heavy and sheds.
    let asked = FRAMES / 10;
    let (_, light) = waited(
        &mut Governor::default(),
        start(),
        asked,
        Duration::from_millis(2),
        LIGHT * 2,
    );
    assert_eq!(light, Level::Full, "a light frame holds at Full");
    let (_, heavy) = waited(
        &mut Governor::default(),
        start(),
        asked,
        Duration::from_millis(50),
        HEAVY,
    );
    assert_eq!(
        heavy,
        Level::NoTrail,
        "a heavy frame still sheds under slow motion"
    );
}
