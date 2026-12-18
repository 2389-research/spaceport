#![allow(clippy::unwrap_used, clippy::expect_used)]
use super::*;
use core::prelude::v1::test;
use spaceport_settings::Ambient;

const SIZE: (f32, f32) = (240., 640.);
const INK: Ink = Ink {
    star: 0x827e91,
    accent: 0xd581ff,
};

/// Panels a scene has to cover whatever shape it is given: the sidebar's own,
/// a short wide one, and a tall narrow one.
const SHAPES: [(f32, f32); 3] = [(240., 640.), (320., 420.), (160., 900.)];
/// The bands a panel is cut into to check a scene covers all of it.
const BANDS: usize = 8;

/// The sidebar's own three scenes, which draw from marks alone. The studies
/// are read through `study::frame` instead, in `study/tests.rs`.
fn styles() -> impl Iterator<Item = Ambient> {
    [Ambient::Starfield, Ambient::Warp, Ambient::Orbit].into_iter()
}

/// A mark within `tolerance` pixels and alpha of `other`.
fn close(a: &Mark, b: &Mark, tolerance: f32) -> bool {
    (a.x - b.x).abs() < tolerance
        && (a.y - b.y).abs() < tolerance
        && (a.w - b.w).abs() < tolerance
        && (a.h - b.h).abs() < tolerance
        && a.color == b.color
        && (a.alpha - b.alpha).abs() < tolerance * 0.01
}

/// The brightest alpha a scene shows at `t`.
fn brightest(style: Ambient, t: f32) -> f32 {
    marks(style, SIZE.0, SIZE.1, t, &INK)
        .into_iter()
        .map(|mark| mark.alpha)
        .fold(0., f32::max)
}

#[test]
fn off_draws_nothing_and_every_style_draws_a_complete_bounded_frame() {
    for style in std::iter::once(Ambient::Off).chain(styles()) {
        let marks = marks(style, SIZE.0, SIZE.1, 0., &INK);
        if style == Ambient::Off {
            assert!(marks.is_empty(), "off drew {} marks", marks.len());
            continue;
        }
        assert!(!marks.is_empty(), "{style:?} drew nothing");
        for mark in &marks {
            assert!(mark.w > 0. && mark.h > 0., "{style:?} {mark:?}");
            assert!(mark.x >= 0. && mark.y >= 0., "{style:?} {mark:?}");
            assert!(
                mark.x + mark.w <= SIZE.0 + 1e-3 && mark.y + mark.h <= SIZE.1 + 1e-3,
                "{style:?} {mark:?}"
            );
            assert!(
                mark.alpha > 0. && mark.alpha <= MAX_ALPHA,
                "{style:?} {mark:?}"
            );
            assert!(mark.color == INK.star || mark.color == INK.accent);
        }
    }
    // Bright enough to read at a glance, and still a wash where it is broad.
    const { assert!(MAX_ALPHA >= 0.5 && MAX_ALPHA <= 0.65) };
}

#[test]
fn a_panel_with_no_room_draws_nothing() {
    for style in Ambient::ALL {
        assert!(marks(*style, 0., 100., 2., &INK).is_empty());
        assert!(marks(*style, 100., 0., 2., &INK).is_empty());
        assert!(marks(*style, -10., 100., 2., &INK).is_empty());
    }
}

#[test]
fn a_frame_is_a_function_of_size_time_and_ink() {
    for style in styles() {
        let at = marks(style, SIZE.0, SIZE.1, 3.5, &INK);
        assert_eq!(at, marks(style, SIZE.0, SIZE.1, 3.5, &INK), "{style:?}");
        assert_ne!(
            at,
            marks(style, SIZE.0, SIZE.1, 3.5 + LOOP / 4., &INK),
            "{style:?} does not move"
        );
    }
}

#[test]
fn every_scene_repeats_with_the_loop() {
    for style in styles() {
        for into in [0., 1.25, 5.5, 11.9] {
            let now = marks(style, SIZE.0, SIZE.1, into, &INK);
            let later = marks(style, SIZE.0, SIZE.1, into + LOOP, &INK);
            assert_eq!(now.len(), later.len(), "{style:?} at {into}");
            for (a, b) in now.iter().zip(&later) {
                assert!(close(a, b, 0.05), "{style:?} at {into}: {a:?} vs {b:?}");
            }
        }
    }
}

#[test]
fn every_scene_fills_the_whole_panel_edge_to_edge() {
    for style in styles() {
        for (width, height) in SHAPES {
            for into in [0., LOOP / 3., LOOP / 2.] {
                let frame = marks(style, width, height, into, &INK);
                // The scene's own shapes, not just the glow under them, reach
                // every band of the panel.
                let shown = frame
                    .iter()
                    .filter(|mark| mark.alpha > FLOOR + 0.02)
                    .collect::<Vec<_>>();
                let band = height / BANDS as f32;
                for index in 0..BANDS {
                    let (top, foot) = (index as f32 * band, (index + 1) as f32 * band);
                    assert!(
                        shown
                            .iter()
                            .any(|mark| mark.y < foot && mark.y + mark.h > top),
                        "{style:?} left {top}..{foot} of {width}x{height} bare at {into}"
                    );
                }
                let foot = shown.iter().map(|mark| mark.y + mark.h).fold(0., f32::max);
                assert!(
                    foot >= height - 2.,
                    "{style:?} stopped at {foot} of {height}"
                );
                let top = shown.iter().map(|mark| mark.y).fold(height, f32::min);
                assert!(top <= 2., "{style:?} started at {top}");
            }
        }
    }
}

