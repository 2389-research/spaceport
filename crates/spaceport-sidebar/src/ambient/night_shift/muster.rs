//! Muster: a relay carrier seen from above, its forks read clockwise from the
//! crown, with one berth for each agent the fleet lists.
//!
//! Each outlined berth holding a symbol is occupied; a blocked watch lights the
//! hub, and the lamp at the end of every fork reads the fleet's load. Longer
//! decks open more piers along the carrier's spine, and the berths widen as the
//! occupancy each pier carries falls.

use super::super::draw::{self, G, Ink, Part};
use super::super::stage::TAU;
use super::bench::{Arc, Bench};
use super::support::{Bay, bays, closed, connectors, ink, mark, peak, polygon};
use spaceport_client::protocol::AgentStatus;
use std::f32::consts::PI;

/// The height one pier of the carrier is composed for, in bench units, and the
/// most piers a roomy gap opens along the spine.
const PITCH: f32 = 231.;
const PIERS: f32 = 9.;

/// The arms a pier carries over two piers of the spine, and under them.
const FIVE_ARMS: usize = 5;
const FOUR_ARMS: usize = 4;

/// The berths a pier lays out on each arm, over four piers and under them.
const WIDE_BERTHS: usize = 4;
const NARROW_BERTHS: usize = 2;

/// The steps a pier's crown ring and its arm's sweep are sampled in: the
/// handoff's own resolution, which is part of the geometry rather than the
/// painter's choice.
const RING: usize = 36;

pub(super) fn plot(b: &Bench, g: &mut G) {
    let piers = bays(b, PITCH, PIERS);
    let Some(first) = piers.first() else {
        return;
    };
    if piers.len() == 1 {
        watch(b, g);
        return;
    }
    connectors(b, g, &piers, 40f32.min(first.step * 0.16));
    for pier in &piers {
        carrier(b, g, pier, piers.len());
    }
}

/// One pier of the spine: the crown at its middle, the arms read clockwise from
/// it, the berths either side of each arm and the lamp at its end.
fn carrier(b: &Bench, g: &mut G, pier: &Bay, piers: usize) {
    let bench = b.within((pier.x, pier.y), ((pier.step - 14.) / 212.).min(1.));
    let arms = if piers == 2 { FIVE_ARMS } else { FOUR_ARMS };
    let per = if piers <= 4 {
        WIDE_BERTHS
    } else {
        NARROW_BERTHS
    };
    bench.arc(g, (0., 0.), 24., 0.37, 1.15, Ink::Primary, Arc::ring(RING));
    bench.arc(
        g,
        (0., 0.),
        18.,
        0.52,
        1.45,
        Ink::Muted,
        Arc::of(0.25, 4.5, RING),
    );
    bench.path(
        g,
        &polygon((0., 0.), 12., arms, -PI / 2.),
        0.45,
        1.2,
        Ink::Primary,
    );
    bench.light(
        g,
        (0., 0.),
        7.,
        0.58,
        if pier.c.blocked() > 0 {
            Ink::Blocked
        } else {
            Ink::Muted
        },
    );
    for number in 0..arms {
        arm(g, &Fork::new(&bench, pier, (number, arms, per)));
    }
}

/// One arm of a pier: the bearing it points at, the deck it stands on and the
/// berths either side of it.
struct Fork<'a> {
    /// The bench the pier's own berths are laid out on, inset into the gap.
    bench: &'a Bench<'a>,
    /// Which arm this is, and how many arms the pier carries.
    arm: usize,
    arms: usize,
    /// How many berths stand either side of the arm.
    per: usize,
    /// The pier the arm belongs to, and the marks it counts.
    pier: &'a Bay,
    /// The bearing the arm points at, in radians.
    theta: f32,
}

impl<'a> Fork<'a> {
    /// The `arm`th of `arms` arms of `pier`, carrying `per` berths either side.
    fn new(bench: &'a Bench<'a>, pier: &'a Bay, (arm, arms, per): (usize, usize, usize)) -> Self {
        let theta = TAU * arm as f32 / arms as f32 - PI * 0.5
            + if arms == FOUR_ARMS {
                PI / 4.
            } else {
                0.12 * if pier.i % 2 == 1 { 1. } else { -1. }
            };
        Self {
            bench,
            arm,
            arms,
            per,
            pier,
            theta,
        }
    }

