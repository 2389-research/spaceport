//! Snowpack: a snowfield of ridged drifts under a flat sun, with the fleet
//! setting the wind that crosses it.
//!
//! Every range is a row of stakes, each with a lit front face and a lee face and
//! a snowline broken along its flank, so the height of the drifts reads as the
//! gap's height and their width as its width. Amber plow lamps run along the
//! contours with a marked stake for each counted agent, and the wind carries the
//! snow further the harder the fleet works.

use crate::ambient::bench::{
    Bench, count, fill, light, line, path, plate, sample, seed, ticks, turn, under,
};
use crate::ambient::draw::{G, Ink, Part};

/// The stakes each range's snowline is broken into.
const SNOWLINE: usize = 10;
/// The streaks the wind drives across the field at most.
const STREAKS: f64 = 410.;

pub(super) fn plot(g: &mut G, bench: Bench) {
    let q = turn(g);
    let (across, down) = (bench.across(), bench.down());
    let ranges = count(down / 66. + 0.9, 2, 10);
    let columns = count(across / 66., 1, 10);
    let sun = (across * 0.45, -down * 0.78 + 14.);
    // The sun: nineteen rays either side of its own middle, longer across than
    // down, so it reads as a flat sun over the horizon.
    g.part(Part::Plate, |g| {
        for j in -9..=9 {
            let reach = (100. - (j * j) as f64).sqrt() * 3.2;
            line(
                g,
                bench,
                (sun.0 - reach, sun.1 + j as f64 * 3.),
                (sun.0 + reach, sun.1 + j as f64 * 3.),
                0.44,
                1.5,
                Ink::Muted,
            );
        }
    });
    for row in 0..ranges {
        let base = -down + 2. * down * (row + 1) as f64 / (ranges as f64 + 0.48);
        let height = down * 1.68 / ranges as f64;
        for j in 0..columns + 1 {
            // The row's stakes are shifted a fraction of a column each range, so
            // the ridges do not line up into a grid.
            let x =
                across * ((j as f64 + (0.26 * row as f64) % 1.) / columns as f64 * 2. - 1.) + 19.;
            let y = base - height * (0.61 + seed(j as i32, row as i32 + 3) * 0.49);
            stake(
                g,
                bench,
                Stake {
                    peak: (x, y),
                    base,
                    slope: 1.23 * across / columns as f64,
                    height,
                },
            );
        }
    }
    contours(g, bench, q);
    streaks(g, bench, q);
}

/// One stake of the field: the peak it rises to, the base it stands on, and how
/// wide and how tall its two faces are.
#[derive(Clone, Copy)]
struct Stake {
    peak: (f64, f64),
    base: f64,
    slope: f64,
    height: f64,
}

/// A stake drawn as a lit front face, a lee face, the four contours down its
/// flank, and the snow gathered over its peak.
fn stake(g: &mut G, bench: Bench, stake: Stake) {
    let Stake {
        peak: (x, y),
        base,
        slope,
        height,
    } = stake;
    let left = (x - slope, base);
    let right = (x + slope, base);
    let foot = (x - slope * 0.12, base + 5.);
    plate(
        g,
        bench,
        &[(x, y), left, foot],
        0.15,
        0.46,
        Ink::Primary,
        1.16,
    );
    plate(
        g,
        bench,
        &[(x, y), right, foot],
        0.048,
        0.34,
        Ink::Primary,
        0.91,
    );
    for i in 1..SNOWLINE {
        let t = i as f64 / SNOWLINE as f64;
        let sheer = [
            (x - slope * t, y + (base - y) * t),
            (x - slope * 0.56 * t, y + (base - y) * t * 0.85),
            (x - slope * 0.13 * t, y + (base - y) * t * 1.07),
        ];
        path(g, bench, &sheer, 0.22, 0.87, Ink::Primary);
    }
    // The snowline: a cap that follows the peak down its lee face, its own edges
    // set back from the stake's.
    let cap = 0.32;
    let snow = [
        (x, y),
        (x - slope * cap, y + cap * (base - y)),
        (x - slope * 0.14, y + 0.24 * height),
        (x, y + 0.42 * height),
        (x + slope * 0.17, y + 0.2 * height),
        (x + slope * 0.34, y + 0.34 * (base - y)),
    ];
    fill(g, bench, &snow, 0.21, Ink::Muted);
}

/// The contours the plow lamps run along, one per level, each carrying a marked
/// stake for every agent of its own share of the fleet.
fn contours(g: &mut G, bench: Bench, q: f64) {
    let (across, down) = (bench.across(), bench.down());
    let levels = count(down / 111., 1, 9);
    for i in 0..levels {
        let at = |t: f64| {
            (
                across * (1.84 * t - 0.92),
                down * 0.73 - i as f64 * 1.38 * down / levels as f64
                    + 10. * (4. * t + i as f64).sin(),
            )
        };
        g.part(Part::Hud, |g| {
            let contour = sample(32, |t, _| at(t));
            path(g, bench, &contour, 0.58, 1.27, Ink::Muted);
        });
        let marks = bench.partition(i, levels);
        ticks(g, bench, marks, 2.55, |g, bench, t, j| {
            let (x, y) = at(t);
            line(g, bench, (x, y + 3.), (x, y - 10.), 0.48, 1., Ink::Primary);
            (x, y - 6. - (j % 2) as f64 * 6.)
        });
        let lamp = at(0.5 + 0.44 * bench.sway(q, i as f64, 3));
        light(g, bench, lamp, 6., 0.6, Ink::Muted);
    }
}

/// The wind: a drift of streaks carried across the field, further the harder the
/// fleet works, each one only as bright as its own travel faces it.
fn streaks(g: &mut G, bench: Bench, q: f64) {
    let (across, down) = (bench.across(), bench.down());
    let load = bench.load();
    for j in 0..under(STREAKS.min(120. + 0.2 * (across + down))) {
        let phase = q * (1. + (j % 3) as f64) + j as f64 * 1.46;
        let x = (seed(j as i32, 15) * 2. - 1.) * across - 17. * load * phase.sin();
        let y = down * phase.sin();
        let bright = (phase.cos() * 2.).clamp(0., 1.)
            * (0.3 + 0.27 * seed(j as i32, 10))
            * if j % 3 != 0 { load } else { 1. };
        line(
            g,
            bench,
            (x, y),
            (x - load * 7., y + 2.),
            bright,
            1.15,
            Ink::Primary,
        );
    }
}

#[cfg(test)]
mod tests;
