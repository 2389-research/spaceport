#![allow(clippy::unwrap_used)]
use super::*;
use core::prelude::v1::test;
use spaceport_settings::Ambient;

const SIZE: (f32, f32) = (240., 640.);
const INK: Ink = Ink {
    star: 0x827e91,
    accent: 0xd581ff,
};

/// A mark within `tolerance` pixels and alpha of `other`.
fn close(a: &Mark, b: &Mark, tolerance: f32) -> bool {
    (a.x - b.x).abs() < tolerance
        && (a.y - b.y).abs() < tolerance
        && (a.w - b.w).abs() < tolerance
        && (a.h - b.h).abs() < tolerance
        && a.color == b.color
        && (a.alpha - b.alpha).abs() < tolerance * 0.01
}

#[test]
fn off_draws_nothing_and_every_style_draws_a_complete_bounded_frame() {
    for style in Ambient::ALL {
        let marks = marks(*style, SIZE.0, SIZE.1, 0., &INK);
        if *style == Ambient::Off {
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
    const { assert!(MAX_ALPHA <= 0.3, "a wash, never a fill") };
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
    for style in Ambient::ALL.iter().filter(|style| **style != Ambient::Off) {
        let at = marks(*style, SIZE.0, SIZE.1, 3.5, &INK);
        assert_eq!(at, marks(*style, SIZE.0, SIZE.1, 3.5, &INK), "{style:?}");
        assert_ne!(
            at,
            marks(*style, SIZE.0, SIZE.1, 3.5 + LOOP / 4., &INK),
            "{style:?} does not move"
        );
    }
}

#[test]
fn every_scene_repeats_with_the_loop() {
    for style in Ambient::ALL.iter().filter(|style| **style != Ambient::Off) {
        let now = marks(*style, SIZE.0, SIZE.1, 1.25, &INK);
        let later = marks(*style, SIZE.0, SIZE.1, 1.25 + LOOP, &INK);
        assert_eq!(now.len(), later.len(), "{style:?}");
        for (a, b) in now.iter().zip(&later) {
            assert!(close(a, b, 0.05), "{style:?}: {a:?} vs {b:?}");
        }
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
    assert!(layer(Ambient::Off, INK).is_none());
    assert!(layer(Ambient::Starfield, INK).is_some());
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
    assert!((starfield::twinkle(0.25, 0.) - 0.24).abs() < 1e-5);
    assert!((starfield::twinkle(0.75, 0.) - 0.05).abs() < 1e-5);
    for step in 0..24 {
        let alpha = starfield::twinkle(0.4, step as f32 * LOOP / 24.);
        assert!((0.05..=0.24).contains(&alpha), "{alpha}");
    }
}

#[test]
fn warp_rungs_ride_from_the_horizon_to_the_foot() {
    assert_eq!(warp::rung(0., 0.), 0.);
    let quarter = warp::rung(0., LOOP / 4.);
    assert!(quarter > 0. && quarter < 0.25, "{quarter}");
    assert!(warp::rung(0., LOOP / 2.) > quarter);
    assert!(warp::rung(0.5, 0.) > warp::rung(0.1, 0.));
}

#[test]
fn orbit_lights_turn_whole_turns_a_loop() {
    for ring in 0..orbit::RINGS.len() {
        assert!(orbit::sweep(ring, 0.).abs() < 1e-6);
        let turn = orbit::sweep(ring, LOOP);
        assert!(turn.fract().abs() < 1e-4, "{turn} whole turns");
    }
    assert!(
        orbit::sweep(1, LOOP / 4.) < 0.,
        "the middle ring turns the other way"
    );
}

#[test]
fn the_riding_light_moves_while_its_ring_stays() {
    let at = |t: f32| {
        marks(Ambient::Orbit, SIZE.0, SIZE.1, t, &INK)
            .into_iter()
            .max_by(|a, b| a.alpha.total_cmp(&b.alpha))
            .unwrap()
    };
    let start = at(0.);
    let quarter = at(LOOP / 4.);
    assert_eq!(start.alpha, quarter.alpha);
    assert!(
        (start.x - quarter.x).abs() > 1. || (start.y - quarter.y).abs() > 1.,
        "{start:?} {quarter:?}"
    );
}
