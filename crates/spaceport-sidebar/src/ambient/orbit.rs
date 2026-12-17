//! A radar sweep over the whole panel: rings centred on it whose radii reach
//! past its corners, each carrying particles, three comets with fading trails,
//! and a wedge of light turning over everything the rows leave uncovered.

use super::{FLOOR, Ink, LOOP, MAX_ALPHA, Mark, floor, quad_at, scatter, wash};
use std::f32::consts::TAU;

/// The rings, by their radius as a share of the panel's long side: the widest
/// reach past the corners, so the orbits cross the whole panel rather than
/// sitting in the middle of it.
pub(super) const RINGS: [f32; 5] = [0.22, 0.34, 0.46, 0.58, 0.70];
/// The dots each ring is drawn with, so its curve reads at sidebar scale.
const DOTS: [usize; 5] = [44, 60, 76, 92, 108];
/// How strongly a ring's curve shows.
const RING: f32 = 0.32;
/// The comets: the ring each rides, the direction it turns, and where it
/// starts in the loop. One turn each a loop, so the loop repeats.
const COMETS: [(usize, f32, f32); 3] = [(1, 1., 0.), (3, -1., 0.35), (4, 1., 0.7)];
/// The pieces of a comet's trail, how far behind its head each step reaches in
/// turns, and how bright the head is.
const TRAIL: usize = 18;
const TRAIL_SPAN: f32 = 0.03;
const COMET: f32 = 0.6;
/// The particles riding the rings, and how strongly the brightest shows.
const SWARM: usize = 48;
const SWARM_FAINT: f32 = 0.26;
const SWARM_BRIGHT: f32 = 0.5;
/// The most the turning wedge shows just behind its leading edge, how far round
/// it fades, and how far round the leading edge takes to reach full strength, in
/// turns: a soft head keeps its edge from stepping across the cells it is
/// drawn in.
const SWEEP: f32 = 0.18;
const SWEEP_SPAN: f32 = 0.5;
const SWEEP_LEAD: f32 = 0.1;
/// The most the glow around the panel's middle shows, and how far out it
/// reaches as a share of the panel's long side: far enough past the corners
/// that no part of the panel is left as flat background to the glow.
const CORE: f32 = 0.22;
const CORE_REACH: f32 = 1.2;
/// The smallest and largest a particle is drawn, in pixels.
const SPECK: f32 = 1.;
const LARGE: f32 = 2.2;
/// The needle the sweep turns with: how far apart its specks are along the ray,
/// how far out it reaches as a share of the panel's long side, and how bright
/// its farthest specks are.
const NEEDLE_STEP: f32 = 9.;
const NEEDLE_REACH: f32 = 0.8;
const NEEDLE_DIM: f32 = 0.14;
/// The light at the middle the sweep turns about: a square and its share of the
/// middle light, from the widest and faintest in.
const SPARK: [(f32, f32); 4] = [(10., 0.14), (7., 0.24), (4.4, 0.38), (2.4, 0.55)];

/// The least a cell of the glow shows for it to be painted at all: a cell
/// darker than this is background.
const FIELD_CUTOFF: f32 = 0.012;

/// Where comet `comet` is, in turns round its ring, at `t`.
pub(super) fn sweep(comet: usize, t: f32) -> f32 {
    let (_, direction, phase) = COMETS[comet];
    direction * (t / LOOP + phase)
}

/// How strongly the glow at `at`, in shares of the panel, shows at `t`: the
/// wedge trailing the sweep angle plus the glow round the middle, so no part of
/// the panel is left as flat background; `None` for a cell darker than
/// [`FIELD_CUTOFF`].
fn field(at: (f32, f32), width: f32, height: f32, t: f32) -> Option<f32> {
    let centre = (width / 2., height / 2.);
    let (dx, dy) = (at.0 * width - centre.0, at.1 * height - centre.1);
    let distance = (dx * dx + dy * dy).sqrt();
    let head = TAU * (t / LOOP).fract();
    let behind = (head - dy.atan2(dx)).rem_euclid(TAU) / TAU;
    let lead = (SWEEP_LEAD - behind) / SWEEP_LEAD;
    let tail = (1. - behind / SWEEP_SPAN).clamp(0., 1.);
    let wedge = SWEEP * lead.clamp(0., 1.).min(tail).powi(2);
    let reach = width.max(height) * CORE_REACH;
    let core = CORE * (1. - distance / reach).clamp(0., 1.).powi(2);
    let glow = wedge + core;
    (glow > FIELD_CUTOFF).then(|| glow.min(MAX_ALPHA))
}

/// Where a point sits `turns` round `radius` from `centre`.
fn orbit(centre: (f32, f32), radius: f32, turns: f32) -> (f32, f32) {
    let angle = TAU * turns;
    (
        centre.0 + radius * angle.cos(),
        centre.1 + radius * angle.sin(),
    )
}

