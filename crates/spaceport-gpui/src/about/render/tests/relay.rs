//! Chrome Relay: the trefoil's own geometry, the two boundary strands, the depth
//! buckets that stamp the Pixel knot, both treatments' frames, and §03's Check as
//! named tests.

use super::*;
use crate::about::model::Receipts;
use crate::about::render::glyphs;
use crate::about::render::mask::{ARTWORK, Cache};
use crate::about::render::palette::Ink;
use crate::about::render::relay::{self, Bead, Point};
use crate::about::render::score;
use crate::about::render::vector::{self, Pos};
use crate::about::session::Palette;

/// The reader's tint. Chrome Relay is drawn in Full color, which resolves its
/// inks without reading it; the kit's own capture passes the same neutral.
const TINT: u32 = 0x95_d9_cd;

/// The inks the scene is drawn in.
fn inks(mode: Palette, pixel: bool) -> Ink {
    Ink::resolve(relay::RENDERER, mode, false, pixel, TINT)
}

/// A Vector frame of the scene alone at `t`, on the ground the stage clears it
/// to. The edge scales and the score strips the frame wears are drawn outside
/// everything these checks measure.
fn vector(t: f32, lettering: bool) -> Surface {
    let inks = inks(Palette::FullColor, false);
    let mut surface = Surface::filled(vector::WIDTH, vector::HEIGHT, inks.ground);
    relay::draw_vector(&mut surface, &inks, t, lettering, &Receipts::default());
    surface
}

