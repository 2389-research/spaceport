//! Keel: a height field rolled about a point just above its middle, with a fixed
//! horizon over it and a dial round the roll, and the approach lights racing out
//! of the notch on the reveal.
//!
//! The ladder up the middle stays plumb while the terrain banks: every profile is
//! carried through one rotation, so a taller gap leans the field a little and a
//! wide one lies it down. The fleet's own work turns that roll on its faster
//! harmonic, a blocked agent lowers a pair of fence posts either side of the
//! gorge, and the reveal opens the notch and sends its flights of approach lights
//! down the pass. A gap taller than it is wide earns the rim's own markers out in
//! the margins as well, and a taller one a larger dial.
//!
//! The scale along the foot is the roster's own: one mark per counted agent,
//! blocked first, in the ink its row draws its dot in.

use super::{
    bench::{
        Arc, Bench, SIGN, TURN, arc, count, dust, glint, line, path, plate, polar, ramp, ray,
        sample, ticks, turn,
    },
    support::story,
};
use crate::ambient::draw::{G, Ink};
use spaceport_client::protocol::AgentStatus;

/// The flights of approach lights the reveal sends down the pass.
const FLIGHTS: usize = 4;
/// The rim's markers, out in each margin of a gap taller than it is wide.
const RIM: usize = 18;

/// The profiles the field is cut into down the gap: `core.js`'s `n`, which is the
/// height's own count — a taller gap opens a longer approach.
fn profiles(bench: Bench) -> usize {
    count(bench.down() / 6., 20, 86)
}

/// The points each profile is sampled at across the gap: `core.js`'s `nx`, which
/// is the width's own count — a wider gap extends the rim.
fn samples(bench: Bench) -> usize {
    count(bench.across() * 0.35, 42, 120)
}

pub(super) fn plot(g: &mut G, bench: Bench) {
    let story = story(g, bench);
    let (across, down) = (bench.across(), bench.down());
    let q = turn(g);
    let roll = Roll::of(bench, q);
    let field = Field::of(bench, roll, q, story.e);
    dust(g, bench, count(across * down / 330., 40, 166), 7);
    contours(g, bench, field);
    dial(g, bench, roll);
    for side in SIGN {
        shoulder(g, bench, side, field);
        flights(g, bench, side, field, story.u);
    }
    scale(g, bench);
}

/// The field's roll about the axis above the middle: the angle, and the two
/// numbers it turns a local point with.
#[derive(Clone, Copy)]
struct Roll {
    /// The angle the field is turned through.
    theta: f64,
    cos: f64,
    sin: f64,
    /// Where the field's own middle sits below the gap's.
    level: f64,
}

impl Roll {
    /// The roll of the field at the loop's angle `q`: the fleet's own sway, a slow
    /// turn and a fixed lean, held to what the gap's own shape admits so a shallow
    /// panel does not lay the field flat. `core.js`'s `theta`.
    fn of(bench: Bench, q: f64) -> Self {
        let (across, down) = (bench.across(), bench.down());
        let theta = (0.38 * bench.sway(q, 0.6, 2) + 0.11 * q.sin() + 0.09)
            * 1f64.min(1.38 * across / down).min(1.5 * down / across);
        Self {
            theta,
            cos: theta.cos(),
            sin: theta.sin(),
            level: -0.12 * down,
        }
    }

    /// A local field point as the rolled frame has it: the whole figure is turned
    /// about the axis above the middle rather than drawn flat and leaned.
    fn to(self, x: f64, y: f64) -> (f64, f64) {
        (
            self.cos * x - self.sin * y,
            self.sin * x + self.cos * y + self.level,
        )
    }
}

/// The height field one frame draws: the roll it is carried through, and the
/// valley the fleet's own work deepens.
#[derive(Clone, Copy)]
struct Field {
    roll: Roll,
    /// The loop's angle.
    q: f64,
    /// How open the reveal is, in 0..1.
    e: f64,
    /// How far the field reaches across and down the gap, in local units.
    wide: f64,
    high: f64,
}

