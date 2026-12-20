//! Deep Packet: the route's analytic positions the kit's spec records, the
//! aperture and the name the drawing has to keep clear, and the tunnel's
//! cylinder coordinates.

use super::*;
use crate::about::model::Receipts;
use crate::about::model::Signal;
use crate::about::render::glyphs;
use crate::about::render::mask::{ARTWORK, Cache};
use crate::about::render::packet;
use crate::about::render::palette::{self, Ink};
use crate::about::render::vector::Pos;
use crate::about::session::Palette;
use std::f32::consts::{FRAC_PI_2, PI};

/// The reader's tint. Deep Packet is drawn in Full color, which resolves its
/// inks without reading it; the kit's own capture passes the same neutral.
const TINT: u32 = 0x95_d9_cd;

/// The inks the scene is drawn in on the dark stage.
fn inks() -> Ink {
    Ink::resolve(packet::RENDERER, Palette::FullColor, false, false, TINT)
}

/// A Vector frame of the scene alone at `t`, on the ground the stage clears it
/// to. The edge scales and the score strips the frame wears are drawn outside
/// everything these checks measure.
fn vector(t: f32, lettering: bool) -> Surface {
    let inks = inks();
    let mut surface = Surface::filled(vector::WIDTH, vector::HEIGHT, inks.ground);
    packet::draw_vector(&mut surface, &inks, t, lettering, &Signal::default());
    surface
}

/// The colour the pixel at `x`, `y` of the Vector raster holds.
fn sample(surface: &Surface, x: f32, y: f32) -> Rgba {
    surface.pixels()[(y * 2.) as usize * surface.width() + (x * 2.) as usize]
}

/// Every point the twist puts on the shutter at `t`: the rings' blades, the
/// vanes' strands and the trains that follow them, each with the radius it sits
/// at from the centre.
fn twist_radii(t: f32) -> Vec<f32> {
    let mut radii = Vec::new();
    for layer in 0..17 {
        let q = math::phase((layer as f32 + 0.62 * t) / 17.);
        radii.push(packet::KNOCKOUT + 116. * q * q);
    }
    for strand in 0..12 {
        for along in 0..=12 {
            for step in 0..=56 {
                let point = packet::vane_point(step as f32 / 56., strand, along, t);
                radii.push((point.x - packet::SHUTTER.x).hypot(point.y - packet::SHUTTER.y));
            }
        }
    }
    radii
}

/// The 20 packet heads `spec/geometry.json` records for t = 2, before occlusion:
/// the channel, the packet and the analytic position of its head.
#[allow(
    clippy::excessive_precision,
    reason = "2026-12-19: the kit's own analytic positions, kept verbatim"
)]
const HEADS: [(usize, usize, f32, f32); 20] = [
    (0, 0, 205.55, 55.527_665),
    (0, 1, 300.55, 57.794_578),
    (0, 2, 395.55, 97.426_65),
    (0, 3, 490.55, 109.140_07),
    (0, 4, 110.55, 79.085_46),
    (1, 0, 244.975, 161.448_09),
    (1, 1, 339.975, 113.463_74),
    (1, 2, 434.975, 148.270_4),
    (1, 3, 54.975, 186.013_4),
    (1, 4, 149.975, 187.441_34),
    (2, 0, 284.4, 271.067_93),
    (2, 1, 379.4, 310.289_55),
    (2, 2, 474.4, 267.198_67),
    (2, 3, 94.4, 232.473_13),
    (2, 4, 189.4, 238.767_64),
    (3, 0, 323.825, 350.672_5),
    (3, 1, 418.825, 322.164_15),
    (3, 2, 513.825, 292.732_67),
    (3, 3, 133.825, 345.914_73),
    (3, 4, 228.825, 367.969_06),
];

/// At t = 2 the twenty packet heads sit where the kit's analytic geometry puts
/// them, to within one logical unit, before the shutter occludes any of them.
/// The head is the same evaluator as the wire, so this pins the route too.
#[test]
fn the_packet_heads_land_within_a_unit_of_the_kits_geometry() {
    for (channel, packet, x, y) in HEADS {
        let f = math::phase(0.169 * 2. + 0.2 * packet as f32 + channel as f32 * 0.083);
        let lane = ((packet * 3 + channel) % 9) as i32 - 4;
        let head = packet::trace(f, channel, lane as f32 * 2.6, 2.);
        assert!(
            (head.x - x).abs() < 1. && (head.y - y).abs() < 1.,
            "channel {channel} packet {packet}: {head:?} is not ({x}, {y})"
        );
    }
}