    /// The bench point `r` along the arm and `z` across it, clockwise from the
    /// arm's own bearing.
    fn at(&self, r: f32, z: f32) -> (f32, f32) {
        let (sin, cos) = self.theta.sin_cos();
        (r * cos - z * sin, r * sin + z * cos)
    }
}

/// One arm: its two edges, the lights along it, the berths either side, the lamp
/// that travels out along it, and the frame over the top.
fn arm(g: &mut G, fork: &Fork) {
    let bench = fork.bench;
    bench.path(
        g,
        &[
            fork.at(26., -6.),
            fork.at(75., -4.),
            fork.at(87., 0.),
            fork.at(75., 4.),
            fork.at(26., 6.),
        ],
        0.42,
        1.18,
        Ink::Primary,
    );
    for j in 0..8 {
        bench.dot(
            g,
            fork.at(30. + j as f32 * 6., 0.),
            2.4,
            0.16 + 0.43
                * peak(j as f64 * 0.63 - 2. * f64::from(bench.q) - fork.pier.i as f64)
                * (0.2 + 0.8 * bench.load),
            Ink::Muted,
        );
    }
    for index in 0..fork.per {
        berth(g, fork, index);
    }
    bench.light(
        g,
        fork.at(
            29. + 44. * (0.5 + 0.5 * bench.sway((fork.pier.i + fork.arm) as f32, 3)),
            0.,
        ),
        4.,
        0.59 * bench.load,
        Ink::Muted,
    );
    g.part(Part::Hud, |g| {
        bench.arc(
            g,
            (0., 0.),
            94.,
            0.39,
            1.28,
            Ink::Muted,
            Arc::of(fork.theta - 0.48, 0.96, 18),
        );
        for j in -3..=3 {
            bench.dot(
                g,
                draw::polar(0., 0., 99., fork.theta + j as f32 * 0.09),
                if j == 0 { 3. } else { 1.7 },
                0.5,
                Ink::Primary,
            );
        }
    });
}

/// One berth of an arm: the outline a place aboard is drawn as, and the mark of
/// the agent the pier counts in it — or a stud where the place is empty.
fn berth(g: &mut G, fork: &Fork, index: usize) {
    let bench = fork.bench;
    let s = if index.is_multiple_of(2) { 1. } else { -1. };
    let r = if fork.per == WIDE_BERTHS {
        43. + 28. * (index / 2) as f32
    } else {
        56.
    };
    let w = if fork.per == WIDE_BERTHS { 11. } else { 19. };
    let status = fork.pier.c.get(index * fork.arms + fork.arm);
    let place = [
        fork.at(r - w, s * 9.),
        fork.at(r - w + 5., s * 28.),
        fork.at(r + w - 6., s * 35.),
        fork.at(r + w, s * 23.),
        fork.at(r + w, s * 10.),
    ];
    bench.line(
        g,
        fork.at(r, 5. * s),
        fork.at(r, 13. * s),
        0.5,
        1.,
        Ink::Primary,
    );
    bench.path(
        g,
        &closed(&place),
        if status.is_some() { 0.46 } else { 0.26 },
        1.25,
        Ink::Primary,
    );
    let Some(status) = status else {
        bench.dot(g, fork.at(r, s * 20.), 2., 0.27, Ink::Primary);
        return;
    };
    let tint = ink(status);
    bench.fill(g, &place, 0.16, tint);
    bench.path(g, &closed(&place), 0.6, 0.93, tint);
    mark(bench, g, fork.at(r, s * 20.), 6., status, 1.);
    bench.line(
        g,
        fork.at(r - w + 3., 12. * s),
        fork.at(r - w + 6., 24. * s),
        0.6,
        1.8,
        tint,
    );
}

