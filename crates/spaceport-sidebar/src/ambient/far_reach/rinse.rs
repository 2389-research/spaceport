//! Rinse: a chain of cradles carrying sealed sample jars under a spray bar,
//! with the fleet raising the jets and a blocked vessel keeping its clips.
//!
//! The chain is an oval whose long axis is the gap's own and whose short axis is
//! its fixed radius, so the same numbers stack down a portrait gap and spread
//! across a landscape one, and the return bend closes on itself without a seam.
//! Every counted agent is a jar on the chain, its own flush line above it and,
//! when it is blocked, its retaining clip below; the spray bars sit between the
//! two runs, and their jets reach further the harder the fleet is washing.

use crate::ambient::bench::{
    Arc, Bench, SIGN, TURN, arc, count, line, mark, path, peak, plate, sample, seed, status_ink,
    turn,
};
use crate::ambient::draw::{G, Ink, Part};
use spaceport_client::protocol::AgentStatus;

/// The chain's own radius, in local units: how far the jars swing out from the
/// run they ride.
const RING: f64 = 57.;
/// The rails the chain is drawn as, either side of its own ring.
const RAILS: [f64; 3] = [RING - 13., RING, RING + 13.];
/// The links the chain's length is marked off in.
const LINKS: i32 = 68;
/// The spray the chain passes through at most.
const JETS: i32 = 43;

pub(super) fn plot(g: &mut G, bench: Bench) {
    let (across, down, q) = (bench.across(), bench.down(), turn(g));
    let load = bench.load();
    // The chain is an oval: its long axis is the gap's and its short one its own
    // radius, so the same numbers stack down a portrait gap and spread across a
    // landscape one.
    let oval = Oval {
        vertical: down > across,
        along: across.max(down) - 44.,
    };
    g.part(Part::Plate, |g| {
        for r in RAILS {
            let rail = sample(84, |t, _| oval.at(t * TURN, r));
            path(g, bench, &rail, 0.36, 1., Ink::Primary);
        }
    });
    g.part(Part::Hud, |g| {
        for i in 0..LINKS {
            let angle = TURN * i as f64 / LINKS as f64;
            line(
                g,
                bench,
                oval.at(angle, RING - 7.),
                oval.at(angle, RING + 7.),
                0.3,
                1.5,
                Ink::Primary,
            );
        }
    });
    // The spray bars: one between every stretch of the chain, its jets reaching
    // out as the fleet takes up the wash.
    let bars = count(oval.along / 45., 2, 12);
    for j in 0..bars {
        let z = (2. * (j as f64 + 0.5) / bars as f64 - 1.) * oval.along;
        let pos = |w: f64, l: f64| {
            if oval.vertical {
                (w, z + l)
            } else {
                (z + l, w)
            }
        };
        for s in SIGN {
            line(
                g,
                bench,
                pos(17. * s, -8.),
                pos(17. * s, 8.),
                0.54,
                3.,
                Ink::Muted,
            );
            for u in -2..=2 {
                let reach = s * (35. + 6. * bench.sway(q, j as f64 + u as f64, 4));
                line(
                    g,
                    bench,
                    pos(19. * s, u as f64 * 2.),
                    pos(reach, u as f64 * 4.),
                    0.22 + 0.38 * load,
                    1.,
                    Ink::Muted,
                );
            }
        }
        line(
            g,
            bench,
            pos(-10., 0.),
            pos(10., 0.),
            0.49,
            1.7,
            Ink::Primary,
        );
    }
    jars(g, bench, oval, q);
    for i in 0..JETS {
        let a = TURN * seed(i, 1);
        let spray = oval.at(a, RING + 29. + 7. * (i as f64 * 4. + q * 2.).sin());
        arc(
            g,
            bench,
            Arc::ring(spray, 1. + seed(i, 2) * 4.).steps(10),
            0.18 + 0.38 * load * peak(i as f64 + q * 3.),
            0.91,
            Ink::Muted,
        );
    }
}

/// The oval the chain runs on: its long axis is the gap's own long axis, and its
/// short one its [`RING`] radius.
#[derive(Clone, Copy)]
struct Oval {
    /// Whether the chain runs down the gap rather than across it.
    vertical: bool,
    /// The chain's reach along its long axis, in local units.
    along: f64,
}

impl Oval {
    /// The point `a` radians round the chain, `r` out from its short axis.
    fn at(self, a: f64, r: f64) -> (f64, f64) {
        if self.vertical {
            (r * a.cos(), self.along * a.sin())
        } else {
            (self.along * a.cos(), r * a.sin())
        }
    }
}

/// Every counted agent as a sealed jar on the chain, its cradle's flush line
/// above it and, for a blocked vessel, the retaining clip below.
fn jars(g: &mut G, bench: Bench, oval: Oval, q: f64) {
    let marks = bench.marks();
    let n = marks.len();
    for j in 0..n {
        let status = marks.get(j);
        let angle = TURN * j as f64 / n as f64 + 0.33 * bench.sway(q, 0.3, 2);
        let (x, y) = oval.at(angle, RING);
        // A jar shrinks as the chain fills, so forty vessels still stand apart.
        let r = (165. / n as f64).min(10.);
        let jar = [
            (x - r, y - r * 0.65),
            (x - r * 0.48, y - r),
            (x - r * 0.48, y - 1.5 * r),
            (x + r * 0.48, y - 1.5 * r),
            (x + r * 0.48, y - r),
            (x + r, y - r * 0.65),
            (x + r, y + r),
            (x - r, y + r),
        ];
        plate(g, bench, &jar, 0.176, 0.6, status_ink(status), 1.22);
        line(
            g,
            bench,
            (x - r * 0.6, y - r * 1.56),
            (x + r * 0.6, y - r * 1.56),
            0.58,
            1.65,
            Ink::Primary,
        );
        mark(g, bench, (x, y), r * 0.56, status, 1.);
        if status == AgentStatus::Blocked {
            line(
                g,
                bench,
                (x - r, y + r * 1.42),
                (x + r, y + r * 1.42),
                0.57,
                1.5,
                status_ink(status),
            );
        }
    }
}

#[cfg(test)]
mod tests;