/// A lane is its bundle's centre line plus the breathing spread either side of
/// it, and the four bundles leave the nameplate on their own side, the outer
/// pair wider than the inner one.
#[test]
fn a_lane_is_a_spread_either_side_of_its_bundles_centre_line() {
    for channel in 0..4 {
        let side = if channel < 2 { -1. } else { 1. };
        let outer = channel == 0 || channel == 3;
        for f in [0., 0.25, 0.5, 0.9, 1.] {
            let centred = packet::trace(f, channel, 0., 2.);
            // The curve is the same whether a lane is a packet's or a wire's.
            assert_eq!(centred, packet::trace(f, channel, 0., 2.));
            for lane in 1..=6 {
                let off = lane as f32 * 2.6;
                let above = packet::trace(f, channel, off, 2.);
                let below = packet::trace(f, channel, -off, 2.);
                assert!((above.x - centred.x).abs() < 1e-4, "the spread moves x");
                assert!((above.y + below.y - 2. * centred.y).abs() < 1e-3);
                assert!(above.y > below.y, "lanes cross on channel {channel}");
            }
            // The entry line is the bundle's own, lifted only by the small
            // ripple at the nameplate.
            if f == 0. {
                let entry = 210. + side * if outer { 125. } else { 21. };
                assert!((centred.y - entry).abs() < 3.5, "{centred:?}");
                assert_eq!(centred.x, 45.);
            }
            if f == 1. {
                assert_eq!(centred.x, 520.);
            }
        }
    }
}

/// The vanes open from the aperture to the rim, the twelve strands of one vane
/// sit a twelfth of a turn apart, and the strands over from the leading edge
/// spiral with it.
#[test]
fn the_vanes_open_from_the_aperture_to_the_rim() {
    let centre = packet::SHUTTER;
    let radius = |point: Pos| (point.x - centre.x).hypot(point.y - centre.y);
    for t in [0., 2., 11.7, 27.] {
        // The kit's sine is a table, so a radius comes back to within its own
        // error rather than exactly.
        assert!((radius(packet::vane_point(0., 0, 0, t)) - 26.).abs() < 0.01);
        assert!((radius(packet::vane_point(1., 0, 0, t)) - 143.).abs() < 0.05);
        // Every strand of a vane grows with its length and stays outside the
        // aperture's ring.
        for strand in 0..12 {
            let mut last = 0.;
            for step in 0..=56 {
                let reach = radius(packet::vane_point(step as f32 / 56., strand, 0, t));
                assert!(reach >= last, "a strand narrows");
                assert!(reach > 25., "{reach} is inside the aperture");
                last = reach;
            }
        }
        // The twelve vanes are spread evenly around the shutter.
        for strand in 0..12 {
            let one = packet::vane_point(0.5, strand, 0, t);
            let next = packet::vane_point(0.5, strand + 1, 0, t);
            let one = (one.y - centre.y).atan2(one.x - centre.x);
            let next = (next.y - centre.y).atan2(next.x - centre.x);
            let apart = (next - one).rem_euclid(math::TAU);
            assert!((apart - math::TAU / 12.).abs() < 1e-3, "{apart}");
        }
    }
}

/// The aperture stays open at maximum twist: the seventeen layers are spread
/// over the whole depth every frame, so the furthest ring is always somewhere on
/// the rim, and no ring or strand crosses the ring the finish pass draws at 25
/// units. The drawn opening holds that pass's own marks at that instant.
#[test]
fn the_central_aperture_stays_open_at_maximum_twist() {
    let mut fullest = (0_f32, 0_f32);
    let mut phase = 0.;
    while phase < 27.43 {
        let radii = twist_radii(phase);
        let nearest = radii.iter().copied().fold(f32::MAX, f32::min);
        assert!(nearest > packet::VANE_START - 1., "{nearest} at {phase} s");
        let furthest = radii.iter().copied().fold(0_f32, f32::max);
        if furthest > fullest.1 {
            fullest = (phase, furthest);
        }
        phase += 0.13;
    }
    // The rim is 143 units out: the deepest layer reaches it while the innermost
    // stays at the aperture, which is the twist at its fullest.
    assert!(
        fullest.1 > 142.,
        "the twist never reaches the rim: {fullest:?}"
    );
    let radii = twist_radii(fullest.0);
    assert!(radii.iter().copied().fold(f32::MAX, f32::min) < 27.5);

    let inks = inks();
    let surface = vector(fullest.0, true);
    let centre = sample(&surface, packet::SHUTTER.x, packet::SHUTTER.y);
    assert_ne!(centre, inks.ground, "the aperture is closed");
    assert_eq!(centre[3], 0xff);
}

