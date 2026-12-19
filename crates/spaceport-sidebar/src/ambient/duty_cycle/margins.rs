//! The part of a Duty Cycle frame every study shares: `core.js`'s `margins` —
//! the readouts at the two poles, and the instruments that unfold along the two
//! wings when the panel is wide enough to carry them.
//!
//! A station is drawn by [`instrument`] with the response [`signal`] gives for
//! the study's own index, so the margins read as the same instrument the figure
//! is rather than as furniture the family shares. The whole of it is one
//! ornamental group, so `[sidebar] ambient_ornaments = "none"` leaves the
//! study's figure on the floor.
//!
//! The handoff's three counts-style scenes draw the fleet's census through these
//! instruments. None of the seven this family ports takes a fleet, so that flank
//! is not ported: the scene that reads a census lands with its own marks.

use super::super::{
    draw::{G, Ink, Part},
    stage::{TAU, ramp, sample},
};
use super::{Bench, peak};

/// Half the room's height at which the poles' readouts start to show, and the
/// half-height at which they show at full strength: a gap barely taller than the
/// figure keeps it to itself.
const SHOW: (f32, f32) = (131., 156.);

/// Half the panel's width at which the wings unfold, and the width at which they
/// are all there.
const WING: (f32, f32) = (130., 202.);

/// The height a pole's instrument needs before it is drawn at all, and the
/// height at which it is drawn at full strength.
const STATION: (f32, f32) = (24., 78.);

/// How far in from the panel's edge a wing stops: the wing's own width is what
/// is left inside it.
const WING_EDGE: f32 = 132.;

/// The bar the wing's instrument is laid out from, and the width it keeps.
const WING_STEM: f32 = 116.;
const WING_HEIGHT: f32 = 106.;

/// The pitch a wing's bars are laid out at, and the most it draws.
const WING_PITCH: f32 = 7.;
const WING_BARS: f32 = 124.;

/// The width a pole's instrument is laid out across.
const POLE_WIDTH: f32 = 178.;

/// Everything the margins draw, in one ornamental group.
pub(super) fn draw(g: &mut G<'_>) {
    g.part(Part::Margins, margins);
}

/// The two poles' readouts, and then the two wings' instruments.
fn margins(g: &mut G<'_>) {
    let mut g = Bench::of(g);
    let show = ramp(SHOW.0, SHOW.1, g.down) * g.fine;
    if show > 0.001 {
        poles(&mut g, show);
    }
    let wing = ramp(WING.0, WING.1, g.across);
    if wing <= 0.001 {
        return;
    }
    let across = g.across;
    let width = across - WING_EDGE;
    // A panel narrower than the two wings' reach gives the wing no width at all:
    // the handoff then draws none of its bars and lays the instrument out across
    // nothing, which is why this count is signed rather than clamped.
    let bars = (width / WING_PITCH).floor().min(WING_BARS) as i32;
    for s in [-1., 1.] {
        for t in [-1., 1.] {
            let brace = [
                (s * 109., t * 55.),
                (s * 120., t * 66.),
                (s * (across - 13.), t * 66.),
            ];
            g.path(&brace, 0.36 * wing, 0.96, Ink::Primary);
            for j in 0..bars {
                let f = j as f32;
                let (tall, a) = if j % 5 == 0 { (6., 0.56) } else { (2., 0.28) };
                g.rect(
                    (s * (120. + WING_PITCH * f) - 0.8, t * 72.),
                    (1.6, tall),
                    wing * a,
                    Ink::Muted,
                );
            }
        }
        let stem = s * (WING_STEM + width / 2.);
        instrument(&mut g, stem, 0., width, WING_HEIGHT, s, wing);
    }
}

