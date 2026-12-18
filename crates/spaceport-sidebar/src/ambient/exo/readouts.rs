//! The part of an Exo Array frame every study shares, in the order the
//! handoff's `core.js` draws it: the cue marks down the panel's edges, the
//! backlight behind the figure, and the readouts that fill the room the figure
//! does not use. A study adds its own figure after these, so a panel reads as
//! one instrument whatever is drawn on it.
//!
//! The alien instruments have a preamble of their own beside this one: the two
//! families share their shape but not their channels, and each is read against
//! the `core.js` it was ported from.
//!
//! Every group here is an ornamental: each is drawn in one [`Part`] of its own,
//! so `[sidebar] ambient_ornaments = "none"` takes the whole preamble away and
//! leaves the study's figure on the floor.

use super::super::{
    draw::{G, Ink, Part, Sweep, arc_trace},
    stage::{TAU, hash, pulse, ramp},
};

/// Spare height at which the readouts start to show, and the height at which
/// they show at full strength: below the first the figure has the gap to
/// itself, and above the second the extra channels are all visible.
const SPARE_MIN: f32 = 4.;
const SPARE_FULL: f32 = 60.;

/// The spare height the channel above or below the figure needs before it
/// appears at all: under it the ends' glyph runs are the whole readout.
const CHANNEL_SPARE: f32 = 36.;

/// The spare height that earns the runs of indexed marks either side of the
/// figure.
const MARKS_SPARE: f32 = 160.;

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
/// behind whatever figure the study draws. The two tall instruments are taller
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

/// The readouts: the glyph run, the bar run and the rule at each end of the
/// panel, a channel above and one below the figure whose kind follows the
/// study's place in the order, the rails that reach along a tall gap, and the
/// indexed marks a generous one earns. `spare` is the local height left over
/// beyond the study's span and `gain` how much of it may be used.
fn readouts(g: &mut G<'_>, spare: f32, gain: f32) {
    let bright = 0.57 * gain;
    let half = g.unit_h / 2.;
    let depth = ramp(35., 90., spare);
    let signal = g.q + g.m * 1.7 + g.i as f32 * 0.73;
    for s in [-1., 1.] {
        let y = s * (half - 16.);
        // Odd studies turn the glyph run over, so no two instruments read the
        // same at either end.
        let side = s * ((g.i % 2) as f32 * 2. - 1.);
        g.part(Part::EdgeRows, |g| ends(g, side, y, s, bright, signal));
        if spare < CHANNEL_SPARE {
            continue;
        }
        let v = s * (half - spare * 0.61);
        let length = (spare * 0.22).min(21.);
        let kind = (g.i + if s > 0. { 3 } else { 0 }) % 7;
        g.part(Part::Channels, |g| {
            channel(g, v, length, kind, depth, signal);
            rails(g, s, v, length, signal);
        });
        if spare > MARKS_SPARE {
            g.part(Part::Margins, |g| marks(g, s, spare, signal));
        }
    }
}

/// The glyph run, the bar run and the rule at one end of the panel: the readout
/// that is always there once the gap outgrows the figure. `side` is the run's
/// own direction across the panel and `s` the end it sits at.
fn ends(g: &mut G<'_>, side: f32, y: f32, s: f32, bright: f32, signal: f32) {
    for j in 0..6 {
        let a = bright * (0.8 + 0.2 * (signal + j as f32).sin());
        let c = if j % 5 == 0 { Ink::Muted } else { Ink::Primary };
        let id = g.i as i32 * 11 + j * 5 + s as i32 * 2;
        g.rune((side * (90. - j as f32 * 11.), y), 4.1, id, a, c, 0.);
    }
    for n in 0..29 {
        let u = hash(n, g.i as i32 + 4);
        let v = 0.6 + 0.4 * (n as f32 * 0.5 + signal).cos();
        let c = if n % 7 == 0 { Ink::Muted } else { Ink::Primary };
        let a = bright * (0.36 + 0.6 * u);
        g.rect(
            (side * (8. - n as f32 * 3.5), y - 4.),
            (1. + u, 2. + 6. * v),
            a,
            c,
        );
    }
    let rule_y = y - 13. * s;
    let rule = [
        (-96., rule_y),
        (-74., rule_y),
        (-69., rule_y - 4. * s),
        (-22., rule_y - 4. * s),
        (-18., rule_y),
        (96., rule_y),
    ];
    g.path(&rule, bright * 0.5, 0.95, Ink::Primary);
    g.line((73., rule_y), (93., rule_y), bright, 2., Ink::Muted);
}