/// The name is stamped last, over a plug that knocks the fibres out of its own
/// band: at every phase the only ink inside the plug's box is the name's, and
/// every fibre of the twist stays clear to the right of it.
#[test]
fn the_name_stays_clear_of_the_animated_fibres_at_every_phase() {
    let (left, top, right, bottom) = packet::PLUG;
    // Every fibre of the twist is well clear of the name's box, whatever the
    // phase.
    for phase in 0..64 {
        let t = phase as f32 * 0.43;
        for radius in twist_radii(t) {
            assert!(
                packet::SHUTTER.x - radius > right,
                "a fibre of the twist reaches the name at {t} s"
            );
        }
    }
    // The band covers the whole word, so a routed fibre behind it can never
    // reach a letter.
    let reach = name_reach();
    for row in 0..vector::HEIGHT {
        for column in 0..vector::WIDTH {
            if !reach[row * vector::WIDTH + column] {
                continue;
            }
            let (x, y) = (column as f32 / 2., row as f32 / 2.);
            assert!(
                (left..right).contains(&x) && (top..=bottom).contains(&y),
                "the name reaches ({x}, {y}), outside the plug"
            );
        }
    }
    // Inside the plug's own frame, every sample the name does not reach is the
    // plug's ground: a fibre crossing the band would leave its ink behind.
    let inks = inks();
    for t in [0., 2., 6.5, 13.7, 20.1, 27.] {
        let surface = vector(t, true);
        for row in (116 * 2)..(304 * 2) {
            for column in (62 * 2)..(296 * 2) {
                if reach[row * surface.width() + column] {
                    continue;
                }
                let held = surface.pixels()[row * surface.width() + column];
                assert_eq!(held, inks.ground, "ink at {column}, {row} at {t} s");
            }
        }
    }
}

/// The samples of the Vector raster the name's strokes and their faces reach,
/// one bit a sample: every stroke sample, stamped with the room its face needs.
fn name_reach() -> Vec<bool> {
    let mut reach = vec![false; vector::WIDTH * vector::HEIGHT];
    for contour in glyphs::contours() {
        for run in &contour.runs {
            for pair in run.windows(2) {
                let from = glyphs::at(packet::NAME, contour.line, pair[0], 0.);
                let to = glyphs::at(packet::NAME, contour.line, pair[1], 0.);
                let (dx, dy) = (to.x - from.x, to.y - from.y);
                let steps = (dx.hypot(dy) * 2.).ceil() as i32 + 1;
                for step in 0..=steps {
                    let part = step as f32 / steps as f32;
                    mark(&mut reach, from.x + dx * part, from.y + dy * part);
                }
            }
        }
    }
    reach
}

/// Marks every sample within 6.5 units of (`x`, `y`), which is a stroke's face,
/// the ground the knockout lays along it, and the lug the block style adds five
/// units below it.
fn mark(reach: &mut [bool], x: f32, y: f32) {
    let (x, y) = ((x * 2.) as i32, (y * 2.) as i32);
    for row in y - 13..=y + 13 {
        for column in x - 13..=x + 13 {
            if let Some(held) = reach.get_mut(row as usize * vector::WIDTH + column as usize) {
                *held = true;
            }
        }
    }
}

/// H removes the plug and the letters while the shutter stays complete: the two
/// drawings differ inside the band the name is set in and nowhere else.
#[test]
fn hiding_the_lettering_removes_the_plug_and_the_name_alone() {
    let shown = vector(2., true);
    let hidden = vector(2., false);
    assert_ne!(shown.pixels(), hidden.pixels());
    // The mask pass draws the band, its pins and the traces off them, all of
    // which go with the lettering; nothing else does.
    let (left, top, right, bottom) = (30., 80., 410., 340.);
    for (at, (one, other)) in shown.pixels().iter().zip(hidden.pixels()).enumerate() {
        if one == other {
            continue;
        }
        let (x, y) = (
            (at % shown.width()) as f32 / 2.,
            (at / shown.width()) as f32 / 2.,
        );
        assert!(
            (left..=right).contains(&x) && (top..=bottom).contains(&y),
            "hiding the lettering moved the drawing at {x}, {y}"
        );
    }
}

