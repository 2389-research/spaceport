//! Brocade's loom: the shuttle only flies through an open shed with the beater
//! back, the cloth's pattern repeats with the loop, a course beaten home joins
//! the cloth it is packed against, and a frame keeps to its budget.

use super::super::tests::depth::keeps_to_budget;
use super::*;
use crate::ambient::space::{dot, sub};

const FRAMES: usize = 1_440;

fn loom(step: usize) -> Loom {
    let t = (step % FRAMES) as f32 / FRAMES as f32;
    Loom::at(t, 0.5, 440., 12)
}

#[test]
fn a_frame_keeps_to_the_layers_budget() {
    keeps_to_budget(6, 4_800, 24_000);
}

#[test]
fn the_shuttle_crosses_an_open_shed_with_the_beater_back() {
    for step in 0..FRAMES {
        let now = loom(step);
        if now.shuttle().abs() < CLOTH {
            assert!(now.shed().abs() > 8., "{} at {step}", now.shed());
            assert!(now.beater() < 5., "{} at {step}", now.beater());
        }
    }
}

#[test]
fn nothing_jumps_from_one_pick_to_the_next() {
    for step in 0..FRAMES {
        let (now, next) = (loom(step), loom(step + 1));
        let moved = [
            now.shed() - next.shed(),
            now.beater() - next.beater(),
            now.shuttle() - next.shuttle(),
        ];
        for by in moved {
            assert!(by.abs() < 8., "{moved:?} at {step}");
        }
    }
}

/// A loop lays exactly one motif, so the cloth it ends on is the one it began.
#[test]
fn the_motif_repeats_with_the_picks_of_a_loop() {
    let floats = |k: usize, i: usize| {
        Loom::floats(
            3. * (k as f32 + 0.5) / FLOATS as f32,
            (i as f32 + 0.5) / PICKS as f32,
        )
    };
    for i in 0..PICKS {
        let row: Vec<bool> = (0..FLOATS).map(|k| floats(k, i)).collect();
        let later: Vec<bool> = (0..FLOATS).map(|k| floats(k, i + PICKS)).collect();
        assert_eq!(row, later, "course {i}");
        assert!(row.iter().any(|&f| !f), "course {i} is all float");
    }
}

/// The cloth is one unbroken surface from the fell to its roller.
#[test]
fn the_cloth_keeps_its_length_round_the_beam() {
    let now = loom(0);
    let steps = 200;
    let long = now.length();
    let mut walked = 0.;
    for n in 0..steps {
        let at = |n: usize| now.cloth(0., long * n as f32 / steps as f32);
        let step = sub(at(n + 1), at(n));
        walked += dot(step, step).sqrt();
    }
    assert!((walked - long).abs() < 0.5, "{walked} of {long}");
}