impl Field {
    /// The field the frame draws in the bench's gap, carried through `roll` at the
    /// loop's angle `q` with the reveal `e` open.
    fn of(bench: Bench, roll: Roll, q: f64, e: f64) -> Self {
        Self {
            roll,
            q,
            e,
            wide: 1.16 * bench.across(),
            high: bench.down() * 1.39,
        }
    }

    /// One profile of the field at `t` back from the near edge, sampled at `u`
    /// across it: a valley the fleet's own work deepens, with the two sides of the
    /// notch bent apart as it does. `core.js`'s `ground`.
    fn at(self, u: f64, t: f64) -> (f64, f64) {
        let x = (u * 2. - 1.) * self.wide;
        let v = x / self.wide;
        let bend = 0.13 * (t * 5. - self.q).sin() + 0.05 * (t * 10. + 2. * self.q).sin();
        let side = ramp(0.035, 0.61, (v - bend).abs());
        let rock = 0.54
            + 0.25 * (12. * v + t * 4.).sin()
            + 0.13 * (32. * v - t * 5.).cos()
            + 0.08 * (83. * v + 3. * t).cos();
        let y = t * t * (0.83 + 0.17 * side) - (0.17 + 0.32 * self.e) * side * rock
            + 0.06 * (8. * v - 4. * t).cos();
        self.roll.to(x, self.high * y)
    }
}

/// The field itself: one contour per profile, the far ones fainter and thinner
/// than the near ones and drifting down the pass on the loop, and the contour
/// lines the field is read off, which hold still as it rolls.
fn contours(g: &mut G, bench: Bench, field: Field) {
    let profiles = profiles(bench);
    let samples = samples(bench);
    for i in 0..profiles {
        let t = (i as f64 + (field.q / TURN * 3.).rem_euclid(1.)) / profiles as f64;
        let drawn = sample(samples, |u, _| field.at(u, t));
        let a = ramp(0., 0.055, t) * (1. - ramp(0.92, 1., t));
        path(
            g,
            bench,
            &drawn,
            (0.22 + 0.28 * t) * a,
            1. + t * 0.5,
            Ink::Muted,
        );
    }
    for i in 0..=16 {
        path(
            g,
            bench,
            &sample(20, |t, _| field.at(i as f64 / 16., t)),
            0.17,
            0.88,
            Ink::Muted,
        );
    }
}

/// The flight reference, level whatever the field does, and the dial round it with
/// the needle the roll itself carries.
fn dial(g: &mut G, bench: Bench, roll: Roll) {
    let across = bench.across();
    ray(
        g,
        bench,
        &[roll.to(-across, 0.), roll.to(across, 0.)],
        0.55,
        1.4,
        Ink::Primary,
    );
    let radius = 92f64.min(bench.down() * 0.72);
    arc(
        g,
        bench,
        Arc::ring((0., 0.), radius).sweep(-2.56, 1.98),
        0.46,
        1.25,
        Ink::Primary,
    );
    for i in -10..=10 {
        let angle = -std::f64::consts::FRAC_PI_2 + i as f64 * 0.098;
        let (short, a) = if i % 5 != 0 { (4., 0.37) } else { (10., 0.6) };
        line(
            g,
            bench,
            polar((0., 0.), radius, angle),
            polar((0., 0.), radius - short, angle),
            a,
            1.36,
            Ink::Primary,
        );
    }
    let needle = [-0.072, 0., 0.072]
        .iter()
        .enumerate()
        .map(|(i, &v)| {
            let reach = radius + if i == 1 { -12. } else { 2. };
            polar(
                (0., 0.),
                reach,
                -std::f64::consts::FRAC_PI_2 + roll.theta + v,
            )
        })
        .collect::<Vec<_>>();
    plate(g, bench, &needle, 0.21, 0.56, Ink::Muted, 1.22);
}