/// A Pixel frame of the scene at `t`, plate and all.
fn pixel(t: f32) -> Surface {
    let inks = inks(Palette::FullColor, true);
    let mut surface = Surface::filled(pixel::WIDTH, pixel::HEIGHT, inks.ground);
    let mut plate = Cache::new(&ARTWORK);
    relay::draw_pixel(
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

/// The colour the Pixel at `x`, `y` holds.
fn texel(surface: &Surface, x: i32, y: i32) -> Rgba {
    surface.pixels()[y as usize * surface.width() + x as usize]
}

/// How far from the ground toward `ink` a colour sits, 0 at the ground and 1 at
/// the ink itself.
fn toward(colour: Rgba, ground: Rgba, ink: Rgba) -> f32 {
    let channel = |index: usize| {
        let span = f32::from(ink[index]) - f32::from(ground[index]);
        if span.abs() < 1. {
            return 0.;
        }
        (f32::from(colour[index]) - f32::from(ground[index])) / span
    };
    (channel(0) + channel(1) + channel(2)) / 3.
}

/// A sample of a bead of `radius`, shaded from `rot`: a sample outside the disc
/// is a failure rather than a colour, so the tests that ask for one say where.
fn sample_at_radius(across: i32, down: i32, radius: i32, rot: f32) -> Rgba {
    match relay::bead_shade(across, down, radius, rot) {
        Some(shade) => shade,
        None => panic!("({across}, {down}) is off a bead of radius {radius}"),
    }
}

/// The same sample, taken from a bead [`relay::beads`] returned.
fn sample_of(across: i32, down: i32, bead: Bead) -> Rgba {
    sample_at_radius(across, down, bead.radius, bead.rot)
}

/// The beats the knot's own clock keeps, for the tests that stamp it.
fn pulse(t: f32) -> f32 {
    score::kick(score::beat(t, relay::BPM))
}

/// §03's Check, the Vector half: the trefoil stays translucent with two strong
/// edge strands. Every strand between the two boundary ones is thin enough that
/// the ground still shows through it, and the two boundary strands are the only
/// ones drawn all but opaque.
#[test]
fn vector_stays_translucent_with_two_strong_edge_strands() {
    assert_eq!(relay::strand_alpha(0), 0.94);
    assert_eq!(relay::strand_alpha(relay::STRANDS - 1), 0.94);
    for pass in 1..relay::STRANDS - 1 {
        assert_eq!(relay::strand_alpha(pass), 0.32, "strand {pass}");
    }
    let inks = inks(Palette::FullColor, false);
    let surface = vector(2., false);
    // A sample of an edge strand is drawn at its own ink; a sample of a strand
    // between them is a blend that still holds the ground, which is what makes
    // the crossing readable in one colour. Each is taken where no other strand
    // comes within three units of it.
    let alone = |pass: usize| -> Rgba {
        for sample in 0..342 {
            let point = relay::strand(pass, sample, 2.);
            let crowded = (0..relay::STRANDS).any(|other| {
                other != pass
                    && (0..=342).step_by(3).any(|step| {
                        let at = relay::strand(other, step, 2.);
                        (at.x - point.x).hypot(at.y - point.y) < 3.
                    })
            });
            if !crowded {
                return sample_at(&surface, point.x, point.y);
            }
        }
        panic!("strand {pass} is never drawn clear of the others");
    };
    let edge = toward(alone(0), inks.ground, inks.primary);
    let inner = toward(alone(20), inks.ground, inks.primary);
    assert!(edge > 0.5, "the edge strand is a blend at {edge}");
    assert!(inner < 0.4, "the inner strand is opaque at {inner}");
    assert!(edge > inner + 0.1, "{edge} is not over {inner}");
}

/// §03's Check, the Pixel half: at a crossing the chrome tube occludes itself.
/// The beads are stamped from the furthest depth bucket to the nearest, so a
/// pixel two beads reach holds the nearer one's own shading — and no bead drawn
/// after it reaches that pixel.
#[test]
fn the_pixel_knot_occludes_itself_at_a_crossing() {
    let t = 2.;
    let surface = pixel(t);
    let beads = relay::beads(t, pulse(t));
    // Two beads whose discs overlap, the later one in the nearer bucket.
    let mut crossing = None;
    for near in 0..beads.len() {
        for far in 0..near {
            let (one, other) = (beads[far], beads[near]);
            if other.bucket <= one.bucket {
                continue;
            }
            let reach = ((other.centre.0 - one.centre.0) as f32)
                .hypot((other.centre.1 - one.centre.1) as f32);
            let (long, short) = (
                one.radius.max(other.radius) as f32,
                one.radius.min(other.radius) as f32,
            );
            if reach < long + short - 8. && reach > (long - short).abs() {
                // A pixel of the nearer bead that the further one also covers.
                let pixel = (other.centre.0 - other.radius / 2, other.centre.1);
                let covered = |bead: Bead| {
                    ((pixel.0 - bead.centre.0) as f32).hypot((pixel.1 - bead.centre.1) as f32)
                        < bead.radius as f32 - 1.
                };
                if covered(other) && covered(one) {
                    crossing = Some((near, one, other, pixel));
                }
            }
        }
    }
    let Some((at, far, near, pixel)) = crossing else {
        panic!("no two beads overlap at 2 s");
    };
    // Nothing is stamped over the crossing afterwards: the nearer bead is the
    // last one to reach it.
    for bead in &beads[at + 1..] {
        assert!(
            ((pixel.0 - bead.centre.0) as f32).hypot((pixel.1 - bead.centre.1) as f32)
                >= bead.radius as f32 - 1.,
            "a bead at {} covers the crossing after the one that should",
            bead.index
        );
    }
    let shade = sample_of(pixel.0 - near.centre.0, pixel.1 - near.centre.1, near);
    assert_eq!(
        texel(&surface, pixel.0, pixel.1),
        shade,
        "the crossing holds the further bead at {far:?}"
    );
}

/// §03's Check, both halves: no depth-order popping. The stamping order is the
/// buckets, furthest first, and inside a bucket the points in the order they were
/// filed — newest first. Nothing is sorted, so the same two beads never swap
/// places between frames.
#[test]
fn the_depth_buckets_keep_their_order_so_nothing_pops() {
    for t in [0., 2., 2.25, 7.5] {
        let beads = relay::beads(t, pulse(t));
        assert_eq!(beads.len(), relay::POINTS);
        assert!(
            beads
                .windows(2)
                .all(|pair| pair[0].bucket <= pair[1].bucket),
            "the buckets are not stamped furthest first at {t} s"
        );
        // Every point of the knot is stamped once, in one bucket only.
        let mut seen = [false; relay::POINTS];
        for bead in &beads {
            assert!(!seen[bead.index], "point {} is stamped twice", bead.index);
            seen[bead.index] = true;
        }
        assert!(seen.iter().all(|at| *at), "a point is never stamped");
        // Inside one bucket the order is descending by index: it is the list the
        // points were threaded onto, not a comparison of their depths.
        let mut start = 0;
        while start < beads.len() {
            let mut end = start + 1;
            while end < beads.len() && beads[end].bucket == beads[start].bucket {
                end += 1;
            }
            let bucket = &beads[start..end];
            for pair in bucket.windows(2) {
                assert!(
                    pair[0].index > pair[1].index,
                    "bucket {} holds {} before {}",
                    pair[0].bucket,
                    pair[0].index,
                    pair[1].index
                );
            }
            start = end;
        }
        // A later frame files the same points the same way: where a bucket keeps
        // two of them, they keep their places too, so nothing pops over anything
        // as the knot turns.
        let later = relay::beads(t + 0.001, pulse(t + 0.001));
        let mut kept = 0;
        for pair in beads.windows(2) {
            if pair[0].bucket != pair[1].bucket {
                continue;
            }
            let of = |index: usize| later.iter().position(|bead| bead.index == index);
            let (Some(one), Some(other)) = (of(pair[0].index), of(pair[1].index)) else {
                continue;
            };
            if later[one].bucket != later[other].bucket {
                continue;
            }
            assert!(
                one < other,
                "{} and {} swapped",
                pair[0].index,
                pair[1].index
            );
            kept += 1;
        }
        assert!(kept > 40, "only {kept} pairs stayed in one bucket at {t} s");
    }
}

/// The knot is the kit's trefoil: `(sin a + 2 sin 2a, cos a − 2 cos 2a, −sin 3a)`
/// 46 units wide and 55 deep, turned by .69 and .4 of the clock and projected by
/// `400/(470 − z)`.
#[test]
fn the_knot_is_the_kits_trefoil() {
    for point in 0..relay::POINTS {
        let at = relay::knot(point);
        assert!(at.x.abs() <= 139. && at.y.abs() <= 139., "{at:?}");
        assert!(at.z.abs() <= 55. + 1e-4, "{at:?}");
    }
    // The first point at a full turn is the first again.
    let first = relay::knot(0);
    let again = relay::knot(relay::POINTS);
    assert!((first.x - again.x).abs() < 1e-2 && (first.y - again.y).abs() < 1e-2);
    // The turn keeps the figure's reach and turns its depths.
    let turned = relay::turn(
        Point {
            x: 10.,
            y: 0.,
            z: 0.,
        },
        0.5,
        0.25,
    );
    assert!(turned.x.hypot(turned.z) - 10. < 1e-3);
    assert_ne!(turned.y, 0.);
    // The stamp of a bead is its own projection: nearer beads are larger.
    let mut sizes = Vec::new();
    for index in 0..relay::POINTS {
        let bead = relay::bead(index, 2., 0.);
        assert!((0..relay::POINTS).contains(&bead.index));
        assert!(bead.radius >= 10, "bead {index} is {} across", bead.radius);
        sizes.push(bead.radius);
    }
    sizes.sort_unstable();
    let Some(largest) = sizes.last() else {
        panic!("the knot has no beads");
    };
    assert!(sizes[0] < *largest);
}

/// A bead is a stamped sphere: nothing is drawn outside its disc, its shading
/// runs across it in the kit's metal ramp, and its glint is the one white sample
/// where the light falls.
#[test]
fn a_bead_is_a_shaded_sphere_with_a_glint() {
    let radius = 30;
    let rot = 2.;
    // Nothing outside the disc is stamped at all.
    assert_eq!(relay::bead_shade(radius + 1, 0, radius, rot), None);
    assert_eq!(relay::bead_shade(-radius - 1, 0, radius, rot), None);
    assert_eq!(relay::bead_shade(0, -radius, radius, rot), None);
    assert_eq!(relay::bead_shade(0, radius + 2, radius, rot), None);
    // The glint sits where the kit puts it — .34 of the radius left and .49 of it
    // up — and is the only pure white on the bead.
    let glint = sample_at_radius(-10, -15, radius, rot);
    assert_eq!(glint, [0xff, 0xff, 0xff, 0xff]);
    // The ramp runs across the bead: a bead of one colour would be a dot.
    let mut shades = Vec::new();
    for down in -radius..=radius {
        for across in -radius..=radius {
            if let Some(shade) = relay::bead_shade(across, down, radius, rot)
                && !shades.contains(&shade)
            {
                shades.push(shade);
            }
        }
    }
    assert!(shades.len() > 20, "a bead holds {} colours", shades.len());
    assert!(
        shades.len() < (radius * radius) as usize,
        "the ramp is noise"
    );
    // The waist and the two limbs are three different samples of it.
    let waist = sample_at_radius(0, 0, radius, rot);
    let top = sample_at_radius(0, -20, radius, rot);
    let bottom = sample_at_radius(0, 20, radius, rot);
    assert_ne!(top, waist);
    assert_ne!(bottom, waist);
    assert_ne!(top, bottom);
}

/// The name is the kit's own lettering for Relay: the plain style in the face
/// whose disc carries a hot counter-dot, 1.32 units a step of the nine-line
/// lattice.
#[test]
fn the_name_is_the_kits_relay_face() {
    assert_eq!(relay::NAME.origin, Pos { x: 199., y: 191. });
    assert_eq!(relay::NAME.scale, 1.32);
    assert_eq!(relay::NAME.style, glyphs::Style::Plain);
    assert_eq!(relay::NAME.face, glyphs::Face::Relay);
    // The lettering is the only thing the switch changes, and it stays inside
    // the box the name is set in.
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
            (30. ..=370.).contains(&column) && (100. ..=290.).contains(&row),
            "the lettering reaches ({column}, {row})"
        );
    }
    assert!(differing > 5_000, "the name draws {differing} samples");
}

