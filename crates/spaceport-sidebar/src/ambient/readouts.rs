//! The part of a frame every study shares, in the order the handoff draws it:
//! bars down the panel's edges, the backlight behind the figure, and the
//! readouts that fill the room the figure does not use. A study adds its own
//! figure after these, so a panel reads as one instrument whatever is drawn on
//! it.
//!
//! Every group here is an ornamental: each is drawn in one [`Part`] of its own,
//! so `[sidebar] ambient_ornaments = "none"` takes the whole preamble away and
//! leaves the study's figure on the floor.

use super::{
    draw::{G, Ink, Part, Sweep, arc_trace},
    stage::{TAU, hash, pulse, ramp},
};

/// Spare height at which the readouts start to show, and the height at which
/// they show at full strength: below the first the figure has the gap to
/// itself, and above the second the extra channels are all visible.
const SPARE_MIN: f32 = 4.;
const SPARE_FULL: f32 = 60.;

/// Everything before a study's own figure: the cues at the panel's edges, the
/// backlight, and the readouts, which fade in as the gap outgrows the study's
/// span.
pub(super) fn draw(g: &mut G<'_>) {
    g.part(Part::EdgeCues, cues);
    g.part(Part::Backlight, backlight);
    let spare = ((g.unit_h - g.stage.span) / 2.).max(0.);
    let gain = ramp(SPARE_MIN, SPARE_FULL, spare);
    if gain > 0.001 {
        readouts(g, spare, gain);
    }
}

/// Bars down both edges of the panel, outside the rows: they extend the usable
/// area without putting an animated mark on text. The long bars are the muted
/// ink and the short ones the primary, so each edge reads as a scale.
fn cues(g: &mut G<'_>) {
    let edge = g.unit_h * 0.5 - 10.;
    let (q, i, unit_w) = (g.q, g.i as f32, g.unit_w);
    for side in [-1., 1.] {
        for n in 0..52 {
            let f = n as f32 / 51.;
            let y = (2. * f - 1.) * edge;
            let long = n % 5 == 0;
            let length = if long { 6. } else { 2. };
            let a = 0.12 + 0.22 * (0.5 + 0.5 * (q * 2. + f * 12. + i).cos()).powf(5.);
            // The right-hand run steps inward by a long bar's length, so the
            // two edges are not the same scale.
            let inset = if side > 0. { length } else { 0. };
            let c = if long { Ink::Muted } else { Ink::Primary };
            g.rect((side * unit_w * 0.459 - inset, y), (length, 0.82), a, c);
        }
    }
}

/// Nested low-opacity rings and paired vanes keep the vector field continuous
/// behind whatever figure the study draws. The two membrane studies are taller
/// than they are round, so their backlight is squashed to match.
fn backlight(g: &mut G<'_>) {
    let aspect = if g.i == 1 || g.i == 8 { 1.35 } else { 0.92 };
    for j in 0..6 {
        let ring = arc_trace(0., 0., 103. - j as f32 * 12., 0., TAU, aspect);
        g.trace(48, 0.014, 0., Ink::Primary, ring);
    }
    let (q, i, h) = (g.q, g.i as f32, g.unit_h);
    for side in [-1., 1.] {
        for j in 0..3 {
            let x = side * (104. - 3. * j as f32);
            let f = 0.56 + 0.29 * (q + j as f32 + i).sin();
            let reach = f * h * 0.21;
            let up = 0.19 - 0.033 * j as f32;
            let down = 0.21 - 0.048 * j as f32;
            g.line(
                (x, -h * 0.38),
                (x, -h * 0.38 + reach),
                up,
                1.06,
                Ink::Primary,
            );
            g.line(
                (-x, h * 0.38),
                (-x, h * 0.38 - reach),
                down,
                1.06,
                Ink::Primary,
            );
        }
    }
}

/// The readouts: the glyph and bar runs at the panel's edges, a bus of branch
/// points between the figure and each edge, and a channel above and below the
/// figure whose kind follows the study. `spare` is the local height left over
/// beyond the study's span and `gain` how much of it may be used.
fn readouts(g: &mut G<'_>, spare: f32, gain: f32) {
    let top = -g.unit_h / 2. + 19.;
    let base = g.unit_h / 2. - 19.;
    g.part(Part::EdgeRows, |g| edge_rows(g, top, base, gain));
    let band = ramp(46., 97., spare);
    if band <= 0. {
        return;
    }
    g.part(Part::Bus, |g| bus(g, spare, band));
    g.part(Part::Channels, |g| {
        channels(g, top, base, spare, (spare / 104.).min(1.), band);
    });
    if spare > 125. {
        g.part(Part::Margins, |g| points(g, spare));
    }
}

