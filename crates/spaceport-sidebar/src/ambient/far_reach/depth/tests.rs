//! The marks land where the stage's own camera puts the solids that carry them.

use super::super::tests::shift;
use super::*;
use crate::ambient::census::{Unit, census};
use crate::ambient::draw::{Draw, Ink};
use crate::ambient::{bench, stage::stage};

#[test]
fn a_point_is_seen_where_the_stage_draws_it() {
    let census = census(&shift(5));
    let stage = stage(0, 232., 640., &[], false);
    let unit = Unit::new(stage.scale_x, stage.scale_y, stage.span, stage.room);
    let bench = Bench::new(&census, unit, (116., 320.), 1.).inset((7., -12.), 0.8);
    for p in [[0., 0., 0.], [40., -30., 90.], [-60., 80., -120.]] {
        let mut draws = Vec::new();
        let mut g = G::new(0, 232., 0., 0.5, stage, &mut draws);
        let mut space = Space::behind(Vec::new());
        space.line(&[p, p], 0.5, 1., Ink::Primary);
        bench::show(&mut g, bench, space);
        bench::path(&mut g, bench, &[seen(p).0; 2], 0.5, 1., Ink::Primary);
        let points: Vec<_> = draws
            .iter()
            .map(|draw| match draw {
                Draw::Path { points, .. } => points[0],
                Draw::Quad { x, y, .. } => (*x, *y),
            })
            .collect();
        let [solid, mark] = points[..] else {
            panic!("{p:?} drew {points:?}");
        };
        assert!(
            (solid.0 - mark.0).abs() < 0.01 && (solid.1 - mark.1).abs() < 0.01,
            "{p:?}: {solid:?} against {mark:?}"
        );
    }
}
