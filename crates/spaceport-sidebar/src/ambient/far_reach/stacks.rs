//! Stacks: the flight logs reshelved, each agent owning a volume of its own,
//! working spines rising out of the shelf and twin clasps marking a blocked
//! return.
//!
//! The shelves are added down the gap and the volumes across them, each by its
//! own count: a taller gap earns more decks and a wider one more room on each,
//! so a spine is only as wide as the share of the fleet the deck carries, and an
//! empty share keeps its shelf space explicit rather than stretching a
//! neighbour's volumes to fill it.

use crate::ambient::bench::{
    Bench, SIGN, Slice, count, line, mark, path, plate, polygon, rect, seed, status_ink, turn,
};
use crate::ambient::draw::{G, Ink, Part};
use spaceport_client::protocol::AgentStatus;

/// The most a spine is drawn across, in local units: a deck with few volumes
/// keeps them book-sized rather than widening them to the shelf.
const SPINE: f64 = 42.;
/// The local units the shelves stand in from the gap's own edges.
const MARGIN: f64 = 6.;
/// The height a volume's top is drawn at, as shares of the deck's pitch: the
/// shortest and the tallest a spine reads beside its neighbours.
const SHORT: f64 = 0.43;
const TALL: f64 = 0.73;
/// The shares of a spine's height its gilt lines are cut at.
const GILT: [f64; 4] = [0.09, 0.16, 0.84, 0.91];
/// The most the last volume of a deck leans out of the row, as a returned book
/// does: a share of its own width, up to this.
const LEAN: f64 = 10.;

pub(super) fn plot(g: &mut G, bench: Bench) {
    let (across, down, q) = (bench.across(), bench.down(), turn(g));
    let rows = count(down / 49. + 0.42, 2, 18);
    let pitch = (down * 2. - 16.) / rows as f64;
    for row in 0..rows {
        let shelf = bench.partition(row, rows);
        let base = -down + 8. + (row as f64 + 1.) * pitch;
        // A deck's rules: the board the volumes stand on and the shadow under
        // it, running the width of the shelf.
        line(
            g,
            bench,
            (-across + MARGIN, base),
            (across - MARGIN, base),
            0.57,
            2.14,
            Ink::Primary,
        );
        line(
            g,
            bench,
            (-across + MARGIN, base + 4.),
            (across - MARGIN, base + 4.),
            0.29,
            1.24,
            Ink::Muted,
        );
        g.part(Part::Plate, |g| {
            for s in SIGN {
                let bracket = [
                    (s * (across - 7.), base),
                    (s * (across - 7.), base - pitch * 0.79),
                    (s * (across - 13.), base - pitch * 0.85),
                ];
                path(g, bench, &bracket, 0.51, 1.32, Ink::Primary);
            }
        });
        volumes(g, bench, shelf, row as i32, base, pitch, q);
        // The truck the reshelved volumes ride on, crossing the deck at its own
        // share of the loop.
        let u = (across - 26.) * bench.sway(q, row as f64, 2);
        rect(g, bench, (u - 8., base - 2.), (16., 6.), 0.56, Ink::Muted);
        line(
            g,
            bench,
            (u - 14., base - 5.),
            (u + 14., base - 5.),
            0.6,
            1.3,
            Ink::Muted,
        );
    }
}

/// The volumes one deck carries: a plate for each of its own share of the fleet,
/// its gilt lines, the mark at its middle, and the clasps a blocked return keeps.
fn volumes(g: &mut G, bench: Bench, shelf: Slice<'_>, row: i32, base: f64, pitch: f64, q: f64) {
    let width = SPINE.min((bench.across() * 2. - 32.) / (shelf.len() as f64).max(1.));
    let start = -width * shelf.len() as f64 / 2.;
    for j in 0..shelf.len() {
        let status = shelf.get(j);
        let x = start + (j as f64 + 0.5) * width;
        let height = pitch * (SHORT + (TALL - SHORT) * seed(j as i32, row + 7));
        let r = width * 0.41;
        // A working volume has been pulled out a little, on the deck's own sway.
        let y = base
            - 3.
            - if status == AgentStatus::Working {
                pitch * (0.07 + 0.06 * bench.sway(q, j as f64, 3))
            } else {
                0.
            };
        let lean = if j == shelf.len() - 1 {
            LEAN.min(width * 0.2)
        } else {
            0.
        };
        plate(
            g,
            bench,
            &[
                (x - r, y),
                (x - r + lean, y - height),
                (x + r + lean, y - height),
                (x + r, y),
            ],
            0.132,
            0.55,
            status_ink(status),
            1.22,
        );
        for share in GILT {
            line(
                g,
                bench,
                (x - r + lean * share, y - height * share),
                (x + r + lean * share, y - height * share),
                0.46,
                1.18,
                status_ink(status),
            );
        }
        mark(
            g,
            bench,
            (x + lean * 0.5, y - height * 0.5),
            5f64.min(r * 0.64),
            status,
            1.,
        );
        // The title mark: geometric tooling on the spine, on nothing else.
        if width > 20. {
            let title = polygon((x + lean * 0.52, y - height * 0.5), 8., 4, 0.);
            path(g, bench, &title, 0.39, 0.94, Ink::Muted);
        }
        // A blocked return keeps its twin clasps, one either side of the mark.
        if status == AgentStatus::Blocked {
            for s in SIGN {
                rect(
                    g,
                    bench,
                    (x - r, y - height * 0.48 + s * 6.),
                    (r * 2., 2.),
                    0.56,
                    status_ink(status),
                );
            }
        }
    }
}

#[cfg(test)]
mod tests;