pub(super) fn marks(width: f32, height: f32, t: f32, ink: &Ink) -> Vec<Mark> {
    let mut marks = vec![floor(width, height, ink.accent, FLOOR)];
    marks.extend(wash(width, height, ink.accent, |at| {
        field(at, width, height, t)
    }));
    marks.extend(rings(width, height, ink));
    marks.extend(needle(width, height, t, ink));
    marks.extend(spark(width, height, t, ink));
    marks.extend(comets(width, height, t, ink));
    marks.extend(swarm(width, height, t, ink));
    marks
}

/// The rings' curves: dots placed round each ring, so the curve reads at the
/// size a sidebar is drawn.
fn rings(width: f32, height: f32, ink: &Ink) -> Vec<Mark> {
    let centre = (width / 2., height / 2.);
    let unit = width.max(height);
    let mut marks = Vec::with_capacity(DOTS.iter().sum());
    for (ring, share) in RINGS.iter().enumerate() {
        let radius = share * unit;
        for dot in 0..DOTS[ring] {
            let turns = dot as f32 / DOTS[ring] as f32;
            let at = orbit(centre, radius, turns);
            marks.extend(quad_at(at, 2., 2., width, height, ink.accent, RING));
        }
    }
    marks
}

/// The needle the sweep turns with: specks out along the leading ray, so the
/// turn reads as a line the wedge trails behind.
fn needle(width: f32, height: f32, t: f32, ink: &Ink) -> Vec<Mark> {
    let centre = (width / 2., height / 2.);
    let head = TAU * (t / LOOP).fract();
    let reach = width.max(height) * NEEDLE_REACH;
    let steps = (reach / NEEDLE_STEP).ceil() as usize;
    (1..=steps)
        .filter_map(|step| {
            let out = step as f32 * NEEDLE_STEP;
            let at = (centre.0 + out * head.cos(), centre.1 + out * head.sin());
            let fade = (1. - out / reach).max(0.);
            quad_at(
                at,
                1.5,
                1.5,
                width,
                height,
                ink.accent,
                (NEEDLE_DIM + (MAX_ALPHA - NEEDLE_DIM) * 0.55 * fade).min(MAX_ALPHA),
            )
        })
        .collect()
}

/// The light at the middle, pulsing with the loop.
fn spark(width: f32, height: f32, t: f32, ink: &Ink) -> Vec<Mark> {
    let pulse = 0.85 + 0.15 * (TAU * 2. * t / LOOP).sin();
    SPARK
        .iter()
        .filter_map(|(side, alpha)| {
            quad_at(
                (width / 2., height / 2.),
                *side,
                *side,
                width,
                height,
                ink.accent,
                alpha * pulse,
            )
        })
        .collect()
}

/// Three comets, each with a trail fading back along the way it came.
fn comets(width: f32, height: f32, t: f32, ink: &Ink) -> Vec<Mark> {
    let centre = (width / 2., height / 2.);
    let unit = width.max(height);
    let mut marks = Vec::with_capacity(COMETS.len() * (TRAIL + 1));
    for (comet, (ring, direction, _)) in COMETS.iter().enumerate() {
        let radius = RINGS[*ring] * unit;
        let head = sweep(comet, t);
        for step in 0..=TRAIL {
            let age = step as f32 / TRAIL as f32;
            let at = orbit(centre, radius, head - direction * age * TRAIL_SPAN);
            let side = 0.9 + 2.9 * (1. - age);
            let alpha = COMET * (1. - age).powi(2);
            marks.extend(quad_at(at, side, side, width, height, ink.accent, alpha));
        }
    }
    marks
}

/// Where swarm particle `index` is, in turns round its ring, at `t`: a whole
/// number of laps a loop, so every particle returns where it started.
pub(super) fn riding(index: usize, t: f32) -> f32 {
    let direction = if scatter(index, 22) < 0.5 { 1. } else { -1. };
    let laps = 1. + (index % 3) as f32;
    scatter(index, 21) + direction * laps * t / LOOP
}

/// Particles riding the rings, each at its own angle, direction and pace.
fn swarm(width: f32, height: f32, t: f32, ink: &Ink) -> Vec<Mark> {
    let centre = (width / 2., height / 2.);
    let unit = width.max(height);
    let mut marks = Vec::with_capacity(SWARM);
    for index in 0..SWARM {
        let ring = index % RINGS.len();
        let at = orbit(centre, RINGS[ring] * unit, riding(index, t));
        let side = SPECK + (LARGE - SPECK) * scatter(index, 24);
        let alpha = SWARM_FAINT + (SWARM_BRIGHT - SWARM_FAINT) * scatter(index, 23);
        marks.extend(quad_at(at, side, side, width, height, ink.accent, alpha));
    }
    marks
}