/// The glyph run, the bar run and the rule at each end of the panel: the
/// readout that is always there once the gap outgrows the figure. `bright`
/// draws the marks that carry data and `faint` the rules between them.
fn edge_rows(g: &mut G<'_>, top: f32, base: f32, gain: f32) {
    let bright = 0.57 * gain;
    let faint = 0.25 * gain;
    let (q, i) = (g.q, g.i as i32);
    for side in [-1., 1.] {
        let y = if side > 0. { base } else { top };
        for j in 0..8 {
            let id = i * 7 + j * 11 + if side > 0. { 2 } else { 0 };
            let a = bright * (0.77 + 0.23 * (q + j as f32).cos());
            let c = if j == 0 { Ink::Muted } else { Ink::Primary };
            g.rune((-95. + j as f32 * 10., y), 3.75, id, a, c, 0.);
        }
        for j in 0..28 {
            let x = 30. + j as f32 * 2.4;
            let tall = if j % 7 == 0 {
                8.
            } else {
                2. + hash(i * 59 + j, 6) * 5.
            };
            let h = tall * (0.8 + 0.2 * (q * 2. + j as f32 * 0.35).sin());
            let (a, c) = if j % 7 == 0 {
                (bright, Ink::Muted)
            } else {
                (bright * 0.65, Ink::Primary)
            };
            g.rect((x, y - h / 2.), (1.24, h), a, c);
        }
        g.line((-7., y), (20., y), faint, 0.8, Ink::Primary);
        let u = y - side * 13.;
        let rule = [
            (-96., u),
            (-66., u),
            (-60., u - side * 4.),
            (-31., u - side * 4.),
            (-27., u),
            (96., u),
        ];
        g.path(&rule, faint, 1., Ink::Primary);
        g.line((-93., u), (-72., u), bright, 2., Ink::Muted);
    }
}

/// The bus the figure feeds: three branches to each edge, the blocks they pass
/// through, a rule of ticks across each branch, and the travelling node that
/// follows the control.
fn bus(g: &mut G<'_>, spare: f32, band: f32) {
    let reach = g.stage.span / 2.;
    let (q, m, h, i) = (g.q, g.m, g.unit_h, g.i as f32);
    let band_cycle = (g.i % 3) as f32 + 1.;
    for s in [-1., 1.] {
        let y0 = reach + 6.;
        let y1 = h / 2. - 45. - spare * 0.38;
        let stem = ramp(7., 40., y1 - y0) * band;
        if stem <= 0. {
            continue;
        }
        for j in 0..3 {
            let f = 0.5 + 0.5 * (q * band_cycle + i + j as f32 * 0.71 + m * 2.).cos();
            let x = 74. + j as f32 * 6.;
            let branch = [
                (s * x, s * y1),
                (s * x, s * (y0 + 15.)),
                (s * (x - 15.), s * y0),
                (s * (x - 26.), s * y0),
            ];
            let a = stem * if j == 1 { 0.43 } else { 0.21 };
            g.path(&branch, a, 0.96, Ink::Primary);
            let block = (s * x - 1.4, s * (y0 + 14. + f * (y1 - y0 - 14.)) - 1.35);
            let c = if j % 2 == 0 { Ink::Primary } else { Ink::Muted };
            g.rect(block, (2.8, 2.8), 0.6 * stem, c);
        }
        for j in 0..10 {
            let x = -67. + 4. * j as f32;
            let l = 2. + 9. * (0.5 + 0.5 * (q * 2. + m * 3. + j as f32 + i).sin()).powf(2.);
            let c = if j % 5 == 0 { Ink::Muted } else { Ink::Primary };
            let mid = s * (y0 + y1) / 2.;
            g.rect((s * x, mid - l / 2.), (2.3, l), 0.43 * stem, c);
        }
        let node = 19. * (q + i + m * 1.6).sin();
        let mid = s * (y0 + y1) / 2.;
        g.line((-16., mid), (30., mid), 0.36 * stem, 0.85, Ink::Primary);
        for j in -3..=3 {
            let x = j as f32 * 6. + 7.;
            g.line(
                (x, mid - 2.),
                (x, mid + 2.),
                0.33 * stem,
                0.88,
                Ink::Primary,
            );
        }
        g.dot((7. + node, mid), 4., 0.59 * stem, Ink::Muted);
    }
}

