//! Flashover: two serrated conductors with filaments jumping between them.
//!
//! Each electrode is a bar with a row of teeth along it, drawn along whichever
//! axis of the gap is longer, so the machine turns as a unit. The filaments are
//! a locus of layered spatial frequencies whose envelope falls to nothing at the
//! metal, so no branch ever slides off a tooth; the harder the fleet works the
//! more forks there are and the thicker the core. A blockage pulls the jaws
//! together, and the stray sparks off the rail open through the reveal.
//!
//! The scale at the foot is the roster's own: one mark per counted agent,
//! blocked first, in the ink its row draws its dot in.

use super::{
    bench::{
        Bench, SIGN, Stock, TURN, count, dot, fill, glint, light, line, path, plate, ray, sample,
        seed, turn,
    },
    support::{Story, register, relay, story},
};
use crate::ambient::draw::{G, Ink};
use spaceport_client::protocol::AgentStatus;

/// The teeth a conductor is cut into, fewest and most, whatever the rail holds.
const TEETH: (usize, usize) = (14, 112);
/// The forks the filaments are drawn in, fewest and most.
const FORKS: (usize, usize) = (1, 8);
/// The branches each fork throws off, and the sparks the reveal scatters.
const BRANCHES: usize = 5;
const SPARKS: usize = 23;

pub(super) fn plot(g: &mut G, bench: Bench) {
    let q = turn(g);
    let story = story(g, bench);
    let load = bench.load();
    let stock = Stock::of(bench);
    let Stock { wide, .. } = stock;
    // A blocked fleet pulls the jaws together: the rail closes in on the axis.
    let rail = wide
        * if bench.count(AgentStatus::Blocked) > 0 {
            0.66
        } else {
            0.78
        };
    electrodes(g, bench, stock, rail);
    filaments(g, bench, stock, rail, story, load, q);
    register(g, bench);
}

/// The two electrodes: a bar each, its guide rails, and the teeth cut along it.
/// The plates are banded, every fourth tooth taking the muted ink.
fn electrodes(g: &mut G, bench: Bench, stock: Stock, rail: f64) {
    let Stock { len, .. } = stock;
    let teeth = count(2. * len / 14., TEETH.0, TEETH.1);
    let step = 2. * len / teeth as f64;
    for side in SIGN {
        bar(
            g,
            bench,
            [
                stock.at(side * rail, -len),
                stock.at(side * (rail + 10.), -len),
                stock.at(side * (rail + 10.), len),
                stock.at(side * rail, len),
            ],
            0.14,
        );
        for k in [-1., 0., 10., 14.] {
            line(
                g,
                bench,
                stock.at(side * (rail + k), -len),
                stock.at(side * (rail + k), len),
                if k != 0. { 0.34 } else { 0.6 },
                1.3,
                Ink::Primary,
            );
        }
        for i in 0..teeth {
            let t = -len + (i as f64 + 0.5) * step;
            let ink = if i % 4 == 0 { Ink::Muted } else { Ink::Primary };
            plate(
                g,
                bench,
                &[
                    stock.at(side * rail, t - step * 0.43),
                    stock.at(side * (rail - 10.), t - 2.),
                    stock.at(side * (rail - 10.), t + 2.),
                    stock.at(side * rail, t + step * 0.43),
                ],
                0.19,
                0.48,
                ink,
                1.22,
            );
            dot(
                g,
                bench,
                stock.at(side * (rail + 6.), t),
                3.2,
                0.51,
                Ink::Muted,
            );
        }
    }
}

/// The area four points enclose: the electrode's own body, and the plate each
/// tooth is cut with.
fn bar(g: &mut G, bench: Bench, corners: [(f64, f64); 4], f: f64) {
    fill(g, bench, &corners, f, Ink::Primary);
}

/// The filaments bridging the gap: a fork for every stretch of the rails, and
/// the stray sparks the reveal throws off them.
fn filaments(g: &mut G, bench: Bench, stock: Stock, rail: f64, story: Story, load: f64, q: f64) {
    let Stock { len, .. } = stock;
    let forks = count(len / 88. + 0.5, FORKS.0, FORKS.1);
    for j in 0..forks {
        let fork = Fork {
            z: relay(story, j, forks),
            a: q + j as f64 * 2.73,
            middle: ((j as f64 + 0.5) * 2. / forks as f64 - 1.) * len,
            span: len / forks as f64,
        };
        // The fork's middle sways along the rails as the fleet takes up work.
        let fork = Fork {
            middle: fork.middle + fork.span * 0.38 * bench.sway(q, j as f64, 3),
            ..fork
        };
        for lane in -2..=2 {
            filament(g, bench, stock, rail, load, Filament { fork, lane });
        }
        if story.e > 0. {
            sparks(g, bench, stock, rail, story.e, q, fork);
        }
    }
}

