//! How a Night Shift figure stands in three dimensions: the ground it is built
//! up from, the walls a mark is fixed to, the one mark a counted agent is drawn
//! as, and the lots a roomy gap divides the fleet between.
//!
//! A figure is laid out on a deck, whose X runs right, Y toward the viewer and
//! Z up. The camera looks down on it by the deck's own tilt, so a study says how
//! high it is seen from once and every solid on the deck agrees.

use super::super::{
    draw::Ink,
    space::{Cover, Finish, Pose, Space, V3, add, round, scale, unit},
    stage::{TAU, ramp},
};
use super::{
    bench::Bench,
    support::{SIDES, Slice, count, ink, slice},
};
use core::{f32::consts::PI, ops::Range};
use spaceport_client::protocol::AgentStatus;

/// A deck seen from `tilt` radians above its own level and turned by `yaw`
/// about its upright, its middle at the stage's point `at`.
pub(super) fn deck(at: V3, tilt: f32, yaw: f32) -> Pose {
    Pose::FRONT
        .moved(at)
        .turned([1., 0., 0.], PI / 2. - tilt)
        .turned([0., 0., 1.], yaw)
}

/// The upright plane through the deck's point `at` that looks along the deck's
/// near side turned by `angle`: a wall's own X runs along it, its Y down and its
/// Z out, so a mark laid on it stands the right way up.
pub(super) fn wall(deck: &Pose, at: V3, angle: f32) -> Pose {
    deck.moved(at)
        .turned([0., 0., 1.], angle)
        .turned([1., 0., 0.], -PI / 2.)
}

/// The two walls of a block a turned deck shows, as covers: `at` is the block's
/// middle and `half` its size along the deck's axes.
pub(super) fn walls(deck: &Pose, at: V3, half: V3) -> [Cover; 2] {
    let side = if deck.aim([1., 0., 0.])[2] > 0. {
        1.
    } else {
        -1.
    };
    let near = add(at, [0., half[1], 0.]);
    let flank = add(at, [side * half[0], 0., 0.]);
    [
        Cover::Panel {
            pose: wall(deck, near, 0.),
            half: (half[0], half[2]),
        },
        Cover::Panel {
            pose: wall(deck, flank, -side * PI / 2.),
            half: (half[1], half[2]),
        },
    ]
}

/// A ring `r` round `pose`'s axis in one stroke: a ripple or a hoop small enough
/// to sit at one depth.
pub(super) fn hoop(
    space: &mut Space,
    pose: &Pose,
    (r, z): (f32, f32),
    a: f32,
    width: f32,
    ink: Ink,
) {
    const STEPS: usize = 14;
    let ring: [V3; STEPS + 1] =
        core::array::from_fn(|n| pose.place(round(r, TAU * n as f32 / STEPS as f32, z)));
    space.line(&ring, a, width, ink);
}

/// The mark one counted agent is drawn as, `r` across on `pose`'s own plane: a
/// pair of bars for blocked, a chevron for working, a dash for idle, a diamond
/// for done and a square for unknown.
///
/// Each is drawn twice, a keyline in the figure's own ink and the status ink over
/// it, so the five stay apart in a theme of one ink. A blocked mark stands in
/// a glow of its own as well, which is what finds it first in a crowd.
pub(super) fn token(space: &mut Space, pose: &Pose, r: f32, status: AgentStatus, a: f32) {
    space.agent(pose.place([0.; 3]), r, status);
    let tint = ink(status);
    let at = |x: f32, y: f32| pose.place([r * x, r * y, 0.6]);
    let mut stroke = |points: &[V3], width: f32| {
        space.line(points, 0.44 * a, width + 1.8, Ink::Primary);
        space.line(points, 0.6 * a, width, tint);
    };
    match status {
        AgentStatus::Blocked => {
            for s in SIDES {
                stroke(&[at(0.43 * s, -1.), at(0.43 * s, 1.)], 0.42 * r);
            }
            for (reach, share) in [(2.4, 0.08), (1.7, 0.12)] {
                let ring: [V3; 12] = core::array::from_fn(|n| {
                    let (sin, cos) = (TAU * n as f32 / 12.).sin_cos();
                    at(reach * cos, reach * sin)
                });
                space.face(&ring, [0., 0., 1.], 2. * share * a, tint);
            }
        }
        AgentStatus::Working => stroke(&[at(-0.55, -1.), at(0.6, 0.), at(-0.55, 1.)], 0.4 * r),
        AgentStatus::Idle => stroke(&[at(-1., 0.), at(1., 0.)], 0.42 * r),
        AgentStatus::Done => stroke(
            &[
                at(0., -1.),
                at(1., 0.),
                at(0., 1.),
                at(-1., 0.),
                at(0., -1.),
            ],
            0.33 * r,
        ),
        AgentStatus::Unknown => {
            space.dot(at(0., 0.), 1.3 * r + 1.9, 0.57 * a, Ink::Primary);
            space.dot(at(0., 0.), 1.3 * r, 0.57 * a, tint);
        }
    }
}