/// One shoulder of the pass: the mast with its rungs, the rim's markers down the
/// margin of a gap taller than it is wide, and the fence posts a blocked job
/// lowers either side of the gorge.
fn shoulder(g: &mut G, bench: Bench, side: f64, field: Field) {
    let (across, down) = (bench.across(), bench.down());
    ray(
        g,
        bench,
        &[
            (side * 49., 0.),
            (side * 14., 0.),
            (side * 7., 8.),
            (0., 0.),
        ],
        0.6,
        2.8,
        Ink::Primary,
    );
    let rungs = count(down / 18., 5, 26) as i32;
    for j in -rungs..=rungs {
        if j == 0 {
            continue;
        }
        let y = f64::from(j) * 16.;
        let reach = if j % 3 != 0 { 11. } else { 20. };
        path(
            g,
            bench,
            &[(side * 6., y), (side * reach, y), (side * reach, y + 2.6)],
            0.5,
            1.1,
            Ink::Primary,
        );
    }
    if down > across * 1.64 {
        rim(g, bench, side, field);
    }
    if bench.count(AgentStatus::Blocked) > 0 {
        path(
            g,
            bench,
            &[(side * 67., -36.), (side * 67., 16.), (side * 58., 25.)],
            0.56,
            2.2,
            Ink::Blocked,
        );
    }
}

/// The rim's markers down one margin of a gap taller than it is wide, and the
/// lateral run that carries them home.
fn rim(g: &mut G, bench: Bench, side: f64, field: Field) {
    let across = bench.across();
    let far = bench.down() * 0.69;
    for j in 0..RIM {
        let v = j as f64 / RIM as f64;
        let x = across * (0.41 + 0.49 * v);
        let drop = if j % 4 != 0 { 7. } else { 17. };
        line(
            g,
            bench,
            (side * x, -far),
            (side * x, -far - drop),
            0.36,
            1.48,
            Ink::Muted,
        );
        line(
            g,
            bench,
            (side * x, -far + 6.),
            (
                side * x,
                -far + 7. + (19. + 18. * bench.sway(field.q, v * 3., 2)) * v,
            ),
            0.4,
            2.35,
            Ink::Primary,
        );
    }
    path(
        g,
        bench,
        &[
            (side * across * 0.88, -far + 36.),
            (side * across * 0.88, -far + 54.),
            (side * across * 0.59, -far + 68.),
            (side * across * 0.59, -far + 85.),
        ],
        0.43,
        1.48,
        Ink::Muted,
    );
}

/// The approach lights, out of the notch and down the pass, each flight a ray
/// with a glint at its tip.
fn flights(g: &mut G, bench: Bench, side: f64, field: Field, u: f64) {
    let (across, down) = (bench.across(), bench.down());
    for flight in 0..FLIGHTS {
        let t = (flight as f64 + u) / FLIGHTS as f64;
        let r = 0.15 + 0.83 * t * t;
        let x = r * across * 0.88 * side;
        let y = r * r * down * 0.89;
        let a = field.e * (1. - ramp(0.91, 1., t));
        let tip = field.roll.to(x * 0.64, y - r * down * 0.61);
        ray(
            g,
            bench,
            &[
                field.roll.to(x, y),
                field.roll.to(x, y - r * down * 0.51),
                tip,
            ],
            a * 0.57,
            1.5 + r * 2.,
            Ink::Primary,
        );
        glint(g, bench, tip, 3. + 10. * r, a, Ink::Muted);
    }
}

/// The scale along the foot: one mark per counted agent, across the gap.
///
/// The marks are sized by the marks this frame lays out rather than by the whole
/// roster, so a room past the census's forty draws the scale the fortieth agent's
/// room draws. The handoff's fixtures stop at forty, so the two readings are one
/// frame there.
fn scale(g: &mut G, bench: Bench) {
    let (across, down) = (bench.across(), bench.down());
    let r = 3f64.min(across / bench.mark_count().max(1) as f64 * 0.82);
    ticks(g, bench, bench.marks(), r, |_, _, t, _| {
        ((t * 2. - 1.) * (across - 8.), down - 9.)
    });
}

#[cfg(test)]
mod tests;
