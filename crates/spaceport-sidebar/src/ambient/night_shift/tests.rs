//! What every Night Shift frame promises whatever study is drawn on it: a
//! panel with no area draws nothing, the floor comes first, a gap too short for
//! a figure — or a fleet with no agent in it — keeps only that, and nothing a
//! study adds leaves the gap, reaches past the ambient ceiling or carries a
//! shape that cannot be painted.

use super::*;
use crate::ambient::draw::{Draw, Part};
use crate::ambient::fleet::{Creature, Fleet};
use crate::ambient::{FLOOR, LOOP};
use spaceport_client::protocol::AgentStatus;

mod contract;
mod fleet;
mod ornaments;
mod peaks;
mod spans;
mod watch;

/// The panels the handoff checks every study in: the sidebar at its own width,
/// a little wider, short and wide, tall and narrow, and large.
const SIZES: [(f32, f32); 5] = [
    (232., 640.),
    (240., 640.),
    (320., 420.),
    (160., 900.),
    (400., 1200.),
];

/// The occupied bands each size is tried with: none, one pinned block at the
/// top, two blocks with a gap between them, and the whole panel.
fn occupancies(h: f32) -> [Vec<(f32, f32)>; 4] {
    let mid = (0.48 * h).round();
    [
        Vec::new(),
        vec![(0., 155.)],
        vec![(0., 126.), (mid, mid + 126.)],
        vec![(0., h)],
    ]
}

/// Every study this family has ported, in the handoff's order.
fn studies() -> impl Iterator<Item = usize> {
    (0..PROGRAMS.len()).filter(|i| PROGRAMS[*i].is_some())
}

/// The three watch designs the Night Shift's rework brought over from the fleet
/// designs — Dunnage, Muster and Brood — by the config key and the handoff's
/// index.
const WATCH: [(&str, usize); 3] = [("dunnage", 3), ("muster", 5), ("brood", 6)];

/// The studies rebuilt in 3D: each answers to a budget of its own rather than to
/// the handoff's counts, and draws every agent's mark through the one the family
/// shares.
const REBUILT: [usize; 9] = [0, 1, 2, 3, 4, 5, 6, 7, 8];

/// The statuses a census lays its marks in, in its own order: what a fleet of
/// one status is built from.
const STATES: [AgentStatus; 5] = [
    AgentStatus::Blocked,
    AgentStatus::Working,
    AgentStatus::Idle,
    AgentStatus::Done,
    AgentStatus::Unknown,
];

/// One agent per status, in the order given: what a scene may read about an
/// agent, and nothing else about it.
fn fleet_of(statuses: &[AgentStatus]) -> Fleet {
    Fleet::new(
        statuses
            .iter()
            .enumerate()
            .map(|(index, status)| Creature {
                endpoint: "local".into(),
                pane: format!("p{index}").into(),
                status: *status,
            })
            .collect(),
    )
}

/// The handoff's sample fleet of `n` agents: every status in turn, so a study
/// drawn from it carries all five marks.
fn mixed(n: usize) -> Fleet {
    fleet_of(
        &(0..n)
            .map(|j| STATES[(3 * j + 1) % STATES.len()])
            .collect::<Vec<_>>(),
    )
}

/// A fleet of `n` agents, every one in `status`.
fn uniform(n: usize, status: AgentStatus) -> Fleet {
    fleet_of(&vec![status; n])
}

/// Every study, at every size the handoff checks, in every occupancy, with the
/// handoff's thirteen-agent sample fleet.
fn cases() -> impl Iterator<Item = (usize, f32, f32, Vec<(f32, f32)>, Fleet)> {
    SIZES.into_iter().flat_map(|(w, h)| {
        occupancies(h)
            .into_iter()
            .flat_map(move |bands| studies().map(move |i| (i, w, h, bands.clone(), mixed(13))))
    })
}

/// Everything a frame promises, for study `i` in a `w` by `h` panel over
/// `bands`, `seconds` into the loop, drawn for `fleet`: the floor first, the
/// floor alone when the gap is too short, and every mark one a study may paint.
fn check(i: usize, w: f32, h: f32, bands: &[(f32, f32)], seconds: f32, fleet: &Fleet) {
    let drawn = frame(i, w, h, seconds, bands, fleet);
    let at = format!("{i} {w}x{h} {bands:?} at {seconds}");
    let floor = Draw::Quad {
        x: 0.,
        y: 0.,
        w,
        h,
        ink: Ink::Primary,
        alpha: FLOOR,
        part: Part::Floor,
    };
    assert_eq!(drawn.draws.first(), Some(&floor), "{at}");
    if !drawn.stage.animate || fleet.agents().is_empty() {
        assert_eq!(drawn.draws.len(), 1, "{at}");
        return;
    }
    // Every study in the family draws its figure from the fleet, so an
    // animating frame always holds more than the floor.
    assert!(drawn.draws.len() > 1, "{at}");
    for draw in drawn.draws.iter().skip(1) {
        let (alpha, points) = match draw {
            Draw::Quad {
                x,
                y,
                w: qw,
                h: qh,
                alpha,
                ..
            } => {
                let inside = *x >= 0. && *x + *qw <= w + 1e-3;
                let tall = *y >= drawn.stage.top - 1e-3 && *y + *qh <= drawn.stage.bottom + 1e-3;
                assert!(inside && tall, "{at}: {draw:?}");
                assert!(*qw > 0. && *qh > 0., "{at}: {draw:?}");
                (*alpha, None)
            }
            Draw::Path {
                points,
                width,
                alpha,
                ..
            } => {
                assert!(*width >= 0. && points.len() >= 2, "{at}: {draw:?}");
                (*alpha, Some(points))
            }
        };
        assert!(
            alpha > 0. && alpha <= crate::ambient::MAX_ALPHA,
            "{at}: {draw:?}"
        );
        for (x, y) in points.into_iter().flatten() {
            assert!(x.is_finite() && y.is_finite(), "{at}: {draw:?}");
        }
    }
}
