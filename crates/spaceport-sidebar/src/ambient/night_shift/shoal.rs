//! Shoal: a school of glass rays wheeling round a column of dark water, one ray
//! for each agent the fleet lists.
//!
//! The rays spiral about the column, so each passes in front of it and behind it
//! once a loop. Halfway through, something far larger goes by in the deep: the
//! school draws in, and a roll runs down it from ray to ray before it opens out
//! again. Working rays beat their wings faster and trail a wake, a blocked one
//! swims with its wings folded, and every ray carries its agent's mark on its
//! back.

use super::super::{
    draw::{G, Ink, Part},
    space::{Pose, Space, V3},
    stage::{TAU, fract, hash, ramp},
};
use super::{
    bench::Bench,
    stand::{Lot, deck, finish, lots, token},
    support::{SIDES, ink},
};
use core::f32::consts::PI;
use spaceport_client::protocol::AgentStatus;

/// The room one school is composed for, and the most a gap earns.
const LOT: (f32, f32) = (250., 560.);
const MOST: f32 = 3.;
/// The radius the school wheels at, and the share it draws in by when it is
/// startled.
const WHEEL: f32 = 74.;
const DRAWN_IN: f32 = 0.3;
/// The turn between one ray and the next down the school: the golden angle, so no
/// two are ever stacked.
const TWIST: f32 = 2.4;
/// When the roll starts at the top of the school, how much later it reaches the
/// foot, and how long one ray takes over it.
const ROLLS: f32 = 0.46;
const PASSES: f32 = 0.2;
const ROLL: f32 = 0.11;
/// Half a ray's span, in its own units, and the steps a wing is drawn in.
const SPAN: f32 = 23.;
const PANELS: usize = 4;

pub(super) fn plot(b: &Bench, g: &mut G) {
    for lot in lots(b, LOT, MOST) {
        let mut space = Space::behind(Vec::new());
        water(&mut space, g.t, &lot);
        leviathan(&mut space, g.t);
        school(&mut space, g.t, &lot);
        b.within(lot.at, 1.).show(g, space);
    }
}

/// How a ray holds itself: how fast it beats, how far, and how high it carries
/// its wings.
#[derive(Clone, Copy)]
struct Stroke {
    beats: f32,
    reach: f32,
    folded: f32,
}

impl Stroke {
    fn of(status: AgentStatus) -> Self {
        let (beats, reach, folded) = match status {
            AgentStatus::Blocked => (2., 0.08, 1.),
            AgentStatus::Working => (9., 0.42, 0.),
            AgentStatus::Idle => (4., 0.24, 0.),
            AgentStatus::Done => (3., 0.3, 0.),
            AgentStatus::Unknown => (3., 0.16, 0.),
        };
        Self {
            beats,
            reach,
            folded,
        }
    }
}

/// Every ray of the school, the blocked ones highest.
fn school(space: &mut Space, t: f32, lot: &Lot) {
    let n = lot.c.total();
    let size = ((464. * lot.half.1 / n.max(1) as f32).sqrt() / 52.).clamp(0.66, 2.1);
    for (j, &status) in lot.c.slots().iter().enumerate() {
        let down = (j as f32 + 0.5) / n as f32;
        let pose = swimmer(t, j, down, 0.9 * lot.half.1 - 42.);
        let stroke = Stroke::of(status);
        let beat = stroke.beats * TAU * t + 1.7 * j as f32;
        ray(space, &pose, size, (stroke, beat, PANELS), Some(status));
        if status == AgentStatus::Working {
            wake(space, &pose, size, fract(3. * t + hash(j as i32, 2)));
        }
        let back = Pose::FRONT.moved(pose.place([0., 0., 5. * size]));
        token(space, &back, (5. * size).clamp(4.2, 8.), status, 1.);
    }
}

/// Where ray `j`, `down` of the way to the foot of the school, is at `t`, and how
/// it is heading.
fn swimmer(t: f32, j: usize, down: f32, high: f32) -> Pose {
    let startled = ramp(0.36, 0.5, t) * (1. - ramp(0.68, 0.92, t));
    let angle = TWIST * j as f32 + TAU * t + 0.35 * (TAU * t).sin();
    let r = WHEEL * (1. - DRAWN_IN * startled) * (0.86 + 0.28 * hash(j as i32, 9));
    let level = high * (0.93 - 2. * down) + 6. * (2. * TAU * t + j as f32).sin();
    let from = ROLLS + PASSES * down;
    let roll = TAU * ramp(from, from + ROLL, t);
    // The wheel is seen from just above its level, and each ray from well above
    // its own, so its back and its mark are turned to the viewer all the way round.
    let at = deck([0., 0., 0.], 0.3, 0.).place([r * angle.cos(), r * angle.sin(), level]);
    deck(at, 0.95, 0.)
        .turned([0., 0., 1.], angle + PI / 2.)
        .turned([1., 0., 0.], roll - 0.24 - 0.2 * startled)
}

