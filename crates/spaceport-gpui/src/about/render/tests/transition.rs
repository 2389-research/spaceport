//! The one worked transition, read off the drawing itself: the branches a seed
//! grows stay off the name and the shutter, the pointer's disturbance is bounded,
//! local and shared by a head and the wire under it, and the shutter answers one
//! of its vane groups only once a disturbance has reached it.

use super::*;
use crate::about::Scene;
use crate::about::model::{Mode, Model, Point, Pulses, Seed, Signal, pointer};
use crate::about::render::packet;
use crate::about::render::palette::Ink;
use crate::about::session::Palette;

/// The reader's tint: Deep Packet is drawn in Full color, which resolves its inks
/// without reading it.
const TINT: u32 = 0x95_d9_cd;

/// The seed the kit's goldens pin.
const SEED: u32 = 0x2389;

/// The art Deep Packet is drawn on at `t`, in the palette it is resolved in.
fn inks() -> Ink {
    Ink::resolve(packet::RENDERER, Palette::FullColor, false, false, TINT)
}

/// A Vector frame of Deep Packet at `t` with `signal`.
fn vector(t: f32, signal: &Signal) -> Surface {
    let inks = inks();
    let mut surface = Surface::filled(vector::WIDTH, vector::HEIGHT, inks.ground);
    packet::draw_vector(&mut surface, &inks, t, true, signal);
    surface
}

/// Every logical point the two frames disagree on, as (x, y).
fn changed(one: &Surface, other: &Surface) -> Vec<(f32, f32)> {
    let mut points = Vec::new();
    let width = one.width();
    for (index, (left, right)) in one.pixels().iter().zip(other.pixels()).enumerate() {
        if left != right {
            let (column, row) = (index % width, index / width);
            points.push((column as f32 / 2., row as f32 / 2.));
        }
    }
    points
}

/// Whether (`x`, `y`) is art a branch may not draw on: the plug's box and the
/// shutter's opening.
fn blocked(x: f32, y: f32) -> bool {
    let (left, top, right, bottom) = packet::PLUG;
    let in_plug = x > left && x < right && y > top && y < bottom;
    let in_shutter = (x - packet::SHUTTER.x).hypot(y - packet::SHUTTER.y) <= packet::KNOCKOUT;
    in_plug || in_shutter
}

/// The signal of a model with one disturbance admitted at `at` and run `run`
/// visible seconds since: the pointer travels a little, the field admits it, and
/// the front is `at.x + run` of the way along every bundle's route.
fn admitted(at: Point, run: f64) -> Signal {
    let mut model = Model::new(Mode::Generative(Seed::fixed(SEED)), false);
    model.advance(0.5);
    model.point_at(Some(Point {
        x: at.x - 0.05,
        y: at.y,
    }));
    model.advance(pointer::GAP);
    model.point_at(Some(at));
    model.advance(run);
    model.signal(Scene::DeepPacket, 2.)
}

/// The branches a seed grows are confined to the art between the nameplate and the
/// shutter: nothing they add lands on the plug or inside the shutter's opening.
#[test]
fn the_branches_stay_between_the_plug_and_the_shutter() {
    let base = vector(2., &Signal::default());
    let grown = Signal {
        branches: Model::new(Mode::Generative(Seed::fixed(SEED)), false)
            .branches(Scene::DeepPacket),
        ..Signal::default()
    };
    assert!(!grown.branches.is_empty(), "the seed grew nothing");
    let points = changed(&base, &vector(2., &grown));
    assert!(!points.is_empty(), "the branches drew nothing");
    for (x, y) in points {
        assert!(
            !blocked(x, y),
            "a branch drew on the plug or shutter at ({x}, {y})"
        );
    }
}

/// Another seed grows other branches, and still only branches: the two drawings
/// disagree inside the gap between the nameplate and the shutter and nowhere else.
#[test]
fn another_seed_grows_other_branches() {
    let plan = |seed: u32| {
        Model::new(Mode::Generative(Seed::fixed(seed)), false).branches(Scene::DeepPacket)
    };
    let one = plan(SEED);
    let other = plan(SEED ^ 1);
    assert_ne!(one, other, "the seed made no difference");
    let first = Signal {
        branches: one,
        ..Signal::default()
    };
    let second = Signal {
        branches: other,
        ..Signal::default()
    };
    let points = changed(&vector(2., &first), &vector(2., &second));
    assert!(!points.is_empty(), "the two seeds drew the same art");
    for (x, y) in points {
        assert!(!blocked(x, y), "a seed changed the drawing at ({x}, {y})");
    }
}

/// A disturbance never moves a sample of the art more than seven logical units,
/// however many of them overlap and wherever their fronts fall.
#[test]
fn a_disturbance_is_never_wider_than_seven_units() {
    let mut model = Model::new(Mode::Generative(Seed::fixed(SEED)), false);
    for step in 0..pointer::MOST * 2 {
        model.advance(pointer::GAP);
        model.point_at(Some(Point {
            x: 0.04 * step as f32,
            y: 0.5,
        }));
    }
    let signal = model.signal(Scene::DeepPacket, 2.);
    assert!(signal.pulses.iter().count() > 1, "too few disturbances");
    for step in 0..=400 {
        let f = step as f32 / 400.;
        let offset = packet::displaced(f, &signal.pulses, signal.visual);
        assert!(
            offset.abs() <= packet::PULSE_REACH,
            "the front at {f} moved the art {offset} units"
        );
    }
}

