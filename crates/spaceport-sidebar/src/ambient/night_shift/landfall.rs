//! Landfall: a watch tower on a headland sweeping its beam across an anchorage,
//! one tender for each agent the fleet lists.
//!
//! Each tender carries a fleet light; workers leave a longer wake; a blocked
//! approach splits the beam in two. A tall sky admits an aurora and a ringed
//! moon, and the anchorage reflows across the water the room gives it.

use super::super::draw::{G, Ink, Part};
use super::super::stage::{self, sample};
use super::bench::{Arc, Bench};
use super::support::{
    SIDES, closed, count, mark, peak, stars, tinted_fill, tinted_path, tinted_rect,
};
use core::f32::consts::PI;
use spaceport_client::protocol::AgentStatus;

/// The tallest the watch tower stands, in local units, and the tallest the deck
/// under it: beyond these a taller gap is spent on the sky rather than on the
/// tower.
const TOWER: f32 = 135.;
const DECK: f32 = 41.;

/// The tenders and the glitter floating on the water, before the count grows
/// with the room.
const GLITTER: f32 = 108.;

pub(super) fn plot(b: &Bench, g: &mut G) {
    let (x_max, y_max) = (b.x, b.y);
    let deck = -(y_max * 0.07).min(DECK);
    let tower = (y_max * 0.57).min(TOWER);
    let x = -(x_max * 0.49).min(86.);
    let y = deck - tower;
    let seas = count(64. + x_max * 0.22 + y_max * 0.23, 70., 260.) as usize;
    stars(b, g, seas, -y_max, deck);
    let open = y_max + y - 30.;
    if open > 24. {
        sky(b, g, x_max, y_max, open);
    }
    swell(b, g, x_max, deck);
    beam(b, g, (x_max, y), x);
    island(b, g, (x, y), (x_max, deck), tower);
    glitter(b, g, (x, deck), (x_max, y_max));
    vessels(b, g, (x_max, y_max), deck);
}

/// The sky over the headland: the aurora's rays, the ridge's contours and the
/// ringed moon a tall gap admits.
fn sky(b: &Bench, g: &mut G, x_max: f32, y_max: f32, open: f32) {
    let m = count(x_max / 1.75, 50., 168.) as usize;
    let f = stage::ramp(24., 128., open);
    let ridge = |t: f32| {
        -y_max + open * (0.56 + 0.16 * (t * 6. + b.q).sin() + 0.085 * (t * 13. - b.q).sin())
    };
    for j in 0..m {
        let t = j as f32 / m as f32;
        let v = ridge(t);
        let u = (2. * t - 1.) * x_max;
        let h = open
            * (0.045
                + 0.36 * peak(11. * f64::from(t) - f64::from(b.q))
                + 0.096 * (9. * t + b.q).sin().powi(2));
        b.line(
            g,
            (u, v),
            (u - 8., v - h),
            f * (0.075 + 0.24 * b.load * peak(9. * f64::from(t) + f64::from(b.q))),
            0.87,
            if j % 4 != 0 { Ink::Primary } else { Ink::Muted },
        );
    }
    g.part(Part::Plate, |g| {
        for j in 0..3 {
            let contour = sample(50, |t, _| (x_max * (t * 2. - 1.), ridge(t) + j as f32 * 4.));
            b.path(g, &contour, f * 0.26, 0.84, Ink::Primary);
        }
    });
    if open > 132. {
        g.part(Part::Plate, |g| moon(b, g, (x_max, y_max), open));
    }
}

/// The ringed moon over the anchorage, with its own shadow across it.
fn moon(b: &Bench, g: &mut G, (x_max, y_max): (f32, f32), open: f32) {
    let r = (open * 0.14).min(31.);
    let cy = -y_max + open * 0.23;
    b.arc(
        g,
        (x_max * 0.48, cy),
        r,
        0.4,
        1.16,
        Ink::Muted,
        Arc::ring(36),
    );
    b.arc(
        g,
        (x_max * 0.48 + 5., cy - 4.),
        r,
        0.37,
        1.,
        Ink::Muted,
        Arc::of(0.29, 3.73, 36),
    );
    b.line(
        g,
        (x_max * 0.48 - 1.54 * r, cy + 7.),
        (x_max * 0.48 + 1.54 * r, cy - 7.),
        0.46,
        1.25,
        Ink::Primary,
    );
}

