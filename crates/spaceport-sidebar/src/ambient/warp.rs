//! A warp grid receding toward the top of the panel: horizontal rungs crowd
//! near the horizon while vertical rails run down the sides, and a plasma band
//! scans from the top to the foot each loop.

use super::{Ink, LOOP, MAX_ALPHA, Mark};

/// The rungs crossing the panel.
pub(super) const RUNGS: usize = 12;
/// The rails running down it.
const RAILS: usize = 6;
/// The rung and rail thickness, in pixels.
const LINE: f32 = 1.;
/// The nearest rung, and the far end where the grid meets the horizon.
const NEAR: f32 = 0.20;
const FAR: f32 = 0.03;
/// A rail is a constant wash down the panel, fainter than a rung at the front.
const RAIL: f32 = 0.07;
/// The plasma band's height in pixels and how strongly it shows.
const BAND: f32 = 36.;
const BAND_ALPHA: f32 = 0.08;

/// Where a rung sits at `t`, 0 at the horizon and 1 at the panel's foot: the
/// fractional part of the rung's own place plus the loop's phase, raised by a
/// power so the rungs crowd toward the horizon as a receding floor does.
pub(super) fn rung(place: f32, t: f32) -> f32 {
    (place + t / LOOP).fract().powf(2.2)
}

pub(super) fn marks(width: f32, height: f32, t: f32, ink: &Ink) -> Vec<Mark> {
    let mut marks = Vec::with_capacity(RUNGS + RAILS + 1);
    for index in 0..RUNGS {
        let depth = rung(index as f32 / RUNGS as f32, t);
        let alpha = (FAR + (NEAR - FAR) * depth).min(MAX_ALPHA);
        marks.push(Mark {
            x: 0.,
            y: depth * (height - LINE).max(0.),
            w: width,
            h: LINE.min(height),
            color: ink.accent,
            alpha,
        });
    }
    for index in 0..RAILS {
        let x = (index as f32 + 1.) / (RAILS as f32 + 1.) * (width - LINE).max(0.);
        marks.push(Mark {
            x,
            y: 0.,
            w: LINE.min(width),
            h: height,
            color: ink.accent,
            alpha: RAIL.min(MAX_ALPHA),
        });
    }
    let band = (t / LOOP).fract();
    let band_height = BAND.min(height);
    marks.push(Mark {
        x: 0.,
        y: band * (height - band_height).max(0.),
        w: width,
        h: band_height,
        color: ink.accent,
        alpha: BAND_ALPHA.min(MAX_ALPHA),
    });
    marks
}