/// The disturbance is a front along the route, not a wash over the picture: a
/// frame drawn with one is unchanged everywhere except the stretch of wire the
/// front reaches.
#[test]
fn a_disturbance_reaches_only_the_stretch_it_has_run_to() {
    let signal = admitted(Point { x: 0.5, y: 0.5 }, 0.);
    assert!(!signal.pulses.is_empty(), "no disturbance was admitted");
    // The same frame without the disturbance: the branches the seed grew are in
    // both, so what the frames disagree on is the pointer's response alone.
    let mut calm = signal;
    calm.pulses = Pulses::default();
    let points = changed(&vector(2., &calm), &vector(2., &signal));
    assert!(!points.is_empty(), "the disturbance drew nothing");
    // A route spans x 45..520 of the 800-unit art, so the pointer at x = 0.5
    // sits at 0.5 × 800 = 400 logical units: the front starts under the pointer.
    let front = 0.5 * 800.;
    // The sweep is `.16` of the route either side of the front. A wire is drawn as
    // segments between samples a 98th of the route apart, and the segment that
    // crosses the edge of the sweep carries the displacement of the end inside it,
    // so the last few units of the reach are that segment and the samples it covers
    // rather than the envelope.
    let sweep = 0.16 * 475. + 6.;
    for (x, y) in points {
        let distance = (x - front).abs();
        assert!(
            distance <= sweep,
            "the disturbance reached ({x}, {y}), {distance} units from its front"
        );
    }
}

/// The shutter answers only once the front has run the whole of its route: one
/// vane group flares for the 450 ms the crystal opens, and nothing answers after
/// that.
#[test]
fn the_shutter_flares_one_group_after_the_front_arrives() {
    let mut model = Model::new(Mode::Generative(Seed::fixed(SEED)), false);
    model.advance(0.5);
    // The pointer rests on the route at x = 0.4 of the art: 320 logical units,
    // which is f = (320 − 45) / 475 = .579 along the route, so the front still
    // has .421 of its route to run before the shutter answers.
    model.point_at(Some(Point { x: 0.36, y: 0.3 }));
    model.advance(pointer::GAP);
    model.point_at(Some(Point { x: 0.4, y: 0.3 }));
    let born = model.visual();
    let pulses = model.signal(Scene::DeepPacket, 2.).pulses;
    assert!(!pulses.is_empty(), "no disturbance was admitted");
    assert!(
        packet::arrival(&pulses, born).is_none(),
        "the shutter answered a front that had not arrived"
    );
    assert!(
        packet::arrival(&pulses, born + 0.40).is_none(),
        "the shutter answered before the front reached it"
    );
    let arrived = born + 0.425;
    let (group, level) = packet::arrival(&pulses, arrived).expect("the shutter answered nothing");
    assert_eq!(group, 3, "the vane group the pointer's own place names");
    assert!(level > 0.9, "the crystal opened {level} of the way");
    assert!(
        packet::arrival(&pulses, arrived + 0.44).is_some(),
        "the crystal closed early"
    );
    assert!(
        packet::arrival(&pulses, arrived + 0.47).is_none(),
        "the crystal stayed open past its 450 ms"
    );
}

/// Deep Packet presents the twenty heads it is sending: five on each of its four
/// bundles, each with an id of its own, a place on the art and the direction its
/// wire runs there.
#[test]
fn the_scene_presents_its_twenty_heads() {
    let tips = packet::tips(2.);
    assert_eq!(tips.len(), 20);
    let mut features: Vec<u32> = tips.iter().map(|tip| tip.feature).collect();
    features.sort_unstable();
    features.dedup();
    assert_eq!(features.len(), tips.len(), "two heads share an id");
    for tip in &tips {
        assert!((0. ..=1.).contains(&tip.point.x), "a head left the art");
        assert!(tip.tangent.is_finite(), "a head carries no direction");
        assert!(tip.channel < 4, "a head left the four bundles");
    }
    assert_eq!(packet::tips(2.), tips, "the heads are not the same twice");
}

/// A head takes exactly the offset the wire under it takes: the head a frame draws
/// is the wire's own point at the head's fraction of the route, raised by the same
/// disturbance the wire is, so the two never come apart.
#[test]
fn a_head_and_its_wire_take_the_same_offset() {
    let pulses = admitted(Point { x: 0.4, y: 0.5 }, 0.);
    assert!(!pulses.pulses.is_empty(), "no disturbance was admitted");
    let visual = pulses.visual;
    let tips = packet::tips(2.);
    for channel in 0..4 {
        for index in 0..5 {
            let calm = packet::head(channel, index, 2., &Pulses::default(), visual);
            let waved = packet::head(channel, index, 2., &pulses.pulses, visual);
            let tip = &tips[channel * 5 + index];
            // The head's own place on the art names its fraction of the route,
            // because a route's x is `45 + 475 f` on every lane of every bundle.
            let fraction = (tip.point.x * vector::UNITS_WIDTH - 45.) / 475.;
            assert_eq!(waved.x, calm.x, "a disturbance moved a head along the wire");
            assert!(
                (waved.y - calm.y - packet::displaced(fraction, &pulses.pulses, visual)).abs()
                    < 0.01,
                "the head took another offset than the wire at its own fraction"
            );
        }
    }
}

/// A plan is the same value on every frame, and a baseline open's signal carries
/// nothing at all: the two facts a frame's own copy of the variation rests on.
#[test]
fn a_frames_signal_is_the_models_own() {
    let model = Model::new(Mode::Generative(Seed::fixed(SEED)), false);
    let plan = model.signal(Scene::DeepPacket, 2.).branches;
    for _ in 0..4 {
        assert_eq!(model.signal(Scene::DeepPacket, 2.).branches, plan);
    }
    let baseline = Model::new(Mode::Baseline, false).signal(Scene::DeepPacket, 2.);
    assert_eq!(
        baseline,
        Signal::default(),
        "a baseline frame carries no variation"
    );
}
