//! Vigil: a synthetic iris samples the field in narrow radial strips, and two
//! calipers measure the pupil as it contracts.
//!
//! The eye wanders with the loop and opens with the review control: the radial
//! fibers shorten as the pupil widens, and the calipers that bracket it spread
//! with it. The striations either side are the field the eye is sampling.

use super::super::{
    draw::{G, Ink, Part, Sweep, polar},
    stage::{TAU, hash, sample},
};
use core::f32::consts::PI;

/// The radial fibers of the iris, and the steps each one is drawn in.
const FIBERS: usize = 162;
const STEPS: usize = 12;
/// The strands the field either side of the eye is drawn in.
const STRANDS: usize = 8;
/// The serrations along each rail the strands meet.
const TEETH: i32 = 17;
/// The concentric rings round the pupil, and the petals that read them.
const RINGS: usize = 4;
const PETALS: usize = 5;

pub(super) fn plot(g: &mut G) {
    let q = g.q;
    let iris = Iris {
        x: 12. * q.sin(),
        y: 6. * (q * 2.).cos(),
        pupil: 18. + 8. * (q * 2.).sin() + 10. * g.m,
    };
    field(g, q);
    strips(g, iris);
    rings(g, iris);
    calipers(g, iris);
    petals(g, iris);
}

/// The eye as this frame sets it: the middle the loop wanders to, and the pupil
/// the control opens.
#[derive(Clone, Copy)]
struct Iris {
    x: f32,
    y: f32,
    pupil: f32,
}

/// The field either side of the eye: eight strands that swell toward the middle
/// and fall away at both ends, the rail they meet, and the serrations along it.
fn field(g: &mut G, q: f32) {
    for s in [-1., 1.] {
        for j in 0..STRANDS {
            let strand = sample(55, |f, _| {
                let swell = (f * PI).sin().max(0.).powf(0.93);
                (
                    192. * f - 96.,
                    s * (62. + j as f32 * 3.1) * swell + 6. * (f * PI).cos() + 3. * q.sin(),
                )
            });
            let (a, width) = if j == 0 { (0.55, 1.23) } else { (0.17, 0.71) };
            g.path(&strand, a, width, Ink::Primary);
        }
        g.line((-87., 96. * s), (87., 96. * s), 0.24, 0.88, Ink::Primary);
        g.part(Part::Plate, |g| {
            for j in -TEETH..=TEETH {
                let major = j % 5 == 0;
                let c = if major { Ink::Muted } else { Ink::Primary };
                let tall = if major { 8. } else { 4. };
                g.rect((j as f32 * 5., 96. * s - 2.), (1., tall), 0.4, c);
            }
        });
    }
}

/// The radial strips of the iris: each one runs from the pupil's rim out to the
/// cornea along its own bearing, so the whole eye turns as one membrane.
fn strips(g: &mut G, iris: Iris) {
    for i in 0..FIBERS {
        let along = i as f32 * TAU / FIBERS as f32;
        let scatter = hash(i as i32, 6);
        let turn = along + 0.22 * (g.q + 3. * along).sin() + 0.06 * scatter;
        let strip = sample(STEPS, |f, _| {
            let r = iris.pupil + f * (51. + 7. * scatter - iris.pupil);
            let angle = along + (turn - along) * f + 0.022 * (f * 13. + i as f32).sin();
            polar(iris.x, iris.y, r, angle)
        });
        let c = if i % 9 == 0 { Ink::Muted } else { Ink::Primary };
        let width = 0.82 + (i % 3) as f32 * 0.18;
        g.path(&strip, 0.2 + 0.37 * scatter, width, c);
    }
}

/// The rings the pupil is read against, the innermost in the muted ink.
fn rings(g: &mut G, iris: Iris) {
    for j in 0..RINGS {
        let c = if j == 0 { Ink::Muted } else { Ink::Primary };
        let r = iris.pupil + j as f32 * 1.9;
        g.arc(
            (iris.x, iris.y),
            r,
            Sweep::ring(),
            0.57 - j as f32 * 0.098,
            1.,
            c,
        );
    }
}

/// The two calipers: a bracket reaching from the pupil's rim out past the eye,
/// the lamp that reads the rim, and the cross the measurement is taken from.
fn calipers(g: &mut G, iris: Iris) {
    let (x, y) = (iris.x, iris.y);
    g.part(Part::Hud, |g| {
        for s in [-1., 1.] {
            let k = x + iris.pupil * s;
            let bracket = [
                (k, y - 7.),
                (k, y + 7.),
                (k + s * 45., y + 7.),
                (k + s * 54., y - 2.),
                (s * 95., y - 2.),
            ];
            g.path(&bracket, 0.51, 0.93, Ink::Muted);
            g.light((k, y + 6.), 6., 0.58, Ink::Muted);
        }
        g.line((x - 4., y), (x + 4., y), 0.49, 0.86, Ink::Primary);
        g.line((x, y - 4.), (x, y + 4.), 0.49, 0.86, Ink::Primary);
    });
}

/// The five petals that turn round the pupil, one for each fifth of a turn, and
/// every other one in the muted ink.
fn petals(g: &mut G, iris: Iris) {
    for j in 0..PETALS {
        let c = if j % 2 == 0 { Ink::Primary } else { Ink::Muted };
        let sweep = Sweep::of(g.q + j as f32 * TAU / PETALS as f32, 0.61);
        g.arc((iris.x, iris.y), 59., sweep, 0.56, 2.05, c);
    }
}

#[cfg(test)]
mod tests;
