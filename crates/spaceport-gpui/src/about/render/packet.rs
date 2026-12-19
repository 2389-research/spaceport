//! Deep Packet: four fibre bundles leaving a stacked nameplate for a twisted
//! shutter, and the tunnel the Pixel treatment dives down instead.
//!
//! Vector is field.c's `packet`, drawn in the kit's five passes, in its order:
//! **route** samples each bundle's thirteen lanes, **send** runs five packets
//! along the same curve, **mask** lays the octagonal plug over the fibres and
//! knocks the inbound lanes out inside the shutter, **twist** turns seventeen
//! depth rings and twelve vanes of thirteen strands, and **finish** opens the
//! aperture, sets the dial and stamps the name. Two of the curves are pure
//! functions of their arguments — [`trace`] a point on a route, [`vane_point`] a
//! point on a twisted strand — so a test can pin the packet heads the kit's
//! `spec/geometry.json` records without drawing anything.
//!
//! Pixel is disk.c's `packet`: every pixel inverse-maps to a cylinder around a
//! centre that moves with the clock ([`drift`] — a centre frozen at one instant
//! visibly pins the vanishing point), and the cell its coordinates fall in
//! decides the colour ([`tile_shade`]).
//!
//! The order is the drawing: the plug is opaque ground over the routes, the
//! shutter's disc hides the lanes inside it, and the name is stamped last, so
//! the animated fibres never cross the letters. Hiding the lettering hides the
//! plug with it; the shutter is whole either way.
//!
//! A lane's path is sampled once into a reused buffer rather than evaluated
//! twice per segment, and every coordinate reaches a surface while it is still
//! signed: nothing here forms an index from a negative point.

use super::glyphs::{self, Lettering};
use super::palette::{Ink, rgb};
use super::vector::Pos;
use super::{Rgba, Surface, blend, mask, math, phase, pixel, score, vector};

/// The renderer id the kit draws Deep Packet at: `field.c`'s `case 7`, which is
/// also the family its inks come from and the row its Pixel plate is set at.
pub(in crate::about) const RENDERER: usize = 7;

/// The scene's tempo, which is the beat its kick falls on.
const BPM: f32 = 140.;

/// The shutter's centre, the point every ring, vane and aperture is measured
/// from.
pub(in crate::about) const SHUTTER: Pos = Pos { x: 574., y: 210. };

/// The radius the aperture's own ring is drawn at, the radius its core is
/// knocked out to, and where the innermost fibre starts: the vanes open one unit
/// outside the ring, so no strand ever crosses the opening.
const APERTURE: f32 = 25.;
pub(in crate::about) const KNOCKOUT: f32 = 27.;
pub(in crate::about) const VANE_START: f32 = 26.;

/// The plug's box in Vector's units: its left and right edges and its top and
/// bottom rows. It is the band the fibres are knocked out of, and the box the
/// name is set inside.
pub(in crate::about) const PLUG: (f32, f32, f32, f32) = (36., 115., 322., 305.);

/// Where and how the scene sets its stacked name: 2.07 units a step of the
/// nine-line lattice, in the block style that splits it into two halves.
pub(in crate::about) const NAME: Lettering = Lettering {
    face: glyphs::Face::Disc,
    hidden: false,
    origin: Pos { x: 178., y: 210. },
    scale: 2.07,
    style: glyphs::Style::Blocks,
};

/// The lanes either side of a bundle's centre line, and the segments each is
/// drawn with.
const LANES: i32 = 6;
const SEGMENTS: i32 = 98;

/// The tunnel's five-stop ramp: the dark ground of a cell through violet to the
/// lit end.
const TUNNEL: [Rgba; 5] = [
    rgb(0x100525),
    rgb(0x301260),
    rgb(0x8843c6),
    rgb(0xeb46dd),
    rgb(0xfec3ff),
];

/// The dark the tunnel's core is blended toward.
const CORE: Rgba = rgb(0x09031c);

/// The cylinder's corner constants, as disk.c spells them: the diagonal's own
/// angle, a quarter turn and a half turn, coarse enough that the kit's ratio
/// approximation reads them.
#[allow(
    clippy::approx_constant,
    clippy::excessive_precision,
    reason = "2026-12-19: disk.c's own quadrant constants, kept verbatim"
)]
const QUADRANT: [f32; 3] = [0.785398, 1.5708, 3.14159];