/// The channel above and the one below the figure. The study's place in the
/// order decides which of four kinds each one draws, so the pair never repeats.
fn channels(g: &mut G<'_>, top: f32, base: f32, spare: f32, narrow: f32, band: f32) {
    let above = top + spare * 0.42;
    let below = base - spare * 0.39;
    for (s, v) in [above, below].into_iter().enumerate() {
        match (g.i + 2 * s) % 5 {
            0 | 3 => waves(g, v, narrow, band),
            1 => bars(g, v, narrow, band),
            2 => rings(g, v, band),
            _ => blocks(g, v, band),
        }
    }
}

/// Three waves over one baseline, with the ticks of the grid they sample.
fn waves(g: &mut G<'_>, v: f32, narrow: f32, band: f32) {
    let (q, m) = (g.q, g.m);
    for k in 0..3 {
        let c = if k % 2 == 0 { Ink::Primary } else { Ink::Muted };
        g.trace(96, band * (0.57 - 0.14 * k as f32), 1., c, |f, _| {
            let swell = (0.28 + 0.72 * pulse((f - 0.5) * 4.)) * narrow;
            let wave = 11. * (f * TAU * (3. + k as f32) + q * (k as f32 + 1.) + m).sin()
                + 6. * (f * 14. - q).cos();
            (f * 180. - 90., v + swell * wave)
        });
    }
    for j in -4..=4 {
        let x = 21. * j as f32;
        g.line((x, v - 15.), (x, v + 15.), 0.17 * band, 0.68, Ink::Primary);
    }
}

/// A histogram of bars whose own lengths carry the wave.
fn bars(g: &mut G<'_>, v: f32, narrow: f32, band: f32) {
    let (q, m) = (g.q, g.m);
    for j in 0..46 {
        let p = j as f32 / 45.;
        let x = p * 178. - 89.;
        let l = (0.5 + 0.5 * (14. * p + q * 2. + m * 2.).sin()) * 0.54
            + 0.27
            + 0.16 * (p * 52. - q).cos();
        let c = if j % 8 == 0 { Ink::Muted } else { Ink::Primary };
        let height = 32. * narrow * l;
        g.rect(
            (x, v - height / 2.),
            (2., height),
            band * (0.18 + 0.41 * l),
            c,
        );
    }
}

/// Five rings, each broken open at the control's angle and read by a glyph in
/// its middle.
fn rings(g: &mut G<'_>, v: f32, band: f32) {
    let (q, m) = (g.q, g.m);
    for j in 0..5 {
        let x = (j as f32 - 2.) * 36.;
        g.arc((x, v), 12., Sweep::ring(), 0.22 * band, 0.8, Ink::Primary);
        let open = j as f32 + q * 2. + m * 2.;
        let sweep = Sweep::of(open, 1.3 + 0.61 * (q + j as f32).cos());
        let c = if j == 2 { Ink::Muted } else { Ink::Primary };
        g.arc((x, v), 12., sweep, 0.54 * band, 2., c);
        g.rune((x, v), 5., g.i as i32 + j, 0.58 * band, Ink::Primary, 0.);
    }
}

/// A lattice of blocks whose lengths the wave sets, like an unexplained readout.
fn blocks(g: &mut G<'_>, v: f32, band: f32) {
    let (q, m) = (g.q, g.m);
    for j in 0..9 {
        for k in 0..4 {
            let l = 0.5 + 0.5 * (q * 2. + j as f32 * 0.6 + k as f32 + m * 2.).sin();
            let c = if j % 3 == 0 { Ink::Muted } else { Ink::Primary };
            let at = (-89. + j as f32 * 20., v - 13. + k as f32 * 7.);
            let size = (3. + 14. * hash(j, k + g.i as i32), 2.);
            g.rect(at, size, 0.14 * band + 0.4 * band * l, c);
        }
    }
}

/// The two tall runs of indexed points a generous gap earns, one above and one
/// below the figure.
fn points(g: &mut G<'_>, spare: f32) {
    let gain = 0.35 * ramp(125., 215., spare);
    let (q, span, i) = (g.q, g.stage.span, g.i as i32);
    for sign in [-1., 1.] {
        for j in 0..48 {
            let f = j as f32 / 47.;
            let y = sign * (span / 2. + 8. + f * (spare - 88.) * 0.49);
            for side in [-1., 1.] {
                let x = side * (25. + 56. * hash(j, i));
                let a = gain * (0.65 + 0.35 * (q + j as f32).sin());
                g.dot((x, y), 1.6, a, Ink::Primary);
            }
        }
    }
}
