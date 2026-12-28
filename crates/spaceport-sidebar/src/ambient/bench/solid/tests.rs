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
fn marks(drawn: &Frame, status: AgentStatus) -> usize {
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
        // Its dot, which is brighter than anything in the glow round it.
        AgentStatus::Unknown => drawn
            .draws
            .iter()
            .filter(|draw| matches!(draw, Draw::Quad { ink: found, alpha, .. } if *found == ink && *alpha > 0.5))
            .count(),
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

/// A fleet of `each` agents in every state, in the census's order.
fn watch(each: usize) -> Fleet {
    let agents = STATES.iter().flat_map(|&status| vec![status; each]);
    Fleet::new(
        agents
            .enumerate()
            .map(|(n, status)| Creature {
                endpoint: "local".into(),
                pane: format!("p{n}").into(),
                status,
            })
            .collect(),
    )
}

/// The states whose marks can be told from everything else a frame draws.
const STATES: [AgentStatus; 5] = [
    AgentStatus::Blocked,
    AgentStatus::Working,
    AgentStatus::Idle,
    AgentStatus::Done,
    AgentStatus::Unknown,
];

/// Holds study `i` to what every rebuilt fleet study promises: one mark for each
/// counted agent, in that agent's ink and shape, in the gap for the whole loop.
/// `draw` makes the study's frame from a panel, the loop's second, the occupied
/// bands and a fleet.
pub(in crate::ambient) fn every_agent_shows(
    i: usize,
    draw: impl Fn((f32, f32), f32, &[(f32, f32)], &Fleet) -> Frame,
) {
    for (panel, bands) in [
        ((232., 720.), vec![(0., 236.)]),
        ((232., 480.), vec![(0., 270.)]),
        ((380., 720.), vec![(0., 236.)]),
        ((900., 312.), Vec::new()),
    ] {
        for each in [1, 3, 8] {
            let fleet = watch(each);
            for step in 0..24 {
                let seconds = step as f32 / 2.;
                let drawn = draw(panel, seconds, &bands, &fleet);
                for status in STATES {
                    assert_eq!(
                        marks(&drawn, status),
                        each,
                        "{i} in {panel:?} at {seconds}: {status:?}"
                    );
                }
            }
        }
    }
}
