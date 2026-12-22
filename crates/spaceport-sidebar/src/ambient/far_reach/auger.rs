//! Auger: a cutter sinking through exposed rock, its flutes turning faster and
//! loosening chips as the fleet works.
//!
//! The rock is a stack of seams either side of the shaft, each reaching from its
//! own wall to the bore, and the shaft is one helix per pitch with only the part
//! above the stop collar exposed: a turn draws as it emerges and not before. The
//! collar's guard lights in the blocked ink while a job is held, and the fleet's
//! marks stand down the bore either side of it.

use crate::ambient::bench::{
    Bench, SIGN, TURN, count, dot, fill, light, line, path, plate, rect, sample, seed, ticks, turn,
    under,
};
use crate::ambient::draw::{G, Ink, Part};
use spaceport_client::protocol::AgentStatus;

/// The rock seams each wall is cut into, fewest and most.
const SEAMS: [usize; 2] = [9, 52];
/// The teeth the stop collar is hatched with, either side of its middle.
const TEETH: i32 = 3;
/// The chips the flutes throw, either side of the bore.
const CHIPS: i32 = 21;
/// The points a turn of the helix is cut into.
const HELIX: usize = 19;
/// The caps each turn of the helix carries across its surface.
const CAPS: usize = 8;
/// The shortest pitch a shaft is drawn at, in local units.
const PITCH: f64 = 24.;

pub(super) fn plot(g: &mut G, bench: Bench) {
    let (down, q) = (bench.down(), turn(g));
    // Where the cutting head has reached: the collar's own place, riding the
    // bore's slow phase as the cutter works deeper.
    let bore = Bore {
        across: bench.across(),
        down,
        top: -down + 23.,
        stop: down * (0.39 + 0.28 * bench.sway(q, 0.2, 1)),
        q,
        load: bench.load(),
    };
    let blocked = bench.marks().count(AgentStatus::Blocked) > 0;
    rock(g, bench, bore);
    shaft(g, bench, bore);
    collar(g, bench, bore, blocked);
    ticks(g, bench, bench.marks(), 3.45, |_, _, t, j| {
        (
            if j % 2 != 0 { 1. } else { -1. } * 48.,
            bore.down * (1.72 * t - 0.81),
        )
    });
    light(g, bench, (0., bore.stop + 36.), 7., 0.6, Ink::Muted);
}

/// The bore as the cutter has sunk it: the gap's extents, the top of the shaft
/// and the collar it has reached, and the loop's angle and load the drive turns
/// on.
#[derive(Clone, Copy)]
struct Bore {
    across: f64,
    down: f64,
    top: f64,
    stop: f64,
    q: f64,
    load: f64,
}

impl Bore {
    /// The phase the whole shaft's helix is spun by, on the drive the fleet
    /// spins up: one surge a turn, twice each loop.
    fn spin(self) -> f64 {
        self.load * 1.22 * (2. * self.q).sin()
    }
}

/// The rock the cutter is sinking through: the seams either side of the bore,
/// the guide rails down them, and the chips the flutes have loosened.
fn rock(g: &mut G, bench: Bench, bore: Bore) {
    let (top, stop) = (bore.top, bore.stop);
    let rows = count(bore.down / 15., SEAMS[0], SEAMS[1]);
    for s in SIGN {
        for j in 0..rows {
            let edge = sample(16, |t, _| {
                (
                    s * (39. + (bore.across - 39.) * t),
                    bore.down * (-0.7 + 1.72 * j as f64 / rows as f64)
                        + 7. * (t * 7. + j as f64 * 0.32 + s).sin()
                        + 6. * seed(j as i32, (t * 16.).round() as i32),
                )
            });
            path(
                g,
                bench,
                &edge,
                if j % 3 != 0 { 0.27 } else { 0.5 },
                if j % 3 != 0 { 0.85 } else { 1.55 },
                if j % 4 != 0 { Ink::Primary } else { Ink::Muted },
            );
            // Every third seam carries a band of its own rock under it.
            if j % 3 == 1 {
                let mut band = edge.clone();
                band.extend(edge.iter().rev().map(|&(x, y)| (x, y + 6.)));
                fill(g, bench, &band, 0.12, Ink::Muted);
            }
        }
        g.part(Part::Plate, |g| {
            path(
                g,
                bench,
                &[(s * 31., top), (s * 31., stop), (s * 13., stop + 27.)],
                0.54,
                1.7,
                Ink::Primary,
            );
        });
        for j in 0..CHIPS {
            dot(
                g,
                bench,
                (
                    s * (36. + seed(j, s as i32) * 18.),
                    stop + 10. + 15. * (j as f64 + bore.q * 3.).sin(),
                ),
                2.5,
                0.49 * bore.load,
                Ink::Muted,
            );
        }
    }
}

/// The shaft: one turn of the helix per pitch, and only the part of a turn
/// above the collar exposed.
fn shaft(g: &mut G, bench: Bench, bore: Bore) {
    let (top, stop, spin) = (bore.top, bore.stop, bore.spin());
    let pitch = PITCH.max((1.67 * bore.down - 23.) / 80.);
    for j in 0..under((stop - top) / pitch) {
        let z = top + pitch * j as f64;
        let fraction = 1f64.min((stop - z) / pitch);
        let w = (fraction * 5.).clamp(0., 1.);
        let at = |t: f64, dy: f64| {
            let a = TURN * t;
            (24. * (a + bore.q + spin).sin(), z + pitch * t + dy)
        };
        let exposed = sample(HELIX, |t, _| at(t * fraction, 0.));
        path(g, bench, &exposed, 0.39 * w, 1.1, Ink::Primary);
        let mut surface = exposed.clone();
        surface.extend(sample(HELIX, |t, _| at((1. - t) * fraction, 5.)));
        fill(g, bench, &surface, 0.15 * w, Ink::Muted);
        for k in 0..CAPS {
            let t = k as f64 / CAPS as f64;
            let facing = (TURN * t + bore.q + spin).cos();
            line(
                g,
                bench,
                at(t, 0.),
                at(t, 5.),
                0.51 * facing.clamp(0., 1.) * ((fraction - t) * 10.).clamp(0., 1.),
                1.38,
                Ink::Muted,
            );
        }
    }
}

/// The stop collar above the bit, its teeth, and the guard that lights in the
/// blocked ink while a job is held.
fn collar(g: &mut G, bench: Bench, bore: Bore, blocked: bool) {
    let (top, stop) = (bore.top, bore.stop);
    plate(
        g,
        bench,
        &[
            (-34., stop),
            (34., stop),
            (18., stop + 27.),
            (0., stop + 37.),
            (-18., stop + 27.),
        ],
        0.18,
        0.6,
        Ink::Muted,
        1.22,
    );
    g.part(Part::Hud, |g| {
        for i in -TEETH..=TEETH {
            line(
                g,
                bench,
                (i as f64 * 9., stop + 3.),
                (i as f64 * 4., stop + 25.),
                0.46,
                1.56,
                Ink::Primary,
            );
        }
    });
    let ink = if blocked { Ink::Blocked } else { Ink::Primary };
    rect(g, bench, (-58., top - 8.), (116., 16.), 0.19, ink);
    path(
        g,
        bench,
        &[
            (-58., top + 6.),
            (-58., top - 8.),
            (58., top - 8.),
            (58., top + 6.),
        ],
        0.57,
        1.5,
        ink,
    );
}

#[cfg(test)]
mod tests;
