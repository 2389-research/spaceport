//! Pennon: a jointed sky dragon flying on the gap's long axis, carrying a string
//! of weather tags.
//!
//! The spine is one long body whose bend travels down it as the fleet takes up
//! work, and every section is drawn on its own tangent and normal, so the body
//! turns without a seam wherever the gap's shape puts it. A busy watch sends a
//! stronger bend down the body and opens its fins, and the fleet's marks fly
//! beside it along the same spine.

use crate::ambient::bench::{
    Bench, SIGN, TURN, count, dust, light, path, plate, sample, ticks, turn,
};
use crate::ambient::draw::{G, Ink};

/// The sections the body is jointed into, fewest and most, whatever the gap's
/// long axis holds.
const SECTIONS: [usize; 2] = [18, 102];
/// The streamers trailing the tail.
const STREAMERS: i32 = 2;
/// The marks the body carries before it draws its tags compactly and tighter.
const COMPACT: usize = 22;

pub(super) fn plot(g: &mut G, bench: Bench) {
    let (across, down, q) = (bench.across(), bench.down(), turn(g));
    let load = bench.load();
    dust(g, bench, 78, 12);
    let spine = Spine {
        vertical: down >= across,
        long: across.max(down),
        short: across.min(down),
        bends: count(across.max(down) / 180. + 0.65, 1, 7),
        q,
    };
    let n = count(spine.long / 7., SECTIONS[0], SECTIONS[1]);
    // The streamers off the tail, trailing the body's own frame.
    for j in -STREAMERS..=STREAMERS {
        let trail = sample(14, |t, _| {
            spine.local(
                bench,
                1.,
                39. * t,
                j as f64 * 4. + (2. + 5. * load) * t * (t * 6. + q * 3. + j as f64).sin(),
            )
        });
        path(g, bench, &trail, 0.53, 0.94, Ink::Muted);
    }
    // The body: one plate per joint, tail first, and a pair of fins on every
    // third.
    for j in (0..n).rev() {
        let t = j as f64 / n as f64;
        let r = 17. * (1. - 0.75 * t);
        let next = (j + 1) as f64 / n as f64;
        plate(
            g,
            bench,
            &[
                spine.local(bench, t, 0., -r),
                spine.local(bench, t, -3., 0.),
                spine.local(bench, t, 0., r),
                spine.local(bench, next, 2., r * 0.93),
                spine.local(bench, next, 2., -r * 0.93),
            ],
            if j % 3 != 0 { 0.105 } else { 0.21 },
            0.47,
            if j % 4 != 0 { Ink::Primary } else { Ink::Muted },
            1.22,
        );
        if j % 3 == 0 {
            for s in SIGN {
                plate(
                    g,
                    bench,
                    &[
                        spine.local(bench, t, 0., r * s),
                        spine.local(bench, t, 12., (r + 11. + 6. * load) * s),
                        spine.local(bench, next, 2., r * 0.8 * s),
                    ],
                    0.14,
                    0.45,
                    Ink::Muted,
                    1.22,
                );
            }
        }
    }
    head(g, bench, spine);
    // The fleet's marks beside the body, compact and tighter once a full shift
    // is flying.
    let compact = bench.mark_count() > COMPACT;
    ticks(
        g,
        bench,
        bench.marks(),
        if compact { 2.11 } else { 3.02 },
        |_, _, t, j| {
            let offset = match (compact, j % 2) {
                (true, 1) => 6.,
                (true, _) => -6.,
                (false, _) => 0.,
            };
            spine.local(bench, 0.036 + t * 0.9, 0., offset)
        },
    );
}

/// The dragon's spine: the gap's long axis it flies on, the short one its bend
/// swings across, and the loop's angle and wave count that bend travels at.
#[derive(Clone, Copy)]
struct Spine {
    /// Whether the body flies down the gap rather than across it.
    vertical: bool,
    /// The gap's long and short half-extents in local units.
    long: f64,
    short: f64,
    /// How many bends the body's wave travels, along its long axis.
    bends: usize,
    /// The loop's angle at this frame.
    q: f64,
}

impl Spine {
    /// The body's own middle line `t` along it: how far it bends off the long
    /// axis, and how far along that axis it has reached.
    fn back(self, bench: Bench, t: f64) -> (f64, f64) {
        let along = (self.long - 47.) * (2. * t - 1.);
        let bend = 0.39 * self.short * (t * TURN * self.bends as f64 + self.q).sin()
            + 0.15 * self.short * bench.sway(self.q, 13. * t, 3);
        if self.vertical {
            (bend, along)
        } else {
            (along, bend)
        }
    }

    /// The point `along` the section's own tangent and `across` its normal at `t`
    /// along the spine, both taken on the bend's finite difference there: how
    /// every part of the body is laid out against it.
    fn local(self, bench: Bench, t: f64, along: f64, across: f64) -> (f64, f64) {
        let (x, y) = self.back(bench, t);
        let (ax, ay) = self.back(bench, t + 0.001);
        let (bx, by) = self.back(bench, t - 0.001);
        let angle = (ay - by).atan2(ax - bx);
        (
            x + along * angle.cos() - across * angle.sin(),
            y + along * angle.sin() + across * angle.cos(),
        )
    }
}

/// The dragon's head: its horns, its whiskers, the plate they sit on and the
/// light in each eye.
fn head(g: &mut G, bench: Bench, spine: Spine) {
    for s in SIGN {
        path(
            g,
            bench,
            &[
                spine.local(bench, 0., -21., s * 10.),
                spine.local(bench, 0., -39., s * 22.),
                spine.local(bench, 0., -14., s * 25.),
                spine.local(bench, 0., 10., s * 15.),
            ],
            0.59,
            1.7,
            Ink::Muted,
        );
        let whisker = sample(22, |t, _| {
            spine.local(
                bench,
                0.,
                -25. + 55. * t,
                s * (8. + 22. * t + 6. * (9. * t + spine.q).sin()),
            )
        });
        path(g, bench, &whisker, 0.48, 1.04, Ink::Primary);
    }
    plate(
        g,
        bench,
        &[
            spine.local(bench, 0., -36., -8.),
            spine.local(bench, 0., -19., -14.),
            spine.local(bench, 0., -7., -21.),
            spine.local(bench, 0., 6., -14.),
            spine.local(bench, 0., 6., 14.),
            spine.local(bench, 0., -7., 21.),
            spine.local(bench, 0., -19., 14.),
            spine.local(bench, 0., -36., 8.),
        ],
        0.19,
        0.6,
        Ink::Primary,
        1.22,
    );
    for s in SIGN {
        light(
            g,
            bench,
            spine.local(bench, 0., -15., 10. * s),
            6.,
            0.6,
            Ink::Muted,
        );
    }
}

#[cfg(test)]
mod tests;