/// The couplers ride their own clocks: four of them, 72 units apart, each bobbing
/// on its own phase, with the link from each to the next drawn between them.
#[test]
fn the_couplers_ride_their_own_clocks() {
    let mut places = Vec::new();
    for index in 0..relay::COUPLERS {
        let (centre, angle) = relay::coupler(index, 2.);
        assert!((centre.x - (76. + 72. * index as f32)).abs() < 1e-4);
        assert!(
            (centre.y - 329.).abs() <= 7.001,
            "coupler {index} at {}",
            centre.y
        );
        assert!((angle - (0.9 + index as f32 * math::TAU / 4.)).abs() < 1e-4);
        places.push(centre);
    }
    assert!(places.windows(2).all(|pair| pair[0].x < pair[1].x));
    // Each bob is its own: no two couplers are at the same row.
    assert_ne!(relay::coupler(0, 2.).0.y, relay::coupler(1, 2.).0.y);
    // The bars hang from one line, which is drawn across the figure.
    let surface = vector(2., false);
    let ground = inks(Palette::FullColor, false).ground;
    let mut drawn = 0;
    for bar in 0..65 {
        let x = 45. + 4.2 * bar as f32;
        if sample_at(&surface, x, 80.) != ground {
            drawn += 1;
        }
    }
    assert!(drawn > 40, "only {drawn} of the 65 bars are drawn");
}

