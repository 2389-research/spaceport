//! Shoal: a school of glass rays in a dark water column, one ray for each agent
//! the fleet lists.
//!
//! A ray turns by banking its two articulated fins, so opposite banks reveal
//! different lengths of the near and far membrane. Working rays beat both fins
//! and trail light; a blocked ray folds its wings and carries two bars; a
//! finished one trails a diamond. The formation changes depth and spacing with
//! the water column it is given.

use super::super::draw::{G, Ink};
use super::super::stage::{self, TAU, sample};
use super::bench::Bench;
use super::support::{SIDES, count, ink, mark, peak, tinted_fill, tinted_path};

/// The most rays a column lays out across, and the most columns it lays out
/// down: a full fleet fills a square of marks rather than one long ribbon.
const WIDE: f32 = 22.;

/// The currents a column shows before the rays hide them.
const CURRENTS: usize = 11;

/// The motes of silt in the water, before the count grows with the column.
const MOTES: f32 = 280.;

pub(super) fn plot(b: &Bench, g: &mut G) {
    let (x_max, y_max) = (b.x, b.y);
    let n = b.c.slots().len();
    let cols = count(
        (n as f32 * x_max / y_max).sqrt() + 0.65,
        1.,
        WIDE.min(n as f32),
    );
    let rows = (n as f32 / cols).ceil();
    let dx = (2. * x_max - 22.) / cols;
    let dy = (2. * y_max - 20.) / rows;
    currents(b, g, x_max, y_max);
    motes(b, g, x_max, y_max);
    for j in 0..n {
        ray(b, g, (j, n), (cols, rows), (dx, dy));
    }
}

/// The current lines the school swims in: eleven flows, a third of them in the
/// muted ink, that thicken as the fleet takes up work.
fn currents(b: &Bench, g: &mut G, x_max: f32, y_max: f32) {
    for j in 0..CURRENTS {
        let j = j as f32;
        let flow = sample(46, |t, _| {
            (
                x_max * (2. * t - 1.),
                y_max
                    * (0.65 * (t * 4.4 + j * 0.21).sin() + 0.075 * (t * 17. + b.q).sin() - 0.24
                        + j * 0.047),
            )
        });
        let ink = if !(j as usize).is_multiple_of(3) {
            Ink::Primary
        } else {
            Ink::Muted
        };
        b.path(g, &flow, 0.058 + 0.16 * b.load, 0.73, ink);
    }
}

/// The silt in the water: fixed motes drifting on the loop, each with its own
/// phase, so the column reads as water rather than as a grid.
fn motes(b: &Bench, g: &mut G, x_max: f32, y_max: f32) {
    // The handoff walks this count as a fraction of a mote, so the last one it
    // starts is the one that turns it over: the loop runs to the ceiling.
    let count = (58. + y_max * 0.4 + x_max * 0.3).min(MOTES).ceil() as usize;
    for m in 0..count {
        let m = m as i32;
        let y = (2. * stage::hash(m, 8) - 1.) * y_max;
        let x = (stage::hash(m, 4) * 2. - 1.) * x_max;
        b.dot(
            g,
            (
                x + (b.q + m as f32).sin() * 6.,
                y + (2. * b.q + m as f32).cos() * b.load * 6.,
            ),
            1.3 + 0.8 * b.load,
            0.12 + 0.21 * peak(f64::from(b.q) + f64::from(m)),
            Ink::Muted,
        );
    }
}

/// One ray: its tail, its two banked wings, the membrane over its body, and the
/// mark its own agent's status is drawn as.
fn ray(
    b: &Bench,
    g: &mut G,
    (j, n): (usize, usize),
    (cols, rows): (f32, f32),
    (dx, dy): (f32, f32),
) {
    let row = (j as f32 / cols).floor();
    let col = j as f32 % cols;
    let k = b.c.slots().get(j).copied();
    let working = k == Some(spaceport_client::protocol::AgentStatus::Working);
    let blocked = k == Some(spaceport_client::protocol::AgentStatus::Blocked);
    let x = dx * (col - (cols.min(n as f32 - row * cols) - 1.) * 0.5);
    let y = dy * (row - (rows - 1.) * 0.5);
    let u = stage::hash(j as i32, 3) * TAU;
    let r = (dx * 0.54).min(dy * 0.48).min(74.) * (0.57 + 0.47 * stage::hash(j as i32, 26));
    let heading =
        -0.64 + 0.55 * (b.q + y * 0.017).sin() + 0.26 * u.cos() + 0.37 * (x * 0.027 + b.q).cos();
    let cx = x + dx * (0.14 * (row * 1.7 + b.q).sin() + 0.085 * u.cos());
    let cy = y + dy
        * (0.19 * (col * 1.46 + row * 0.7 + b.q).sin()
            + 0.09 * u.sin()
            + 0.087 * b.sway(j as f32, 2));
    let (sin, cos) = heading.sin_cos();
    let pt = |a: f32, b: f32| (cx + r * (a * cos - b * sin), cy + r * (b * cos + a * sin));
    let flap = if working {
        0.37 * (3. * b.q + u).sin() + 0.24 * (5. * b.q + u).sin()
    } else {
        0.14 * (b.q + u).sin()
    };
    let tail = sample(9, |t, _| {
        pt(
            -0.19 - 1.15 * t,
            0.25 * (t * 5. + u + b.q).sin() * (t * t) * (0.38 + b.load),
        )
    });
    tinted_path(b, g, &tail, 0.46, 0.95, k);
    for s in SIDES {
        let wing = if blocked { 0.43 } else { 0.85 } + s * flap * 0.58;
        let fin = [
            pt(0.82, 0.),
            pt(0.47, s * 0.24),
            pt(0.03, s * wing * 0.8),
            pt(-0.58 - flap * 0.27, s * wing),
            pt(-0.27, s * 0.44),
            pt(-0.54, s * 0.15),
            pt(-0.11, 0.),
        ];
        tinted_fill(b, g, &fin, if s < 0. { 0.18 } else { 0.105 }, k);
        b.path(g, &fin, 0.33, 1.85, Ink::Primary);
        tinted_path(b, g, &fin, 0.54, 1., k);
        for m in 1..=3 {
            let f = m as f32 / 4.;
            tinted_path(
                b,
                g,
                &[
                    pt(0.49 - f * 0.48, s * 0.19 * f),
                    pt(-0.1 - f * 0.39, s * wing * (0.78 + 0.2 * f)),
                ],
                0.27,
                0.7,
                k,
            );
        }
        tinted_path(
            b,
            g,
            &[pt(0.35, 0.), pt(-0.49, s * wing * 0.9)],
            0.34,
            0.82,
            k,
        );
        if working {
            b.line(g, pt(0.12, 0.), pt(-0.25, s * 0.48), 0.36, 0.88, Ink::Muted);
        }
    }
    let body = [
        pt(0.55, 0.),
        pt(0.05, -0.24),
        pt(-0.32, 0.),
        pt(0.05, 0.24),
        pt(0.55, 0.),
    ];
    b.path(g, &body, 0.46, 0.83, Ink::Primary);
    if let Some(status) = k {
        mark(b, g, (cx, cy), 5f32.min(r * 0.21), status, 1.);
    }
    b.dot(g, pt(0.59, 0.), 2.2, 0.6, Ink::Primary);
    if working {
        if let Some(status) = k {
            b.light(g, tail[9], 3.5, 0.47, ink(status));
        }
        b.path(g, &tail, 0.45 * b.load, 1.15, Ink::Muted);
    }
}
