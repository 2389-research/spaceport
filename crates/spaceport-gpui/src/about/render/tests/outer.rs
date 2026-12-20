//! Outer Track: the projection two scenes share, the two halves of the rings and
//! what the globe hides, the eight tracked nodes, both treatments' frames, and
//! §03's Check as named tests.

use super::*;
use crate::about::model::Receipts;
use crate::about::render::glyphs;
use crate::about::render::mask::{self, ARTWORK, Cache};
use crate::about::render::outer::{self, Nebula};
use crate::about::render::palette::{Ink, rgb};
use crate::about::render::vector::{self, Pos};
use crate::about::session::Palette;

/// The reader's tint. Outer Track is drawn in Full color, which resolves its
/// inks without reading it; the kit's own capture passes the same neutral.
const TINT: u32 = 0x95_d9_cd;

/// The inks the scene is drawn in.
fn inks(mode: Palette, pixel: bool) -> Ink {
    Ink::resolve(outer::RENDERER, mode, false, pixel, TINT)
}

/// A Vector frame of the scene alone at `t`, on the ground the stage clears it
/// to. The edge scales and the score strips the frame wears are drawn outside
/// everything these checks measure.
fn vector(t: f32, lettering: bool) -> Surface {
    let inks = inks(Palette::FullColor, false);
    let mut surface = Surface::filled(vector::WIDTH, vector::HEIGHT, inks.ground);
    outer::draw_vector(&mut surface, &inks, t, lettering, &Receipts::default());
    surface
}

/// A Pixel frame of the scene at `t`, plate and all.
fn pixel(t: f32) -> Surface {
    let inks = inks(Palette::FullColor, true);
    let mut surface = Surface::filled(pixel::WIDTH, pixel::HEIGHT, inks.ground);
    let mut plate = Cache::new(&ARTWORK);
    outer::draw_pixel(
        &mut surface,
        &inks,
        t,
        true,
        &mut plate,
        &Nebula::new(),
        &Receipts::default(),
    );
    surface
}

/// A Vector frame of the scene at `t` carrying `receipts`: the same frame [`vector`]
/// draws, with B1's residue on its ring plane.
fn vector_with(t: f32, lettering: bool, receipts: &Receipts) -> Surface {
    let inks = inks(Palette::FullColor, false);
    let mut surface = Surface::filled(vector::WIDTH, vector::HEIGHT, inks.ground);
    outer::draw_vector(&mut surface, &inks, t, lettering, receipts);
    surface
}

/// The residue a committed switch out of Deep Packet leaves on Outer Track, as the
/// model places it — so each point's `behind` flag is the globe's own occlusion
/// test, not one a test wrote down.
fn residue() -> Receipts {
    let tips: Vec<crate::about::model::Sample> = (0..12)
        .map(|index| crate::about::model::Sample {
            channel: index as u8 % 4,
            feature: index as u32,
            point: crate::about::model::Point {
                x: 0.12 + 0.06 * index as f32,
                y: 0.28 + 0.05 * index as f32,
            },
            tangent: 0.3 * index as f32,
        })
        .collect();
    let mut model = crate::about::model::Model::new(
        crate::about::model::Mode::Generative(crate::about::model::Seed::fixed(0x2389)),
        false,
    );
    model.advance(0.5);
    model.present(&tips);
    model.leave(crate::about::Scene::DeepPacket);
    model.advance(1.);
    model.receipts(crate::about::Scene::OuterTrack, 1.)
}

/// The pair's own order: the half of the residue behind the globe is drawn before
/// the globe and erased by its disc, and the half in front of it lands over it. A
/// mark the model put behind the globe leaves the frame exactly as it was; one in
/// front changes it.
#[test]
fn the_globe_erases_the_residue_behind_it_and_keeps_the_residue_in_front() {
    let receipts = residue();
    let calm = vector(1., true);
    let marked = vector_with(1., true, &receipts);
    let (mut behind, mut front) = (0, 0);
    for receipt in receipts.iter() {
        let x = receipt.at.x.clamp(0., 799.);
        let y = receipt.at.y.clamp(0., 449.);
        if receipt.behind {
            behind += 1;
            assert_eq!(
                sample_at(&calm, x, y),
                sample_at(&marked, x, y),
                "a mark behind the globe showed through it at ({x}, {y})"
            );
        } else if sample_at(&calm, x, y) != sample_at(&marked, x, y) {
            front += 1;
        }
    }
    assert!(behind > 0, "the fixture put no mark behind the globe");
    assert!(front > 0, "no mark in front of the globe was drawn");
}

