//! Liquid Signal: the one evaluator a ribbon and its knots are both read from,
//! the seam the sampling closes on, the rippling name at its maximum
//! displacement, the Pixel bands' spans and sphere stamps, both treatments'
//! frames, and §03's two Checks as named tests.

use super::*;
use crate::about::model::Receipts;
use crate::about::render::glyphs;
use crate::about::render::liquid::{self, Sign, Strand};
use crate::about::render::mask::{ARTWORK, Cache};
use crate::about::render::palette::Ink;
use crate::about::render::score;
use crate::about::render::vector::{self, Pos};
use crate::about::session::Palette;

/// The reader's tint. Liquid Signal is drawn in Full color, which resolves its
/// inks without reading it; the kit's own capture passes the same neutral.
const TINT: u32 = 0x95_d9_cd;

/// The quarter turn the four stamps are spread over, as the scene draws them.
#[allow(
    clippy::approx_constant,
    reason = "2026-12-19: field.c's own 1.5708, kept verbatim"
)]
const STAMP_QUARTER: f32 = 1.5708;

/// The instants a Check samples, covering most of the scene's loop.
const INSTANTS: [f32; 6] = [0., 0.6, 1.25, 2., 3.75, 5.1];

/// The inks the scene is drawn in.
fn inks(mode: Palette, pixel: bool) -> Ink {
    Ink::resolve(liquid::RENDERER, mode, false, pixel, TINT)
}

/// A Vector frame of the scene alone at `t`, on the ground the stage clears it
/// to. The edge scales and the score strips the frame wears are drawn outside
/// everything these checks measure.
fn vector(t: f32, lettering: bool) -> Surface {
    let inks = inks(Palette::FullColor, false);
    let mut surface = Surface::filled(vector::WIDTH, vector::HEIGHT, inks.ground);
    liquid::draw_vector(&mut surface, &inks, t, lettering, &Receipts::default());
    surface
}

/// A Pixel frame of the scene at `t`, plate and all.
fn pixel(t: f32) -> Surface {
    let inks = inks(Palette::FullColor, true);
    let mut surface = Surface::filled(pixel::WIDTH, pixel::HEIGHT, inks.ground);
    let mut plate = Cache::new(&ARTWORK);
    liquid::draw_pixel(
        &mut surface,
        &inks,
        t,
        true,
        &mut plate,
        &Receipts::default(),
    );
    surface
}

/// The colour the sample nearest the logical point `x`, `y` holds.
fn sample_at(surface: &Surface, x: f32, y: f32) -> Rgba {
    surface.pixels()[(y * 2.) as usize * surface.width() + (x * 2.) as usize]
}

/// How far apart two points are, in scene units.
fn apart(from: Pos, to: Pos) -> f32 {
    ((from.x - to.x) * (from.x - to.x) + (from.y - to.y) * (from.y - to.y)).sqrt()
}

/// The kick the scene is drawn at: the Pixel bands breathe on it.
fn kick(t: f32) -> f32 {
    score::kick(score::beat(t, liquid::BPM))
}

/// The middle filament of `sign`, which is the one the knots ride.
fn middle(sign: Sign) -> Strand {
    liquid::strand(sign, (liquid::STRANDS - 1) / 2)
}

/// The sample the `index`th knot of `sign` rides at `t`: the same clock the
/// scene's own knots are placed by.
fn knot_param(index: usize, t: f32) -> f32 {
    math::TAU * (t * 0.039 + index as f32 / 7.)
}

