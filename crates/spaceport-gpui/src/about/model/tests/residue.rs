//! The residue a committed switch carries: how many points a batch holds and in
//! what order, how many batches an open keeps, that a quick switch takes none and
//! resets no age, that ages are the picture's rather than the song's, and that a
//! still clears the traces.

use super::*;
use crate::about::Scene;
use crate::about::model::residue;

/// The geometry a test presents: more points than a batch may carry, so the
/// thinning has something to do.
fn run() -> Vec<Sample> {
    (0..200).map(point_at).collect()
}

/// A switch made after four hundred milliseconds of visible motion takes a batch
/// of sixty-four points: evenly spaced through the geometry the last frame
/// presented, and in that source's own order.
#[test]
fn a_committed_switch_takes_a_batch_of_evenly_spaced_points() {
    let mut model = generative();
    model.advance(0.5);
    let geometry = run();
    model.present(&geometry);
    model.leave(Scene::DeepPacket);
    let (opacity, batch) = model.residue().next().expect("a batch was taken");
    assert_eq!(opacity, residue::PEAK[0], "the newest batch's peak");
    assert_eq!(batch.points().len(), residue::POINTS);
    for (at, point) in batch.points().iter().enumerate() {
        assert_eq!(
            *point,
            geometry[at * geometry.len() / residue::POINTS],
            "point {at} is not the source's own"
        );
    }
}

/// Geometry shorter than a batch carries is kept whole, in its own order: the
/// thinning never invents a point and never reorders one.
#[test]
fn a_short_run_is_kept_whole() {
    let mut model = generative();
    model.advance(0.5);
    let geometry: Vec<Sample> = (0..12).map(point_at).collect();
    model.present(&geometry);
    model.leave(Scene::DeepPacket);
    let (_, batch) = model.residue().next().expect("a batch was taken");
    assert_eq!(batch.points(), geometry.as_slice());
}

/// An open keeps three batches, newest first: a fourth switch pushes the oldest
/// out, and every batch that is left is drawn at its own rank's fade.
#[test]
fn an_open_keeps_three_batches() {
    let mut model = generative();
    for switch in 0..4 {
        model.advance(0.5);
        model.present(&run());
        model.leave(Scene::ALL[switch]);
    }
    let batches: Vec<(f32, &Batch)> = model.residue().collect();
    assert_eq!(batches.len(), residue::BATCHES, "an open kept more");
    let visual = model.visual();
    let ages: Vec<f64> = batches.iter().map(|(_, batch)| batch.age(visual)).collect();
    assert_eq!(ages[0], 0., "the newest batch is not the first");
    for pair in ages.windows(2) {
        assert!(pair[0] < pair[1], "the batches are not newest first");
    }
    for (rank, (opacity, batch)) in batches.iter().enumerate() {
        let faded = residue::fade(rank, batch.age(visual));
        assert!((opacity - faded).abs() < 1e-6, "rank {rank} at {opacity}");
    }
}

/// A quick switch neither takes a batch nor resets the age of one already fading:
/// the ages are the open's visible seconds, and a selection is not one of them.
#[test]
fn a_quick_switch_takes_no_batch_and_resets_no_age() {
    let mut model = generative();
    model.advance(0.5);
    model.present(&run());
    model.leave(Scene::DeepPacket);
    let before = model.residue().next().map(|(opacity, _)| opacity);
    // Away again with no visible motion in between.
    model.advance(0.2);
    model.leave(Scene::OuterTrack);
    assert_eq!(
        model.residue().count(),
        1,
        "a quick switch took a second batch"
    );
    assert!(
        model.residue().next().map(|(opacity, _)| opacity) < before,
        "a quick switch reset a batch's age"
    );
}

/// Ages are the picture's, not the song's: a batch keeps fading across a switch
/// into a scene whose own clock has just been restarted, while the batch that
/// switch takes starts its life at the newest rank's peak.
#[test]
fn ages_run_on_across_a_switch() {
    let mut model = generative();
    model.advance(0.5);
    model.present(&run());
    model.leave(Scene::DeepPacket);
    // Two seconds of the next scene's visible motion, then its own switch.
    model.advance(2.);
    model.present(&run());
    model.leave(Scene::OuterTrack);
    let batches: Vec<(f32, &Batch)> = model.residue().collect();
    assert_eq!(batches.len(), 2);
    assert!((batches[0].0 - residue::PEAK[0]).abs() < 1e-6, "the newest");
    // It is the batch behind the newest one, so it is drawn at the second
    // rank's peak, faded by the two seconds it has lived.
    assert!(
        (batches[1].0 - residue::fade(1, 2.)).abs() < 1e-6,
        "the older batch did not age through the switch: {}",
        batches[1].0
    );
}

/// A batch is retired on its sixth second of visible motion: at five it is still
/// there, and at six it is gone.
#[test]
fn the_sixth_second_retires_a_batch() {
    let mut model = generative();
    model.advance(0.5);
    model.present(&run());
    model.leave(Scene::DeepPacket);
    model.advance(5.);
    assert_eq!(model.residue().count(), 1, "retired inside its six seconds");
    model.advance(1.);
    assert_eq!(model.residue().count(), 0, "outlived its six seconds");
}

/// A switch under a still clears the traces, so a paused or reduced reader who
/// changes scene is shown a clean still rather than residue frozen mid-fade.
#[test]
fn a_switch_under_a_still_clears_the_traces() {
    let mut model = generative();
    model.advance(0.5);
    model.present(&run());
    model.leave(Scene::DeepPacket);
    assert_eq!(model.residue().count(), 1);
    model.hold();
    model.leave(Scene::OuterTrack);
    assert_eq!(model.residue().count(), 0, "a still kept the traces");
}

/// A batch is never fed back in as a fresh frame's geometry: with nothing
/// presented since, a second switch carries nothing forward.
#[test]
fn a_batch_is_never_sampled_as_fresh_geometry() {
    let mut model = generative();
    model.advance(0.5);
    model.present(&run());
    model.leave(Scene::DeepPacket);
    model.advance(0.5);
    model.leave(Scene::OuterTrack);
    assert_eq!(
        model.residue().count(),
        1,
        "a batch was re-sampled as fresh geometry"
    );
}

/// The baseline carries no residue at all, however long the frame moves and
/// whatever geometry it is handed.
#[test]
fn the_baseline_carries_no_residue() {
    let mut model = Model::new(Mode::Baseline, false);
    model.advance(1.);
    model.present(&run());
    model.leave(Scene::DeepPacket);
    assert_eq!(model.residue().count(), 0);
}

/// Pixel places residue with a stable ordered dither whose mean is the opacity
/// the Vector treatment draws the batch at: the tile repeats every four pixels,
/// and the share of it a batch fills is that batch's peak.
#[test]
fn pixel_dithers_to_the_same_mean_opacity() {
    for (rank, peak) in residue::PEAK.iter().enumerate() {
        let filled = (0..4)
            .flat_map(|y| (0..4).map(move |x| (x, y)))
            .filter(|(x, y)| residue::dithered(*peak, *x, *y))
            .count();
        let mean = filled as f32 / 16.;
        assert!(
            (mean - peak).abs() <= 1. / 16.,
            "rank {rank} dithers to {mean}, not {peak}"
        );
        for (x, y) in [(0, 0), (1, 2), (3, 3)] {
            assert_eq!(
                residue::dithered(*peak, x, y),
                residue::dithered(*peak, x + 4, y + 4),
                "the tile does not repeat at ({x}, {y})"
            );
        }
    }
}
