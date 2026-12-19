//! Wayfinder: a survey globe turns beneath three arcing routes, and tracking
//! points pass over the illuminated coastlines.
//!
//! The globe is projected rather than drawn flat: latitude and longitude are
//! turned by the loop's phase and tipped by the review control, so a tilted
//! globe brings its far pole and the route crossings into view. Only the near
//! face carries its tracking points, which is what makes the figure read as
//! solid.

use super::super::{
    draw::{G, Ink, Part, Sweep, polar},
    stage::{TAU, hash, ramp, sample},
};
use core::f32::consts::PI;

/// The sphere's radius in local pixels: the routes are plotted on it, and the
/// latitude and longitude lines across it.
const RADIUS: f32 = 80.;
/// The latitude lines, either side of the equator.
const PARALLELS: i32 = 4;
/// The longitude lines from one pole to the other.
const MERIDIANS: usize = 9;
/// The tracking field's rows and columns: one sample each, lit where the
/// surface's own interference is high enough.
const SAMPLES: usize = 34;
const COLUMNS: usize = 64;
/// The ticks round the outer bezel, every eleventh of them long and muted.
const BEZEL: usize = 88;
/// The rings the globe's own outline is drawn as, each wider and fainter than
/// the last so its limb glows rather than cuts.
const OUTLINE: usize = 3;

pub(super) fn plot(g: &mut G) {
    let globe = Globe {
        q: g.q,
        tilt: 0.44 * g.q.sin() + g.m * 0.94 + 0.3,
    };
    outline(g);
    latlines(g, &globe);
    meridians(g, &globe);
    grid(g, &globe);
    routes(g, &globe);
    g.part(Part::Plate, bezel);
    g.part(Part::Plate, |g| {
        g.corners((0., 0.), (194., 211.), 11., 0.48, Ink::Primary);
    });
}

/// The globe's outline, so the sphere reads as a body rather than a net of
/// lines.
fn outline(g: &mut G) {
    for n in 0..OUTLINE {
        let r = RADIUS + 3. * n as f32;
        let a = 0.59 - 0.18 * n as f32;
        g.arc((0., 0.), r, Sweep::ring(), a, 1.08, Ink::Primary);
    }
}

/// The globe as this frame turns it: the loop's phase about its vertical axis
/// and the control's tilt about its horizontal one.
struct Globe {
    q: f32,
    tilt: f32,
}

impl Globe {
    /// The point at longitude `along` and latitude `across` on a sphere `r`
    /// across, as the panel's `(x, y)` and a depth: a positive depth is the
    /// face turned toward the reader.
    fn at(&self, along: f32, across: f32, r: f32) -> [f32; 3] {
        let turn = along + self.q;
        let (across_sin, across_cos) = across.sin_cos();
        let x = r * across_cos * turn.sin();
        let y = r * across_sin;
        let z = r * across_cos * turn.cos();
        let (tilt_sin, tilt_cos) = self.tilt.sin_cos();
        [x, y * tilt_cos - z * tilt_sin, z * tilt_cos + y * tilt_sin]
    }

    /// The globe's screen position at longitude `along` and latitude `across`.
    fn flat(&self, along: f32, across: f32, r: f32) -> (f32, f32) {
        let [x, y, _] = self.at(along, across, r);
        (x, y)
    }
}

/// The latitude lines the globe turns across: each a ring at one latitude, so
/// they bunch toward the poles as the tilt brings them into view.
fn latlines(g: &mut G, globe: &Globe) {
    for j in -PARALLELS..=PARALLELS {
        let across = j as f32 * 0.32;
        let line = sample(60, |f, _| globe.flat(TAU * f, across, RADIUS));
        g.path(&line, 0.19, 0.76, Ink::Primary);
    }
}

/// The longitude lines from pole to pole, which the turn swings round the
/// globe and the tilt carries across it.
fn meridians(g: &mut G, globe: &Globe) {
    for n in 0..MERIDIANS {
        let along = PI * n as f32 / MERIDIANS as f32;
        let line = sample(60, |f, _| globe.flat(along, TAU * f, RADIUS));
        g.path(&line, 0.18, 0.78, Ink::Primary);
    }
}

/// The tracking points: an interference field sampled over the whole sphere,
/// lit where its value is high and on the face turned to the reader, so the
/// scattered lights read as coastlines passing under the routes.
fn grid(g: &mut G, globe: &Globe) {
    for row in 0..SAMPLES {
        for col in 0..COLUMNS {
            let along = TAU * (col as f32 + 0.5 * (row % 2) as f32) / COLUMNS as f32;
            let across = PI * ((row as f32 + 0.5) / SAMPLES as f32 - 0.5);
            let value = (4. * along + 2. * (4. * across).sin()).sin()
                + (5. * across + (7. * along).sin()).cos()
                + (3. * across + 3. * along).sin()
                + hash(col as i32, row as i32) * 0.8;
            let [x, y, depth] = globe.at(along, across, RADIUS);
            if value <= 0.92 || depth <= 0. {
                continue;
            }
            let a = ramp(0., 16., depth) * (0.29 + 0.23 * hash(col as i32, row as i32));
            g.dot((x, y), 1.2 + value * 0.49, a, Ink::Primary);
        }
    }
}

/// The three survey routes, each in the muted ink so it reads over the grid,
/// with the tracking point that rides it at the loop's own place along the arc.
fn routes(g: &mut G, globe: &Globe) {
    for j in 0..3 {
        let route = |f: f32| {
            globe.flat(
                j as f32 * 1.93 + f * 2.8,
                -0.82 + (j % 2) as f32 * 0.46 + f * 1.27,
                RADIUS + (PI * f).sin() * (20. - j as f32 * 4.),
            )
        };
        let arc = sample(42, |f, _| route(f));
        g.path(&arc, 0.46, 1.18, Ink::Muted);
        let at = route(0.5 + 0.5 * (globe.q + j as f32 * 2.).sin());
        g.light(at, 8., 0.56, Ink::Muted);
        g.arc(at, 4., Sweep::ring(), 0.53, 1., Ink::Muted);
    }
}

/// The ticks round the bezel, every eleventh of them long and in the muted
/// ink: the scale the globe turns inside.
fn bezel(g: &mut G) {
    for n in 0..BEZEL {
        let angle = n as f32 * TAU / BEZEL as f32;
        let major = n % 11 == 0;
        let tip = if major { 101. } else { 95. };
        let c = if major { Ink::Muted } else { Ink::Primary };
        g.path(
            &[polar(0., 0., 92., angle), polar(0., 0., tip, angle)],
            if major { 0.56 } else { 0.29 },
            0.93,
            c,
        );
    }
}

#[cfg(test)]
mod tests;