/// The swell breaking along the headland: three wave lines that run the whole
/// width of the panel.
fn swell(b: &Bench, g: &mut G, x_max: f32, deck: f32) {
    for j in 0..3 {
        let wave = sample(38, |t, _| {
            (
                x_max * (t * 2. - 1.),
                deck - 4. - (j as f32 + 1.) * 5.
                    + 5. * (t * 18. + j as f32).cos()
                    + stage::hash(j, (t * 38.).round() as i32) * 7.,
            )
        });
        b.path(g, &wave, 0.14, 1.13, Ink::Primary);
    }
}

/// The tower's beam: one fan across the water, and a second when an approach is
/// blocked.
fn beam(b: &Bench, g: &mut G, (x_max, y): (f32, f32), x: f32) {
    let beams = if b.c.count(AgentStatus::Blocked) > 0 {
        2
    } else {
        1
    };
    for j in 0..beams {
        let j = j as f32;
        let theta = 0.36 * b.sway(j * PI, 2)
            + 0.11 * (3. * b.q).sin() * b.load
            + if j != 0. { 0.22 } else { 0.04 };
        let fan = |t: f32| (x_max + 5., y + (x_max + 5. - x) * (theta + t).tan());
        let tint = if j != 0. { Ink::Blocked } else { Ink::Muted };
        for k in 0..4 {
            let w = 0.104 - 0.023 * k as f32;
            b.fill(g, &[(x, y), fan(-w), fan(w)], 0.036 + 0.011 * b.load, tint);
        }
        b.line(g, (x, y), fan(0.102), 0.32, 1., tint);
        b.line(g, (x, y), fan(-0.102), 0.32, 1., tint);
    }
}

/// The headland and the watch tower on it: the deck the tenders put out from,
/// its railings, the light at the top of the tower and the hatch at its foot.
fn island(b: &Bench, g: &mut G, (x, y): (f32, f32), (x_max, deck): (f32, f32), tower: f32) {
    let land = [
        (-x_max, deck + 7.),
        (-x_max, deck - 10.),
        (x - 25., deck - 16.),
        (x - 11., deck - 9.),
        (x + 19., deck - 6.),
        (x + 41., deck + 6.),
    ];
    b.fill(g, &land, 0.19, Ink::Primary);
    b.path(g, &land, 0.55, 1.36, Ink::Primary);
    let shaft = [
        (x - 14., deck - 9.),
        (x - 7., y + 8.),
        (x + 7., y + 8.),
        (x + 14., deck - 9.),
    ];
    b.fill(g, &shaft, 0.16, Ink::Primary);
    b.path(g, &shaft, 0.58, 1.6, Ink::Primary);
    for k in 0..4 {
        let u = y + 12. + k as f32 * (tower - 27.) / 4.;
        let r = 7. + k as f32 * 1.43;
        b.line(g, (x - r, u), (x + r, u + 6.), 0.51, 3.3, Ink::Muted);
    }
    let head = [
        (x - 11., y + 6.),
        (x - 11., y - 9.),
        (x, y - 17.),
        (x + 11., y - 9.),
        (x + 11., y + 6.),
        (x - 11., y + 6.),
    ];
    b.path(g, &head, 0.6, 1.5, Ink::Primary);
    b.line(
        g,
        (x - 16., y + 7.),
        (x + 16., y + 7.),
        0.6,
        2.,
        Ink::Primary,
    );
    b.line(g, (x, y - 16.), (x, y - 25.), 0.54, 1., Ink::Primary);
    let watch = if b.c.count(AgentStatus::Blocked) > 0 {
        Ink::Blocked
    } else {
        Ink::Muted
    };
    b.dot(g, (x, y - 25.), 2.9, 0.59, watch);
    b.light(g, (x, y), 10., 0.6, Ink::Muted);
    b.line(
        g,
        (x - 16., y + 2.),
        (x + 16., y + 2.),
        0.52,
        1.12,
        Ink::Muted,
    );
    g.part(Part::Plate, |g| {
        for j in -3..=3 {
            b.line(
                g,
                (x + j as f32 * 5., y + 2.),
                (x + j as f32 * 5., y + 7.),
                0.52,
                0.9,
                Ink::Primary,
            );
        }
    });
    g.part(Part::Hud, |g| {
        for j in 0..7 {
            b.line(
                g,
                (x - 24. + j as f32 * 8., deck - 4.),
                (x - 30. + j as f32 * 8., deck + 4.),
                0.36,
                1.32,
                Ink::Primary,
            );
        }
    });
}