/// The readouts at the two poles, at `show` strength: the rule and its ticks,
/// the glyph ladder, the pair of traces, and the instrument either pole carries.
fn poles(g: &mut Bench<'_, '_>, show: f32) {
    let (index, q) = (g.index, g.q);
    let y = 112. + ((g.down - 115.) * 0.26).min(49.);
    for s in [-1., 1.] {
        let rule = [
            (s * 100., -y + 6.),
            (s * 100., -y - 3.),
            (s * 92., -y - 3.),
            (s * 87., -y + 2.),
            (s * 34., -y + 2.),
        ];
        g.path(&rule, show * 0.35, 0.85, Ink::Primary);
        for j in 0..12 {
            let f = j as f32;
            let foot = if j % 4 == 0 { 3. } else { 0. };
            g.rect(
                (s * (36. + 4. * f) - 0.7, -y - 5. - foot),
                (1.4, 3. + foot),
                show * (0.16 + 0.39 * peak(f * 0.4 + s * q)),
                Ink::Muted,
            );
        }
        let a = show * 0.24;
        g.line((s * 99., -104.), (s * 99., -y + 12.), a, 0.7, Ink::Primary);
        g.line((s * 99., 106.), (s * 99., y - 13.), a, 0.7, Ink::Primary);
    }
    // The ladder between the poles: one bar per octave of the study's own
    // pitch, tallest at the middle.
    for j in -3..=3 {
        let f = j as f32;
        let tall = 2. + 7. * ((f + 4.) * (index as f32 + 1.) * 0.7).sin().abs();
        let (a, c) = if j == 0 {
            (show * 0.58, Ink::Muted)
        } else {
            (show * 0.37, Ink::Primary)
        };
        g.rect((6. * f - 1.45, -y - tall / 2.), (2.9, tall), a, c);
    }
    g.line((-99., y), (99., y), show * 0.16, 0.6, Ink::Primary);
    for s in [-1., 1.] {
        let trace = sample(66, |f, _| {
            (178. * f - 89., y + 9. * signal(index, f * 6., s, q))
        });
        let (a, width, c) = if s > 0. {
            (show * 0.54, 1.2, Ink::Muted)
        } else {
            (show * 0.26, 0.7, Ink::Primary)
        };
        g.path(&trace, a, width, c);
    }
    let height = (g.down - y - 32.).min(120.);
    if height <= STATION.0 {
        return;
    }
    for s in [-1., 1.] {
        let middle = s * (y + 20. + height / 2.);
        let gain = ramp(STATION.0, STATION.1, height) * 0.77;
        instrument(g, 0., middle, POLE_WIDTH, height, s, gain);
    }
}

/// One auxiliary instrument: `w` wide about `x` and `h` tall about `y`, on the
/// side `s` of the figure, at `a` strength. Its response is the study's own, so
/// each study's margins repeat the instrument its figure draws.
fn instrument(g: &mut Bench<'_, '_>, x: f32, y: f32, w: f32, h: f32, s: f32, a: f32) {
    let station = Station {
        a,
        half: h * 0.39,
        left: x - w / 2.,
        right: x + w / 2.,
        side: s,
        steps: (w / 3.).floor().clamp(12., 160.) as usize,
        w,
        x,
        y,
    };
    match g.index {
        0 | 2 => membrane(g, &station),
        1 | 8 => timing(g, &station),
        9 => facets(g, &station),
        _ => fan(g, &station),
    }
}

/// Where one auxiliary instrument is drawn: its middle, its width, half its
/// height, the side of the figure it sits on, its strength, the steps a curve
/// there is sampled in, and the columns of its two edges.
#[derive(Clone, Copy)]
struct Station {
    a: f32,
    half: f32,
    left: f32,
    right: f32,
    side: f32,
    steps: usize,
    w: f32,
    x: f32,
    y: f32,
}

/// The two membrane instruments: Branchia's paired flow loops and Caduceus's
/// electrophoresis bars under their trace.
fn membrane(g: &mut Bench<'_, '_>, k: &Station) {
    let (x, y, w, half, a, steps, s, q) = (k.x, k.y, k.w, k.half, k.a, k.steps, k.side, g.q);
    if g.index != 0 {
        for j in 0..steps {
            let t = j as f32 / steps as f32;
            let b = peak(j as f32 * 0.75 + s + q);
            let v = half * (0.28 + 0.67 * b);
            g.rect(
                (k.left + t * w, y - v),
                (w / steps as f32 * 0.55, v * 2.),
                a * (0.18 + 0.38 * b),
                Ink::Primary,
            );
        }
        let trace = sample(steps, |t, _| {
            (
                k.left + w * t,
                y + 0.73 * half * signal(g.index, t * 8., s, q),
            )
        });
        g.path(&trace, a * 0.58, 1.3, Ink::Muted);
        return;
    }
    for j in 0..6 {
        let f = j as f32;
        let loops = sample(56, |t, _| {
            (
                x + w
                    * 0.41
                    * (TAU * t + 0.11 * f).cos()
                    * (0.83 + 0.13 * (q * 2. + f * 0.32).sin()),
                y + half
                    * ((TAU * t).sin() * 0.71
                        + 0.28 * (2. * TAU * t + q * 2. + s + f * 0.21).sin()),
            )
        });
        let (share, width, c) = if j == 0 {
            (0.6, 1.35, Ink::Muted)
        } else {
            (0.24, 0.87, Ink::Primary)
        };
        g.path(&loops, a * share, width, c);
    }
    for j in 0..13 {
        let f = j as f32;
        g.dot((k.left + w * f / 12., y), 1.8, 0.4 * a, Ink::Primary);
    }
}

