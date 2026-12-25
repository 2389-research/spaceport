// ABOUTME: Pins MT-02's order: the trail, the cadence, the motion, then the material.
// ABOUTME: The load is a frame gap handed in, so a forced heavy run never sleeps.

// The module under test shares this file's name, so the path names the crate's.
use crate::identity::degrade::{
    CADENCE_GAP, FRAMES, Governor, HEAVY, LIGHT, Level, SLOW_FRAMES, TRAIL, TRAIL_GAP,
};
use std::time::{Duration, Instant};

/// The instant a graded run starts from.
fn start() -> Instant {
    Instant::now()
}

/// `count` frames' worth of gaps after `now`, answering the level the last one
/// left. The frame before the first gap only starts the clock, as the first
/// frame of a travel does.
fn frames(load: &mut Governor, now: Instant, gap: Duration, count: u32) -> (Instant, Level) {
    let mut at = now;
    for _ in 0..=count {
        at += gap;
        load.observe(at);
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
    let (at, level) = frames(&mut load, at, CADENCE_GAP - Duration::from_millis(1), 9);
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
    // Three frames at 40 ms take the trail; the next nine do not take the
    // cadence with it, because 40 ms is still under the cadence's own gap.
    let mut load = Governor::default();
    let (_, level) = frames(&mut load, start(), TRAIL_GAP, HEAVY * 4);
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
    load.observe(at + Duration::from_secs(5));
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
