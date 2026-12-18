//! Rainfall: five residential towers over a distant skyline, one lit apartment
//! for each agent the fleet lists, and a rain that falls harder as the fleet
//! takes up work.
//!
//! A blocked apartment shows twin shutters and lights the beacon on its roof, so
//! the blocked agents are found by looking up rather than by reading the rows.
//! The distant skyline has a window pitch of its own: more width exposes more of
//! it, and a taller gap buys service levels and night buses rather than taller
//! towers alone.

use super::super::draw::{G, Ink, Part};
use super::super::stage::{self, TAU, sample};
use super::bench::Bench;
use super::support::{count, ink, mark, peak};
use core::f32::consts::PI;
use spaceport_client::protocol::AgentStatus;

/// The five towers' heights before the extra room is spent on them, in local
/// units: the middle one stands tallest and the two beside it step down, so the
/// group reads as a city block rather than as a fence.
const TOWERS: [f32; 5] = [72., 109., 157., 91., 123.];

/// The apartments a tower carries: eight address slots, five towers.
const FLATS: usize = 8;

/// One tower of the block: where it stands, how tall the room made it, and the
/// group it belongs to.
struct Tower {
    /// The tower's place in the block, from the left.
    j: i32,
    /// Its centre line across the bench.
    x: f32,
    /// Its roof, down the bench.
    y: f32,
    /// The width of its shell.
    w: f32,
    /// The distance to the tower beside it, which its bridges reach across.
    jump: f32,
    /// The skyline the block stands on.
    horizon: f32,
}

impl Tower {
    /// The height the tower stands above the skyline.
    fn tall(&self) -> f32 {
        self.horizon - self.y
    }

    /// Its two wall lines.
    fn walls(&self) -> (f32, f32) {
        (self.x - self.w / 2., self.x + self.w / 2.)
    }
}

pub(super) fn plot(b: &Bench, g: &mut G) {
    let (x_max, y_max) = (b.x, b.y);
    let horizon = y_max * 0.53;
    let deep = (y_max / 130.).min(1.85);
    let wet = b.c.activity();
    g.part(Part::Plate, |g| {
        b.path(
            g,
            &[(-x_max, horizon), (x_max, horizon)],
            0.42,
            1.15,
            Ink::Muted,
        );
    });
    let roofs = count(2. * x_max / 19., 12., 42.) as usize;
    g.part(Part::Plate, |g| skyline(b, g, x_max, horizon, deep, roofs));
    towers(b, g, x_max, y_max, horizon, deep);
    if y_max > 178. {
        g.part(Part::Plate, |g| bands(b, g, x_max, y_max));
        buses(b, g, x_max, y_max);
    }
    if y_max > 170. {
        g.part(Part::Plate, |g| sign(b, g, x_max, y_max));
    }
    rain(b, g, x_max, y_max, wet);
}

/// The distant skyline behind the block: a wall of roofs with their own window
/// pitch, drawn flat so the towers in front of them stand out.
fn skyline(b: &Bench, g: &mut G, x_max: f32, horizon: f32, deep: f32, n: usize) {
    let w = 2. * x_max / n as f32;
    for j in 0..n {
        let j = j as i32;
        let x = -x_max + j as f32 * w;
        let tall = deep * (25. + stage::hash(j, 1) * 69.);
        b.rect(g, (x, horizon - tall), (w - 1., tall), 0.058, Ink::Primary);
        b.path(
            g,
            &[
                (x, horizon),
                (x, horizon - tall),
                (x + w - 1., horizon - tall),
            ],
            0.17,
            0.86,
            Ink::Primary,
        );
        for k in 0..6 {
            b.rect(
                g,
                (x + w * 0.22, horizon - tall + 5. + k as f32 * 3.),
                ((w * 0.4).min(6.), 1.),
                0.18 * stage::hash(k, j),
                Ink::Primary,
            );
        }
    }
}

/// The five towers of the block.
fn towers(b: &Bench, g: &mut G, x_max: f32, y_max: f32, horizon: f32, deep: f32) {
    let spread = (x_max / 116.).min(2.6);
    let w = (32. * spread).min(36.);
    let jump = 41. * spread;
    for j in 0..5 {
        let x = (j as f32 - 2.) * jump;
        let tall = (y_max * 1.19).min(
            deep * TOWERS[j as usize] + (y_max - 240.).max(0.) * (0.55 + stage::hash(j, 19) * 0.43),
        );
        let tower = Tower {
            j,
            x,
            y: horizon - tall,
            w,
            jump,
            horizon,
        };
        shell(b, g, &tower);
        floors(b, g, &tower);
        flats(b, g, &tower);
        landings(b, g, &tower);
        cage(b, g, &tower);
        streaks(b, g, &tower, y_max);
    }
}