/// The colour the sample nearest the logical point `x`, `y` holds.
fn sample_at(surface: &Surface, x: f32, y: f32) -> Rgba {
    surface.pixels()[(y * 2.) as usize * surface.width() + (x * 2.) as usize]
}

/// The colour the Pixel at `x`, `y` holds.
fn texel(surface: &Surface, x: i32, y: i32) -> Rgba {
    surface.pixels()[y as usize * surface.width() + x as usize]
}

/// Whether any sample within `reach` units of `point` carries ink: a line is a
/// sample wide, so its own vertices are where the drawing is checked.
fn inked(surface: &Surface, point: Pos, reach: f32) -> bool {
    let ground = inks(Palette::FullColor, false).ground;
    let steps = (reach * 2.) as i32;
    for down in -steps..=steps {
        for across in -steps..=steps {
            let at = sample_at(
                surface,
                point.x + across as f32 / 2.,
                point.y + down as f32 / 2.,
            );
            if at != ground {
                return true;
            }
        }
    }
    false
}

/// Whether a sample is one of the rings' own inks rather than the ground, the
/// globe's teal grid or the near-white name: amber runs warmer than green, the
/// third ink bluer than it. A ring drawn over a grid line can read as neither,
/// which is why the checks look at whole halves rather than single samples.
fn ring_ink(pixel: Rgba) -> bool {
    let (red, green, blue) = (pixel[0], pixel[1], pixel[2]);
    (red > green.saturating_add(4) && red > blue.saturating_add(10))
        || blue > green.saturating_add(6)
}

/// Whether the two frames differ anywhere within `reach` units of `centre`.
fn moved(one: &Surface, other: &Surface, centre: Pos, reach: f32) -> bool {
    let steps = (reach * 2.) as i32;
    for down in -steps..=steps {
        for across in -steps..=steps {
            let (x, y) = (centre.x + across as f32 / 2., centre.y + down as f32 / 2.);
            if sample_at(one, x, y) != sample_at(other, x, y) {
                return true;
            }
        }
    }
    false
}

/// Whether any of the eight tracked nodes the globe leaves visible is within
/// `reach` units of `point`: a node is drawn in the hot ink, which is not the
/// rings', and a check of what the rings left behind has to look past it.
fn near_node(point: Pos, reach: f32, t: f32) -> bool {
    (0..outer::TRACKED).any(|index| {
        outer::tracked_node(index, t).is_some_and(|node| {
            (node.x - point.x).hypot(node.y - point.y) < reach + outer::tracked_size(index)
        })
    })
}

/// The pair the kit's own C answers for `globe`: the longitude and latitude in
/// radians, and the point they project to on the globe at (400, 211) of radius
/// 148, leaned by .39.
#[allow(
    clippy::excessive_precision,
    reason = "2026-12-19: the kit's own projection, kept verbatim"
)]
const PROJECTED: [(f32, f32, f32, f32); 6] = [
    (0., 0., 400., 211.),
    (0.7, 0., 488.185_03, 247.248_87),
    (0., 0.7, 363.751_25, 299.184_72),
    (1.2, -0.5, 538.941_4, 191.396_91),
    (-1.570_796_4, 0.3, 252.598_53, 197.697_77),
    (2.4, 1.1, 391.793_98, 350.234_04),
];

/// The projection puts a longitude and latitude where the kit's own C puts it,
/// and the limb — a quarter turn either side of the near face — is the circle
/// the disc is inked at, whatever latitude it is measured at.
#[test]
fn the_globe_projects_longitude_and_latitude_where_the_kit_does() {
    for (longitude, latitude, x, y) in PROJECTED {
        let point = outer::project_globe(outer::CENTRE, outer::RADIUS, longitude, latitude, 0.39);
        assert!(
            (point.x - x).abs() < 1e-3 && (point.y - y).abs() < 1e-3,
            "({longitude}, {latitude}) projected to {point:?}, not ({x}, {y})"
        );
    }
    // Every point of the sphere projects inside the disc, and a quarter turn
    // from the near face — the limb — projects onto it: the projection is not a
    // bulge or a shrink.
    for longitude in -8..=8 {
        for latitude in -8..=8 {
            let (u, v) = (longitude as f32 * 0.2, latitude as f32 * 0.2);
            let point = outer::project_globe(outer::CENTRE, outer::RADIUS, u, v, 0.39);
            let reach = (point.x - outer::CENTRE.x).hypot(point.y - outer::CENTRE.y);
            assert!(reach <= outer::RADIUS + 1e-3, "{reach} at ({u}, {v})");
        }
    }
    for longitude in [-math::TAU / 4., math::TAU / 4.] {
        let point = outer::project_globe(outer::CENTRE, outer::RADIUS, longitude, 0., 0.39);
        let reach = (point.x - outer::CENTRE.x).hypot(point.y - outer::CENTRE.y);
        assert!((reach - outer::RADIUS).abs() < 1e-2, "{reach} on the limb");
    }
}

