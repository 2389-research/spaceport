//! Nightline: a cable shuttle crossing a ring ferry's shaft, one lit window for
//! each passenger the fleet lists, with the brake lamps and the barrier down
//! whenever anyone is blocked.
//!
//! The car changes elevation on a real catenary and its speed reads the fleet's
//! load, so a working fleet runs later and further. A taller shaft opens more
//! landings and a wider one divides the riders between the carriages.

use super::super::draw::{G, Ink, Part};
use super::super::stage::sample;
use super::bench::{Arc, Bench};
use super::support::{Bay, SIDES, bays, closed, mark, peak, stars};
use spaceport_client::protocol::AgentStatus;

/// The stars a night crossing shows.
const STARS: usize = 70;

/// The most landings a shaft is given, however long the gap: a roomy panel
/// changes the figure's topology in steps rather than stretching it.
const RUNGS: f32 = 9.;

/// One landing of the shuttle's route: the bay it stands in, how far its cable
/// runs across the bench and the marks it carries.
#[derive(Clone, Copy)]
struct Landing<'a> {
    /// The bay the landing stands in.
    run: &'a Bay,
    /// The cable's half span across the bench.
    d: f32,
    /// Which way the catenary leans, alternating landing by landing.
    side: f32,
    /// The cable's height at the landing's middle.
    mid: f32,
    /// Whether the landings run down the panel rather than across it.
    down: bool,
    /// How many landings the shaft holds.
    count: usize,
    /// The car's width, which a shaft with more than one landing narrows.
    span: f32,
    /// The panel's half height in bench units.
    y_max: f32,
}

impl Landing<'_> {
    /// The cable's height at `x` across the landing: a catenary, so the car's
    /// elevation follows the cable it hangs from rather than a timer.
    fn y_of(&self, x: f32) -> f32 {
        self.mid + self.side * 31. * x / self.d + 16. * (1. - (x / self.d).powi(2))
    }
}

pub(super) fn plot(b: &Bench, g: &mut G) {
    let (x_max, y_max) = (b.x, b.y);
    let runs = bays(b, 176., RUNGS);
    let down = runs.first().is_none_or(|run| run.v);
    stars(b, g, STARS, -y_max, y_max * 0.7);
    hill(b, g, 20., y_max * 0.14, 0.06, 0.);
    hill(b, g, 29., y_max * 0.57, 0.094, 3.);
    if y_max > 182. {
        g.part(Part::Plate, |g| moon(b, g, y_max));
    }
    let span = if runs.len() > 1 {
        (42. + 5. * (40. / runs.len() as f32 / 2.).ceil().max(4.)).min(93.)
    } else {
        145.
    };
    for run in &runs {
        let landing = Landing {
            run,
            d: if down { x_max } else { run.step / 2. - 2. },
            side: if run.i % 2 == 1 { -1. } else { 1. },
            mid: run.y - 18.,
            down,
            count: runs.len(),
            span,
            y_max,
        };
        platform(b, g, &landing);
    }
}

/// A line of hills across the panel, closed down to its foot: the ferry's route
/// runs behind them rather than through empty air.
fn hill(b: &Bench, g: &mut G, rise: f32, base: f32, a: f32, k: f32) {
    let (x_max, y_max) = (b.x, b.y);
    let crest = sample(50, |t, _| {
        (
            (t - 0.5) * x_max * 2.,
            base + rise
                * ((10. * t + k).sin() + 0.39 * (28. * t).cos() + 0.18 * (55. * t + k).sin()),
        )
    });
    let mut field = crest.clone();
    field.extend([(x_max, y_max), (-x_max, y_max)]);
    b.fill(g, &field, a, Ink::Primary);
    b.path(g, &crest, a * 3., 1., Ink::Primary);
}

/// The moon a tall sky admits, with its own hatch of cloud across it.
fn moon(b: &Bench, g: &mut G, y_max: f32) {
    let r = (y_max * 0.125).min(49.);
    let cy = -y_max + r + 20.;
    b.arc(g, (42., cy), r, 0.24, 1., Ink::Muted, Arc::ring(50));
    for j in -6..=6 {
        let dy = j as f32 * r / 7.;
        let dx = (r * r - dy * dy).sqrt();
        b.line(
            g,
            (42. - dx, cy + dy),
            (42. + dx, cy + dy),
            0.17,
            1.7,
            Ink::Muted,
        );
    }
}