/// A tower's own body: its shell, the pole on its roof and the beacon a blocked
/// agent lights there.
fn shell(b: &Bench, g: &mut G, tower: &Tower) {
    let Tower {
        j, x, y, horizon, ..
    } = *tower;
    let (t, e) = tower.walls();
    let outline = [
        (t, horizon),
        (t, y + 14.),
        (t + 6., y + 8.),
        (t + 6., y),
        (e - 8., y),
        (e - 8., y + 9.),
        (e, y + 14.),
        (e, horizon),
    ];
    b.fill(g, &outline, 0.13, Ink::Primary);
    b.path(g, &outline, 0.46, 1.1, Ink::Primary);
    b.rect(
        g,
        (t + 2., y + 16.),
        (4., tower.tall() - 18.),
        0.13,
        Ink::Primary,
    );
    let pole = 14. + stage::hash(j, 33) * 19.;
    b.line(g, (x, y), (x, y - pole), 0.56, 1.11, Ink::Primary);
    for k in 0..3 {
        b.line(
            g,
            (x - 6., y - k as f32 * 4. - 3.),
            (x + 5., y - k as f32 * 4. - 3.),
            0.41,
            1.08,
            Ink::Muted,
        );
    }
    if b.c.count(AgentStatus::Blocked) as i32 > j {
        b.light(g, (x, y - pole), 6., 0.6, Ink::Blocked);
    } else {
        b.dot(g, (x, y - pole), 2., 0.48, Ink::Muted);
    }
}

/// The floors of one tower: a lit strip at every window band and the side lamp
/// the corridor shows from outside.
fn floors(b: &Bench, g: &mut G, tower: &Tower) {
    let Tower { j, y, w, .. } = *tower;
    let (t, e) = tower.walls();
    for f in 0..(((tower.tall() - 20.) / 6.).floor().min(70.)) as usize {
        let l = y + 17. + f as f32 * 6.;
        b.rect(
            g,
            (t + 7., l),
            (w - 10., 1.2),
            0.1 + 0.1 * stage::hash(f as i32, j),
            Ink::Primary,
        );
        if stage::hash(j + 4, f as i32) > 0.58 {
            b.rect(g, (e - 6., l), (3., 2.), 0.49, Ink::Muted);
        }
    }
}

/// The eight apartments: the block's first forty address slots, one mark for
/// each agent, and the rest drawn dark.
fn flats(b: &Bench, g: &mut G, tower: &Tower) {
    let Tower { j, x, y, .. } = *tower;
    for k in 0..FLATS {
        let u = x + if k % 2 == 1 { 6. } else { -5. };
        let v = y + 20. + (k / 2) as f32 * ((tower.tall() - 30.) / 3.).min(265.);
        match b.c.slots().get(k * 5 + j as usize).copied() {
            Some(status) => {
                let tint = ink(status);
                b.rect(g, (u - 4., v - 3.), (8., 6.), 0.21, tint);
                mark(b, g, (u, v), 2.9, status, 1.);
                if status == AgentStatus::Working {
                    b.rect(g, (u - 4., v + 4.), (8., 1.2), 0.54, tint);
                }
            }
            None => b.rect(g, (u - 3., v - 2.), (6., 4.), 0.08, Ink::Primary),
        }
    }
}

/// The service landings a tall tower is worth: a floor plate every ninety-four
/// units with its lamps working along it, and the bridges that reach across to
/// the tower beside it.
fn landings(b: &Bench, g: &mut G, tower: &Tower) {
    let Tower {
        j, jump, horizon, ..
    } = *tower;
    let (t, e) = tower.walls();
    for m in 0..((tower.tall() / 94.).floor().min(6.)) as usize {
        let z = tower.y + 79. + m as f32 * 94.;
        let plate = [
            (t - 3., z - 5.),
            (e + 4., z - 5.),
            (e + 4., z),
            (t - 3., z),
            (t - 3., z - 5.),
        ];
        b.path(g, &plate, 0.4, 0.95, Ink::Primary);
        for f in 0..5 {
            b.rect(
                g,
                (t + f as f32 * 6., z - 4.),
                (3., 2.5),
                0.18 + 0.41
                    * b.load
                    * peak(f64::from(j) + m as f64 + f as f64 - 3. * f64::from(b.q)),
                Ink::Muted,
            );
        }
        b.line(g, (t - 3., z), (t + 5., z + 9.), 0.37, 1., Ink::Primary);
        b.line(g, (e + 4., z), (e - 5., z + 9.), 0.37, 1., Ink::Primary);
        if j < 4 && z > horizon - 85. {
            b.line(g, (e, z), (e + jump - tower.w, z), 0.55, 1.42, Ink::Muted);
        }
    }
}

/// The maintenance cage a tall tower carries, slung on its cable and riding the
/// fleet's sway.
fn cage(b: &Bench, g: &mut G, tower: &Tower) {
    let Tower { j, y, horizon, .. } = *tower;
    let tall = tower.tall();
    if tall <= 92. {
        return;
    }
    let (t, _) = tower.walls();
    let cy = y + 22. + (tall - 36.) * (0.5 + 0.45 * b.sway(j as f32 * 1.5, 2));
    b.line(
        g,
        (t + 3., y + 13.),
        (t + 3., horizon - 1.),
        0.28,
        0.85,
        Ink::Primary,
    );
    b.rect(g, (t, cy), (6., 8.), 0.58, Ink::Muted);
    b.rect(g, (t + 1., cy - 3.), (4., 1.), 0.44, Ink::Primary);
}

