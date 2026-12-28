//! The marks land where the stage's own camera puts the solids that carry them.

use super::*;
use crate::ambient::{
    bench,
    census::{Unit, census},
    draw::{Draw, Frame, Ink},
    fleet::{Creature, Fleet},
    stage::stage,
};

/// How many marks of `status` a frame shows, told by the silhouette
/// [`mark`](crate::ambient::bench::mark) gives that state and no glow has.
pub(in crate::ambient) fn marks(drawn: &Frame, status: AgentStatus) -> usize {
    let ink = status_ink(status);
    let strokes = |sides: usize| {
        let inside = |p: &(f32, f32)| {
            (0. ..=2. * drawn.stage.x).contains(&p.0)
                && (drawn.stage.top..=drawn.stage.bottom).contains(&p.1)
        };
        drawn
            .draws
            .iter()
            .filter(|draw| {
                matches!(draw, Draw::Path { points, width, ink: found, .. }
                    if *found == ink && *width > 0. && points.len() == sides && points.iter().all(inside))
            })
            .count()
    };
    match status {
        AgentStatus::Working => strokes(3),
        AgentStatus::Idle => strokes(2),
        AgentStatus::Done => strokes(5),
        // The two bars of a pause, each far taller than it is wide.
        AgentStatus::Blocked => {
            let bars = drawn.draws.iter().filter(|draw| {
                matches!(draw, Draw::Quad { w, h, ink: found, .. } if *found == ink && *h > 2. * w)
            });
            bars.count() / 2
        }
        AgentStatus::Unknown => 0,
    }
}

#[test]
fn a_point_is_seen_where_the_stage_draws_it() {
    let fleet = Fleet::new(vec![Creature {
        endpoint: "local".into(),
        pane: "p0".into(),
        status: AgentStatus::Working,
    }]);
    let census = census(&fleet);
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