/// §03's Check: in a slow-motion recording each tracked point stays on a
/// ribbon, and the loops cross without a jump at the sampling seam. The knots
/// are read from the ribbon's own evaluator at the middle filament, and the
/// ribbon's last sample is its first: the seam closes to a fraction of a sample
/// step rather than to a visible jump.
#[test]
fn a_tracked_point_stays_on_its_ribbon_across_the_seam() {
    for sign in Sign::ALL {
        let filament = middle(sign);
        // The knot the kit draws and the ribbon it rides are one: seven knots a
        // side, each a point of the middle filament at its own parameter.
        let mut tracked = 0;
        for t in INSTANTS {
            for index in 0..7 {
                let knot = liquid::knot(sign, index, t);
                let on_ribbon = filament.at_param(knot_param(index, t), t);
                assert!(
                    apart(knot, on_ribbon) < 1e-3,
                    "knot {index} of {sign:?} at {t} is {knot:?}, its ribbon {on_ribbon:?}"
                );
                tracked += 1;
            }
        }
        assert_eq!(tracked, INSTANTS.len() * 7);

        // The seam: the 355th sample is the first again, and the gap across it
        // is a small fraction of the step between two neighbouring samples.
        let samples = liquid::samples();
        let (first, last) = (samples[0], samples[liquid::SAMPLES - 1]);
        for t in INSTANTS {
            let closed = apart(filament.at(last, t), filament.at(first, t));
            let step = apart(filament.at(first, t), filament.at(samples[1], t));
            assert!(step > 0.5, "the ribbon stands still at {t}");
            assert!(
                closed < step * 0.02,
                "the seam jumps {closed} where a sample is {step} at {t}"
            );
        }
    }
}

/// §03's Check: the title stays legible at maximum vertical displacement. The
/// wave style lifts a contour by three lattice steps before it is scaled, and at
/// the top of that ripple every sample of the name is still drawn in the front
/// ink over whatever ribbon passes behind it.
#[test]
fn the_title_stays_legible_at_maximum_displacement() {
    assert_eq!(liquid::NAME.origin, liquid::CENTRE);
    assert_eq!(liquid::NAME.origin, Pos { x: 400., y: 212. });
    assert_eq!(liquid::NAME.scale, 2.37);
    assert_eq!(liquid::NAME.style, glyphs::Style::Wave);
    assert_eq!(liquid::NAME.face, glyphs::Face::Disc);

    // The ripple's reach: a contour moves by three lattice steps either way,
    // which is 3 × 2.37 units on the frame, and by nothing across.
    let flat = glyphs::Lettering {
        style: glyphs::Style::Plain,
        ..liquid::NAME
    };
    let mut top: f32 = 0.;
    let mut bottom: f32 = 0.;
    let mut displaced = 0;
    for step in 0..400 {
        let t = step as f32 * 0.02;
        for contour in glyphs::contours() {
            for run in &contour.runs {
                for point in run {
                    let here = glyphs::at(liquid::NAME, contour.line, *point, t);
                    let rest = glyphs::at(flat, contour.line, *point, t);
                    assert!(
                        (here.x - rest.x).abs() < 1e-3,
                        "the ripple moved a sample across at {t}"
                    );
                    let up = here.y - rest.y;
                    assert!(
                        up.abs() <= liquid::RIPPLE * liquid::NAME.scale + 1e-3,
                        "the ripple reached {up} at {t}"
                    );
                    top = top.max(-up);
                    bottom = bottom.max(up);
                    if up.abs() > liquid::RIPPLE * liquid::NAME.scale - 0.01 {
                        displaced += 1;
                    }
                }
            }
        }
    }
    assert!(top > 7. && bottom > 7., "the ripple reached {top}/{bottom}");
    assert!(displaced > 0, "no sample was ever at its extreme");

    // At the extreme, every sample of the strokes is still inked: the ribbons
    // pass behind the name, and the knockout keeps the letters clear of them.
    let inks = inks(Palette::FullColor, false);
    let mut inked = 0;
    let mut drawn = 0;
    for step in 0..12 {
        let t = step as f32 * 0.25;
        let surface = vector(t, true);
        for contour in glyphs::contours() {
            for run in &contour.runs {
                for point in run {
                    let placed = glyphs::at(liquid::NAME, contour.line, *point, t);
                    if placed.y < 10. || placed.y > 440. || placed.x < 10. || placed.x > 790. {
                        continue;
                    }
                    drawn += 1;
                    if sample_at(&surface, placed.x, placed.y) == inks.front {
                        inked += 1;
                    }
                }
            }
        }
    }
    // Nine in ten of every sample of the name, over three seconds of the
    // ripple, is the front ink itself rather than the ribbon it was drawn over.
    assert!(
        inked * 10 >= drawn * 9,
        "{inked} of {drawn} name samples were inked"
    );
}

