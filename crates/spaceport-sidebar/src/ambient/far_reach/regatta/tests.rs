//! Regatta's race: the yacht heels to leeward on either tack and rounds the mark
//! without touching it, the sails cross the keel only in a tack, nothing jumps
//! between ticks, and a frame keeps to its budget.

use super::super::tests::depth::keeps_to_budget;
use super::*;
use crate::ambient::space::{dot, sub};

const TALL: (f32, f32) = (116., 236.);

fn apart(a: V3, b: V3) -> f32 {
    dot(sub(a, b), sub(a, b)).sqrt()
}

#[test]
fn a_frame_keeps_to_the_layers_budget() {
    keeps_to_budget(15, 2_300, 12_000);
}

/// The wind blows down the course, so whichever way the yacht points, its mast
/// leans and its sails belly toward the viewer.
#[test]
fn the_yacht_leans_away_from_the_wind_on_either_tack() {
    for t in [0.25, 0.75] {
        let yacht = Race::at(t, TALL, 12).yacht();
        let (foot, head) = (yacht.at(0., 0., 10.), yacht.at(0., 0., 170.));
        let across = head[0] - foot[0];
        assert!(across * yacht.side > 10., "{across} at {t}");
        let (luff, leech) = (yacht.main(0., 0.3), yacht.main(1., 0.3));
        let belly = yacht.main(0.5, 0.3)[2] - (luff[2] + leech[2]) / 2.;
        assert!(belly > 4., "{belly} at {t}");
    }
}

#[test]
fn the_yacht_rounds_the_mark_without_touching_it() {
    let mut nearest = f32::MAX;
    for step in 0..240 {
        let race = Race::at(step as f32 / 240., TALL, 12);
        let ahead = race.laid();
        if ahead < 40. {
            continue;
        }
        let mark = race.place(race.across(ROUND) + BERTH * race.k, 0., ahead);
        let yacht = race.yacht();
        for fore in [-50., -20., 0., 20., 40., 60.] {
            nearest = nearest.min(apart(mark, yacht.at(fore, 0., 0.)));
        }
    }
    assert!((16. ..60.).contains(&nearest), "{nearest} from the mark");
}

#[test]
fn nothing_jumps_between_ticks() {
    const FRAMES: usize = 720;
    for step in 0..FRAMES {
        let at = |step: usize| Race::at((step % FRAMES) as f32 / FRAMES as f32, TALL, 12).yacht();
        let (now, next) = (at(step), at(step + 1));
        for (from, to) in [
            (now.at(0., 0., 178.), next.at(0., 0., 178.)),
            (now.main(1., 0.), next.main(1., 0.)),
            (now.jib(1., 0.), next.jib(1., 0.)),
        ] {
            let moved = apart(from, to);
            assert!(moved < 7., "{moved} at {step}");
        }
    }
}
