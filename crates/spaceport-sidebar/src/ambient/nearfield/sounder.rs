//! Sounder: a fan of returns cast from a transducer, describing the ice
//! overhead, with the sounding cable run down the machine's long axis.
//!
//! One sweep casts the beam; a wide gap fills with further sweeps, each phased
//! from the last, so extra length buys adjacent soundings and pressure stations
//! rather than stretching a single fan. A noisy distance function supplies both
//! the ice boundary and the roots of the spires that grow off it, and every
//! return is a stem out of the transducer to the echo it found.
//!
//! Workers send out a second pulse, which the reveal opens. Blocked readings
//! leave a cut in the depth line. The scale along the sounding cable is the
//! roster's own, divided between the sweeps: one mark per counted agent, blocked
//! first, in the ink its row draws its dot in.

use super::{
    bench::{
        Arc, Bench, SIGN, Stock, arc, dot, fill, glint, light, line, path, ray, sample, seed,
        ticks, turn,
    },
    support::{Bay, Story, modules, relay, story},
};
use crate::ambient::draw::{G, Ink};
use spaceport_client::protocol::AgentStatus;

/// The sweeps a long gap earns, and how many fit at most.
const PITCH: f64 = 212.;
const SWEEPS: usize = 8;
/// The range arcs the beam is drawn with.
const RANGES: usize = 7;
/// The samples each echo is traced from.
const SAMPLES: usize = 62;
/// The returns the beam listens for.
const RETURNS: usize = 24;
/// The angle the fan is cast through, from the transducer at its foot.
const BEAM: f64 = 2.08;

pub(super) fn plot(g: &mut G, bench: Bench) {
    let q = turn(g);
    let load = bench.load();
    let story = story(g, bench);
    let stock = Stock::of(bench);
    let Stock { len, .. } = stock;
    // The sounding cable, run down the whole machine before the sweeps are laid.
    line(
        g,
        bench,
        stock.at(0., -len),
        stock.at(0., len),
        0.18,
        1.,
        Ink::Muted,
    );
    modules(g, bench, PITCH, SWEEPS, |g, h, b| {
        sweep(g, h, b, q, load, story);
    });
}

/// One sweep of the fan: the range arcs, the bearing scale round them, the ice
/// the beam found, the returns off it and the second pulse a working fleet
/// sends out.
fn sweep(g: &mut G, h: Bench, b: &Bay<'_>, q: f64, load: f64, story: Story) {
    let phase = q + b.i as f64 * 2.32;
    let aim = 0.96 * h.sway(q, b.i as f64 * 0.56, 2);
    let level = relay(story, b.i, b.n);
    // A bearing and a range measured from the transducer at the fan's foot.
    let echo = |a: f64, d: f64| (d * a.sin(), 70. - d * a.cos());
    // The ice: three harmonics and a per-sweep drift, so no two sweeps read the
    // same boundary.
    let depth = |a: f64| {
        98. + 16. * ((5. + (b.i % 3) as f64) * a - phase).sin()
            + 11. * (a * 11. + phase).cos()
            + 6. * (27. * a + phase * 2.).sin()
            + 9. * (b.i as f64 * 2.5).cos()
    };
    fan(g, h);
    ice(g, h, &depth, &echo);
    returns(g, h, level, &depth, &echo);
    for k in 0..(if load > 0.24 { 2 } else { 1 }) {
        let a = if k > 0 { -aim * 0.88 } else { aim };
        pulse(g, h, a, k > 0, &depth, &echo);
    }
    transducer(g, h);
    scale(g, h, b, &echo);
}

/// The range arcs and the bearing scale round the fan.
fn fan(g: &mut G, h: Bench) {
    for i in 1..=RANGES {
        arc(
            g,
            h,
            Arc::sector(
                (0., 70.),
                22. * i as f64,
                -std::f64::consts::FRAC_PI_2 - 1.04,
                BEAM,
                1.,
            )
            .steps(48),
            if i % 2 == 1 { 0.3 } else { 0.16 },
            1.05,
            Ink::Muted,
        );
    }
    // The bearing scale, every sixth bearing drawn long.
    for i in -24..=24 {
        let a = i as f64 / 24. * 1.04;
        let long = i % 6 != 0;
        line(
            g,
            h,
            echo_at(a, if long { 146. } else { 22. }),
            echo_at(a, 154.),
            if long { 0.4 } else { 0.25 },
            1.18,
            Ink::Primary,
        );
    }
}