/// The channel above or below the figure. The study's place in the order
/// decides which of seven kinds it draws, so the pair either side of a figure
/// never repeats within one instrument.
fn channel(g: &mut G<'_>, v: f32, length: f32, kind: usize, depth: f32, signal: f32) {
    match kind {
        0 => waves(g, v, length, depth, signal),
        1 => rings(g, v, depth, signal),
        2 => bars(g, v, length, depth, signal),
        3 => grid(g, v, depth, signal),
        4 => runes(g, v, depth, signal),
        5 => chevrons(g, v, depth, signal),
        _ => blocks(g, v, depth, signal),
    }
}

/// Four waves over one baseline, each phase a harmonic of the first.
fn waves(g: &mut G<'_>, v: f32, length: f32, depth: f32, signal: f32) {
    let q = g.q;
    for j in 0..4 {
        let c = if j == 0 { Ink::Muted } else { Ink::Primary };
        g.trace(68, depth * (0.52 - 0.09 * j as f32), 0.91, c, |f, _| {
            (
                178. * f - 89.,
                v + length * 0.68 * (TAU * f * (2. + j as f32) + signal).sin() * (f * 3. + q).cos(),
            )
        });
    }
}

/// Five rings, each broken open at the signal's angle and read by a glyph in
/// its middle.
fn rings(g: &mut G<'_>, v: f32, depth: f32, signal: f32) {
    for j in 0..5 {
        let x = j as f32 * 38. - 76.;
        g.arc((x, v), 13., Sweep::ring(), 0.2 * depth, 0.74, Ink::Primary);
        let open = signal + j as f32;
        let sweep = Sweep::of(open, 2.4 + 1.8 * open.sin());
        let c = if j == 2 { Ink::Muted } else { Ink::Primary };
        g.arc((x, v), 13., sweep, 0.56 * depth, 1.5, c);
        g.rune(
            (x, v),
            5.3,
            5 * g.i as i32 + j,
            0.54 * depth,
            Ink::Primary,
            0.,
        );
    }
}

/// A row of narrow bars whose own lengths carry a travelling pulse, with the
/// stud each one tops out under.
fn bars(g: &mut G<'_>, v: f32, length: f32, depth: f32, signal: f32) {
    for j in 0..47 {
        let x = j as f32 * 3.8 - 87.4;
        let b = length
            * (0.12 + 0.88 * pulse((x - 39. * signal.sin()) / 34.))
            * (0.68 + 0.28 * (signal + j as f32 * 1.9).sin());
        let c = if j % 7 == 0 { Ink::Muted } else { Ink::Primary };
        g.rect((x - 1.2, v - b), (2.7, 2. * b), 0.45 * depth, c);
        g.dot((x, v - b - 3.), 1.6, depth * 0.46, Ink::Muted);
    }
}

/// A lattice of dots whose brightness follows the signal across it.
fn grid(g: &mut G<'_>, v: f32, depth: f32, signal: f32) {
    for j in 0..25 {
        let x = j as f32 * 7.2 - 86.4;
        for r in 0..5 {
            let swell = 0.5 + 0.5 * (j as f32 * 0.6 + signal - r as f32 * 0.77).sin();
            let c = if r == 0 { Ink::Muted } else { Ink::Primary };
            g.dot(
                (x, v + 6. * (r as f32 - 2.)),
                2.9,
                depth * (0.08 + 0.51 * swell.powf(3.)),
                c,
            );
        }
    }
}