/// The 23 candidate radii, `181 + 5.2i`, without the sixteenth to the
/// eighteenth: 20 rings, from 181 to 295.4.
#[test]
fn the_rings_are_the_kits_candidates_with_three_left_out() {
    let mut drawn = Vec::new();
    for candidate in 0..outer::RING_CANDIDATES {
        if let Some(major) = outer::ring_major(candidate) {
            assert!((major - (181. + 5.2 * candidate as f32)).abs() < 1e-3);
            drawn.push(major);
        }
    }
    assert_eq!(drawn.len(), 20);
    assert!((drawn[0] - 181.).abs() < 1e-3);
    assert!((drawn[19] - 295.4).abs() < 1e-2);
    for omitted in 15..18 {
        assert_eq!(outer::ring_major(omitted), None, "candidate {omitted}");
    }
}

/// The two halves of a ring are half a turn each, and they meet at the ellipse's
/// ends: the first runs over the lower lobe (the sine of its angle positive),
/// the second over the upper one. The whole of the occlusion follows from which
/// half is painted when.
#[test]
fn the_ring_halves_meet_at_the_ellipses_ends() {
    for major in [181., 220.4, 295.4] {
        let start = outer::ring_point(outer::CENTRE, major, outer::ring_angle(0, 0));
        let end = outer::ring_point(
            outer::CENTRE,
            major,
            outer::ring_angle(1, outer::RING_SAMPLES),
        );
        assert!(start.x > outer::CENTRE.x && start.y < outer::CENTRE.y);
        assert!((start.x - end.x).abs() < 1e-3 && (start.y - end.y).abs() < 1e-3);
        let meeting = outer::ring_point(
            outer::CENTRE,
            major,
            outer::ring_angle(0, outer::RING_SAMPLES),
        );
        let other = outer::ring_point(outer::CENTRE, major, outer::ring_angle(1, 0));
        assert!((meeting.x - other.x).abs() < 1e-3 && (meeting.y - other.y).abs() < 1e-3);
        for sample in 0..=outer::RING_SAMPLES {
            assert!(phase::sn(outer::ring_angle(0, sample)) >= 0., "{sample}");
            assert!(phase::sn(outer::ring_angle(1, sample)) <= 0., "{sample}");
        }
        // Each half dips inside the globe: it is the disc's fill, not the
        // ellipse's own shape, that decides what of them is seen.
        for side in 0..2 {
            let deepest = outer::ring_point(outer::CENTRE, major, outer::ring_angle(side, 71));
            let reach = (deepest.x - outer::CENTRE.x).hypot(deepest.y - outer::CENTRE.y);
            assert!(reach < outer::RADIUS, "{reach} of {major} on side {side}");
        }
    }
}

/// §03's Check: the globe occludes the far linework. The half of the rings the
/// kit paints before the globe is erased where the disc covers it, while the
/// half painted afterwards is left standing on the disc; and the tracked nodes
/// the C hides are the far ones whose flattened radius falls inside the globe.
#[test]
fn the_globe_occludes_the_far_linework() {
    let t = 2.;
    let surface = vector(t, true);
    let mut erased = 0;
    let mut standing = 0;
    for candidate in 0..outer::RING_CANDIDATES {
        let Some(major) = outer::ring_major(candidate) else {
            continue;
        };
        for side in 0..2 {
            for sample in 0..=outer::RING_SAMPLES {
                let point =
                    outer::ring_point(outer::CENTRE, major, outer::ring_angle(side, sample));
                let reach = (point.x - outer::CENTRE.x).hypot(point.y - outer::CENTRE.y);
                if reach >= outer::RADIUS - 2. || near_node(point, 3., t) {
                    continue;
                }
                let ink = ring_ink(sample_at(&surface, point.x, point.y));
                match side {
                    0 => {
                        assert!(!ink, "the far rings reach {point:?} inside the globe");
                        erased += 1;
                    }
                    _ => standing += ink as usize,
                }
            }
        }
    }
    // The check has teeth: every ring's far half crosses the disc, and the near
    // halves are drawn over it.
    assert!(
        erased > 20 * 2,
        "only {erased} far samples inside the globe"
    );
    assert!(standing > 20, "only {standing} near samples on the globe");
}