/// A bearing and a range measured from the transducer at the fan's foot:
/// `core.js`'s own `r(a, d)`, which is the fan's whole coordinate system.
fn echo_at(a: f64, d: f64) -> (f64, f64) {
    (d * a.sin(), 70. - d * a.cos())
}

/// The ice boundary itself, its spires grown off the same distance function,
/// and the water under them.
fn ice(g: &mut G, h: Bench, depth: &impl Fn(f64) -> f64, echo: &impl Fn(f64, f64) -> (f64, f64)) {
    for i in 0..7 {
        let crest = sample(SAMPLES, |t, _| {
            let a = (t - 0.5) * BEAM;
            echo(a, depth(a) + i as f64 * 4.25)
        });
        path(
            g,
            h,
            &crest,
            if i > 0 { 0.34 } else { 0.59 },
            if i > 0 { 1. } else { 2.15 },
            if i > 0 { Ink::Primary } else { Ink::Muted },
        );
        if i == 0 {
            let mut area = crest.clone();
            area.extend(sample(32, |t, _| echo((0.5 - t) * BEAM, 151.)));
            fill(g, h, &area, 0.09, Ink::Primary);
        }
    }
}

/// The returns: one stem per bearing, its echo thrown out where the ice is.
fn returns(
    g: &mut G,
    h: Bench,
    level: f64,
    depth: &impl Fn(f64) -> f64,
    echo: &impl Fn(f64, f64) -> (f64, f64),
) {
    for i in 0..RETURNS {
        let a = (i as f64 - 11.5) * 0.083;
        let d = depth(a);
        let throw = level * (9. + 36. * seed(i as i32, 8));
        if level > 0.002 {
            let tip = echo(a, d + throw);
            line(g, h, echo(a, 28.), tip, 0.28 * level, 1., Ink::Muted);
            let found = [echo(a - 0.047, d), tip, echo(a + 0.047, d + 1.)];
            fill(g, h, &found, 0.22 * level, Ink::Muted);
            path(g, h, &found, 0.58 * level, 1.6, Ink::Muted);
            if i % 4 == 2 {
                glint(g, h, tip, 5.5, level, Ink::Primary);
            }
        }
    }
}

/// The second pulse a working fleet sends out, at its own bearing: a cone of
/// light out of the transducer and a lamp where the ice answers it.
fn pulse(
    g: &mut G,
    h: Bench,
    a: f64,
    second: bool,
    depth: &impl Fn(f64) -> f64,
    echo: &impl Fn(f64, f64) -> (f64, f64),
) {
    fill(
        g,
        h,
        &[echo(a, 1.), echo(a - 0.22, 153.), echo(a, 153.)],
        if second { 0.08 } else { 0.19 },
        Ink::Muted,
    );
    ray(
        g,
        h,
        &[echo(a, 6.), echo(a, 157.)],
        if second { 0.34 } else { 0.59 },
        1.8,
        Ink::Muted,
    );
    light(g, h, echo(a, depth(a)), 9., 0.6, Ink::Primary);
}

/// The transducer the whole fan is cast from.
fn transducer(g: &mut G, h: Bench) {
    arc(g, h, Arc::ring((0., 70.), 10.), 0.54, 2., Ink::Primary);
    arc(g, h, Arc::ring((0., 70.), 15.), 0.39, 1.3, Ink::Primary);
    dot(g, h, (0., 70.), 7., 0.59, Ink::Muted);
}

/// The sweep's scale and its blocked reading: one mark per agent the sweep's
/// share of the census lists, and a cut in the depth line where one is blocked.
fn scale(g: &mut G, h: Bench, b: &Bay<'_>, echo: &impl Fn(f64, f64) -> (f64, f64)) {
    ticks(
        g,
        h,
        b.c,
        (3.6f64).min(114. / b.c.len().max(1) as f64),
        |_, _, t, _| echo((t - 0.5) * 2.05, 139.),
    );
    if b.c.count(AgentStatus::Blocked) > 0 {
        for side in SIGN {
            line(
                g,
                h,
                echo(-0.36 + side * 0.027, 91.),
                echo(-0.36 + side * 0.027, 135.),
                0.6,
                2.,
                Ink::Blocked,
            );
        }
    }
}

#[cfg(test)]
mod tests;
