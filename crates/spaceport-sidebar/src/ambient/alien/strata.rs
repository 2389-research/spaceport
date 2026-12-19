//! Strata: a survey front crosses an isometric city of data columns, and the
//! tall returns lift out of the field to leave a moving section trace.
//!
//! The towers and the trace sample one height field, so the control raises the
//! gain of both together and the trace never reads as a signal of its own.

use super::super::draw::{G, Ink, Part};
use super::super::stage::{hash, pulse};

/// The lattice the city stands on: rows across the field and columns along it.
/// A cell further out than [`COLUMNS`] from the middle is left to the field's
/// own fade rather than drawn at the panel's edge.
const ROWS: i32 = 16;
const COLUMNS: i32 = 8;

pub(super) fn plot(g: &mut G) {
    let (q, m) = (g.q, g.m);
    let scan = 7. * (q + 0.2).sin();
    city(g, q, m, scan);
    section(g, q, m, scan);
    g.part(Part::Plate, |g| {
        g.corners((0., -7.), (192., 191.), 11., 0.43, Ink::Primary);
    });
}

/// The city: a column at each lattice point, the front row lit and carrying the
/// diamond the survey reads it by.
fn city(g: &mut G, q: f32, m: f32, scan: f32) {
    for r in -ROWS..=ROWS {
        for j in -COLUMNS..=COLUMNS {
            let l = r - j;
            if l.abs() > COLUMNS {
                continue;
            }
            let rise = height(q, m, j as f32, l as f32);
            let (x, y) = at(j as f32, l as f32, rise);
            let hot = pulse((l as f32 - scan) * 0.84);
            let ink = if rise > 45. { Ink::Muted } else { Ink::Primary };
            g.line((x - 2., y), (x - 2., y + rise), 0.22 + 0.28 * hot, 2., ink);
            g.line((x + 1., y), (x + 1., y + rise), 0.09 + 0.14 * hot, 3., ink);
            let return_mark = [
                (x - 4.5, y),
                (x, y - 2.25),
                (x + 4.5, y),
                (x, y + 2.25),
                (x - 4.5, y),
            ];
            g.path(&return_mark, 0.09 + 0.15 * hot, 0., ink);
            g.path(&return_mark, 0.36 + 0.22 * hot, 0.85, ink);
            if hot > 0.4 {
                g.dot((x, y), 2., 0.58, Ink::Muted);
            }
        }
    }
}

/// The survey front: the plane it cuts, the beam across the top of it, and the
/// section trace the same height field draws along it.
fn section(g: &mut G, q: f32, m: f32, scan: f32) {
    let start = at(-COLUMNS as f32, scan, 0.);
    let end = at(COLUMNS as f32, scan, 0.);
    let across = (start.0, start.1 - 100.);
    let far = (end.0, end.1 - 100.);
    g.path(&[start, end, far, across], 0.082, 0., Ink::Muted);
    g.ray(&[across, far], 0.55, 1.15, Ink::Muted);
    for j in -COLUMNS..=COLUMNS {
        let rise = height(q, m, j as f32, scan);
        let (x, y) = at(j as f32, scan, rise);
        g.dot((x, y), 2.3, 0.58, Ink::Muted);
        g.rect(
            (j as f32 * 10. - 2., 114. - 0.29 * rise),
            (4., 0.29 * rise),
            0.54,
            if j % 3 == 0 { Ink::Muted } else { Ink::Primary },
        );
    }
}

/// A lattice point `x` along the city and `y` across it, `z` up, projected into
/// the panel: the city is drawn isometric, so both ground axes slant.
fn at(x: f32, y: f32, z: f32) -> (f32, f32) {
    ((x - y) * 5.21, (x + y) * 2.64 + 35. - z)
}

/// The field's height at `x` along the city and `y` across it: the ridge the
/// survey front lets rise as the gain `m` raises it, one wave of the field
/// itself, and the fixed offset each point carries.
fn height(q: f32, m: f32, x: f32, y: f32) -> f32 {
    let ridge = 1.5 * q.sin();
    (75. + 25. * m) * pulse((x - ridge) / 4.5) * pulse((y - 2. * q.cos()) / 4.2)
        + 29. * (0.5 + 0.5 * (0.57 * x + q).sin() * (0.63 * y - q).cos()).powf(3.)
        + 5. * hash(x as i32, 3)
}

#[cfg(test)]
mod tests;