/// One ray, `size` times its own units: two wings that beat from the root out, a
/// ridged back between them, its horns and its tail. One with no status is drawn
/// in the figure's own ink.
fn ray(
    space: &mut Space,
    pose: &Pose,
    size: f32,
    (stroke, beat, panels): (Stroke, f32, usize),
    status: Option<AgentStatus>,
) {
    let skin = status.map_or(Ink::Primary, ink);
    let put = |p: V3| pose.place([p[0] * size, p[1] * size, p[2] * size]);
    for side in SIDES {
        // A wing's leading and trailing edge, `out` of the way to its tip.
        let edge = |out: f32| {
            let lag = beat - 1.5 * out;
            let bend = out.powf(1.5) * (stroke.reach * lag.sin() + 0.1);
            let lift = bend * (1. - stroke.folded) + 1.15 * out * stroke.folded;
            let y = side * (3. + (SPAN - 3.) * out * lift.cos());
            let z = (SPAN - 3.) * out * lift.sin() + 1.5;
            [
                put([12. - 16. * out.powf(1.4), y, z]),
                put([-10. + 5.5 * (PI * out).sin() + 4. * out, y, z]),
            ]
        };
        let edges: Vec<[V3; 2]> = (0..=panels)
            .map(|n| edge(n as f32 / panels as f32))
            .collect();
        for pair in edges.windows(2) {
            space.sheet(
                &[pair[0][0], pair[1][0], pair[1][1], pair[0][1]],
                0.34,
                skin,
            );
        }
        let [lead, trail] = [0, 1].map(|e| edges.iter().map(|pair| pair[e]).collect::<Vec<V3>>());
        space.line(&lead, 0.6, 1.5, Ink::Primary);
        space.line(&trail, 0.42, 1., Ink::Primary);
        for rib in edges.iter().skip(1).take(panels - 2) {
            space.line(rib, 0.24, 0.8, Ink::Primary);
        }
        let horn = [
            [12., 3. * side, 1.5],
            [16., 3.6 * side, 1.],
            [18., 2. * side, 0.],
        ];
        space.line(&horn.map(put), 0.52, 1.3, Ink::Primary);
        let flank = [
            put([13., 0., 2.4]),
            put([4., 4.4 * side, 2.]),
            put([-11., 0., 1.6]),
            put([0., 0., 5.]),
        ];
        space.sheet(&flank, 0.4, skin);
        let keel = [flank[0], flank[1], flank[2]];
        space.line(&keel, 0.4, 0.9, Ink::Primary);
    }
    let tail: [V3; 7] = core::array::from_fn(|n| {
        let back = n as f32 / 6.;
        let swing = 5. * back * (beat - 3. * back).sin();
        put([-11. - 25. * back, swing, 1.6 + 2. * back])
    });
    space.line(&tail, 0.5, 1.1, Ink::Primary);
}

/// The wake a working ray leaves off its wing tips.
fn wake(space: &mut Space, pose: &Pose, size: f32, gone: f32) {
    for side in SIDES {
        let at = |back: f32| pose.place([-(8. + back) * size, 0.82 * side * SPAN * size, 1.]);
        let start = 30. * gone;
        space.line(
            &[at(start), at(start + 11.)],
            0.5 * (1. - gone),
            1.1,
            Ink::Muted,
        );
    }
}

/// The huge ray that crosses in the deep, there for the middle of the loop only.
fn leviathan(space: &mut Space, t: f32) {
    let gone = (t - 0.3) / 0.44;
    if !(0. ..1.).contains(&gone) {
        return;
    }
    let pose = deck(
        [360. - 720. * gone, 50. - 70. * gone, -112.],
        1.12,
        PI - 0.12,
    )
    .turned([1., 0., 0.], 0.16 * (TAU * gone).sin());
    let stroke = Stroke {
        beats: 1.,
        reach: 0.4,
        folded: 0.,
    };
    space.part(Part::Atmosphere, |space| {
        ray(space, &pose, 5.6, (stroke, 2. * TAU * t, 9), None);
    });
}

/// The water the school hangs in: its bright surface overhead, the shafts of
/// light that come down through it, the column of bubbles they wheel about and
/// the silt.
fn water(space: &mut Space, t: f32, lot: &Lot) {
    let q = TAU * t;
    let high = lot.half.1;
    space.part(Part::Atmosphere, |space| {
        space.drape(
            (8, 4),
            |across, back| {
                let (x, z) = (300. * (across - 0.5), 130. - 270. * back);
                let swell = (0.04 * x + q).sin() + (0.05 * z - 2. * q).sin();
                [x, -high * 0.86 + 4. * swell, z]
            },
            finish(Ink::Primary, 0.12, 0.17, 0.8),
        );
        for shaft in 0..4 {
            let n = shaft as f32;
            let x = -80. + 52. * n + 12. * (q + n).sin();
            let z = -70. + 30. * (n % 2.);
            let lit = 0.15 + 0.1 * (q + 2. * n).sin();
            // Each shaft is lost a little more to the water at every step down.
            const STEPS: usize = 5;
            let across = |step: usize| {
                let down = step as f32 / STEPS as f32;
                let y = high * (1.7 * down - 0.86);
                [[x + 26. * down, y, z], [x + 13. + 60. * down, y, z]]
            };
            for step in 0..STEPS {
                let ([a, b], [c, d]) = (across(step), across(step + 1));
                let left = 1. - step as f32 / STEPS as f32;
                space.face(&[a, b, d, c], [-0.44, -0.6, 0.67], lit * left, Ink::Primary);
            }
        }
        for n in 0..34 {
            let rise = fract((1. + (n % 2) as f32) * t + hash(n, 21));
            let angle = 5. * rise + TAU * hash(n, 22);
            let r = 5. + 13. * hash(n, 23);
            let at = [r * angle.cos(), high * (1. - 1.86 * rise), r * angle.sin()];
            let a = 0.5 * ramp(0., 0.1, rise) * (1. - ramp(0.9, 1., rise));
            space.dot(at, 1.2 + 1.9 * hash(n, 24), a, Ink::Muted);
        }
        for n in 0..70 {
            let drift = 9. * (q + TAU * hash(n, 25)).sin();
            let at = [
                124. * (2. * hash(n, 26) - 1.) + drift,
                high * (2. * hash(n, 27) - 1.) + 0.5 * drift,
                90. * (2. * hash(n, 28) - 1.),
            ];
            space.dot(at, 1. + 0.8 * hash(n, 29), 0.3, Ink::Primary);
        }
    });
}

#[cfg(test)]
mod tests;
