//! The family's shared helpers against the handoff's own arithmetic: the reveal
//! envelope, the relay that staggers it, the census's partition, the bays a roomy
//! gap earns, the local transform a module is drawn in, and the decorative
//! primitives — each pinned to the numbers `core.js` produces for the same input.
//!
//! The doubles the helpers measure in are the handoff's, so a value here is the
//! handoff's to a rounding error; the reveal's own second is read from the loop's
//! `f32` phase, which is why it is held to a hundredth of a thousandth.

#![allow(clippy::unwrap_used, clippy::expect_used)]

use super::*;
use crate::ambient::census::{self, Census, Unit};
use crate::ambient::draw::{Draw, Ink, Part};
use crate::ambient::nearfield::bench::{self, Bench, Stock, count, peak, ramp, seed, turn};
use crate::ambient::nearfield::support::{Story, bays, relay, story};
use crate::ambient::stage;

/// The thirteen-agent fleet every golden below was taken with: three blocked,
/// three working, three idle, two done and two unknown, one of each after another
/// in the order the census lists them.
const MIXED: [AgentStatus; 13] = [
    AgentStatus::Working,
    AgentStatus::Blocked,
    AgentStatus::Idle,
    AgentStatus::Done,
    AgentStatus::Unknown,
    AgentStatus::Working,
    AgentStatus::Blocked,
    AgentStatus::Idle,
    AgentStatus::Done,
    AgentStatus::Unknown,
    AgentStatus::Working,
    AgentStatus::Blocked,
    AgentStatus::Idle,
];

/// The unit space the goldens were taken in: one local unit to the panel pixel on
/// both axes, so a helper's own numbers are the numbers below.
pub(crate) fn unit() -> Unit {
    Unit::new(1., 1., 248., 400.)
}

/// The mixed fleet counted, for the bench that reads it.
fn mixed() -> Census {
    census::census(&fleet(&MIXED))
}

/// The reveal envelope of Ward's own second of the loop, over the mixed fleet: the
/// handoff's `story()` read at `seconds`.
#[test]
fn the_reveal_envelope_is_the_handoffs() {
    let counted = mixed();
    let bench = Bench::new(&counted, unit(), (100., 140.), 1.);
    let mut draws = Vec::new();
    // `core.js`: story() over this census at each of these seconds.
    for (seconds, u, e) in [
        (0., 0., 0.),
        (3., 0., 0.),
        (4.5, 0., 0.),
        (6.5, 0.5, 0.932_246_153_846_153_8),
        (8., 0.875, 0.216_219_200_721_153_83),
        (9., 1., 0.),
    ] {
        let story = story(&drawing(&mut draws, seconds), bench);
        assert!((story.u - u).abs() < 1e-5, "u at {seconds}: {}", story.u);
        assert!((story.e - e).abs() < 1e-5, "e at {seconds}: {}", story.e);
        assert!((story.luxe - 1.).abs() < 1e-12, "luxe at {seconds}");
    }
    // A panel that keeps none of the study's detail shows the smallest luxe.
    let coarse = Bench::new(&counted, unit(), (100., 140.), 0.);
    assert!((story(&drawing(&mut draws, 6.5), coarse).luxe - 0.36).abs() < 1e-12);
}

/// The stagger a bank of bays opens on: the middle bay leads, and the ends are
/// still opening or settling at the same instant.
#[test]
fn the_relay_is_the_handoffs_own_stagger() {
    let three = Story {
        u: 0.4,
        e: 0.8,
        luxe: 1.,
    };
    for (j, want) in [
        (0, 0.798_972_800_925_926),
        (1, 0.757_990_397_805_212_7),
        (2, 0.309_046_532_064_472),
    ] {
        assert!((relay(three, j, 3) - want).abs() < 1e-12, "bay {j} of 3");
    }
    for (j, want) in [
        (0, 0.798_972_800_925_926),
        (1, 0.8),
        (2, 0.757_990_397_805_212_7),
        (3, 0.566_217_032_643_175_8),
        (4, 0.309_046_532_064_472),
    ] {
        assert!((relay(three, j, 5) - want).abs() < 1e-12, "bay {j} of 5");
    }
    // A study that opens one bay has nothing to stagger: at the envelope's own
    // plateau the single bay shows all of it.
    let plateau = Story {
        u: 0.5,
        e: 0.8,
        luxe: 1.,
    };
    assert!((relay(plateau, 0, 1) - 0.8).abs() < 1e-12);
    assert!((relay(plateau, 1, 3) - 0.8).abs() < 1e-12);
}

