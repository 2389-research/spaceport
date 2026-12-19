//! Transfer: two reservoirs deformed under one tide, with a stream piped out of
//! the middle of the pair into the receiving tank.
//!
//! Each reservoir is a family of shells, drawn about its own centre in a frame
//! that turns with the loop, and each shell is stretched toward the saddle
//! between the two by a narrow cosine power, so the pair deforms as one body
//! rather than two circles passing. A stream of nested spirals carries the fuel
//! across, and the beads on it move faster the harder the fleet is working.
//!
//! A blocked agent closes one of the feeder gates. The valve marks round the
//! middle are the roster's own: one per counted agent, blocked first, in the ink
//! its row draws its dot in, divided between the reservoirs.

use super::{
    bench::{
        Bench, SIGN, Stock, TURN, dot, fill, glint, light, line, path, polar, sample, ticks, turn,
    },
    support::{Bay, Story, modules, relay, story},
};
use crate::ambient::draw::{G, Ink};
use spaceport_client::protocol::AgentStatus;

/// The shells each reservoir is drawn with, from its rim in.
const SHELLS: usize = 7;
/// The lines each reservoir is lathed with.
const LATHES: usize = 8;
/// The rings a reservoir's shell is braced with.
const BRACES: usize = 3;
/// The spirals the receiving stream is drawn as, either side of the axis.
const STREAMS: i32 = 4;
/// The beads carried along the stream.
const BEADS: usize = 24;
/// The modules the tanker's bays are drawn at, and how many fit at most.
const PITCH: f64 = 223.;
const BAYS: usize = 8;
/// The pipes run in from either side of the pair, along the machine's length.
const PIPES: usize = 3;
/// Where the valve marks stand round the pair, and how large each one is.
const VALVE: f64 = 100.;
const VALVE_MARK: f64 = 3.12;
/// How far out the reservoirs' saddles meet, and how far apart their centres are.
const LOBE: f64 = 49.;

pub(super) fn plot(g: &mut G, bench: Bench) {
    let q = turn(g);
    let load = bench.load();
    let story = story(g, bench);
    let stock = Stock::of(bench);
    let Stock { len, wide, .. } = stock;
    // The pipes that feed the pair, three either side, winding along its length.
    for side in SIGN {
        for i in 0..PIPES {
            let pipe = sample(45, |t, _| {
                stock.at(
                    side * (0.81 * wide - i as f64 * 3. + 4. * (t * 11.).cos()),
                    len * (t * 2. - 1.),
                )
            });
            path(g, bench, &pipe, 0.23, 1.12, Ink::Primary);
        }
    }
    modules(g, bench, PITCH, BAYS, |g, h, b| {
        pair(g, h, b, q, load, story);
    });
}

/// One pair of reservoirs: the two bodies, the stream between them, the beads
/// it carries and the valve marks the pair's share of the census is drawn on.
fn pair(g: &mut G, h: Bench, b: &Bay<'_>, q: f64, load: f64, story: Story) {
    let z = relay(story, b.i, b.n);
    let a = b.i as f64 * 1.8 + q;
    // The frame the pair is turned in: one whole pitch of the loop's own sway,
    // so every reservoir sits at its own angle to the tide.
    let rot = 0.69 + 0.87 * b.i as f64 + 0.58 * a.sin() * (0.42 + load);
    let (cos, sin) = (rot.cos(), rot.sin());
    let pose = |x: f64, y: f64| (x * cos - y * sin, x * sin + y * cos);
    for side in SIGN {
        let r = if side > 0. { 34. } else { 40. } + side * 5. * h.sway(q, 1., 2);
        reservoir(g, h, side, r, z, a, &pose);
    }
    jet(g, h, q, load, z, &pose);
    // A blocked agent closes a feeder gate on either side of the saddle.
    if b.c.count(AgentStatus::Blocked) > 0 {
        for side in SIGN {
            line(
                g,
                h,
                pose(4. * side, -12.),
                pose(4. * side, 12.),
                0.56,
                2.3,
                Ink::Blocked,
            );
        }
    }
    glint(g, h, pose(0., 0.), 5. + z * 16., 0.94, Ink::Primary);
    ticks(g, h, b.c, VALVE_MARK, |_, _, t, _| {
        polar((0., 0.), VALVE, t * TURN)
    });
}