/// A solid's finish in one of the figure's own inks.
pub(super) fn finish(ink: Ink, face: f32, edge: f32, width: f32) -> Finish {
    Finish {
        ink,
        face,
        edge,
        width,
    }
}

/// How far a beat that rises from `from` to `up` and falls from `down` to `to`
/// has got at `t`, in 0..1: the shape most of the family's stories are timed by.
pub(super) fn hold(t: f32, (from, up): (f32, f32), (down, to): (f32, f32)) -> f32 {
    ramp(from, up, t) * (1. - ramp(down, to, t))
}

/// A plate cut to `outline` on `pose`'s own plane and `z` thick, the nearer face
/// last: a hull, a deck or a cog. `outline` runs once round a convex shape.
pub(super) fn prism(
    space: &mut Space,
    pose: &Pose,
    outline: &[(f32, f32)],
    z: (f32, f32),
    finish: Finish,
) {
    let n = outline.len().max(1);
    let middle = outline.iter().fold((0., 0.), |sum, p| {
        (sum.0 + p.0 / n as f32, sum.1 + p.1 / n as f32)
    });
    for (height, side) in [(z.0, -1.), (z.1, 1.)] {
        let plate: Vec<V3> = outline
            .iter()
            .map(|&(x, y)| pose.place([x, y, height]))
            .collect();
        space.plate(&plate, scale(pose.facing(), side), finish);
    }
    for (i, &(x, y)) in outline.iter().enumerate() {
        let (u, v) = outline[(i + 1) % n];
        let out = [v - y, x - u, 0.];
        let away =
            (x + u) / 2. * out[0] + (y + v) / 2. * out[1] - middle.0 * out[0] - middle.1 * out[1];
        let normal = unit(scale(out, if away < 0. { -1. } else { 1. }));
        let side = [[x, y, z.0], [u, v, z.0], [u, v, z.1], [x, y, z.1]].map(|p| pose.place(p));
        space.plate(&side, pose.aim(normal), finish);
    }
}

/// One share of the gap and of the fleet: where a figure's middle sits on the
/// bench, half the room it has, and the marks it carries.
pub(super) struct Lot {
    pub(super) i: usize,
    pub(super) at: (f32, f32),
    pub(super) half: (f32, f32),
    pub(super) c: Slice,
}

/// The lots a figure composed for `size` divides the bench into, `most` at most:
/// a taller or a wider gap earns another whole figure at a threshold rather than
/// stretching the ones it has.
pub(super) fn lots(b: &Bench, size: (f32, f32), most: f32) -> Vec<Lot> {
    let across = count(2. * b.x / size.0 + 0.42, 1., most);
    let down = count(
        2. * b.y / size.1 + 0.42,
        1.,
        (most / across).floor().max(1.),
    );
    let half = (b.x / across, b.y / down);
    let n = (across * down) as usize;
    (0..n)
        .map(|i| {
            let (row, column) = (i / across as usize, i % across as usize);
            Lot {
                i,
                at: (
                    (2. * column as f32 + 1. - across) * half.0,
                    (2. * row as f32 + 1. - down) * half.1,
                ),
                half,
                c: slice(b.c, i, n),
            }
        })
        .collect()
}

/// The slots of `total` that the `n`th of `of` carriers holds: the census shared
/// out evenly and kept in its own order.
pub(super) fn share(total: usize, of: usize, n: usize) -> Range<usize> {
    (n * total).div_ceil(of)..((n + 1) * total).div_ceil(of)
}