/// The point `f` of the way along `channel`'s route, its lane `off` units off
/// the centre line, at `t`.
///
/// The kit draws the wire and the packet with this one equation, which is why a
/// head always sits on its lane: the route is the curve each of a bundle's
/// thirteen lanes is sampled along, and a packet is one more sample of it.
pub(in crate::about) fn trace(f: f32, channel: usize, off: f32, t: f32) -> Pos {
    let side = if channel < 2 { -1. } else { 1. };
    let outer = channel == 0 || channel == 3;
    // The smoothstep that eases a lane from the bundle's entry to the point it
    // attaches at, and the arch that lifts the outer pairs over the nameplate.
    let eased = f * f * (3. - 2. * f);
    let entry = 210. + side * if outer { 125. } else { 21. };
    let attach = 210. + side * if outer { 89. } else { 46. };
    let arch = (if outer { 45. } else { 94. })
        * phase::sn(f * math::TAU * 0.5 + 0.03)
        * phase::sn(f * math::TAU * 0.5);
    let arch = if outer {
        arch
    } else {
        arch * math::clamp((f - 0.38) * 3.)
    };
    Pos {
        x: 45. + 475. * f,
        y: math::lerp(entry, attach, eased)
            + side * arch
            + off * (0.76 + 0.40 * phase::cs(7. * f + channel as f32 + 0.35 * t))
            + phase::sn(8. * f + t * 0.32) * (1. - f) * 3.,
    }
}

/// The point `f` of the way along the `strand`th of the twelve vanes at `t`,
/// `along` strands over from its leading edge.
///
/// The radius starts one unit outside the aperture's own ring and reaches 143 at
/// the rim, so no strand ever enters the opening the finish pass knocks out.
pub(in crate::about) fn vane_point(f: f32, strand: usize, along: usize, t: f32) -> Pos {
    let angle =
        strand as f32 * math::TAU / 12. + t * 0.17 + 1.43 * f + along as f32 * (0.006 + 0.017 * f);
    vector::polar(SHUTTER.x, SHUTTER.y, VANE_START + 117. * f * f, angle)
}

/// The colour one cell of the tunnel's 32 × 32 tile is drawn in. Its place in
/// the tile chooses a circuit pad, a rail or a striped contact, and `identity` —
/// the hash of its whole-number coordinates — decides whether the cell is lit.
/// `light` is the glow the two depth sines give the cell before its place in the
/// tile overrides it.
pub(in crate::about) fn tile_shade(across: i32, down: i32, identity: u32, light: f32) -> Rgba {
    let mut light = light;
    if across == 0 || down == 0 || across == 31 || down == 31 {
        light = 0.;
    } else if across == 2 || down == 2 {
        light = 0.53;
    } else if (across == 6 || across == 10) && down < 20 {
        light = 0.67;
    } else if across > 15 && across < 29 && down > 6 && down < 25 {
        light = if identity.is_multiple_of(7) {
            0.96
        } else {
            0.11
        };
    } else if down > 25 && across % 3 == 0 {
        light = 0.47;
    }
    let mut shade = if identity.is_multiple_of(5) && light > 0.5 {
        // A lit pad is cyan whatever the cell's own light was.
        rgb(0x4ff5ff)
    } else {
        pixel::ramp(&TUNNEL, light)
    };
    if (across == 5 || across == 11) && down > 21 && down < 26 {
        shade = rgb(0xffb56e);
    }
    if identity % 4 == 1 && (17..=27).contains(&across) && (9..=22).contains(&down) {
        shade = if down % 4 < 2 {
            rgb(0x43d5de)
        } else {
            rgb(0x295b8c)
        };
    }
    if across == 8 && down < 18 {
        shade = rgb(0xe47aff);
    }
    shade
}

/// The tunnel's centre in Pixel's own pixels, before the drift the clock puts on
/// it.
pub(in crate::about) const CENTRE: (f32, f32) = (312., 121.);

/// How far the tunnel's centre has drifted at `t`, in pixels: the centre is
/// re-evaluated every frame, because one frozen at a single instant visibly pins
/// the vanishing point.
pub(in crate::about) fn drift(t: f32) -> (f32, f32) {
    (31. * phase::s(0.68 * t), 23. * phase::c(0.72 * t))
}

/// The cylinder's angle at the point `u`, `v` from the tunnel's centre: the
/// ratio of the shorter side to the longer, corrected into its quadrant. The
/// only division adds 0.001 to the longer side, so the centre itself — where
/// both are zero — reads 0 rather than dividing by it.
pub(in crate::about) fn angle(u: f32, v: f32) -> f32 {
    let (across, down) = (u.abs(), v.abs());
    let (short, long) = if across < down {
        (across, down)
    } else {
        (down, across)
    };
    let ratio = short / (long + 0.001);
    let mut angle = ratio * (QUADRANT[0] + 0.273 * (1. - ratio));
    if across < down {
        angle = QUADRANT[1] - angle;
    }
    if u < 0. {
        angle = QUADRANT[2] - angle;
    }
    if v < 0. {
        angle = -angle;
    }
    angle
}