/// One landing of the route: the cable its car hangs from, the two stops at its
/// ends, the car itself and the platform it draws up to.
fn platform(b: &Bench, g: &mut G, landing: &Landing) {
    let Landing { run, d, span, .. } = *landing;
    for lift in [-4., 0., 4.] {
        let rail = sample(36, |t, _| {
            let at = (2. * t - 1.) * d;
            (run.x + at, landing.y_of(at) + lift)
        });
        let (a, width) = if lift == 0. {
            (0.57, 1.56)
        } else {
            (0.23, 0.89)
        };
        b.path(g, &rail, a, width, Ink::Primary);
    }
    for s in SIDES {
        stop(b, g, landing, s);
    }
    carriage(b, g, landing, span);
}

/// One end of a landing: the barrier the car stops at, its ladder and the lamp
/// that turns red when anyone is blocked.
fn stop(b: &Bench, g: &mut G, landing: &Landing, s: f32) {
    let (run, d, down) = (landing.run, landing.d, landing.down);
    let x = run.x + s * (d - 13.);
    let y = landing.y_of(s * (d - 13.));
    let end = if down {
        run.y + run.step * 0.49
    } else {
        landing.y_max
    };
    let post = [
        (x - 7., end),
        (x - 4., y - 10.),
        (x + 4., y - 10.),
        (x + 7., end),
    ];
    b.path(g, &post, 0.36, 1.16, Ink::Primary);
    for j in 0..(((end - y) / 11.).floor().min(12.)) as usize {
        b.line(
            g,
            (x - 5., y + 11. * j as f32),
            (x + 5., y + 11. * j as f32 + 9.),
            0.24,
            0.88,
            Ink::Primary,
        );
    }
    b.line(
        g,
        (x - 13., y - 9.),
        (x + 13., y - 9.),
        0.52,
        1.8,
        Ink::Primary,
    );
    b.rect(g, (x - 9., y + 21.), (18., 8.), 0.17, Ink::Primary);
    b.line(
        g,
        (x - 11., y + 20.),
        (x + 10., y + 20.),
        0.56,
        1.22,
        Ink::Primary,
    );
    let blocked = b.c.count(AgentStatus::Blocked) > 0;
    b.light(
        g,
        (x, y - 14.),
        5.,
        0.6,
        if blocked { Ink::Blocked } else { Ink::Muted },
    );
    if blocked {
        b.line(
            g,
            (x, y + 16.),
            (x - s * 14., y + 16.),
            0.6,
            2.,
            Ink::Blocked,
        );
    }
}

/// The car: its body, the windows its riders light, its hatch and the lamps that
/// show which end leads.
fn carriage(b: &Bench, g: &mut G, landing: &Landing, span: f32) {
    let (run, d) = (landing.run, landing.d);
    let speed = 0.12 + 0.88 * b.load;
    let across = (d - span / 2. - 18.)
        * (0.55 * (b.q + run.i as f32).sin()
            + 0.45
                * ((1. - b.load) * (b.q + run.i as f32).sin()
                    + b.load * (2. * b.q + run.i as f32).sin()))
        * speed;
    let y = landing.y_of(across) + 22.;
    let ox = run.x + across;
    let r = span / 2.;
    for s in SIDES {
        let u = across + s * r * 0.46;
        let hook = landing.y_of(u);
        b.path(
            g,
            &[
                (run.x + u, hook),
                (ox + s * r * 0.3, y - 5.),
                (ox + s * r * 0.3, y),
            ],
            0.58,
            1.32,
            Ink::Primary,
        );
        b.arc(
            g,
            (run.x + u, hook),
            4.,
            0.59,
            1.6,
            Ink::Muted,
            Arc::ring(12),
        );
    }
    let body = [
        (ox - r, y + 7.),
        (ox - r + 9., y),
        (ox + r - 12., y),
        (ox + r, y + 11.),
        (ox + r - 3., y + 32.),
        (ox + r - 13., y + 39.),
        (ox - r + 11., y + 39.),
        (ox - r, y + 30.),
    ];
    b.fill(g, &body, 0.15, Ink::Primary);
    b.path(g, &closed(&body), 0.6, 1.68, Ink::Primary);
    b.line(
        g,
        (ox - r + 6., y + 32.),
        (ox + r - 6., y + 32.),
        0.56,
        2.,
        Ink::Muted,
    );
    for k in 0..4 {
        b.rect(
            g,
            (ox - 12. + k as f32 * 6., y - 4.),
            (4., 3.),
            0.45,
            Ink::Primary,
        );
    }
    windows(b, g, landing, (ox, y), (r, span));
    for s in SIDES {
        let blocked = s > 0. && b.c.count(AgentStatus::Blocked) > 0;
        b.light(
            g,
            (ox + s * (r - 4.), y + 25.),
            5.,
            0.58,
            if blocked { Ink::Blocked } else { Ink::Muted },
        );
    }
    fitments(b, g, landing, (ox, y), r);
}