/// One fork of the arc: the reveal it opens on, its own angle in the loop, where
/// its middle sits along the rails and how much of them it spans.
#[derive(Clone, Copy)]
struct Fork {
    z: f64,
    a: f64,
    middle: f64,
    span: f64,
}

/// One filament of a fork: the fork it hangs in, and its own offset in the fan
/// of five.
#[derive(Clone, Copy)]
struct Filament {
    fork: Fork,
    lane: i32,
}

/// One filament: a locus whose envelope vanishes at both teeth, so the ends
/// cannot slide off the metal however the loop turns, its branches, the lamps
/// where it meets the rails, and the glint a bright core carries.
fn filament(g: &mut G, bench: Bench, stock: Stock, rail: f64, load: f64, drawn: Filament) {
    let Filament { fork, lane } = drawn;
    let Fork {
        z, a, middle, span, ..
    } = fork;
    let core = lane == 0;
    let ink = if lane % 2 != 0 {
        Ink::Primary
    } else {
        Ink::Muted
    };
    let lane = f64::from(lane);
    let pi = std::f64::consts::PI;
    let locus = |t: f64| {
        let d = (pi * t).sin();
        let u = TURN * t;
        stock.at(
            (2. * t - 1.) * (rail - 9.),
            middle
                + span
                    * (lane * 0.22 * (1. - 0.78 * z)
                        + d * (0.18 * (2. * u - a + lane).sin()
                            + 0.086 * (7. * u + 3. * a + lane).cos()
                            + 0.05 * (16. * u - 6. * a + lane).sin()
                            + 0.021 * (25. * u + 9. * a).sin())),
        )
    };
    let bright = if core {
        0.44 + 0.15 * z
    } else {
        0.11 + 0.24 * load + 0.19 * z
    };
    let spine = sample(57, |t, _| locus(t));
    ray(
        g,
        bench,
        &spine,
        bright,
        if core { 1.9 + z * 2. } else { 0.95 },
        ink,
    );
    if core || lane.abs() <= load * 3. + z {
        for branch in 0..BRANCHES {
            let t = 0.14 + 0.15 * branch as f64;
            let lean = if branch % 2 == 0 { -1. } else { 1. };
            let fork = sample(14, |v, _| {
                let (x, y) = locus(t + v * 0.17);
                let (dx, dy) = stock.at(
                    0.,
                    lean * span * v * (0.18 + z * 0.28 + 0.07 * (29. * v + a * 4.).sin()),
                );
                (x + dx, y + dy)
            });
            path(g, bench, &fork, bright * 0.93, 1.18, Ink::Primary);
        }
    }
    for t in [0., 1.] {
        light(g, bench, locus(t), 4. + z * 7., bright, Ink::Muted);
    }
    if core {
        glint(
            g,
            bench,
            locus(0.5 + 0.32 * (a * 3.).sin()),
            6. + 19. * z,
            0.87,
            Ink::Muted,
        );
    }
}

/// The stray sparks the reveal throws off the rail, scattered about the fork's
/// own middle by the fixed hash rather than by the fleet.
fn sparks(g: &mut G, bench: Bench, stock: Stock, rail: f64, e: f64, q: f64, fork: Fork) {
    let Fork { middle, span, .. } = fork;
    for i in 0..SPARKS {
        let v = seed(i as i32, 2);
        let t = seed(i as i32, 9) * TURN + q;
        line(
            g,
            bench,
            stock.at(t.cos() * rail * v, middle + span * 0.86 * v * t.sin()),
            stock.at(
                t.cos() * rail * (v + 0.067),
                middle + span * 0.86 * (v + 0.067) * t.sin(),
            ),
            e * 0.58,
            1.65,
            Ink::Primary,
        );
    }
}

#[cfg(test)]
mod tests;