/// The two timing instruments: Detent's cams, whose dwell traces are offset from
/// the node that reads them, and Umbra's diffraction envelope.
fn timing(g: &mut Bench<'_, '_>, k: &Station) {
    let (x, y, w, half, a, steps, s, q) = (k.x, k.y, k.w, k.half, k.a, k.steps, k.side, g.q);
    if g.index != 1 {
        for j in 0..steps {
            let t = j as f32 / steps as f32;
            let b = (0.5 + 0.5 * (11. * t + q + s).cos()).powf(4.);
            let v = half * (0.13 + 0.88 * b) * (0.69 + 0.31 * (t * 39. + q).cos());
            let c = if j % 5 == 0 { Ink::Muted } else { Ink::Primary };
            let at = k.left + t * w;
            g.line((at, y - v), (at, y + v), (0.27 + 0.31 * b) * a, 1.35, c);
        }
        return;
    }
    for j in -1..=1 {
        let f = j as f32;
        let v = y + f * half * 0.68;
        let trace = sample(steps, |t, _| {
            (
                k.left + w * t,
                v + 0.32 * half * signal(g.index, 4. * t + f * 0.7, s, q),
            )
        });
        let (share, width, c) = if j == 0 {
            (0.6, 1.52, Ink::Muted)
        } else {
            (0.36, 1.04, Ink::Primary)
        };
        g.path(&trace, a * share, width, c);
        g.dot(
            (x + w * 0.37 * (q + f).sin(), v),
            3.5,
            0.57 * a,
            Ink::Primary,
        );
    }
}

/// Assay's facets: one light path per facet, each read at the receiver it lands
/// on.
fn facets(g: &mut Bench<'_, '_>, k: &Station) {
    let (x, y, half, a, s) = (k.x, k.y, k.half, k.a, k.side);
    let _ = s;
    let q = g.q;
    for j in -6..=6 {
        let f = j as f32;
        let gain = peak(f * 0.53 + q * 2.);
        let path = [
            (k.left, y + 0.6 * half * (2. * q).sin()),
            (x, y + half * f / 14.),
            (k.right, y + half * f / 6.),
        ];
        let c = if j % 2 == 0 { Ink::Muted } else { Ink::Primary };
        g.path(&path, a * (0.19 + 0.4 * gain), 1.1, c);
        g.dot((k.right, y + half * f / 6.), 2.7, 0.58 * a, Ink::Primary);
    }
}

/// Every other instrument: a fan of traces whose spread the study's own response
/// sets.
fn fan(g: &mut Bench<'_, '_>, k: &Station) {
    let (y, w, half, a, steps, s) = (k.y, k.w, k.half, k.a, k.steps, k.side);
    let q = g.q;
    for j in -4..=4 {
        let f = j as f32;
        let trace = sample(steps, |t, _| {
            (
                k.left + w * t,
                y + half * (f * 0.14 + 0.46 * signal(g.index, t * 6. + f * 0.14, s, q)),
            )
        });
        let (share, width, c) = if j == 0 {
            (0.6, 1.57, Ink::Muted)
        } else {
            (0.26, 0.85, Ink::Primary)
        };
        g.path(&trace, a * share, width, c);
    }
}

/// Each study's response, read at `x` on the side `s` of the figure at the loop's
/// angle `q`: the harmonics its own instrument answers with, so the margins and
/// the figure agree. Every response closes with the loop.
fn signal(index: usize, x: f32, s: f32, q: f32) -> f32 {
    match index {
        // Paired gill lamellae: two flow loops half a turn apart.
        0 => 0.8 * (2. * q - x).sin() + 0.21 * (4. * q - 2. * x + s).sin(),
        // Three steel leaves: a cam's steep dwell.
        1 => 0.75 * (6. * (3. * x + q + s * 0.4).cos()).tanh(),
        // A twisted specimen: a beat that deepens with the collar.
        2 => (2. * q + 2. * x + s).cos() * (0.65 + 0.35 * (q + x).sin()),
        // A displaced survey mesh: a pressure wave crossing the bed.
        4 => 0.55 * (2. * q + 3. * x + s).cos() + 0.39 * (x - 2. * q).cos(),
        // A tension pulse between two banks of stays.
        7 => (6. * x - 2. * q).sin() * (x + s * q).sin(),
        // An occulting plate's envelope: the light its edge lets past.
        8 => peak(x - q) - peak(x - q + s * 1.6),
        // The rest: one lattice's pitch against another.
        _ => 0.82 * (2. * q + x * s).sin() * (4. * x + q).cos(),
    }
}
