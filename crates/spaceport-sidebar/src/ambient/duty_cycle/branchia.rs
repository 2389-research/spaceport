//! Branchia: an Oru physician's gill graft — paired lamellae that open a little
//! later than their neighbour, with blood returning along the margin.
//!
//! Each rib's leading edge is bowed out by the loop's breath and trails a
//! returning edge behind it, so the two banks show the lag between their flow
//! loops. A roomy panel earns the fine ribs between the coarse ones.

use super::super::{
    draw::{G, Ink, Part, arc_points},
    stage::TAU,
};
use super::{Bench, peak};
use core::f32::consts::PI;

/// The ribs along one bank. Each one opens a little later than the last, so the
/// whole bank breathes as a wave.
const RIBS: i32 = 26;

/// One tap of a rib's edge: how far along the rib it lies, the slight overshoot
/// across it, the sag down its length, and the extra drop a returning edge
/// carries.
type Tap = (f32, f32, f32, f32);

pub(super) fn plot(g: &mut G<'_>) {
    let mut g = Bench::of(g);
    let front = taps(14, false);
    let back = taps(9, true);
    for s in [-1., 1.] {
        let mut tips = Vec::with_capacity(RIBS as usize + 1);
        for i in 0..=RIBS {
            let t = i as f32 / RIBS as f32;
            let opening = g.q * 2. - t * 3.8;
            let breath = opening.sin();
            let y = -68. + t * 141.;
            // The rib's own bulge, which the handoff raises to a fractional
            // power: it is clamped at the rib's ends, where the sine of a whole
            // number of half turns lands a hair either side of zero.
            let rib = (PI * t).sin().max(0.);
            let base = 8. + 4. * rib;
            let length = 24. + 49. * rib.powf(0.62) + 8. * breath;
            let bow = 21. + 19. * rib;
            let trace = |(u, dx, dy, off): Tap| {
                (
                    s * (base + u * length + dx),
                    y - bow * dy + u * 12. * breath + u * t * 19. + off,
                )
            };
            let edge: Vec<(f32, f32)> = front.iter().copied().map(trace).collect();
            let tip = edge[edge.len() - 1];
            let v = peak(opening - 0.8);
            tips.push(tip);
            if i % 2 == 1 && g.fine <= 0. {
                continue;
            }
            let alpha = if i % 2 == 1 { g.fine } else { 1. };
            let mut lamella = edge.clone();
            lamella.extend(back.iter().copied().map(trace));
            g.fill(&lamella, alpha * (0.08 + 0.12 * v), Ink::Primary);
            let width = if i % 3 == 0 { 1.7 } else { 1. };
            g.path(&edge, alpha * (0.23 + 0.36 * v), width, Ink::Primary);
            let u = 0.5 + 0.46 * opening.sin();
            let vein = trace((u, 6. * (PI * u).sin(), (u * 2.25).sin(), 0.));
            g.dot(vein, 1.7 + 1.4 * v, alpha * 0.56, Ink::Muted);
            if i % 3 == 0 {
                g.line(tip, (tip.0 + s * 4., tip.1 - 2.), 0.5, 1., Ink::Muted);
            }
        }
        g.ray(&tips, 0.55, 1.2, Ink::Primary);
        let traced: Vec<(f32, f32)> = tips.iter().map(|&(x, y)| (x + s * 6., y)).collect();
        g.path(&traced, g.fine * 0.25, 0.8, Ink::Muted);
        g.part(Part::Hud, |g| {
            for i in 0..11 {
                let y = i as f32 * 12. - 58.;
                let glyph = [(s * 3., y - 3.), (s * 8., y), (s * 4., y + 4.)];
                g.path(
                    &glyph,
                    0.38 + 0.22 * (g.q * 2. - i as f32).cos(),
                    1.65,
                    Ink::Muted,
                );
            }
        });
        g.part(Part::Plate, |g| {
            let hold = [
                (s * 2., -64.),
                (s * 10., -80.),
                (s * 22., -91.),
                (s * 33., -91.),
            ];
            g.path(&hold, 0.47, 1., Ink::Primary);
            g.light((33. * s, -91.), 5., 0.52, Ink::Muted);
            let foot = [
                (s * 4., 70.),
                (s * 14., 84.),
                (s * 39., 93.),
                (s * 58., 93.),
            ];
            g.path(&foot, 0.4, 1., Ink::Primary);
        });
        g.part(Part::Hud, |g| {
            for j in 0..19 {
                let tall = if j % 3 == 0 { 3. } else { 1. };
                let at = (99. * s, -49. + 6. * j as f32);
                g.rect(at, (tall, 1.3), 0.36 * g.fine, Ink::Primary);
            }
        });
    }
    g.part(Part::Hud, |g| {
        let spine = [(0., -74.), (0., 77.)];
        g.ray(&spine, 0.38, 1.5, Ink::Muted);
        g.light((0., 55. * (g.q * 2.).sin()), 9., 0.56, Ink::Muted);
        let bowl = arc_points(0., 79., 7., 0., TAU, 16, 0.65);
        g.path(&bowl, 0.58, 1.4, Ink::Muted);
    });
}

/// The taps one rib's edge is drawn through, sampled once for every rib: the
/// rib's coordinate along its length and the three offsets that bow it.
fn taps(n: usize, back: bool) -> Vec<Tap> {
    (0..=n)
        .map(|i| {
            let f = i as f32 / n as f32;
            let u = if back { 1. - f } else { f };
            let off = if back { 4. * (PI * f).sin() } else { 0. };
            (u, 6. * (PI * u).sin(), (u * 2.25).sin(), off)
        })
        .collect()
}