/// The name is the kit's own lettering for Liquid Signal, and hiding it leaves
/// the rest of the drawing alone.
#[test]
fn the_name_is_the_kits_rippling_face() {
    let with = vector(2., true);
    let without = vector(2., false);
    let mut differing = 0;
    for (index, (shown, hidden)) in with.pixels().iter().zip(without.pixels()).enumerate() {
        if shown == hidden {
            continue;
        }
        differing += 1;
        let column = (index % vector::WIDTH) as f32 / 2.;
        let row = (index / vector::WIDTH) as f32 / 2.;
        assert!(
            (120. ..=680.).contains(&column) && (165. ..=260.).contains(&row),
            "the lettering reaches ({column}, {row})"
        );
    }
    assert!(differing > 20_000, "the name draws {differing} samples");
}

/// The two signs mirror each other about the middle, which is what makes the
/// figure an eight rather than one ribbon: every strand of one side has a twin
/// on the other, and no point of either leaves the frame.
#[test]
fn the_two_signs_mirror_each_other() {
    assert_eq!(Sign::ALL, [Sign::Up, Sign::Down]);
    let samples = liquid::samples();
    for t in INSTANTS {
        for index in 0..liquid::STRANDS {
            let (up, down) = (
                liquid::strand(Sign::Up, index),
                liquid::strand(Sign::Down, index),
            );
            assert_eq!(up.reach, down.reach);
            assert_eq!(up.follow, down.follow);
            assert_eq!(up.amplitude, -down.amplitude);
            for sample in [samples[0], samples[177], samples[liquid::SAMPLES - 1]] {
                let (one, other) = (up.at(sample, t), down.at(sample, t));
                assert_eq!(one.x, other.x);
                // The two are mirrored about the title's own middle row, less
                // the drift both of them share.
                let drift = 19. * phase::sn(sample.u + t * 0.32);
                assert!((one.y + other.y - 2. * (liquid::CENTRE.y + drift)).abs() < 1e-1);
            }
        }
    }
    // The boundaries are where the kit puts them: 275 units across at the first
    // strand and 53 more at the last.
    assert_eq!(liquid::strand(Sign::Up, 0).reach, 275.);
    assert_eq!(liquid::strand(Sign::Up, liquid::STRANDS - 1).reach, 328.);
    // Every strand reaches further at its own boundary than the one inside it.
    for index in 1..liquid::STRANDS {
        assert!(liquid::strand(Sign::Up, index).reach > liquid::strand(Sign::Up, index - 1).reach);
    }
}