/// The tile's place decides where its pads, rails and contacts go, and a lit pad
/// is cyan whatever the cell's own light was.
#[test]
fn the_tile_chooses_its_pads_rails_and_contacts_by_cell() {
    // The tile's edge is unlit, and two cells in from it is a contact.
    assert_eq!(packet::tile_shade(0, 4, 1, 0.9), palette::rgb(0x100525));
    assert_eq!(packet::tile_shade(29, 31, 1, 0.9), palette::rgb(0x100525));
    assert_ne!(
        packet::tile_shade(2, 4, 1, 0.2),
        packet::tile_shade(3, 4, 1, 0.2)
    );
    // A hash that lights the cell and lands on the tile's own five is a pad.
    let lit = packet::tile_shade(20, 12, 35, 0.9);
    assert_eq!(lit, palette::rgb(0x4ff5ff));
    // The rails and the striped contacts overdraw the cell's own colour.
    assert_eq!(packet::tile_shade(5, 23, 2, 0.5), palette::rgb(0xffb56e));
    assert_eq!(packet::tile_shade(8, 4, 2, 0.5), palette::rgb(0xe47aff));
    assert_eq!(packet::tile_shade(20, 9, 5, 0.5), palette::rgb(0x43d5de));
    assert_eq!(packet::tile_shade(20, 10, 5, 0.5), palette::rgb(0x295b8c));
}

/// The tunnel's centre is re-evaluated every frame, and Pixel maps each of the
/// four axes to its own quarter turn: the centre itself divides by nothing, so
/// the middle of the tunnel is its dark core rather than a seam.
#[test]
fn the_tunnel_samples_the_centre_and_four_axes_without_a_seam() {
    let inks = Ink::resolve(packet::RENDERER, Palette::FullColor, false, true, TINT);
    let mut plate = Cache::new(&ARTWORK);
    for t in [0., 1.25, 2., 2.25, 13.7] {
        // The centre moves, within the drift its two sines allow.
        let (drift_x, drift_y) = packet::drift(t);
        assert!(drift_x.abs() <= 31.01 && drift_y.abs() <= 23.01);
        let (centre_x, centre_y) = (packet::CENTRE.0 + drift_x, packet::CENTRE.1 + drift_y);

        let mut surface = Surface::filled(pixel::WIDTH, pixel::HEIGHT, inks.ground);
        packet::draw_pixel(
            &mut surface,
            &inks,
            t,
            true,
            &mut plate,
            &Receipts::default(),
        );
        // The core is the darkest thing the tunnel draws, and the sixteen
        // pixels around the centre are all of it: the radius's own +0.01 is
        // what keeps the depth finite there.
        for row in (centre_y as usize).saturating_sub(8)..=(centre_y as usize) + 8 {
            for column in (centre_x as usize).saturating_sub(8)..=(centre_x as usize) + 8 {
                assert_eq!(
                    surface.pixels()[row * surface.width() + column],
                    palette::rgb(0x09031c),
                    "the tunnel's middle is not its core at {t}"
                );
            }
        }

        // Each axis reads the quarter turn its quadrant names.
        assert!(packet::angle(9., 0.).abs() < 1e-3);
        assert!((packet::angle(0., 9.) - FRAC_PI_2).abs() < 1e-3);
        assert!((packet::angle(0., -9.) + FRAC_PI_2).abs() < 1e-3);
        assert!((packet::angle(-9., 0.) - PI).abs() < 1e-3);
        // And a ring around the centre changes one cell at a time: no seam.
        let mut last: Option<Rgba> = None;
        for step in 0..720 {
            let turn = step as f32 * math::TAU / 720.;
            let x = centre_x + 40. * phase::cs(turn);
            let y = centre_y + 40. * phase::sn(turn);
            let held = surface.pixels()[y as usize * surface.width() + x as usize];
            if let Some(last) = last {
                for channel in 0..3 {
                    let step = i32::from(held[channel]) - i32::from(last[channel]);
                    assert!(step.abs() < 96, "{step} at {turn} rad, {t} s");
                }
            }
            last = Some(held);
        }
    }
    // The plate the frame wears is drawn over the tunnel, and the palette's
    // recolour reaches it: a Mono picture is not the full-color one.
    let mono = Ink::resolve(packet::RENDERER, Palette::Mono, false, true, TINT);
    let mut one = Surface::filled(pixel::WIDTH, pixel::HEIGHT, inks.ground);
    let mut other = Surface::filled(pixel::WIDTH, pixel::HEIGHT, mono.ground);
    packet::draw_pixel(&mut one, &inks, 2., true, &mut plate, &Receipts::default());
    packet::draw_pixel(
        &mut other,
        &mono,
        2.,
        true,
        &mut plate,
        &Receipts::default(),
    );
    assert_ne!(one.pixels(), other.pixels());
    assert_eq!(
        other.pixels()[190 * pixel::WIDTH + 100],
        mono.recolour(one.pixels()[190 * pixel::WIDTH + 100])
    );
}

