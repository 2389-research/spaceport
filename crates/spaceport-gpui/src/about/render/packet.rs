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
use super::{Rgba, Surface, blend, mask, math, phase, pixel, residue, score, vector};
use crate::about::model::Receipts;
use crate::about::model::branch;
use crate::about::model::{Plan, Point, Pulses, Sample, Signal};

/// The renderer id the kit draws Deep Packet at: `field.c`'s `case 7`, which is
/// also the family its inks come from and the row its Pixel plate is set at.
pub(in crate::about) const RENDERER: usize = 7;

/// The scene's tempo, which is the beat its kick falls on.
const BPM: f32 = 140.;

/// The Vector treatment's dust: how many specks and how fast they drift.
const SPECKS: u32 = 210;
const SPECK_RATE: f32 = 0.003;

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

/// The bundles leaving the nameplate and the packets each of them is sending:
/// the twenty heads a committed switch carries.
const BUNDLES: usize = 4;
const PACKETS: usize = 5;

/// The hash every head's stable id is spaced from, so the five packets of a
/// bundle are five features rather than one.
const HEADS: u32 = 9_000;

/// How far along its route a disturbance has run `age` visible seconds in: one
/// normalized route length a second.
const PULSE_SPEED: f32 = 1.;

/// Where a route starts and how far it spans in logical units, the same 45 and
/// 475 [`trace`] draws it across: the pointer's place on the art has to be read
/// in these before it can be a place on the route.
const ROUTE_START: f32 = 45.;
const ROUTE_SPAN: f32 = 475.;

/// The most a disturbance moves a sample of the drawing, in logical units.
pub(in crate::about) const PULSE_REACH: f32 = 7.;

/// The stretch of route either side of a disturbance's front it reaches, and the
/// half turns of sine it holds across that stretch: the front pushes one way and
/// the wire behind it answers the other, so the wire bends rather than shifts.
const PULSE_SWEEP: f32 = 0.16;
const PULSE_WAVES: f32 = 1.5;

/// How long the shutter holds open once a disturbance has reached it, and how far
/// the crystal opens: the six-sided crystal the finish pass draws, which retracts
/// again within the [`OPENING`].
const OPENING: f32 = 0.45;
const OPENING_REACH: f32 = 7.;

/// How long a short segment of a branch is, in logical units, and how much one
/// level turns off the wire as it goes: enough to read as a branch off the fibre
/// and never as a second bundle.
const BRANCH_LENGTH: f32 = 3.2;
const BRANCH_TURN: f32 = 0.22;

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

/// The ink a residue root is drawn in on the Pixel plate, before the palette
/// recolours it: the scene's own primary violet, which no cell of the tunnel is
/// painted in, so a mark never paints the colour already laid down under it.
const ROOT: Rgba = rgb(0xbf9cff);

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
        x: ROUTE_START + ROUTE_SPAN * f,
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

