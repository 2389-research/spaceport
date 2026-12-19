//! Knot Lab: a closed trefoil cable winds over and under itself, turned in three
//! dimensions so the crossings read as depth rather than as an outline. A band
//! of brighter rings travels along the cable and lights the sections it passes.
//!
//! The control sets the tube's radius. The ring of each section is built on a
//! normal taken in the knot's own space, so the mesh cannot flip where the
//! projection turns the curve away from the camera.

use super::super::{
    draw::{G, Ink, Part, polar},
    stage::TAU,
};

/// A point of the knot's own space, before it is projected: across, down and
/// into the panel.
type Point3 = [f32; 3];

/// The rings the cable is drawn with, and the points round each one.
const RINGS: usize = 128;
const AROUND: usize = 18;

/// The tube's radius with the control at its middle, and the share the control
/// adds to it.
const RADIUS: f32 = 13.;
const THICKEN: f32 = 6.;

/// How thick the trefoil's own curve is, in each of its two turns.
const LOBE: f32 = 27.;
const LIFT: f32 = 29.;

/// The share of the band that reads as lit, and where the lit rings sit on the
/// loop.
const BAND: f32 = 0.89;

/// The crosses that mark the frame's own quarters, and how far out they sit.
const MARKS: usize = 4;
const BEZEL: f32 = 103.;

pub(super) fn plot(g: &mut G) {
    let (q, m) = (g.q, g.m);
    let rings = cable(q, RADIUS + THICKEN * m);
    band(g, q, &rings);
    for i in (0..AROUND).step_by(3) {
        let spine: Vec<(f32, f32)> = rings.iter().map(|ring| ring[i]).collect();
        g.path(&spine, 0.43, 0.85, Ink::Primary);
    }
    // The head rides the same share of the curve the camera has turned to.
    let head = knot(q, q);
    g.light((head[0], head[1]), 6., 0.55, Ink::Muted);
    g.part(Part::Plate, |g| {
        for j in 0..MARKS {
            let at = polar(0., 0., BEZEL, j as f32 * TAU / MARKS as f32);
            g.cross(at, 4., 0.54, Ink::Primary);
        }
    });
}

/// The cable as its rings: one per step round the knot, each the section's own
/// ring of `radius` about the curve.
fn cable(q: f32, radius: f32) -> Vec<Vec<(f32, f32)>> {
    (0..=RINGS)
        .map(|j| section(j as f32 / RINGS as f32 * TAU, q, radius).1)
        .collect()
}

/// The traveling band: a ring reads bright as the band's own wave passes it, and
/// every eighth ring carries a stud on the cable's shoulder.
fn band(g: &mut G, q: f32, rings: &[Vec<(f32, f32)>]) {
    for (j, ring) in rings.iter().take(RINGS).enumerate() {
        let glow = 0.5 + 0.5 * (j as f32 * TAU / RINGS as f32 * 4. - q * 2.).sin();
        let ink = if glow > BAND {
            Ink::Muted
        } else {
            Ink::Primary
        };
        g.path(ring, 0.15 + 0.32 * glow * glow, 0.86, ink);
        if j % 8 == 0 {
            g.dot(ring[1], 2.4, 0.55, Ink::Muted);
        }
    }
}

/// The curve's point at `a` and the ring of `radius` standing on it. The normal
/// is taken in the knot's own space and turned with the camera, so the ring
/// keeps its place on the cable however the projection leans.
fn section(a: f32, q: f32, radius: f32) -> (Point3, Vec<(f32, f32)>) {
    let p = knot(a, q);
    let ahead = knot(a + 0.001, q);
    let along = unit([ahead[0] - p[0], ahead[1] - p[1], ahead[2] - p[2]]);
    let normal = unit(rotate(
        [
            a.sin() - 4. * (2. * a).sin(),
            a.cos() + 4. * (2. * a).cos(),
            0.,
        ],
        q,
    ));
    let across = [
        along[1] * normal[2] - along[2] * normal[1],
        along[2] * normal[0] - along[0] * normal[2],
        along[0] * normal[1] - along[1] * normal[0],
    ];
    let ring = (0..=AROUND)
        .map(|i| {
            let (sin, cos) = (TAU * i as f32 / AROUND as f32).sin_cos();
            let reach = |k: usize| p[k] + radius * (normal[k] * cos + across[k] * sin);
            (reach(0), reach(1))
        })
        .collect();
    (p, ring)
}

/// The trefoil's point at `a`, in the camera's space.
fn knot(a: f32, q: f32) -> Point3 {
    rotate(
        [
            LOBE * (a.sin() + 2. * (2. * a).sin()),
            LOBE * (a.cos() - 2. * (2. * a).cos()),
            -LIFT * (3. * a).sin(),
        ],
        q,
    )
}

/// The cable's turn: about the vertical axis through `q`, then a lean that
/// follows the same turn, so the projection never shows the same side twice in
/// one loop.
fn rotate(p: Point3, q: f32) -> Point3 {
    let (sin, cos) = q.sin_cos();
    let across = p[1] * cos - p[2] * sin;
    let depth = p[1] * sin + p[2] * cos;
    let (lean_sin, lean_cos) = (0.48 * sin).sin_cos();
    [
        p[0] * lean_cos - across * lean_sin,
        p[0] * lean_sin + across * lean_cos,
        depth,
    ]
}

/// `p` at unit length. A vector with no length has no direction to keep, so the
/// section lies flat rather than filling the frame with numbers that cannot
/// paint.
fn unit(p: Point3) -> Point3 {
    let length = (p[0] * p[0] + p[1] * p[1] + p[2] * p[2])
        .sqrt()
        .max(f32::MIN_POSITIVE);
    [p[0] / length, p[1] / length, p[2] / length]
}

#[cfg(test)]
mod tests;