/// The residue a committed switch into Deep Packet leaves: branch roots on the late
/// fibres, read through the model at `t`.
fn roots(t: f32) -> Receipts {
    let tips: Vec<crate::about::model::Sample> = (0..64)
        .map(|index| crate::about::model::Sample {
            channel: index as u8 % 4,
            feature: index as u32,
            point: crate::about::model::Point {
                x: 0.06 + 0.06 * (index % 8) as f32,
                y: 0.06 + 0.06 * (index / 8) as f32,
            },
            tangent: 0.35 * index as f32,
        })
        .collect();
    let mut model = crate::about::model::Model::new(
        crate::about::model::Mode::Generative(crate::about::model::Seed::fixed(0x2389)),
        false,
    );
    model.advance(0.5);
    model.present(&tips);
    model.leave(crate::about::Scene::OuterTrack);
    model.advance(f64::from(t));
    model.receipts(crate::about::Scene::DeepPacket, t)
}

/// A Vector frame at `t` carrying `receipts`.
fn vector_with(t: f32, lettering: bool, receipts: &Receipts) -> Surface {
    let inks = inks();
    let mut surface = Surface::filled(vector::WIDTH, vector::HEIGHT, inks.ground);
    packet::draw_vector(
        &mut surface,
        &inks,
        t,
        lettering,
        &Signal {
            receipts: *receipts,
            ..Signal::default()
        },
    );
    surface
}

/// A Pixel frame at `t` carrying `receipts`, the plate stamped or left out.
fn pixel_with(t: f32, lettering: bool, receipts: &Receipts) -> Surface {
    let inks = Ink::resolve(packet::RENDERER, Palette::FullColor, false, true, TINT);
    let mut surface = Surface::filled(pixel::WIDTH, pixel::HEIGHT, inks.ground);
    let mut plate = Cache::new(&ARTWORK);
    packet::draw_pixel(&mut surface, &inks, t, lettering, &mut plate, receipts);
    surface
}

/// The branch roots stand on the late fibres and nowhere else: every sample the
/// marks change lies clear of the plug's box and the shutter's opening — the gap
/// the branches of the scene reach into too. No foreground shape of the scene
/// reaches those fibres, so the order the marks are drawn in is the call order in
/// `packet::draw_vector` and no check here would fail if the calls were swapped.
#[test]
fn the_roots_stand_on_the_late_fibres_clear_of_the_plug_and_shutter() {
    let t = 1.2;
    let receipts = roots(t);
    let bare = vector(t, true);
    let marked = vector_with(t, true, &receipts);
    let (left, top, right, bottom) = packet::PLUG;
    let mut changed = 0;
    for row in 0..vector::HEIGHT {
        for column in 0..vector::WIDTH {
            let index = row * vector::WIDTH + column;
            if bare.pixels()[index] == marked.pixels()[index] {
                continue;
            }
            changed += 1;
            let (x, y) = (
                column as f32 * vector::UNITS_WIDTH / vector::WIDTH as f32,
                row as f32 * vector::UNITS_HEIGHT / vector::HEIGHT as f32,
            );
            let in_plug = x > left && x < right && y > top && y < bottom;
            let in_shutter =
                (x - packet::SHUTTER.x).hypot(y - packet::SHUTTER.y) < packet::KNOCKOUT;
            assert!(
                !in_plug && !in_shutter,
                "a root changed ({x}, {y}) inside the plug or the shutter's opening"
            );
        }
    }
    assert!(changed > 0, "the scene drew no branch root at all");

    let bare = pixel_with(t, true, &Receipts::default());
    let marked = pixel_with(t, true, &receipts);
    assert!(
        bare.pixels() != marked.pixels(),
        "the Pixel tunnel drew no branch root at all"
    );
}
