//! Fenlight: marsh reeds and the fireflies the fleet keeps over the water.
//!
//! Each counted agent has a firefly. A working insect ranges further above the
//! reeds and pulls a luminous tail behind it; a still one hovers closer to the
//! bank. The water records each passing light as a short chain of reflected
//! glints, and each bank of reeds stands lower than the one behind it, so the
//! marsh reads in layers.

use super::support::{Cell, grid};
use crate::ambient::bench::{
    Bench, count, light, line, mark, path, peak, plate, rect, sample, seed, status_ink, turn,
};
use crate::ambient::draw::{G, Ink, Part};
use spaceport_client::protocol::AgentStatus;

/// The steps one reed is drawn in.
const STEM: usize = 7;
/// The glints each firefly leaves on the water.
const GLINTS: usize = 3;

pub(super) fn plot(g: &mut G, bench: Bench) {
    let (across, down) = (bench.across(), bench.down());
    let shore = down * 0.78;
    let banks = count(down / 148. + 0.35, 1, 8);
    for i in 0..banks {
        let water = shore - i as f64 * down * 1.69 / banks as f64;
        reeds(g, bench, Bank { water, i, banks });
        g.part(Part::Plate, |g| {
            line(
                g,
                bench,
                (-across, water),
                (across, water),
                0.41,
                0.96,
                Ink::Primary,
            );
        });
    }
    fireflies(g, bench, shore);
}

/// One bank of the marsh: where its waterline lies, which bank it is from the
/// near shore, and how many banks the gap is given.
#[derive(Clone, Copy)]
struct Bank {
    water: f64,
    i: usize,
    banks: usize,
}

/// One bank of reeds: a stand whose stalks sway on the loop and lean with the
/// fleet's work, with a seed head on every third and a lit tip on every fourth.
fn reeds(g: &mut G, bench: Bench, bank: Bank) {
    let Bank { water, i, banks } = bank;
    let (q, load) = (turn(g), bench.load());
    let (across, down) = (bench.across(), bench.down());
    let n = count(2. * across / 7., 23, 95);
    for j in 0..n {
        let x = across * (2. * j as f64 / n as f64 - 1.);
        let height = (0.13 + 0.76 * seed(j as i32, i as i32 + 1)) * 180f64.min(down / banks as f64);
        let lean = (9. + 12. * load) * (q + j as f64 * 0.17 + i as f64).sin();
        let stem = |t: f64| (x + lean * t * t, water - t * height);
        let stalk = sample(STEM, |t, _| stem(t));
        let a = 0.22 + 0.29 * seed(j as i32, i as i32);
        path(g, bench, &stalk, a, 1., Ink::Primary);
        if j % 4 == 0 {
            line(g, bench, stem(0.78), stem(1.), 0.51, 3.1, Ink::Muted);
        }
        if j % 3 == 1 {
            let (tip_x, tip_y) = stem(0.4);
            let head = [
                (tip_x, tip_y),
                (tip_x - 7., tip_y - 9.),
                (tip_x - 10., tip_y - 26.),
                (tip_x - 4., tip_y - 15.),
            ];
            plate(g, bench, &head, 0.16, 0.27, Ink::Primary, 0.8);
        }
    }
}

/// The fireflies: one per counted agent, on the lattice its own place divides
/// into, a working one trailing a lit tail and every one recorded on the water
/// below.
fn fireflies(g: &mut G, bench: Bench, shore: f64) {
    let (down, q) = (bench.down(), turn(g));
    for cell in grid(bench, bench.mark_count()) {
        let Cell {
            x,
            y,
            dx,
            dy,
            j,
            slot,
        } = cell;
        let phase = j as f64 * 2.41;
        let range = if slot == AgentStatus::Working {
            1.
        } else {
            0.29
        };
        let fly = |a: f64| {
            (
                x + 0.37 * dx * range * (a * 2. + phase).sin(),
                y * 0.75 - down * 0.17 + 0.35 * dy * range * (a * 3. + phase).cos(),
            )
        };
        let (u, v) = fly(q);
        let ink = status_ink(slot);
        if slot == AgentStatus::Working {
            let tail = sample(12, |t, _| fly(q - t * 0.53));
            path(g, bench, &tail, 0.39, 1.15, ink);
        }
        light(
            g,
            bench,
            (u, v),
            8. + 5. * range * peak(q * 3. + phase),
            0.6,
            ink,
        );
        mark(g, bench, (u, v), 2.5, slot, 1.);
        for h in 0..GLINTS {
            let at = (
                u - 3. + 2. * (phase + q + h as f64).sin(),
                shore + (0.036 + h as f64 * 0.068) * down + 4. * (j as f64).sin(),
            );
            rect(
                g,
                bench,
                at,
                (6. - h as f64, 1.25),
                0.37 - h as f64 * 0.07,
                ink,
            );
        }
    }
}

#[cfg(test)]
mod tests;