/// `core.js`'s `partition()`: module `i` of `n` takes every `n`th mark from its own
/// place, so no agent stands in two modules and none is dropped.
#[test]
fn a_partition_hands_each_module_a_disjoint_share() {
    let counted = mixed();
    let bench = Bench::new(&counted, unit(), (100., 140.), 1.);
    let handoff = [
        (0, "blocked,working,idle,done,unknown"),
        (1, "blocked,working,idle,done"),
        (2, "blocked,working,idle,unknown"),
    ];
    for (i, want) in handoff {
        let slice = bench.partition(i, 3);
        let held = (0..slice.len())
            .map(|j| name(slice.get(j)))
            .collect::<Vec<_>>()
            .join(",");
        assert_eq!(held, want, "module {i} of 3");
    }
}

/// The bays a gap holds: `core.js`'s `bays()`, which fills the long axis, places
/// the run's bays about the middle, and hands each its own marks.
#[test]
fn the_bays_fill_the_gaps_long_axis_as_the_handoff_lays_them() {
    let counted = mixed();
    // A wide gap holds three bays across.
    let across = Bench::new(&counted, unit(), (350., 60.), 1.);
    let laid = bays(across, 212., 8);
    assert_eq!(laid.len(), 3);
    let step = 228.666_666_666_666_66;
    for (bay, x) in laid.iter().zip([-step, 0., step]) {
        assert!((bay.step - step).abs() < 1e-9, "step");
        assert!(!bay.v, "a wide gap runs across");
        assert!(
            (bay.x - x).abs() < 1e-9 && bay.y == 0.,
            "bay {} at {x}",
            bay.i
        );
    }
    assert_eq!(
        (0..laid[0].c.len())
            .map(|j| name(laid[0].c.get(j)))
            .collect::<Vec<_>>()
            .join(","),
        "blocked,working,idle,done,unknown"
    );
    // The same room turned down the panel is the same three bays, down.
    let down = Bench::new(&counted, unit(), (60., 350.), 1.);
    let laid = bays(down, 212., 8);
    assert_eq!(laid.len(), 3);
    assert!(
        laid.iter().all(|bay| bay.v && bay.x == 0.),
        "a tall gap runs down"
    );
    assert!((laid[2].y - step).abs() < 1e-9 && (laid[0].y + step).abs() < 1e-9);
    // A short gap holds one bay, and a limit under the room's own is kept.
    let narrow = Bench::new(&counted, unit(), (100., 140.), 1.);
    assert_eq!(bays(narrow, 212., 8).len(), 1);
    assert_eq!(bays(across, 212., 2).len(), 2);
}

/// The local transform a module is drawn in: `core.js`'s `inset()`, which carries a
/// bay's own numbers to its origin at its own scale, so a module's geometry is
/// written once.
#[test]
fn a_module_draws_in_its_own_inset_frame() {
    let counted = mixed();
    let bench = Bench::new(&counted, unit(), (100., 140.), 1.);
    let within = bench.inset((10., -25.), 0.6);
    // `core.js`: inset(g, 10, -25, .6) maps (2, 3) to (11.2, -23.2), and a
    // radius of 4 to 2.4.
    assert_close(within.point((2., 3.)), (11.2, -23.2), "the module's origin");
    assert_close(within.size((4., 4.)), (2.4, 2.4), "the module's scale");
    // A bay's own bench is the same transform, at the scale its room gives it.
    let lone = &bays(bench, 212., 8)[0];
    assert_close(lone.bench(bench).point((0., 0.)), (0., 0.), "the only bay");
}