/// A run of glyphs, each with the tick that registers it underneath.
fn runes(g: &mut G<'_>, v: f32, depth: f32, signal: f32) {
    for j in 0..12 {
        let x = j as f32 * 15.5 - 85.;
        let c = if j % 4 == 0 { Ink::Muted } else { Ink::Primary };
        let a = depth * (0.3 + 0.27 * (j as f32 + signal).cos());
        g.rune((x, v), 6.1, j + g.i as i32, a, c, 0.);
        let tick = depth * (0.3 + 0.26 * (signal + j as f32).sin());
        g.rect((x - 5., v + 13.), (10., 1.7), tick, Ink::Primary);
    }
}

/// A run of chevrons, each one a channel's worth of the signal.
fn chevrons(g: &mut G<'_>, v: f32, depth: f32, signal: f32) {
    for j in 0..13 {
        let x = 14. * j as f32 - 84.;
        let c = if j % 3 == 0 { Ink::Muted } else { Ink::Primary };
        let a = depth * (0.29 + 0.27 * (signal + j as f32).cos());
        let arrow = [(x - 5., v + 10.), (x, v - 10.), (x + 5., v + 10.)];
        g.path(&arrow, a, 1.7, c);
    }
}

/// A lattice of blocks whose lengths the signal sets, like an unexplained
/// readout.
fn blocks(g: &mut G<'_>, v: f32, depth: f32, signal: f32) {
    for j in 0..6 {
        let x = j as f32 * 31. - 78.;
        for l in 0..4 {
            let c = if l % 3 == 0 { Ink::Muted } else { Ink::Primary };
            let wide = 3. + 21. * (0.5 + 0.5 * (j as f32 + signal + l as f32 * 1.3).sin());
            g.rect(
                (x - 12., v + 6. * l as f32 - 10.),
                (wide, 2.3),
                depth * 0.45,
                c,
            );
        }
    }
}

/// The fine rails that fill the distance between the figure's span and its
/// channel on a narrow display: a bracket out from each edge, and the ticks
/// that measure between them.
fn rails(g: &mut G<'_>, s: f32, v: f32, length: f32, signal: f32) {
    let near = g.stage.span / 2. + 8.;
    let far = v.abs() - length - 6.;
    let bridge = ramp(5., 28., far - near);
    if bridge <= 0. {
        return;
    }
    for j in [-1., 1.] {
        let bracket = [
            (88. * j, far * s),
            (88. * j, (near + 12.) * s),
            (76. * j, near * s),
            (54. * j, near * s),
        ];
        g.path(&bracket, 0.33 * bridge, 0.95, Ink::Primary);
        for k in 0..14 {
            let tall = 2. + 6. * (0.5 + 0.5 * (k as f32 * 0.5 + signal).cos());
            let at = (j * (28. + 2.8 * k as f32), s * (near + far) / 2.);
            g.rect(at, (1.6, tall), 0.35 * bridge, Ink::Primary);
        }
    }
}

/// Two tall runs of indexed marks, one above and one below the figure, that
/// only a generous gap earns.
fn marks(g: &mut G<'_>, s: f32, spare: f32, signal: f32) {
    let gain = 0.32 * ramp(MARKS_SPARE, 300., spare);
    for j in 0..35 {
        let f = j as f32 / 34.;
        let z = s * (g.stage.span / 2. + 8. + f * (spare * 0.38 - 34.));
        for side in [-1., 1.] {
            let x = side * (15. + 46. * hash(j, 3));
            let a = gain * (0.7 + 0.3 * (signal + j as f32).sin());
            g.dot((x, z), 1.6, a, Ink::Primary);
        }
    }
}