/// The visibility predicate is the C's: a node is hidden when the sine of its
/// angle is negative *and* its flattened radius is inside the globe — not the
/// sign the two ring halves are split on, and not the projected distance. A
/// revolution shows both halves of that: hidden nodes inside the disc, drawn
/// nodes outside it on the same sign.
#[test]
fn the_globe_hides_the_far_nodes_it_covers() {
    let mut hidden = 0;
    let mut drawn_far = 0;
    for index in 0..outer::TRACKED {
        let major = 196. + 12. * index as f32;
        for tick in 0..200 {
            let t = tick as f32 * 0.17;
            let a = outer::tracked_angle(index, t);
            let (u, v) = (major * phase::cs(a), outer::FLATTEN * major * phase::sn(a));
            let covered = u * u + v * v < outer::RADIUS * outer::RADIUS;
            let behind = phase::sn(a) < 0. && covered;
            assert_eq!(
                outer::behind_globe(major, a),
                behind,
                "node {index} at {t} s"
            );
            assert_eq!(outer::tracked_node(index, t).is_none(), behind);
            if behind {
                hidden += 1;
                let point = outer::ring_point(outer::CENTRE, major, a);
                let reach = (point.x - outer::CENTRE.x).hypot(point.y - outer::CENTRE.y);
                assert!(reach < outer::RADIUS, "a hidden node at {reach}");
            } else if phase::sn(a) < 0. {
                drawn_far += 1;
            }
        }
    }
    assert!(
        hidden > 0 && drawn_far > 0,
        "{hidden} hidden, {drawn_far} far"
    );
}

/// The eight nodes turn on orbits of their own on the rings' plane: their radii
/// step by twelve units, the outer ones the faster, and where the kit's C puts
/// them at 2 s is where this draws them.
#[allow(
    clippy::excessive_precision,
    reason = "2026-12-19: the kit's own node positions, kept verbatim"
)]
const TRACKED_AT_2: [(f32, f32); 8] = [
    (577.781_86, 191.762_6),
    (456.274_69, 257.375_49),
    (272.567_47, 292.025_12),
    (174.407_14, 262.801_85),
    (253.859_39, 187.147_34),
    (463.151_18, 123.517_26),
    (640.618_53, 126.232_57),
    (635.525_51, 199.377_76),
];

#[test]
fn the_eight_tracked_nodes_orbit_on_the_rings_plane() {
    assert_eq!(outer::TRACKED, TRACKED_AT_2.len());
    let mut speeds = Vec::new();
    for (index, (x, y)) in TRACKED_AT_2.iter().enumerate() {
        // Each node advances t × (.22 + .035 × index) around its own orbit, so
        // the outer ones overtake the inner ones.
        let speed = outer::tracked_angle(index, 1.) - outer::tracked_angle(index, 0.);
        assert!((speed - (0.22 + 0.035 * index as f32)).abs() < 1e-5);
        speeds.push(speed);
        assert!((3. ..=6.).contains(&outer::tracked_size(index)));
        let point = outer::tracked_node(index, 2.);
        match point {
            Some(point) => assert!(
                (point.x - x).abs() < 1e-2 && (point.y - y).abs() < 1e-2,
                "node {index} at {point:?}, not ({x}, {y})"
            ),
            // The sixth node is the one the globe hides at 2 s; the kit's
            // position for it is recorded all the same.
            None => assert_eq!(index, 5, "node {index} was hidden"),
        }
    }
    speeds.sort_by(f32::total_cmp);
    assert!(speeds.windows(2).all(|pair| pair[0] < pair[1]));
}