/// The decorative primitives: a plate fills its shape and outlines it in its own
/// ink, a stud is a small turned ring and its bolt, and the dust is a field of
/// motes breathing on the loop.
#[test]
fn the_decorative_primitives_draw_what_the_handoff_draws() {
    let counted = mixed();
    let bench = Bench::new(&counted, unit(), (100., 140.), 1.);
    let glow = f64::from(counted.glow());
    let mut draws = Vec::new();
    let square = [(0., 0.), (10., 0.), (10., 10.), (0., 10.)];
    bench::plate(
        &mut drawing(&mut draws, 0.),
        bench,
        &square,
        0.17,
        0.6,
        Ink::Muted,
        1.33,
    );
    // A plate is the area filled, then the closed outline stroked: two draws, the
    // fill a little under the quarter, the stroke at the maximum.
    assert_eq!(draws.len(), 2, "{draws:?}");
    assert_eq!(draws[0].part(), Part::Figure);
    let fill = f64::from(alpha(&draws[0]));
    let stroke = f64::from(alpha(&draws[1]));
    assert!(
        (fill - 0.17 * 1.13 * glow).abs() < 1e-6,
        "the fill at {fill}"
    );
    assert!((stroke - 0.6).abs() < 1e-6, "the stroke at {stroke}");
    match &draws[1] {
        Draw::Path { points, width, .. } => {
            assert_eq!(points.len(), 5, "the outline closed");
            assert!((width - 1.33).abs() < 1e-6, "the stroke at {width}");
        }
        other => panic!("{other:?}"),
    }
    // A stud is a ten-step ring and a bolt: an arc of ten steps and a square.
    let mut studs = Vec::new();
    bench::stud(
        &mut drawing(&mut studs, 0.),
        bench,
        (5., 7.),
        3.,
        Ink::Muted,
    );
    assert_eq!(studs.len(), 2, "{studs:?}");
    match &studs[0] {
        Draw::Path { points, alpha, .. } => {
            assert_eq!(points.len(), 11, "ten steps of a ring");
            assert!((alpha - 0.6).abs() < 1e-6, "the ring at {alpha}");
        }
        other => panic!("{other:?}"),
    }
    match &studs[1] {
        Draw::Quad { w, h, .. } => {
            assert!(
                (w - 1.55).abs() < 1e-4 && (h - 1.55).abs() < 1e-4,
                "{h} by {w}"
            );
        }
        other => panic!("{other:?}"),
    }
    // The dust the handoff scatters over the gap, from its own fixed salt: five
    // motes and the rule through the first.
    let mut motes = Vec::new();
    bench::dust(&mut drawing(&mut motes, 0.), bench, 5, 7);
    assert_eq!(motes.len(), 6, "{motes:?}");
    assert!(motes.iter().all(|mote| mote.part() == Part::Atmosphere));
    // The first mote is the handoff's own: `core.js` scatters it 48.015 across and
    // 44.7184 down a 100 by 140 half-gap, 2.4 across, breathing at 0.34658462 of
    // its peak in the muted ink.
    let (x, y, w, alpha, ink) = match &motes[0] {
        Draw::Quad {
            x,
            y,
            w,
            alpha,
            ink,
            ..
        } => (*x, *y, *w, *alpha, *ink),
        other => panic!("{other:?}"),
    };
    // The frame is composed in a 232 by 640 panel, so the gap's middle is at 116.
    let stage = stage::stage_span_retaining_in(248., 232., 640., &[], false, None, None);
    assert!(
        (x + w / 2. - (stage.x + 48.015)).abs() < 1e-3,
        "the mote's x: {x}"
    );
    assert!(
        (y + w / 2. - (stage.y + 44.7184)).abs() < 1e-3,
        "the mote's y: {y}"
    );
    assert!((w - 2.4).abs() < 1e-5, "the mote's width: {w}");
    assert_eq!(ink, Ink::Muted, "every seventh mote is the muted ink");
    let breathed = 0.13 + (0.16 + 0.24 * f64::from(counted.load())) * peak(0.);
    assert!(
        (f64::from(alpha) - 1.13 * breathed * glow).abs() < 1e-5,
        "the mote's breath: {alpha}"
    );
}

/// The scale a lengthwise machine lays its marks down: one mark for each counted
/// agent, and a mark that shrinks as the roster fills so a full scale still fits.
#[test]
fn the_scale_shrinks_as_the_roster_fills() {
    let counted = mixed();
    let bench = Bench::new(&counted, unit(), (100., 140.), 1.);
    let stock = Stock::of(bench);
    // Thirteen agents on a scale a hundred and forty units long: the marks stay at
    // the handoff's own ceiling.
    let r = 3.15f64.min(stock.len / bench.mark_count().max(1) as f64 * 0.84);
    assert!((r - 3.15).abs() < 1e-9, "a thirteen-agent scale at {r}");
    assert_eq!(bench.marks().len(), 13);
    let full = census::census(&fleet(&[AgentStatus::Working; 40]));
    let dense = Bench::new(&full, unit(), (100., 140.), 1.);
    let dense_stock = Stock::of(dense);
    let r = 3.15f64.min(dense_stock.len / dense.mark_count().max(1) as f64 * 0.84);
    assert!(
        (r - dense_stock.len / 40. * 0.84).abs() < 1e-9,
        "a full scale at {r}"
    );
}

