//! Tempest: a gas giant under a squall, with the fleet's work tightening the
//! cloud bands and spinning up the storm eye.
//!
//! Each counted agent takes a place along the orbit, so the satellites and the
//! marks about them are the room's count read at a distance. A blocked job
//! splits the warning buoy either side of the ring. Every streamline stays
//! inside the projected sphere: the storm is round even in a gap much shallower
//! than it is wide, and the long axis becomes the satellite track.

use crate::ambient::bench::{
    Arc, Bench, SIGN, TURN, arc, arc_points, count, dust, fill, light, line, path, peak, sample,
    seed, ticks, turn,
};
use crate::ambient::draw::{G, Ink, Part};
use core::f64::consts::PI;
use spaceport_client::protocol::AgentStatus;

/// The cloud bands the storm is streamed with, either side of its equator.
const BANDS: i32 = 26;
/// The orbits the buoy's own ring is drawn as.
const RIMS: usize = 4;
/// The spirals the storm eye is wound from.
const EYES: usize = 6;

pub(super) fn plot(g: &mut G, bench: Bench) {
    dust(g, bench, 144, 19);
    let q = turn(g);
    let (across, down) = (bench.across(), bench.down());
    let vertical = down > across;
    // The sphere's own radius, and the tilt the whole storm is turned by: a gas
    // giant seen a little from below.
    let r = 83f64.min(across.min(down) * 0.76);
    let (sin, cos) = (-0.28f64).sin_cos();
    let turned = |x: f64, y: f64| (x * cos - y * sin, x * sin + y * cos);
    // A satellite's place on its track: the track runs along the long axis.
    let oval = |t: f64, reach: f64| {
        if vertical {
            (reach * t.sin(), (down - 11.) * t.cos())
        } else {
            ((across - 11.) * t.cos(), reach * t.sin())
        }
    };
    let track = |t: f64| oval(TURN * t, 101.);
    g.part(Part::Plate, |g| {
        let path_points = sample(100, |t, _| track(t));
        path(g, bench, &path_points, 0.31, 0.96, Ink::Primary);
    });
    streamlines(g, bench, r, turned, q);
    arc(
        g,
        bench,
        Arc::ring((0., 0.), r).steps(76),
        0.57,
        1.66,
        Ink::Primary,
    );
    // The rim: four arcs on the sphere's edge, each shorter and fainter than the
    // one inside it, so the giant reads as lit from one side.
    g.part(Part::Hud, |g| {
        for i in 0..RIMS {
            arc(
                g,
                bench,
                Arc::of((0., 0.), r + 3. + 2. * i as f64, PI * 0.69, 1.38).steps(29),
                0.34 - i as f64 * 0.06,
                1.,
                Ink::Primary,
            );
        }
    });
    eye(g, bench, turned, q);
    buoys(g, bench, vertical, q);
    let marks = bench.marks();
    ticks(g, bench, marks, 3.32, |_, _, t, _| track(t));
    if bench.count(AgentStatus::Blocked) > 0 {
        for s in SIGN {
            let buoy = oval(PI * 0.5 + s * 0.079, 100.);
            light(g, bench, buoy, 5., 0.6, Ink::Blocked);
        }
    }
}

/// The storm's streamlines: twenty-six bands either side of its equator, each
/// one wave whose height the storm's own kernels set, so the bands bunch under
/// the eye and lie flat toward the poles.
fn streamlines(g: &mut G, bench: Bench, r: f64, turned: impl Fn(f64, f64) -> (f64, f64), q: f64) {
    for j in -BANDS..=BANDS {
        let y = r * j as f64 / 27.;
        let lim = (r * r - y * y).max(0.).sqrt();
        let wave = sample(24, |t, _| {
            let x = lim * (t * 2. - 1.);
            let tight = peak((x / r - 0.26) * 2.6) * peak((y / r - 0.2) * 5.);
            let lift = 2. * (x * 0.079 + 2. * q + j as f64 * 0.18).sin()
                + tight * 12. * (2.9 * y / r + 1.34 * x / r + bench.sway(q, 0.4, 2) * 0.8).sin();
            turned(x, y + (PI * t).sin() * lift)
        });
        // Every fourth band is drawn heavier and every fifth wider, so the
        // streamlines are not one texture.
        let a = if j % 4 != 0 { 0.25 } else { 0.47 };
        let width = if j % 5 != 0 { 1.15 } else { 2.2 };
        let ink = if j % 7 < 2 { Ink::Muted } else { Ink::Primary };
        path(g, bench, &wave, a, width, ink);
    }
}

/// The storm eye: six spirals wound about the giant's own middle, each turned a
/// little further than the last by the fleet's sway, and the lit core they wind
/// around.
fn eye(g: &mut G, bench: Bench, turned: impl Fn(f64, f64) -> (f64, f64), q: f64) {
    let (x, y) = turned(19., 18.);
    for j in 0..EYES {
        let spiral = sample(29, |t, _| {
            let turn = TURN * t + j as f64 * 0.84 + bench.sway(q, j as f64 * 0.05, 3);
            turned(
                19. + (5. + j as f64 * 2.6) * turn.cos() * (1. - 0.42 * t),
                18. + (3. + j as f64 * 1.77) * turn.sin() * (1. - 0.42 * t),
            )
        });
        path(g, bench, &spiral, 0.48, 1.22, Ink::Muted);
    }
    light(g, bench, (x, y), 7., 0.59, Ink::Muted);
}

/// The satellites along the extended orbit: one buoy every sixty-eight local
/// units out from the sphere's edge, with a lit body, a hatched hull and a ring
/// turned about it.
fn buoys(g: &mut G, bench: Bench, vertical: bool, q: f64) {
    let along = if vertical {
        bench.down()
    } else {
        bench.across()
    };
    for s in SIGN {
        for i in 0..count((along - 98.) / 68., 0, 12) {
            let out = s * (124. + i as f64 * 68.);
            let r = 12. + seed(i as i32, s as i32) * 15.;
            let drift =
                38. * (i as f64 * 1.25 + s + q).sin() + 10. * bench.sway(q, i as f64 + s, 2);
            // The buoys run out along the track's long axis, so the same numbers
            // stack down a portrait gap and spread across a landscape one.
            let at = if vertical { (drift, out) } else { (out, drift) };
            arc(g, bench, Arc::ring(at, r), 0.58, 1.2, Ink::Muted);
            arc(
                g,
                bench,
                Arc::of(at, r + 4., q + s * i as f64, PI * 0.8),
                0.27,
                1.8,
                Ink::Muted,
            );
            let hull = arc_points(at, r, 0., TURN, 1., 22);
            fill(g, bench, &hull, 0.11, Ink::Muted);
            let spin = q * (1. + (i % 2) as f64) + s * i as f64;
            light(
                g,
                bench,
                (
                    at.0 + 1.62 * r * spin.cos(),
                    at.1 + 0.19 * 1.62 * r * spin.sin(),
                ),
                3.4,
                0.58,
                Ink::Primary,
            );
            g.part(Part::Hud, |g| {
                for j in -3..=3 {
                    line(
                        g,
                        bench,
                        (at.0 - 0.77 * r, at.1 + j as f64 * 2.),
                        (at.0 + 0.77 * r, at.1 + j as f64 * 2.),
                        0.23,
                        0.83,
                        Ink::Primary,
                    );
                }
            });
            arc(
                g,
                bench,
                Arc::of(at, r * 1.62, 0.1, TURN - 0.2)
                    .squashed(0.19)
                    .steps(23),
                0.41,
                0.9,
                Ink::Primary,
            );
        }
    }
}

#[cfg(test)]
mod tests;