/// The colour the tunnel gives the point `u`, `v` from its centre at `t`.
fn colour(u: f32, v: f32, t: f32) -> Rgba {
    let reach = (u * u + v * v).sqrt() + 0.01;
    let depth = 562. / reach + 2.7 * t;
    let tile = angle(u, v) * 3.81972 + 2. * phase::s(0.31 * depth + 0.2 * t) + 1.43 * t;
    let across = (math::phase(tile) * 32.) as i32;
    let down = (math::phase(depth) * 32.) as i32;
    let identity = math::hash(
        (tile.floor() as i32 as u32)
            .wrapping_mul(377)
            .wrapping_add(depth as i32 as u32),
    );
    let light = 0.21 + 0.15 * phase::s(tile * 1.37) + 0.15 * phase::s(depth * 2.5);
    // `clamp((reach − 16) × .01)` is the whole blend, so the middle of the
    // tunnel is the dark core rather than a cell.
    blend(
        CORE,
        tile_shade(across, down, identity, light),
        (reach - 16.) * 0.01,
    )
}

/// The Vector treatment at `t`, drawn in `inks`.
pub(in crate::about) fn draw_vector(surface: &mut Surface, inks: &Ink, t: f32, lettering: bool) {
    specks(surface, inks, t);
    route(surface, inks, t);
    send(surface, inks, t);
    if lettering {
        plug(surface, inks);
    }
    shutter(surface, inks, t);
    twist(surface, inks, t);
    finish(surface, inks, t, lettering);
}

/// The Pixel treatment at `t`: the whole surface inverse-mapped to the tunnel,
/// the plate wordmark over it, then the palette's recolour of the finished
/// picture — field.c's order, which is why the recolour reaches the plate too.
pub(in crate::about) fn draw_pixel(
    surface: &mut Surface,
    inks: &Ink,
    t: f32,
    lettering: bool,
    plate: &mut mask::Cache,
) {
    let (drift_x, drift_y) = drift(t);
    for row in 0..pixel::HEIGHT as i32 {
        for column in 0..pixel::WIDTH as i32 {
            let shade = colour(
                column as f32 - CENTRE.0 - drift_x,
                row as f32 - CENTRE.1 - drift_y,
                t,
            );
            pixel::dot(surface, column, row, shade);
        }
    }
    if lettering {
        mask::draw(surface, plate, &mask::ARTWORK, RENDERER, t);
    }
    for drawn in surface.pixels_mut() {
        *drawn = inks.recolour(*drawn);
    }
}

/// The ink a bundle is drawn in: the outer two in the primary, the inner two in
/// the hot one.
fn fibre(channel: usize, inks: &Ink) -> Rgba {
    if channel == 0 || channel == 3 {
        inks.primary
    } else {
        inks.hot
    }
}

/// The scene's dust: 210 specks drifting left across a fixed spread, every
/// nineteenth of them a cross in the third ink.
fn specks(surface: &mut Surface, inks: &Ink, t: f32) {
    for speck in 0..210_u32 {
        let x = 28.
            + 744.
                * math::phase(math::sample(speck + 651) - t * 0.003 * (0.25 + math::sample(speck)));
        let y = 40. + math::sample(speck + 511) * 361.;
        let alpha = 0.24 + 0.36 * (0.5 + 0.5 * phase::sn(t + speck as f32 * 6.41));
        if speck % 19 == 0 {
            let reach = 1.4 + 2. * alpha;
            vector::ln(surface, x - reach, y, x + reach, y, inks.third, alpha);
            vector::ln(surface, x, y - reach, x, y + reach, inks.third, alpha);
        } else {
            let radius = 0.34 + math::sample(speck + 56) * 0.51;
            vector::dot(surface, x, y, radius, inks.primary, alpha);
        }
    }
}