/// The shared arithmetic the handoff's helpers are built on: the integer count a
/// layout derives, the spike a mote's breath is drawn with, a smoothstep, and the
/// fixed hash's ten thousand steps.
#[test]
fn the_shared_arithmetic_is_the_handoffs() {
    assert_eq!(count(6.9, 7, 52), 7);
    assert_eq!(count(52.9, 7, 52), 52);
    assert_eq!(count(20.0, 7, 52), 20);
    assert_eq!(count(19.9, 7, 52), 19);
    // A bound a ten-millionth under a whole number is the handoff's whole number:
    // the stage's own `f32` scales are what leave it there, and `core.js` counts
    // nineteen of a genuinely nineteen-and-nine-tenths bound.
    assert_eq!(count(19.999_999_9, 7, 52), 20);
    assert!((peak(0.) - 1.).abs() < 1e-12);
    assert!((ramp(0., 0.4, 0.2) - 0.5).abs() < 1e-12);
    assert!((ramp(0., 0.4, 0.5) - 1.).abs() < 1e-12);
    // The handoff's own hash, pinned: `core.js` scatters the same field.
    for (i, j, want) in [(0, 7, 0.7475), (1, 8, 0.8918), (0, 8, 0.6497)] {
        assert!((seed(i, j) - want).abs() < 1e-12, "seed({i}, {j})");
    }
}

/// The loop's own angle: a whole turn per loop, in the doubles a study measures its
/// geometry in.
#[test]
fn the_turn_is_a_whole_loop() {
    let mut draws = Vec::new();
    assert_eq!(turn(&drawing(&mut draws, 0.)), 0.);
    let quarter = turn(&drawing(&mut draws, 3.));
    assert!(
        (quarter - std::f64::consts::TAU / 4.).abs() < 1e-6,
        "a quarter of the loop turned {quarter}"
    );
}

/// Ward's frame `seconds` into the loop, making its draws into `draws`: what a
/// helper is tested with when it reads the loop's phase and leaves its own marks
/// on the panel.
fn drawing<'a>(draws: &'a mut Vec<Draw>, seconds: f32) -> G<'a> {
    let stage = stage::stage_span_retaining_in(248., 232., 640., &[], false, None, None);
    G::new(9, 232., seconds, 0.5, stage, draws)
}

/// The opacity one draw shows.
fn alpha(draw: &Draw) -> f32 {
    match draw {
        Draw::Quad { alpha, .. } | Draw::Path { alpha, .. } => *alpha,
    }
}

/// A local point held against the handoff's own to a rounding error.
fn assert_close(got: (f32, f32), want: (f64, f64), what: &str) {
    assert!(
        (f64::from(got.0) - want.0).abs() < 1e-5 && (f64::from(got.1) - want.1).abs() < 1e-5,
        "{what}: {got:?} against {want:?}"
    );
}

/// The handoff's own name for a status, as its `partition()` lists them.
fn name(status: AgentStatus) -> &'static str {
    match status {
        AgentStatus::Blocked => "blocked",
        AgentStatus::Working => "working",
        AgentStatus::Idle => "idle",
        AgentStatus::Done => "done",
        AgentStatus::Unknown => "unknown",
    }
}

/// The three studies that divide the visible census between neighbouring
/// modules — Sounder, Cantor and Transfer — hand every counted agent to exactly
/// one module: `core.js`'s `partition()`, which gives slot `j` to module `j` mod
/// `count`. The slices are disjoint, they cover the census once over, and their
/// total never passes the forty marks a census lists: a blank bay is physical
/// capacity the machinery is drawn with, never an agent standing in it.
#[test]
fn the_module_studies_divide_the_census_between_them() {
    // The three pitches the studies open their modules at, in the handoff's order:
    // Sounder's sweeps, Cantor's emitters and Transfer's reservoirs.
    for (pitch, study) in [(212., "Sounder"), (217., "Cantor"), (223., "Transfer")] {
        for (agents, half) in [(13, (100., 140.)), (40, (350., 140.)), (41, (350., 400.))] {
            let counted = census::census(&shift(agents));
            let bench = Bench::new(&counted, unit(), half, 1.);
            let laid = bays(bench, pitch, 8);
            let marks = counted.slots().len();
            let mut total = 0;
            let mut stood = vec![0; marks];
            for bay in &laid {
                assert_eq!(
                    bay.c.len(),
                    marks.saturating_sub(bay.i).div_ceil(laid.len()),
                    "{study}: bay {} of {} holds the wrong number of marks",
                    bay.i,
                    laid.len()
                );
                for j in 0..bay.c.len() {
                    let slot = bay.i + j * laid.len();
                    assert_eq!(
                        bay.c.get(j),
                        counted.slots()[slot],
                        "{study}: bay {} mark {j}",
                        bay.i
                    );
                    stood[slot] += 1;
                }
                total += bay.c.len();
            }
            assert_eq!(
                total,
                marks,
                "{study}: {total} marks over {} bays",
                laid.len()
            );
            assert!(total <= 40, "{study} drew {total} marks");
            assert!(
                stood.iter().all(|&times| times == 1),
                "{study}: a mark stood in two modules"
            );
        }
    }
}

