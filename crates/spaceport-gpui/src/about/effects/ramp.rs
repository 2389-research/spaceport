//! Colours taken from a short set of stops, so a layer's palette is a value
//! its maths returns rather than a table it indexes. Three stops hold what
//! every layer needs: a dark end, a bright one, and a hue between them.

use crate::contrast::{luminance, ratio};

/// `k` of the way from `from` to `to`, with `k` clamped to 0..1.
pub(in crate::about) fn mix(from: u32, to: u32, k: f32) -> u32 {
    let k = k.clamp(0., 1.);
    let channel = |shift: u32| {
        let from = ((from >> shift) & 0xff) as f32;
        let to = ((to >> shift) & 0xff) as f32;
        (from + (to - from) * k).round() as u32
    };
    (channel(16) << 16) | (channel(8) << 8) | channel(0)
}

/// The colour of `stops` at `v`: the first stop at 0, the last at 1, and the
/// mix of the two stops either side in between.
pub(in crate::about) fn ramp(stops: &[u32; 3], v: f32) -> u32 {
    let at = v.clamp(0., 1.) * (stops.len() - 1) as f32;
    let below = (at.floor() as usize).min(stops.len() - 2);
    mix(stops[below], stops[below + 1], at - below as f32)
}

/// `color` driven `gain` times as far from its own grey, keeping its hue and
/// very nearly its luminance.
///
/// A layer shows through a veil, so what it gains in saturation it does not
/// pay for in brightness: a dark stage has almost no contrast to spend on the
/// layers, and a stop that is merely lifted toward white spends it as a wash.
pub(in crate::about) fn saturate(color: u32, gain: f32) -> u32 {
    let channel = |shift: u32| ((color >> shift) & 0xff) as f32;
    // The grey the colour carries its luminance as, so the lift moves chroma
    // and leaves the light where it was.
    let grey = 0.2126 * channel(16) + 0.7152 * channel(8) + 0.0722 * channel(0);
    let lift = |shift: u32| {
        (grey + (channel(shift) - grey) * gain)
            .clamp(0., 255.)
            .round() as u32
    };
    (lift(16) << 16) | (lift(8) << 8) | lift(0)
}

/// Whether `ground` separates what is drawn on it by darkening: a ground
/// nearer white than black has room below it, and one nearer black has the
/// room above instead. Decided the way [`crate::contrast::ink`] decides which
/// way to move a colour off the chrome it is drawn on.
pub(in crate::about) fn darkens(ground: u32) -> bool {
    ratio(ground, 0x000000) >= ratio(ground, 0xffffff)
}

/// The positions [`horizon`] reads each layer's ramp at. A mix is brightest at
/// one of its own stops, but the darkest colour between two of them need not
/// be, so the search walks the ramp; a thousandth of it finds that turn to
/// well inside the rounding of the ratio it is read as.
const HORIZON_STOPS: usize = 1024;

/// The colour `layers` reach that stands furthest from `ground` once `veil` of
/// it is laid over: of everything the stage can show, the one an ink moved off
/// the ground to read reaches last, so the one text drawn over the stage is
/// worst off against.
pub(in crate::about) fn horizon(ground: u32, veil: f32, layers: &[&[u32; 3]]) -> u32 {
    let from = luminance(ground);
    let mut worst = (0., ground);
    for stops in layers {
        for step in 0..=HORIZON_STOPS {
            let hue = ramp(stops, step as f32 / HORIZON_STOPS as f32);
            let composite = mix(ground, hue, veil);
            let apart = (luminance(composite) - from).abs();
            if apart > worst.0 {
                worst = (apart, composite);
            }
        }
    }
    worst.1
}