/// Route: thirteen lanes either side of each bundle's centre line, each sampled
/// once and drawn as 98 segments whose ends fade.
fn route(surface: &mut Surface, inks: &Ink, t: f32) {
    // One lane's samples, reused lane after lane: the kit evaluates the curve
    // again for every segment it draws.
    let mut path = [Pos { x: 0., y: 0. }; SEGMENTS as usize + 1];
    for channel in 0..4 {
        let colour = fibre(channel, inks);
        for lane in -LANES..=LANES {
            let off = lane as f32 * 2.6;
            for (step, point) in path.iter_mut().enumerate() {
                *point = trace(step as f32 / SEGMENTS as f32, channel, off, t);
            }
            for pair in path.windows(2) {
                let alpha = if lane == 0 {
                    0.94
                } else if lane % 6 == 0 {
                    0.73
                } else {
                    0.32
                };
                vector::seg(surface, pair[0], pair[1], colour, alpha);
            }
        }
    }
}

/// Send: five packets per bundle along its own curve, each with a bright head
/// and a tapering train of nine bytes behind it.
fn send(surface: &mut Surface, inks: &Ink, t: f32) {
    for channel in 0..4 {
        let colour = fibre(channel, inks);
        for packet in 0..5 {
            let f = math::phase(0.169 * t + 0.2 * packet as f32 + channel as f32 * 0.083);
            let fade = math::clamp(f * 21.) * math::clamp((1. - f) * 12.);
            let lane = ((packet * 3 + channel) % 9) as i32 - 4;
            let off = lane as f32 * 2.6;
            for sample in 0..9 {
                let u = f - 0.006 * sample as f32;
                if u < 0. {
                    continue;
                }
                let point = trace(u, channel, off, t);
                vector::rect(
                    surface,
                    point.x - 1.,
                    point.y - 1.,
                    2.1,
                    2.1,
                    if sample == 0 { inks.front } else { colour },
                    (1. - sample as f32 * 0.1) * fade,
                );
            }
            let head = trace(f, channel, off, t);
            if packet % 2 == 0 {
                vector::node(surface, head, 3., colour, fade);
            } else {
                vector::diamond(surface, head, 4., colour, fade);
            }
        }
    }
}

/// Mask: the opaque octagonal plug over the fibres where they meet the
/// nameplate, its twenty-four terminal pins, and the angled traces off the
/// twelve that run on to the shutter's edge.
fn plug(surface: &mut Surface, inks: &Ink) {
    let (left, top, right, bottom) = PLUG;
    for row in top as i32..=bottom as i32 {
        let corner = if (row as f32 - 210.).abs() > 70. {
            (row as f32 - 210.).abs() - 70.
        } else {
            0.
        };
        vector::rect(
            surface,
            left + corner,
            row as f32,
            right - left - 2. * corner,
            1.,
            inks.ground,
            1.,
        );
    }
    for side in [-1., 1.] {
        let edge = if side < 0. { top } else { bottom };
        vector::ln(surface, 62., edge, 296., edge, inks.primary, 0.7);
        vector::ln(
            surface,
            296.,
            edge,
            322.,
            edge - side * 26.,
            inks.primary,
            0.9,
        );
        for pin in 0..24 {
            vector::rect(
                surface,
                64. + pin as f32 * 9.8,
                edge + side * 5.,
                5.,
                1.5,
                if pin % 4 == 0 { inks.hot } else { inks.primary },
                0.48,
            );
        }
    }
    for pin in 0..12 {
        let row = 139. + pin as f32 * 13.;
        let reach = (pin % 3) as f32 * 7.;
        vector::rect(surface, 317., row, 9., 4., inks.primary, 0.68);
        vector::rect(surface, 329., row, 3., 4., inks.hot, 0.85);
        vector::ln(
            surface,
            333.,
            row + 2.,
            366. + reach,
            row + 2.,
            inks.primary,
            0.5,
        );
        vector::ln(
            surface,
            366. + reach,
            row + 2.,
            391. + reach,
            row + 2. + (pin as f32 - 5.5) * 3.,
            inks.primary,
            0.5,
        );
    }
}

/// The dark shutter: a ground disc that hides the inbound lanes inside it, three
/// rims, and 24 encoder groups of eight ticks each, turning with the clock.
fn shutter(surface: &mut Surface, inks: &Ink, t: f32) {
    vector::dot(surface, SHUTTER.x, SHUTTER.y, 149., inks.ground, 1.);
    for rim in 0..3 {
        vector::ring(
            surface,
            SHUTTER,
            148. + rim as f32 * 4.,
            if rim == 1 { inks.hot } else { inks.primary },
            0.58,
        );
    }
    for group in 0..24 {
        let from = group as f32 * math::TAU / 24. + t * 0.093;
        let depth = 0.5 + 0.5 * phase::cs(from * 3. - t * 0.8);
        let colour = blend(inks.primary, inks.hot, depth);
        vector::arc(surface, SHUTTER, 161., from, 0.19, colour, 0.81);
        for tick in 0..8 {
            let angle = from + tick as f32 * 0.024;
            let reach = 169. + if tick == 0 { 9. } else { 0. } + depth * 4.;
            vector::seg(
                surface,
                vector::polar(SHUTTER.x, SHUTTER.y, 165., angle),
                vector::polar(SHUTTER.x, SHUTTER.y, reach, angle),
                colour,
                if tick == 0 { 0.99 } else { 0.68 },
            );
        }
        if group % 3 == 0 {
            let node = vector::polar(SHUTTER.x, SHUTTER.y, 186., from);
            vector::node(surface, node, 3.7, inks.hot, 0.93);
        }
    }
}