/// The ink one draw asks for.
pub(in crate::ambient::nearfield) fn ink(draw: &Draw) -> Ink {
    match draw {
        Draw::Quad { ink, .. } | Draw::Path { ink, .. } => *ink,
    }
}

/// The same dump adapter for the studies that name their own `cases` and `dump`
/// on the environment and hand the paths in: study `index`'s frames for every
/// input `cases` lists, written to `dump` as the NDJSON `compare.cjs` reads. The input is echoed as the fixture carries it because the
/// comparator looks a frame up by its own key and never reads the port's
/// arithmetic, and because a Rust port need not reproduce JavaScript's decimal
/// formatting.
pub(in crate::ambient::nearfield) fn dump_frames(
    index: usize,
    cases: &std::path::Path,
    dump: &std::path::Path,
) {
    let cases = std::fs::read_to_string(cases).unwrap();
    let fixtures: serde_json::Value = serde_json::from_str(&cases).unwrap();
    let mut written = String::new();
    for fixture in fixtures.as_array().unwrap() {
        let input = &fixture["input"];
        let w = input["w"].as_f64().unwrap() as f32;
        let h = input["h"].as_f64().unwrap() as f32;
        let seconds = input["seconds"].as_f64().unwrap() as f32;
        let bands = input["bands"]
            .as_array()
            .unwrap()
            .iter()
            .map(|band| {
                let band = band.as_array().unwrap();
                (
                    band[0].as_f64().unwrap() as f32,
                    band[1].as_f64().unwrap() as f32,
                )
            })
            .collect::<Vec<_>>();
        let statuses = input["fleet"]
            .as_array()
            .unwrap()
            .iter()
            .map(|agent| named(agent["status"].as_str().unwrap()))
            .collect::<Vec<_>>();
        let drawn = frame(index, w, h, seconds, &bands, &fleet(&statuses));
        written.push_str(
            &serde_json::json!({
                "input": input,
                "draws": drawn.draws.iter().map(exported).collect::<Vec<_>>(),
            })
            .to_string(),
        );
        written.push('\n');
    }
    std::fs::write(dump, written).unwrap();
}

/// The mixed thirteen-agent fleet of [`MIXED`], counted: what a study's own
/// layout is measured over when a test builds a bench rather than a frame.
pub(crate) fn counted() -> Census {
    mixed()
}

/// Every peak the handoff counts for study `index`, against the handoff's own row
/// of `counts.json` and then against the draw ceiling.
///
/// `handoff` is the study's row in the order [`Peaks`] counts it: commands,
/// quads, paths, strokes, fills, path vertices and the longest path.
pub(crate) fn peaks_within(index: usize, handoff: [usize; 7]) {
    let peaks = Peaks::of(index, 4);
    for (found, want, what) in [
        (peaks.commands, handoff[0], "commands"),
        (peaks.quads, handoff[1], "quads"),
        (peaks.paths, handoff[2], "paths"),
        (peaks.strokes, handoff[3], "strokes"),
        (peaks.fills, handoff[4], "fills"),
        (peaks.vertices, handoff[5], "vertices"),
        (peaks.longest, handoff[6], "longest path"),
    ] {
        assert!(
            found <= want,
            "{index}: {found} {what} against the handoff's {want}"
        );
    }
    assert!(
        peaks.commands < COMMANDS,
        "{index}: {} commands against the {COMMANDS} ceiling",
        peaks.commands
    );
}