/// The carrier as it is drawn when the gap holds one pier: five forks end on,
/// each with four berths to port and four to starboard, and the hub they meet
/// at. A roomy panel divides the fleet between the piers, so this is the shape a
/// cramped one keeps rather than a stretched carrier.
fn watch(b: &Bench, g: &mut G) {
    for j in 0..FIVE_ARMS {
        let angle = TAU * j as f32 / FIVE_ARMS as f32 - PI * 0.5;
        let (sin, cos) = angle.sin_cos();
        let loc = |x: f32, y: f32| (y * cos - x * sin, y * sin + x * cos);
        let hub = [
            loc(-6., 21.),
            loc(-12., 31.),
            loc(0., 89.),
            loc(12., 31.),
            loc(6., 21.),
        ];
        b.fill(g, &hub, 0.105, Ink::Primary);
        b.path(g, &hub, 0.42, 1.05, Ink::Primary);
        b.line(g, loc(0., 26.), loc(0., 87.), 0.54, 1.3, Ink::Primary);
        b.light(
            g,
            loc(0., 54. + 27. * b.sway(-(j as f32) * TAU / 5., 3)),
            4.,
            0.5,
            Ink::Muted,
        );
        for k in 0..8 {
            end_on(b, g, &loc, (j, k));
        }
        b.arc(
            g,
            (0., 0.),
            89.,
            0.45 * b.load,
            2.2,
            Ink::Muted,
            Arc::of(angle - 0.43, 0.86, 14),
        );
        b.light(
            g,
            draw::polar(0., 0., 89., angle + 0.39 * b.sway(j as f32, 3)),
            4.,
            0.59 * b.load,
            Ink::Muted,
        );
        g.part(Part::Hud, |g| {
            b.arc(
                g,
                (0., 0.),
                98.,
                0.47,
                1.25,
                Ink::Muted,
                Arc::of(angle - 0.48, 0.96, 17),
            );
            for i in -5..=5 {
                let t = angle + i as f32 * 0.081;
                b.line(
                    g,
                    draw::polar(0., 0., 94., t),
                    draw::polar(0., 0., if i == 0 { 88. } else { 92. }, t),
                    b.fine * 0.42,
                    1.,
                    Ink::Primary,
                );
            }
            let at = angle + PI / 5.;
            b.path(
                g,
                &[
                    draw::polar(0., 0., 63., at - 0.05),
                    draw::polar(0., 0., 72., at),
                    draw::polar(0., 0., 63., at + 0.05),
                ],
                0.49,
                1.2,
                Ink::Muted,
            );
        });
    }
    for i in 0..3 {
        b.path(
            g,
            &polygon(
                (0., 0.),
                7. + 6. * i as f32,
                FIVE_ARMS,
                -PI / 2. + b.sway(0., 2) * 0.2 * (i as f32 - 1.),
            ),
            0.56,
            1.4,
            if i % 2 == 1 { Ink::Primary } else { Ink::Muted },
        );
    }
    b.light(
        g,
        (0., 0.),
        7.,
        0.6,
        if b.c.count(AgentStatus::Blocked) > 0 {
            Ink::Blocked
        } else {
            Ink::Primary
        },
    );
}

/// One berth of a fork seen end on: a place `k` of the eight a fork counts, `j`
/// of five forks round the hub, laid out by `loc`.
fn end_on(b: &Bench, g: &mut G, loc: &impl Fn(f32, f32) -> (f32, f32), (fork, k): (usize, usize)) {
    let s = if k % 2 == 1 { 1. } else { -1. };
    let rank = k / 2;
    let y = 36. + 15. * rank as f32;
    let x = 16. + 4. * rank as f32;
    let status = b.c.slots().get(fork * 8 + k).copied();
    let outline = [
        loc(s * (x - 8.), y - 7.),
        loc(s * (x + 5.), y - 5.),
        loc(s * (x + 12.), y + 4.),
        loc(s * (x - 5.), y + 7.),
    ];
    b.line(
        g,
        loc(0., y - 7.),
        loc(s * (x - 5.), y),
        0.36,
        0.85,
        Ink::Primary,
    );
    let Some(status) = status else {
        b.dot(g, loc(s * x, y), 1.5, 0.28, Ink::Primary);
        b.path(g, &closed(&outline), 0.24, 0.87, Ink::Primary);
        return;
    };
    b.path(g, &closed(&outline), 0.41, 1.9, Ink::Primary);
    b.fill(g, &outline, 0.19, ink(status));
    mark(b, g, loc(s * x, y), 4.1, status, 1.);
    if status == AgentStatus::Working {
        b.light(
            g,
            loc(s * (x + 8.), y + 2.),
            4.,
            0.38 + 0.18 * (3. * b.q + rank as f32).cos(),
            ink(status),
        );
    }
    b.path(g, &closed(&outline), 0.59, 1.14, ink(status));
}