#[test]
fn every_scene_lays_its_glow_over_the_whole_panel() {
    for style in styles() {
        let frame = marks(style, SIZE.0, SIZE.1, 0., &INK);
        let glow = frame.first().expect("every scene draws its glow first");
        assert_eq!((glow.x, glow.y), (0., 0.), "{style:?}");
        assert_eq!((glow.w, glow.h), SIZE, "{style:?}");
        assert_eq!(glow.alpha, FLOOR, "{style:?}");
    }
}

#[test]
fn every_scene_shows_a_mark_brighter_than_the_faint_ceiling() {
    for style in styles() {
        for step in 0..12 {
            let alpha = brightest(style, step as f32 * LOOP / 12.);
            assert!(
                alpha > FAINT_CEILING + 0.14,
                "{style:?} at step {step} only reached {alpha}"
            );
        }
    }
}

#[test]
fn a_frame_stays_a_bounded_number_of_quads() {
    for style in styles() {
        for (width, height) in SHAPES {
            let drawn = marks(style, width, height, 2., &INK).len();
            assert!(drawn <= 3_000, "{style:?} drew {drawn} at {width}x{height}");
        }
        let tall = marks(style, 400., 1_200., 2., &INK).len();
        assert!(tall <= 6_000, "{style:?} drew {tall} at 400x1200");
    }
}

#[test]
fn the_scene_reads_its_time_from_the_animation() {
    assert_eq!(time(0.), 0.);
    assert!((time(0.5) - LOOP / 2.).abs() < 1e-6);
    assert!((time(1.) - LOOP).abs() < 1e-6);
}

#[test]
fn off_builds_no_layer_and_a_style_builds_one() {
    let measured = Occupancy::new();
    assert!(layer(Ambient::Off, INK, &measured).is_none());
    assert!(layer(Ambient::Starfield, INK, &measured).is_some());
    assert!(layer(Ambient::Strata, INK, &measured).is_some());
}

/// The quad path is the sidebar's own three scenes': a study draws strokes and
/// fills as well as quads, so it is read from `study::frame` instead.
#[test]
fn a_study_draws_no_marks() {
    for style in Ambient::ALL {
        let studied = study::scene(*style).is_some_and(|scene| matches!(scene, Scene::Study(_)));
        if studied {
            assert!(
                marks(*style, SIZE.0, SIZE.1, 2., &INK).is_empty(),
                "{style:?}"
            );
        }
    }
}

#[test]
fn stars_drift_down_a_whole_number_of_laps_per_loop() {
    assert_eq!(starfield::drift(0.25, 1., 0.), 0.25);
    assert!((starfield::drift(0.25, 1., LOOP / 4.) - 0.5).abs() < 1e-6);
    assert!((starfield::drift(0.25, 2., LOOP / 4.) - 0.75).abs() < 1e-6);
    assert!((starfield::drift(0.25, 3., LOOP) - 0.25).abs() < 1e-5);
}

#[test]
fn stars_twinkle_between_their_faint_and_bright_ends() {
    assert!((starfield::twinkle(0.25, 0.) - 0.55).abs() < 1e-5);
    assert!((starfield::twinkle(0.75, 0.) - 0.18).abs() < 1e-5);
    for step in 0..24 {
        let alpha = starfield::twinkle(0.4, step as f32 * LOOP / 24.);
        assert!((0.18..=0.55).contains(&alpha), "{alpha}");
    }
}

#[test]
fn the_sky_scatters_stars_of_every_size_across_the_whole_panel() {
    let stars = marks(Ambient::Starfield, SIZE.0, SIZE.1, 0., &INK);
    let side = |mark: &Mark| mark.w * mark.h;
    let smallest = stars.iter().map(side).fold(f32::MAX, f32::min);
    let largest = stars.iter().map(side).fold(0., f32::max);
    assert!(smallest < 2.5, "every star is a blob: {smallest}");
    assert!(largest >= 9., "no star stands out: {largest}");
    let columns = stars
        .iter()
        .map(|mark| mark.x)
        .fold((f32::MAX, 0.), |(low, high): (f32, f32), x| {
            (low.min(x), high.max(x))
        });
    assert!(
        columns.0 < SIZE.0 / 4. && columns.1 > SIZE.0 * 3. / 4.,
        "the sky is {columns:?} across a {} panel",
        SIZE.0
    );
}