/// The water's own glitter, drifting off the headland on the loop, with the
/// chop that crosses it.
fn glitter(b: &Bench, g: &mut G, (x, deck): (f32, f32), (x_max, y_max): (f32, f32)) {
    // The handoff walks a fractional number of flecks and divides by it as it
    // stands, so the loop runs to the ceiling of that count while the flecks
    // themselves are spaced by the fraction.
    let flecks = (y_max / 3. + 12.).min(GLITTER);
    for m in 0..flecks.max(0.).ceil() as usize {
        let m = m as i32;
        let t = (m as f32 + 0.4) / flecks;
        let z = deck + 8. + (y_max - deck - 8.) * t;
        let u = x + (3. + 11. * t) * (m as f32 + b.q * 2.).sin();
        b.rect(
            g,
            (u - 7., z),
            (8. + 16. * stage::hash(m, 17), 1.45),
            0.37 * (1. - t),
            Ink::Muted,
        );
        let spot = x_max * (stage::hash(m, 22) * 2. - 1.);
        b.line(
            g,
            (spot, z),
            (spot + 11. + 15. * (m as f32).sin(), z),
            0.22,
            0.84,
            Ink::Primary,
        );
    }
}

/// The anchorage: one tender for each agent, laid out in rows that reflow with
/// the water the room gives them.
fn vessels(b: &Bench, g: &mut G, (x_max, y_max): (f32, f32), deck: f32) {
    let n = b.c.slots().len();
    let cols = count(
        ((n as f32 * x_max * 1.6) / y_max).sqrt() + 0.65,
        1.,
        n as f32,
    );
    let rows = (n as f32 / cols).ceil();
    for j in 0..n {
        let i = j % (cols as usize).max(1);
        let row = (j as f32 / cols).floor();
        let k = b.c.slots().get(j).copied();
        let slot = 2. * (x_max - 6.) / cols;
        let w = (slot * 0.31).min(19.);
        let u = -x_max + 6. + slot * ((i as f32) + 0.5 + 0.12 * (b.q + j as f32).sin() * b.load);
        let v = deck
            + 11.
            + (y_max - deck - 17.)
                * (row
                    + 0.51
                    + 0.126 * (2. * b.q + i as f32).sin()
                    + 0.085 * (j as f32 * 3.4).cos())
                / rows;
        let hull = [
            (u - w, v - 1.),
            (u + w, v - 1.),
            (u + w * 0.5, v + 3.),
            (u - w * 0.55, v + 3.),
        ];
        tinted_fill(b, g, &hull, 0.21, k);
        b.path(g, &hull, 0.49, 2., Ink::Primary);
        tinted_path(b, g, &hull, 0.6, 1.22, k);
        if (y_max - deck) / rows > 27. {
            let sail = [(u - 2., v - 3.), (u - 2., v - 16.), (u - w * 0.91, v - 3.)];
            tinted_fill(b, g, &sail, 0.2, k);
            b.path(g, &closed(&sail), 0.48, 0.91, Ink::Primary);
            for m in 1..=4 {
                let m = m as f32;
                tinted_rect(
                    b,
                    g,
                    (u - w * 0.45 + 3. * (b.q + m).sin(), v + 3. + m * 2.),
                    (w * (1. - m * 0.14), 0.87),
                    0.23,
                    k,
                );
            }
        }
        tinted_path(b, g, &[(u, v - 1.), (u, v - 7.)], 0.52, 1., k);
        if let Some(status) = k {
            mark(b, g, (u, v - 5.), (w * 0.55).min(3.), status, 1.);
        }
        if k == Some(AgentStatus::Working) {
            for a in SIDES {
                tinted_path(
                    b,
                    g,
                    &[(u - w * 0.68, v + 2.), (u - w * 1.72, v + 2. + a * 2.7)],
                    0.43,
                    1.,
                    k,
                );
            }
        }
    }
}