/// §03's Check: the name follows the rings. The lettering is set at the globe's
/// own centre, and every point of it lands through the same .97/.24 turn the
/// ring plane is inclined by — so the word lies on the plane rather than square
/// to the frame.
#[test]
fn the_name_follows_the_rings() {
    assert_eq!(outer::NAME.origin, outer::CENTRE);
    assert_eq!(outer::NAME.scale, 1.83);
    assert_eq!(outer::NAME.style, glyphs::Style::Rotate);
    let mut points = 0;
    for contour in glyphs::contours() {
        for run in &contour.runs {
            for point in run {
                let placed = glyphs::at(outer::NAME, contour.line, *point, 0.);
                let turned = outer::incline(
                    outer::NAME.origin,
                    point.x * outer::NAME.scale,
                    point.y * outer::NAME.scale,
                );
                assert!(
                    (placed.x - turned.x).abs() < 1e-3 && (placed.y - turned.y).abs() < 1e-3,
                    "line {} at {point:?} landed at {placed:?}",
                    contour.line
                );
                points += 1;
            }
        }
    }
    assert!(points > 40, "only {points} lattice points");
    // The turn is the rings': a point on the ellipse's first quadrant is moved
    // the same way as a letter's.
    let (u, v) = (60., 30.);
    let ring = outer::incline(Pos { x: 0., y: 0. }, u, v);
    assert!((ring.x - (0.97 * u + 0.24 * v)).abs() < 1e-4);
    assert!((ring.y - (0.97 * v - 0.24 * u)).abs() < 1e-4);
}

/// §03's Check: a colourless still reads as a ringed planet. Reduced to one ink
/// over a flat ground, the drawing still has its globe — rim, dial and grid —
/// and the rings running out past it on both sides.
#[test]
fn a_colourless_still_reads_as_a_ringed_planet() {
    let inks = inks(Palette::Mono, false);
    let mut surface = Surface::filled(vector::WIDTH, vector::HEIGHT, inks.ground);
    outer::draw_vector(&mut surface, &inks, 2., true, &Receipts::default());
    let ground = inks.ground;
    assert_ne!(ground, inks.front);
    // The globe's outline is inked at most of eight points around it.
    let mut rim = 0;
    for step in 0..8 {
        let angle = step as f32 * math::TAU / 8. + 0.2;
        let point = vector::polar(outer::CENTRE.x, outer::CENTRE.y, outer::RADIUS, angle);
        rim += inked(&surface, point, 1.5) as usize;
    }
    assert!(rim >= 6, "only {rim} of the globe's rim is drawn");
    // The grid reaches the disc's middle, and the outermost rod of the rings
    // runs out past the globe on both sides.
    let middle = vector::polar(outer::CENTRE.x, outer::CENTRE.y, 40., 1.9);
    assert!(
        inked(&surface, middle, 12.),
        "no grid in the globe's middle"
    );
    for side in 0..2 {
        let end = outer::ring_point(
            outer::CENTRE,
            295.6,
            outer::ring_angle(side, if side == 0 { 0 } else { 143 }),
        );
        assert!(inked(&surface, end, 2.), "the rings stop at {end:?}");
    }
    // The colour is the palette's, not the scene's: the same still in Full
    // color is a different picture.
    assert_ne!(surface.pixels(), vector(2., true).pixels());
}

/// §03's Check: a pause during rotation freezes the moons too. A frame is a
/// pure function of the instant it is asked for, and the moons read that instant
/// rather than a clock of their own, so holding the scene holds them with it.
#[test]
fn a_pause_during_rotation_freezes_the_moons_too() {
    let still = vector(2., true);
    assert_eq!(still.pixels(), vector(2., true).pixels());
    let later = vector(2.25, true);
    assert_ne!(still.pixels(), later.pixels());
    for index in 0..2 {
        assert_eq!(outer::moon_phase(index, 2.), outer::moon_phase(index, 2.));
        assert_ne!(outer::moon_phase(index, 2.), outer::moon_phase(index, 2.25));
        let (centre, radius) = outer::moon(index);
        assert!(
            moved(&still, &later, centre, radius + 12.),
            "moon {index} did not move with the scene"
        );
    }
    // The globes' own grid moved on the same instant.
    let face = outer::project_globe(outer::CENTRE, 70., 1., 0.4, 0.39);
    let turned = outer::project_globe(outer::CENTRE, 70., 1.2, 0.4, 0.39);
    assert_ne!(face, turned);
}