/// The Vector treatment at `t`, drawn in `inks`, with the variation `signal`
/// carries: the branches a seed grew off the late fibres, the pointer's disturbance
/// on the wires and heads it has reached, and the shutter's flare once one arrives.
pub(in crate::about) fn draw_vector(
    surface: &mut Surface,
    inks: &Ink,
    t: f32,
    lettering: bool,
    signal: &Signal,
) {
    let visual = signal.visual;
    vector::specks(surface, SPECKS, SPECK_RATE, inks, t);
    route(surface, inks, t, &signal.pulses, visual);
    send(surface, inks, t, &signal.pulses, visual);
    branches(surface, inks, t, &signal.branches);
    // The roots residue anchors stand on the late fibres the branches leave, so
    // they go down with the branches, ahead of the plug, the shutter, the twisted
    // vanes and the name. None of that foreground reaches the late fibres — the
    // plug's box ends at its right edge, the twist stays further right again, and
    // the name is kept inside the plug — so the order is the branches' own.
    residue::points(surface, signal.receipts.iter(), inks.hot, inks.primary);
    if lettering {
        plug(surface, inks);
    }
    shutter(surface, inks, t);
    let arrival = arrival(&signal.pulses, visual);
    twist(surface, inks, t, arrival);
    finish(surface, inks, t, lettering, arrival);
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
    receipts: &Receipts,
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
    // The roots a mark anchored are drawn over the finished tunnel and under the
    // plate wordmark.
    residue::cells(surface, receipts, ROOT);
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

/// Route: thirteen lanes either side of each bundle's centre line, each sampled
/// once and drawn as 98 segments whose ends fade.
fn route(surface: &mut Surface, inks: &Ink, t: f32, pulses: &Pulses, visual: f64) {
    // One lane's samples, reused lane after lane: the kit evaluates the curve
    // again for every segment it draws.
    let mut path = [Pos { x: 0., y: 0. }; SEGMENTS as usize + 1];
    for channel in 0..4 {
        let colour = fibre(channel, inks);
        for lane in -LANES..=LANES {
            let off = lane as f32 * 2.6;
            for (step, sample) in path.iter_mut().enumerate() {
                let f = step as f32 / SEGMENTS as f32;
                *sample = wire(f, channel, off, t, pulses, visual);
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
///
/// A disturbance bends the wire and the train with it: each byte reads the offset
/// its own point of the route is given, and the head reads the same offset as the
/// wire under it, so a disturbance never parts the two.
fn send(surface: &mut Surface, inks: &Ink, t: f32, pulses: &Pulses, visual: f64) {
    for channel in 0..4 {
        let colour = fibre(channel, inks);
        for packet in 0..5 {
            let f = front_of(channel, packet, t);
            let fade = math::clamp(f * 21.) * math::clamp((1. - f) * 12.);
            let off = lane_of(channel, packet);
            for sample in 0..9 {
                let u = f - 0.006 * sample as f32;
                if u < 0. {
                    continue;
                }
                let point = wire(u, channel, off, t, pulses, visual);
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
            let head = head(channel, packet, t, pulses, visual);
            if packet % 2 == 0 {
                vector::node(surface, head, 3., colour, fade);
            } else {
                vector::diamond(surface, head, 4., colour, fade);
            }
        }
    }
}

/// The route fraction the `packet`th head of `channel` has reached at `t`: the
/// point of its bundle's route the head sits on and the wire it rides is at.
fn front_of(channel: usize, packet: usize, t: f32) -> f32 {
    math::phase(0.169 * t + 0.2 * packet as f32 + channel as f32 * 0.083)
}

/// How far off its bundle's centre line, in logical units, the `packet`th head of
/// `channel` rides: the lane of the thirteen its route is sampled on.
fn lane_of(channel: usize, packet: usize) -> f32 {
    (((packet * 3 + channel) % 9) as i32 - 4) as f32 * 2.6
}

/// The heads Deep Packet has on the art at `t`: the five packets each of its four
/// bundles is sending, at the point [`send`] draws each of them, normalized to the
/// art and carrying the direction the wire runs there.
///
/// This is the geometry a committed switch carries into the next drawing, and the
/// heads the pointer's pass disturbs. A head under the plug or inside the shutter
/// is in the list all the same: the drawing masks it, and a mask is not a fact
/// about where the scene's geometry is.
pub(in crate::about) fn tips(t: f32) -> Vec<Sample> {
    let mut tips = Vec::with_capacity(BUNDLES * PACKETS);
    for channel in 0..BUNDLES {
        for packet in 0..PACKETS {
            let f = front_of(channel, packet, t);
            let off = lane_of(channel, packet);
            let head = trace(f, channel, off, t);
            let ahead = trace(f + 0.004, channel, off, t);
            tips.push(Sample {
                channel: channel as u8,
                feature: math::hash(HEADS + (channel * PACKETS + packet) as u32),
                point: Point {
                    x: head.x / vector::UNITS_WIDTH,
                    y: head.y / vector::UNITS_HEIGHT,
                },
                tangent: (ahead.y - head.y).atan2(ahead.x - head.x),
            });
        }
    }
    tips
}

/// Where the wire of `channel` is drawn at `f`, `off` units off its centre line,
/// at `t`, with the pointer's disturbances on it.
pub(in crate::about) fn wire(
    f: f32,
    channel: usize,
    off: f32,
    t: f32,
    pulses: &Pulses,
    visual: f64,
) -> Pos {
    let mut point = trace(f, channel, off, t);
    point.y += displaced(f, pulses, visual);
    point
}

/// Where the `packet`th head of `channel` is drawn at `t` with the pointer's
/// disturbances on it: the wire's own point, at the head's fraction and lane, so a
/// disturbance never parts a head from the wire it rides.
pub(in crate::about) fn head(
    channel: usize,
    packet: usize,
    t: f32,
    pulses: &Pulses,
    visual: f64,
) -> Pos {
    wire(
        front_of(channel, packet, t),
        channel,
        lane_of(channel, packet),
        t,
        pulses,
        visual,
    )
}

/// Where the pointer sat on the route, as the route's own fraction `f`: its
/// normalised x over the 800-unit art lies on the route's span, so the
/// disturbance starts under the pointer rather than at the art's left edge.
fn route_fraction(at: Point) -> f32 {
    ((at.x * vector::UNITS_WIDTH - ROUTE_START) / ROUTE_SPAN).clamp(0., 1.)
}

/// The offset the pointer's impulses put on the sample `f` of a route `visual`
/// visible seconds in: a decaying sine envelope around each disturbance's front,
/// no wider than [`PULSE_SWEEP`] either side of it and never further than
/// [`PULSE_REACH`] from where the sample would have been.
///
/// The head of a packet and the wire it rides read this at the same `f`, so the
/// two move together, as the PRD asks. Two disturbances that overlap are one
/// offset, held to the same bound.
pub(in crate::about) fn displaced(f: f32, pulses: &Pulses, visual: f64) -> f32 {
    let mut offset = 0.;
    for impulse in pulses.iter() {
        let front = route_fraction(impulse.at) + PULSE_SPEED * (visual - impulse.born) as f32;
        let away = f - front;
        if away.abs() >= PULSE_SWEEP {
            continue;
        }
        let decay = 1. - away.abs() / PULSE_SWEEP;
        offset +=
            PULSE_REACH * decay * decay * phase::sn(away / PULSE_SWEEP * math::TAU * PULSE_WAVES);
    }
    offset.clamp(-PULSE_REACH, PULSE_REACH)
}

/// The vane group the shutter flares, and how far its crystal is open, once a
/// disturbance has reached it: the newest one whose front has run the whole of its
/// route, for the share of the [`OPENING`] it still has to run before the vanes
/// close again. `None` while no disturbance has arrived.
///
/// The group is the one the pointer was nearest when the disturbance was admitted,
/// so only one of the twelve vanes answers it, and the rest of the shutter — the
/// rims, the dial, the core — is untouched.
pub(in crate::about) fn arrival(pulses: &Pulses, visual: f64) -> Option<(usize, f32)> {
    let mut open: Option<(usize, f32)> = None;
    for impulse in pulses.iter() {
        let arrived =
            route_fraction(impulse.at) + PULSE_SPEED * (visual - impulse.born) as f32 - 1.;
        if !(0. ..OPENING).contains(&arrived) {
            continue;
        }
        let level = 1. - arrived / OPENING;
        let group = (math::clamp(impulse.at.y) * 12.) as usize % 12;
        if open.is_none_or(|(_, held)| level > held) {
            open = Some((group, level));
        }
    }
    open
}

/// The branches a seed grows: short segments off the late fibres of every bundle,
/// one or two angular levels each, turning away from the wire as they go.
///
/// A branch is drawn in its bundle's own ink and never crosses the nameplate's
/// plug or the shutter's opening, so the picture a reader identifies the scene by —
/// the four bundles, the plug, the shutter and the name — is exactly what it was,
/// and what the seed added sits in the gap between them.
pub(in crate::about) fn branches(surface: &mut Surface, inks: &Ink, t: f32, plan: &Plan) {
    for branch in plan.iter() {
        let channel = usize::from(branch.channel).min(BUNDLES - 1);
        let colour = fibre(channel, inks);
        let side = if (branch.channel + branch.levels) % 2 == 0 {
            1.
        } else {
            -1.
        };
        for level in 0..branch.levels {
            let root = branch.root + 0.014 * f32::from(level);
            let from = trace(root, channel, 0., t);
            let ahead = trace(root + 0.02, channel, 0., t);
            let mut heading = (ahead.y - from.y).atan2(ahead.x - from.x);
            let mut last = from;
            for _ in 0..branch::SEGMENTS {
                heading += side * BRANCH_TURN;
                let next = Pos {
                    x: last.x + BRANCH_LENGTH * phase::cs(heading),
                    y: last.y + BRANCH_LENGTH * phase::sn(heading),
                };
                if clear(&last, &next) {
                    vector::seg(surface, last, next, colour, 0.31 + 0.11 * f32::from(level));
                }
                last = next;
            }
        }
    }
}

/// Whether a short segment lies in the art a branch may reach: both ends outside
/// the nameplate's plug and clear of the shutter's opening.
fn clear(from: &Pos, to: &Pos) -> bool {
    outside(from) && outside(to)
}

/// Whether `point` is outside the plug's box and the shutter's opening.
fn outside(point: &Pos) -> bool {
    let (left, top, right, bottom) = PLUG;
    let in_plug = point.x > left && point.x < right && point.y > top && point.y < bottom;
    !in_plug && (point.x - SHUTTER.x).hypot(point.y - SHUTTER.y) > KNOCKOUT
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
///
/// A disturbance that has reached the shutter flares the one vane group it arrived
/// at: those thirteen strands and their trains are drawn brighter for the
/// [`OPENING`], and the other eleven groups are left exactly as they were.
fn twist(surface: &mut Surface, inks: &Ink, t: f32, arrival: Option<(usize, f32)>) {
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
        let flared = match arrival {
            Some((group, level)) if group == strand => 1. + 1.4 * level,
            _ => 1.,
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
                    (if along % 6 == 0 { 0.88 } else { 0.23 }) * flared.min(1.),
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
                if sample == 0 {
                    2.45 * flared
                } else {
                    0.98 * flared
                },
                if sample == 0 { inks.front } else { inks.hot },
                ((1. - sample as f32 * 0.05)
                    * math::clamp(lead * 8.)
                    * math::clamp((1. - lead) * 6.))
                .min(1.),
            );
        }
    }
}

/// Finish: the core knocked out, its inner ring, the 24-tick dial, the
/// counter-rotating hexagon, the beat dot, and the stacked name over the plug.
///
/// A disturbance that has reached the shutter opens the hexagon for the
/// [`OPENING`] and it retracts again inside it.
fn finish(
    surface: &mut Surface,
    inks: &Ink,
    t: f32,
    lettering: bool,
    arrival: Option<(usize, f32)>,
) {
    vector::dot(surface, SHUTTER.x, SHUTTER.y, KNOCKOUT, inks.ground, 1.);
    vector::ring(surface, SHUTTER, APERTURE, inks.hot, 0.9);
    vector::dial(surface, SHUTTER, 18., t * 0.53, math::TAU, 24, inks.third);
    let crystal = 12. + OPENING_REACH * arrival.map_or(0., |(_, level)| level);
    for side in 0..6 {
        vector::seg(
            surface,
            vector::polar(
                SHUTTER.x,
                SHUTTER.y,
                crystal,
                side as f32 * math::TAU / 6. - t * 0.3,
            ),
            vector::polar(
                SHUTTER.x,
                SHUTTER.y,
                crystal,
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