/// One reservoir: its shells, the lines it is lathed with, the braces round it
/// and the lamp at its centre. `side` is -1 or 1 for the two bodies.
fn reservoir(
    g: &mut G,
    h: Bench,
    side: f64,
    r: f64,
    z: f64,
    a: f64,
    pose: &impl Fn(f64, f64) -> (f64, f64),
) {
    let ink = if side > 0. { Ink::Muted } else { Ink::Primary };
    // One shell of the reservoir: a circle stretched toward the saddle by a ninth
    // power of a shifted cosine, so the far rim stays round.
    let shape = |u: f64, f: f64| {
        let d = r * f + (6. + z * (LOBE - r)) * ((1. + u.cos()) * 0.5).powi(9) * f;
        pose(side * (LOBE - d * u.cos()), d * u.sin() * 0.96)
    };
    for shell in 0..SHELLS {
        let f = 1. - shell as f64 * 0.13;
        let outline = sample(42, |t, _| shape(t * TURN, f));
        if shell == 0 {
            fill(g, h, &outline, 0.16, ink);
        }
        path(
            g,
            h,
            &outline,
            if shell > 0 { 0.28 } else { 0.6 },
            if shell > 0 { 1.17 } else { 2.1 },
            ink,
        );
    }
    // The lines the surface is lathed with, half of them leaning each way.
    for j in 0..LATHES {
        let x = (j as f64 * std::f64::consts::PI / 8.).sin();
        let lean = if j % 2 == 0 { 1. } else { -1. };
        let lathe = sample(23, |t, _| {
            pose(
                side * (LOBE + r * (t * std::f64::consts::PI).cos()),
                x * r * (t * std::f64::consts::PI).sin() * lean,
            )
        });
        path(g, h, &lathe, 0.22, 1.05, Ink::Primary);
    }
    // The braces round the shell, and the lamp at the reservoir's centre.
    for j in 0..BRACES {
        let start = a * (j as f64 + 1.) + side * j as f64 * 2.;
        let reach = r + 6. + j as f64 * 3.;
        let brace = sample(36, |t, _| {
            pose(
                side * LOBE + reach * (start + t * 4.).cos(),
                reach * (start + t * 4.).sin(),
            )
        });
        path(g, h, &brace, 0.41, 1.1, Ink::Muted);
    }
    light(g, h, pose(LOBE * side, 0.), 10., 0.6, Ink::Muted);
}

/// The stream out of the pair's middle: a spiral of falling radius, drawn once
/// per offset so the flow reads as a band, and the beads it carries.
fn jet(g: &mut G, h: Bench, q: f64, load: f64, z: f64, pose: &impl Fn(f64, f64) -> (f64, f64)) {
    let spiral = |t: f64, bias: f64| {
        let u = t * 5.46 + std::f64::consts::PI;
        let radius = 48. - 24. * t + bias * (t * std::f64::consts::PI).sin() * (0.35 + z * 0.65);
        pose(LOBE + u.cos() * radius, u.sin() * radius)
    };
    for i in -STREAMS..=STREAMS {
        let stream = sample(46, |t, _| spiral(t, f64::from(i) * 4.));
        let ink = if i < 0 { Ink::Primary } else { Ink::Muted };
        path(
            g,
            h,
            &stream,
            if i != 0 { 0.19 + 0.2 * z } else { 0.58 },
            if i != 0 { 1.18 } else { 2.6 },
            ink,
        );
    }
    for j in 0..BEADS {
        let t = (j as f64 / BEADS as f64 + q / TURN * if load > 0.4 { 3. } else { 1. }) % 1.;
        dot(
            g,
            h,
            spiral(t, (j % 3) as f64 * 7. - 7.),
            2.6 + z * 2.,
            0.57 * (t * std::f64::consts::PI).sin(),
            Ink::Primary,
        );
    }
}

#[cfg(test)]
mod tests;