/// Twist: seventeen depth rings turning at their own rate, then twelve vanes of
/// thirteen strands each, each strand followed up to the aperture by a train of
/// eighteen samples.
fn twist(surface: &mut Surface, inks: &Ink, t: f32) {
    for layer in 0..17 {
        let q = math::phase((layer as f32 + 0.62 * t) / 17.);
        let depth = q * q;
        // The rings start where the aperture's core is knocked out and reach
        // 143 at the rim.
        let radius = KNOCKOUT + 116. * depth;
        let from = t * 0.17 + 1.43 * q;
        let alpha = math::clamp(q * 8.) * math::clamp((1. - q) * 10.);
        for blade in 0..12 {
            let head = vector::polar(
                SHUTTER.x,
                SHUTTER.y,
                radius,
                from + blade as f32 * math::TAU / 12.,
            );
            let tail = vector::polar(
                SHUTTER.x,
                SHUTTER.y,
                radius,
                from + (blade + 1) as f32 * math::TAU / 12.,
            );
            vector::seg(
                surface,
                head,
                tail,
                if blade % 3 == 0 {
                    inks.hot
                } else {
                    inks.primary
                },
                alpha * (0.57 + 0.23 * depth),
            );
            if (blade + layer) % 4 == 0 {
                vector::diamond(surface, head, 1. + depth * 2., inks.third, alpha);
            }
        }
    }
    for strand in 0..12 {
        let colour = if strand % 3 == 0 {
            inks.hot
        } else {
            inks.primary
        };
        for along in 0..=12 {
            let mut last = vane_point(0., strand, along, t);
            for step in 1..=56 {
                let point = vane_point(step as f32 / 56., strand, along, t);
                vector::seg(
                    surface,
                    last,
                    point,
                    colour,
                    if along % 6 == 0 { 0.88 } else { 0.23 },
                );
                last = point;
            }
        }
        let lead = math::phase(t * 0.22 + strand as f32 * 0.071);
        for sample in 0..18 {
            let f = lead - sample as f32 * 0.006;
            if f < 0. {
                continue;
            }
            let point = vane_point(f, strand, 0, t);
            vector::dot(
                surface,
                point.x,
                point.y,
                if sample == 0 { 2.45 } else { 0.98 },
                if sample == 0 { inks.front } else { inks.hot },
                (1. - sample as f32 * 0.05)
                    * math::clamp(lead * 8.)
                    * math::clamp((1. - lead) * 6.),
            );
        }
    }
}

/// Finish: the core knocked out, its inner ring, the 24-tick dial, the
/// counter-rotating hexagon, the beat dot, and the stacked name over the plug.
fn finish(surface: &mut Surface, inks: &Ink, t: f32, lettering: bool) {
    vector::dot(surface, SHUTTER.x, SHUTTER.y, KNOCKOUT, inks.ground, 1.);
    vector::ring(surface, SHUTTER, APERTURE, inks.hot, 0.9);
    vector::dial(surface, SHUTTER, 18., t * 0.53, math::TAU, 24, inks.third);
    for side in 0..6 {
        vector::seg(
            surface,
            vector::polar(
                SHUTTER.x,
                SHUTTER.y,
                12.,
                side as f32 * math::TAU / 6. - t * 0.3,
            ),
            vector::polar(
                SHUTTER.x,
                SHUTTER.y,
                12.,
                (side + 1) as f32 * math::TAU / 6. - t * 0.3,
            ),
            inks.hot,
            1.,
        );
    }
    let kick = score::kick(score::beat(t, BPM));
    vector::dot(
        surface,
        SHUTTER.x,
        SHUTTER.y,
        4. + kick * 2.,
        inks.front,
        1.,
    );
    glyphs::draw(
        surface,
        Lettering {
            hidden: !lettering,
            ..NAME
        },
        inks,
        t,
    );
}