/// The peaks are the handoff's own order rather than a quiet walk of the matrix:
/// a study whose walk drew well under half of what the handoff counts for it
/// would pass the maxima above and prove nothing.
pub(crate) fn peaks_reach(index: usize, handoff: [usize; 7]) {
    let peaks = Peaks::of(index, 8);
    assert!(
        peaks.commands * 2 > handoff[0],
        "{index}: {} commands is a narrower walk than the handoff's {}",
        peaks.commands,
        handoff[0]
    );
}

/// The most commands a frame of a study may draw: the handoff's own ceiling for a
/// panel at or under four hundred pixels wide, held here over every panel the
/// matrix walks.
pub(super) const COMMANDS: usize = 3_000;

/// The dump adapter for the handoff's comparator, which is the one authority on a
/// study's geometry: `SPACEPORT_NEARFIELD_<STUDY>_CASES` names the study's own
/// fixture of one JSON input per frame, and `SPACEPORT_NEARFIELD_<STUDY>_DUMP`
/// the file each input's ordered draws are written to, for `compare.cjs` to hold
/// against `core.js` frame by frame.
///
/// The input is echoed exactly as the fixture carries it, so the comparator's own
/// key matches; it looks a frame up by its input and never reads the port's
/// arithmetic, which is what lets a Rust port keep its own decimal formatting. A
/// run with either variable unset writes nothing: the fixtures live with the
/// handoff, not in this repository.
pub(crate) fn dump(index: usize, study: &str) {
    let (Some(cases), Some(dump)) = (
        std::env::var_os(format!("SPACEPORT_NEARFIELD_{study}_CASES")),
        std::env::var_os(format!("SPACEPORT_NEARFIELD_{study}_DUMP")),
    ) else {
        return;
    };
    let cases = std::fs::read_to_string(cases).unwrap();
    let fixtures: serde_json::Value = serde_json::from_str(&cases).unwrap();
    let mut written = String::new();
    for fixture in fixtures.as_array().unwrap() {
        let input = &fixture["input"];
        let w = input["w"].as_f64().unwrap() as f32;
        let h = input["h"].as_f64().unwrap() as f32;
        let seconds = input["seconds"].as_f64().unwrap() as f32;
        let bands = input["bands"]
            .as_array()
            .unwrap()
            .iter()
            .map(|band| {
                let band = band.as_array().unwrap();
                (
                    band[0].as_f64().unwrap() as f32,
                    band[1].as_f64().unwrap() as f32,
                )
            })
            .collect::<Vec<_>>();
        let statuses = input["fleet"]
            .as_array()
            .unwrap()
            .iter()
            .map(|agent| named(agent["status"].as_str().unwrap()))
            .collect::<Vec<_>>();
        let drawn = frame(index, w, h, seconds, &bands, &fleet(&statuses));
        written.push_str(
            &serde_json::json!({
                "input": input,
                "draws": drawn.draws.iter().map(exported).collect::<Vec<_>>(),
            })
            .to_string(),
        );
        written.push('\n');
    }
    std::fs::write(dump, written).unwrap();
}

/// One draw as the handoff's comparator reads it: the primitive, its ink, its
/// opacity and its own geometry, in the order the study drew it.
fn exported(draw: &Draw) -> serde_json::Value {
    match draw {
        Draw::Quad {
            x,
            y,
            w,
            h,
            ink,
            alpha,
            ..
        } => serde_json::json!({
            "type": "quad", "x": x, "y": y, "w": w, "h": h,
            "alpha": alpha, "ink": ink_name(*ink),
        }),
        Draw::Path {
            points,
            width,
            ink,
            alpha,
            ..
        } => serde_json::json!({
            "type": "path", "points": points, "width": width,
            "alpha": alpha, "ink": ink_name(*ink),
        }),
    }
}

/// The name `core.js` draws an ink under: the two structural inks are `Primary`
/// and `Muted`, and a status mark carries the daemon's own name for the state its
/// row draws the ink in.
fn ink_name(ink: Ink) -> &'static str {
    match ink {
        Ink::Primary => "Primary",
        Ink::Muted => "Muted",
        Ink::Blocked => "blocked",
        Ink::Working => "working",
        Ink::Idle => "idle",
        Ink::Done => "done",
        Ink::Unknown => "unknown",
    }
}

/// The status the handoff's own name for a state stands for.
fn named(status: &str) -> AgentStatus {
    match status {
        "blocked" => AgentStatus::Blocked,
        "working" => AgentStatus::Working,
        "idle" => AgentStatus::Idle,
        "done" => AgentStatus::Done,
        _ => AgentStatus::Unknown,
    }
}