/// A frame is a pure function of the instant it is asked for: holding the scene
/// holds the strands, the threads, the couplers and the Pixel knot with it.
#[test]
fn a_pause_freezes_the_trefoil_with_the_scene() {
    assert_eq!(vector(2., true).pixels(), vector(2., true).pixels());
    assert_ne!(vector(2., true).pixels(), vector(2.25, true).pixels());
    assert_ne!(relay::strand(3, 40, 2.), relay::strand(3, 40, 2.25));
    assert_ne!(relay::thread(2, 0.5, 2.), relay::thread(2, 0.5, 2.25));
    assert_ne!(relay::coupler(1, 2.), relay::coupler(1, 2.25));
    assert_ne!(relay::bead(40, 2., 0.), relay::bead(40, 2.25, 0.));
    assert_eq!(pixel(2.).pixels(), pixel(2.).pixels());
    assert_ne!(pixel(2.).pixels(), pixel(2.25).pixels());
}

/// The Pixel knot's own ground is drawn under every bead, from the first sample
/// of the frame to the last: a sky ramped from its two ends, its stars and the
/// nine bands, so no bead floats on the stage's own ground.
#[test]
fn the_pixel_sky_is_drawn_under_the_knot() {
    let surface = pixel(2.);
    let ground = inks(Palette::FullColor, true).ground;
    let luma = |colour: Rgba| {
        (f32::from(colour[0]) * 0.25 + f32::from(colour[1]) * 0.62 + f32::from(colour[2]) * 0.13)
            / 255.
    };
    // Every sample of the frame is the drawing's, and none of them the stage's
    // ground: the sky reaches the corners the knot never does.
    assert!(
        !surface.pixels().contains(&ground),
        "a sample of the stage's ground survived the frame"
    );
    // The sky is a ramp rather than one colour: the top of the frame is the
    // darker end, wherever the knot is not.
    assert!(luma(texel(&surface, 2, 2)) < luma(texel(&surface, 2, 60)));
}