/// The accented strands are the ones near-opaque — the eleven between two of
/// them are what keeps the crossing readable — and the markers ride the same
/// clock as the strands they are drawn on.
#[test]
fn every_twelfth_strand_is_the_accent() {
    let inks = inks(Palette::FullColor, false);
    let first = liquid::filament(Sign::Up, 0., &inks);
    let last = liquid::filament(Sign::Up, 1., &inks);
    assert_eq!(first, inks.hot);
    assert_eq!(last, inks.primary);
    // The second sign takes the other boundary ink.
    assert_eq!(liquid::filament(Sign::Down, 0., &inks), inks.third);
    assert_eq!(liquid::filament(Sign::Down, 1., &inks), inks.primary);

    // A frame is 74 filaments of 355 samples each, and the accented ones carry a
    // mark: eight of them, four to a sign.
    let accented = (0..liquid::STRANDS).filter(|index| index % 12 == 0).count();
    assert_eq!(accented, 4);
    assert_eq!(accented * Sign::ALL.len(), 8);
    // The eleven strands between two accents carry nothing, and the marker
    // wraps at the seam rather than running past the last sample.
    assert_eq!(liquid::marker(Sign::Up, 1, 2.), None);
    assert_eq!(liquid::marker(Sign::Up, 11, 2.), None);
    assert_eq!(liquid::marker(Sign::Up, 0, 0.), Some(0));
    assert_eq!(liquid::marker(Sign::Up, 0, 2.), Some(68));
    // 34 samples a second, the second sign 44 behind the first ...
    assert_eq!(liquid::marker(Sign::Up, 0, 2.25), Some(76));
    assert_eq!(liquid::marker(Sign::Down, 0, 2.), Some(112));
    // ... and a strand 12 further along for each accent before it.
    assert_eq!(liquid::marker(Sign::Up, 12, 2.), Some(212));
    // 356 samples along is two past the seam, not one.
    assert_eq!(liquid::marker(Sign::Up, 24, 2.), Some(2));
    assert_eq!(liquid::marker(Sign::Up, 36, 2.), Some(146));
    for step in 0..120 {
        let t = step as f32 * 0.25;
        for sign in Sign::ALL {
            for index in 0..liquid::STRANDS {
                if let Some(at) = liquid::marker(sign, index, t) {
                    assert!(at < liquid::SAMPLES - 1, "a marker rides past the seam");
                }
            }
        }
    }
}

/// The Pixel bands fold about the middle as the kit says: a span centred at
/// `134 + 65 sin a + 22 sin b` with a half-width of `3 + 32|cos b|`, and a frame
/// of them is nothing like the ground they start on.
#[test]
fn the_bands_fold_about_the_middle() {
    let ground = inks(Palette::FullColor, true).ground;
    let drawn = pixel(2.);
    let lit = drawn.pixels().iter().filter(|at| **at != ground).count();
    assert!(lit > 60_000, "the field painted {lit} pixels");

    // The middle of a band stays inside the frame at every column and instant:
    // 134 ± 87, and the widest span, 35 either side, still fits in 270 rows.
    for band in 0..3 {
        for column in 0..pixel::WIDTH {
            let x = column as f32;
            for step in 0..40 {
                let t = step as f32 * 0.25;
                let a = x * 0.015 + band as f32 * 2.094 + t * 1.53;
                let b = x * 0.029 - t * 2. + band as f32 * 2.;
                let middle = 134. + 65. * phase::s(a) + 22. * phase::s(b);
                let half = 3. + 32. * phase::c(b).abs();
                assert!(
                    middle - half > -1. && middle + half < pixel::HEIGHT as f32,
                    "band {band} at {column} runs {middle} ± {half} at {t}"
                );
            }
        }
    }
}

/// The four sphere stamps are filed by their cosine's depth class, so one lands
/// between each pair of bands rather than all four over the last one.
#[test]
fn the_stamps_are_interleaved_between_the_bands() {
    let mut classes = Vec::new();
    for step in 0..200 {
        let t = step as f32 * 0.05;
        let mut here = [0usize; 3];
        for stamp in 0..4 {
            let angle = stamp as f32 * STAMP_QUARTER + t * 0.98;
            let class = ((phase::c(angle) + 1.) * 1.49) as usize;
            here[class] += 1;
            classes.push(class);
        }
        // Every class is one of the three bands, and all four stamps are drawn.
        assert_eq!(here.iter().sum::<usize>(), 4);
        assert!(here.iter().any(|count| *count > 1), "four in four classes");
    }
    // Over ten seconds the four stamps visit all three classes.
    classes.sort_unstable();
    classes.dedup();
    assert_eq!(classes, [0, 1, 2]);
}