/// The Pixel sphere is lit from the upper left, as the kit's normals say, and
/// its limb is a ramp: warm where the light reaches it and cold where the shell
/// turns away.
#[test]
fn the_sphere_is_lit_from_the_upper_left_and_rimmed() {
    let surface = pixel(2.);
    let (lit_y, dark_y) = (
        texel(&surface, 240 - 40, 133 - 40),
        texel(&surface, 240 + 40, 133 + 40),
    );
    let take = |pixel: Rgba| u16::from(pixel[0]) + u16::from(pixel[1]) + u16::from(pixel[2]);
    assert!(
        take(lit_y) > take(dark_y),
        "{lit_y:?} is not lit over {dark_y:?}"
    );
    let (warm, cold) = (
        texel(&surface, 240 - 92, 133),
        texel(&surface, 240 + 92, 133),
    );
    assert!(warm[0] > warm[2], "the lit limb is not warm: {warm:?}");
    assert!(cold[2] > cold[0], "the far limb is not cold: {cold:?}");
    // The terrain drifts, so two instants are two spheres.
    assert_ne!(surface.pixels(), pixel(2.25).pixels());
}

/// The two radial gaps are the kit's: a candidate whose orbit falls in either is
/// drawn by neither pass, and every other candidate is drawn by exactly one of
/// them, which is all the two-pass split is.
#[test]
fn the_grains_leave_the_two_radial_gaps() {
    let mut excluded = 0;
    let mut drawn = 0;
    for index in 0..outer::GRAINS {
        let radius = outer::grain_orbit(index);
        let gap = (radius > 143. && radius < 153.) || (radius > 181. && radius < 185.);
        let near = outer::grain(index, 0, 2.);
        let far = outer::grain(index, 1, 2.);
        assert!(
            near.is_some() != far.is_some() || (gap && near.is_none() && far.is_none()),
            "grain {index}"
        );
        if gap {
            assert!(near.is_none() && far.is_none(), "grain {index} in a gap");
            excluded += 1;
        } else {
            assert!(near.is_some() || far.is_some(), "grain {index} dropped");
            drawn += 1;
        }
        if let Some((place, orbit)) = near.or(far) {
            assert_eq!(orbit, radius);
            // The plane is flattened to .248 and turned, so a grain's screen
            // offset from the sphere is a fraction of the orbit it flies at:
            // at most .96 of it across and .39 of it down.
            let (across, down) = (place.x - 240., place.y - 133.);
            assert!(
                across.abs() <= 0.96 * radius + 0.5,
                "grain {index} at {across}"
            );
            assert!(down.abs() <= 0.39 * radius + 0.5, "grain {index} at {down}");
        }
    }
    assert!(excluded > 0 && drawn > 0, "{excluded} in the gaps");
}

/// The Pixel frame starts from the nebula the box keeps, not from a new one:
/// the three-frequency ground is measured once, and a frame paints over it.
#[test]
fn the_pixel_frame_starts_from_the_cached_nebula() {
    let one = Nebula::new();
    assert_eq!(one.pixels(), Nebula::new().pixels());
    let surface = pixel(2.);
    // The top left corner of the plate is nebula: nothing the scene draws
    // reaches it.
    assert_eq!(texel(&surface, 1, 1), one.pixels()[pixel::WIDTH + 1]);
    assert!(
        one.pixels().iter().any(|pixel| *pixel != rgb(0x05061a)),
        "the nebula is one flat colour"
    );
}

/// Outer Track's plate is set at its own row — 183, the kit's `BASE` for
/// renderer 9 — so the wordmark sits below the sphere's waist rather than at
/// Deep Packet's row.
#[test]
fn the_plate_lands_at_outer_tracks_own_row() {
    let mut cache = Cache::new(&ARTWORK);
    let ground = rgb(0x171418);
    let mut surface = Surface::filled(pixel::WIDTH, pixel::HEIGHT, ground);
    mask::draw(&mut surface, &mut cache, &ARTWORK, outer::RENDERER, 0.);
    let drawn: Vec<(i32, i32)> = (0..pixel::HEIGHT as i32)
        .flat_map(|row| (0..pixel::WIDTH as i32).map(move |column| (column, row)))
        .filter(|(column, row)| texel(&surface, *column, *row) != ground)
        .collect();
    assert!(drawn.len() > 6_000, "{} samples drawn", drawn.len());
    for (column, row) in drawn {
        assert!((24..470).contains(&column), "column {column}");
        assert!((173..=260).contains(&row), "row {row}");
    }
}