/// The car's fitments: the hatch across its flank, the guards and running lamps
/// beside it, and the platform it draws up to.
fn fitments(b: &Bench, g: &mut G, landing: &Landing, (ox, y): (f32, f32), r: f32) {
    let (run, d) = (landing.run, landing.d);
    g.part(Part::Hud, |g| {
        for j in 0..7 {
            let z = ox + (j as f32 - 3.) * r * 0.22;
            b.line(
                g,
                (z - 2., y + 35.),
                (z + 1., y + 37.),
                0.51,
                1.,
                Ink::Primary,
            );
        }
    });
    for s in SIDES {
        let guard = [
            (ox + s * (r - 10.), y + 1.),
            (ox + s * (r - 7.), y + 7.),
            (ox + s * (r - 7.), y + 29.),
        ];
        b.path(g, &guard, 0.46, 1.1, Ink::Primary);
        let py = run.y - (run.step * 0.42).min(73.);
        let px = run.x + s * d * 0.67;
        b.line(g, (px - 15., py), (px + 15., py), 0.27, 0.82, Ink::Primary);
        for j in 0..4 {
            b.dot(
                g,
                (px + j as f32 * 5. - 7.5, py + 4.),
                2.3,
                0.16 + b.load * 0.39 * peak(2. * f64::from(b.q) + f64::from(j)),
                Ink::Muted,
            );
        }
    }
    let platform = run.y + (run.step * 0.45).min(78.);
    b.line(
        g,
        (run.x - d, platform),
        (run.x + d, platform),
        0.39,
        1.,
        Ink::Primary,
    );
    for j in -7..=7 {
        b.rect(
            g,
            (run.x + j as f32 * d / 8., platform + 4.),
            (d / 15., 1.8),
            0.18 + 0.34 * b.load * peak(j as f64 * 0.59 - 3. * f64::from(b.q)),
            Ink::Primary,
        );
    }
}

/// The car's windows: two rows of them, one mark for each of the landing's own
/// riders and the rest drawn dark.
fn windows(b: &Bench, g: &mut G, landing: &Landing, (ox, y): (f32, f32), (r, span): (f32, f32)) {
    let columns = if landing.count > 1 {
        (20. / landing.count as f32).ceil() as usize
    } else {
        20
    };
    for j in 0..2 * columns {
        let u = ox - r + 9. + ((j % columns) as f32 + 0.5) * (span - 18.) / columns as f32;
        let z = y + 11. + 10. * (j / columns) as f32;
        match landing.run.c.get(j) {
            Some(status) => {
                b.rect(
                    g,
                    (u - 2.45, z - 3.),
                    (4.9, 6.5),
                    0.21,
                    super::support::ink(status),
                );
                mark(b, g, (u, z), 2.42, status, 1.);
            }
            None => b.rect(g, (u - 2.45, z - 3.), (4.9, 6.5), 0.09, Ink::Primary),
        }
    }
}