#[test]
fn the_mesh_flows_without_a_seam_and_spans_the_panel() {
    let (width, height) = SIZE;
    for k in [0.1, 0.5, 0.9] {
        for u in [0., 0.3, 0.8] {
            assert!(
                (warp::row_wave(k, u, 0.) - warp::row_wave(k, u, LOOP)).abs() < 1e-5,
                "row {k} at {u} does not return"
            );
            assert!((warp::row_wave(k, u, LOOP / 4.) - warp::row_wave(k, u, 0.)).abs() > 1e-3);
        }
        for v in [0., 0.3, 0.8] {
            assert!(
                (warp::column_wave(k, v, 0.) - warp::column_wave(k, v, LOOP)).abs() < 1e-5,
                "column {k} at {v} does not return"
            );
        }
    }
    let mesh = marks(Ambient::Warp, width, height, 1.5, &INK);
    let edges = |low: f32, high: f32| {
        mesh.iter()
            .any(|mark| mark.x >= low && mark.x + mark.w <= high + 1.)
    };
    assert!(
        mesh.iter().any(|mark| mark.x <= 1.),
        "no thread at the start edge"
    );
    assert!(
        mesh.iter().any(|mark| mark.x + mark.w >= width - 1.),
        "no thread at the end edge"
    );
    assert!(edges(0., width), "the mesh does not span the panel");
}

#[test]
fn orbit_lights_turn_whole_turns_a_loop() {
    for comet in 0..3 {
        let turn = (orbit::sweep(comet, LOOP) - orbit::sweep(comet, 0.)).abs();
        assert!((turn - 1.).abs() < 1e-4, "{turn} turns");
        assert!((orbit::sweep(comet, LOOP / 4.) - orbit::sweep(comet, 0.)).abs() > 1e-3);
    }
    assert!(
        orbit::sweep(1, LOOP / 4.) < orbit::sweep(1, 0.),
        "one comet turns back"
    );
}

#[test]
fn every_particle_rides_whole_laps_a_loop() {
    for index in 0..24 {
        let laps = orbit::riding(index, LOOP) - orbit::riding(index, 0.);
        assert!(
            (laps - laps.round()).abs() < 1e-4 && laps.round().abs() >= 1.,
            "particle {index} rides {laps} laps"
        );
    }
}

#[test]
fn the_wide_rings_reach_past_the_corners() {
    let (width, height) = SIZE;
    let corner = ((width / 2.).powi(2) + (height / 2.).powi(2)).sqrt();
    let widest = orbit::RINGS[orbit::RINGS.len() - 1] * width.max(height);
    assert!(widest > corner, "{widest} stays inside {corner}");
}

#[test]
fn the_comets_leave_a_trail_behind_their_heads() {
    let frame = marks(Ambient::Orbit, SIZE.0, SIZE.1, LOOP / 8., &INK);
    let brightest = frame.iter().map(|mark| mark.alpha).fold(0., f32::max);
    let heads = frame
        .iter()
        .filter(|mark| (mark.alpha - brightest).abs() < 1e-6)
        .count();
    assert!(
        brightest >= 0.4,
        "the brightest mark only reached {brightest}"
    );
    assert!(heads >= 1, "no comet head is in the panel");
}

/// A preview is the style's own first frame at the size a study draws at full
/// strength, so a thumbnail shows the scene rather than the floor a panel as
/// short as the thumbnail itself would leave.
#[test]
fn every_study_has_a_preview_of_its_own_first_frame() {
    for &style in Ambient::ALL {
        let frame = preview_frame(style);
        let Some(Scene::Study(study)) = study::scene(style) else {
            assert!(frame.is_none(), "{style:?} has no study frame");
            continue;
        };
        let frame = frame.unwrap_or_else(|| panic!("{style:?} has no preview"));
        assert_eq!(
            frame.draws,
            study::frame(study, PREVIEW_WIDTH, PREVIEW_HEIGHT, 0., &[]).draws,
            "{style:?} is its frame at the loop's start"
        );
        assert_eq!(
            frame.stage.strength, 1.,
            "{style:?} is drawn at full strength"
        );
        assert!(
            frame.stage.animate && frame.draws.len() > 1,
            "{style:?} drew its floor alone"
        );
    }
}

/// The preview box is 2:1, like the boxes every thumbnail is drawn in, so
/// scaling a frame into one of them distorts nothing.
#[test]
fn the_preview_box_is_two_to_one() {
    assert_eq!(PREVIEW_WIDTH, PREVIEW_HEIGHT * 2.);
    assert_eq!(PREVIEW_HEIGHT, stage::FULL_ROOM);
}

/// A style's frame is composed once and shared from then on: the settings
/// window draws a thumbnail for every style on each of its redraws.
#[test]
fn a_preview_is_composed_once() {
    let first = preview_frame(Ambient::Strata).expect("a study");
    let second = preview_frame(Ambient::Strata).expect("a study");
    assert!(Rc::ptr_eq(&first, &second), "the frame was composed again");
}