/// The rain streaking across one tower's face, thicker where the street below it
/// is: a wetter fleet draws more of it.
fn streaks(b: &Bench, g: &mut G, tower: &Tower, y_max: f32) {
    let Tower {
        j, x, w, horizon, ..
    } = *tower;
    for k in 0..14 {
        let z = (k as f32 + 0.7) / 15.;
        let streak = (w * (1. - z) * 0.65 + 2.) * (0.45 + 0.55 * stage::hash(k, j));
        b.rect(
            g,
            (
                x - streak / 2. + 5. * (2. * b.q + k as f32 + j as f32).sin(),
                horizon + (y_max - horizon) * z,
            ),
            (streak, 1.3 + 0.9 * stage::hash(j, k)),
            0.33 * (1. - z),
            if k % 3 != 0 { Ink::Muted } else { Ink::Primary },
        );
    }
}

/// The high atmosphere: a stack of bands over the city, which only a tall gap
/// has room for.
fn bands(b: &Bench, g: &mut G, x_max: f32, y_max: f32) {
    for j in 0..((y_max - 120.) / 86.).floor().min(5.) as usize {
        let j = j as f32;
        let yy = -y_max * 0.96 + (j + 0.8) * 45.;
        let d = if j as usize % 2 == 1 { 1. } else { -1. } * x_max * 0.59;
        let band = sample(32, |t, _| {
            (
                2. * x_max * t - x_max,
                yy - 9. * (t * PI).cos() + 3. * (t * 12. + j).sin(),
            )
        });
        b.path(g, &band, 0.18, 1., Ink::Primary);
        for p in 0..9 {
            b.line(
                g,
                (d - 28. + p as f32 * 6., yy - 17.),
                (d - 25. + p as f32 * 6., yy - 14.),
                0.27,
                0.85,
                Ink::Muted,
            );
        }
    }
}

/// The elevated night buses: a pod on each line, crossing the sky above the
/// towers as the loop turns.
fn buses(b: &Bench, g: &mut G, x_max: f32, y_max: f32) {
    for k in 0..((y_max / 155.).floor().min(4.)) as usize {
        let k = k as f32;
        let sky = -y_max * 0.44 + 51. * k;
        let xx = x_max * 0.77 * (b.q + k).sin();
        b.rect(g, (xx - 11., sky - 4.), (22., 6.), 0.17, Ink::Muted);
        let pod = [
            (xx - 17., sky),
            (xx - 8., sky - 5.),
            (xx + 9., sky - 5.),
            (xx + 16., sky),
            (xx + 7., sky + 3.),
            (xx - 13., sky + 3.),
            (xx - 17., sky),
        ];
        b.path(g, &pod, 0.35, 0.95, Ink::Muted);
        b.line(g, (xx - 12., sky), (xx + 9., sky), 0.55, 1.22, Ink::Muted);
    }
}

/// The hanging sign over the street, swinging on the fleet's sway: the one mark
/// of the study that says the panel is a district rather than a diagram.
fn sign(b: &Bench, g: &mut G, x_max: f32, y_max: f32) {
    let x = 34. * b.sway(PI / 2., 2);
    let y = -y_max * 0.74;
    b.path(
        g,
        &[(-x_max, y - 17.), (x_max, y - 17.)],
        0.19,
        0.8,
        Ink::Primary,
    );
    let board = [
        (x - 21., y),
        (x - 12., y - 6.),
        (x + 14., y - 6.),
        (x + 22., y),
        (x + 12., y + 4.),
        (x - 16., y + 4.),
        (x - 21., y),
    ];
    b.path(g, &board, 0.42, 1.1, Ink::Primary);
    for k in -2..=2 {
        b.dot(g, (x + 5. * k as f32, y), 2., 0.47, Ink::Muted);
    }
    b.line(g, (x, y - 17.), (x, y - 6.), 0.51, 1., Ink::Primary);
}

/// The rain: only the descending half of each orbit is visible, so no drop
/// resets at the top of its fall. A working fleet brings it down harder.
fn rain(b: &Bench, g: &mut G, x_max: f32, y_max: f32, wet: f32) {
    let drops = count(145. + wet * 126. + x_max * 0.19 + y_max * 0.22, 138., 420.) as usize;
    for j in 0..drops {
        let j = j as i32;
        let theta = b.q * (1 + j % 3) as f32 + TAU * stage::hash(j, 9);
        let fall = stage::clamp(theta.cos() * 2.);
        let y = y_max * theta.sin();
        let x = (2. * stage::hash(j, 4) - 1.) * x_max - 0.12 * y;
        let reach = 6. + stage::hash(j, 21) * 11.;
        let heavy = if j % 3 == 0 { 1. } else { b.load };
        b.line(
            g,
            (x, y),
            (x - 1.6, y + reach),
            fall * (0.1 + 0.18 * stage::hash(j, 5)) * heavy,
            0.73,
            Ink::Primary,
        );
    }
}
