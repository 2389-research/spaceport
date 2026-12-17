//! An optional ambient scene behind the sidebar: a sky of stars over a nebula
//! wash, a woven mesh of flowing lines, and a radar sweep over rings that reach
//! past the panel's corners. Each scene fills the whole panel, including the
//! empty space under the rows, so the sidebar reads as a lit room rather than
//! as a list on a page.
//!
//! Each scene is a pure function of the panel's size and the loop's time, so a
//! frame depends on nothing before it and a test can pin the shapes rather than
//! the pixels. Every shape is an axis-aligned rectangle: a broad field is drawn
//! as a coarse grid of cells whose alpha falls off with it, so the whole panel
//! is a bounded number of quads a frame. Bright shapes are small, so the rows
//! painted over them keep their contrast; nothing takes the pointer, and no
//! accessibility node is made.
//!
//! The app drives the loop on the synced motion clock at [`AMBIENT_MAX_FPS`],
//! so QA > Slow Animations slows it with every other motion and GPUI holds
//! the first frame under reduced motion. Off by default; while a style is on,
//! the sidebar's cached view rebuilds a frame per tick.

pub mod alien;
pub mod draw;
pub mod exo;
mod orbit;
mod readouts;
pub mod stage;
mod starfield;
mod warp;

use gpui::{prelude::*, *};
use spaceport_motion::{AMBIENT_MAX_FPS, duration};
use spaceport_settings::{Ambient, Theme};
use std::{cell::Cell, rc::Rc, time::Duration};

/// Seconds one turn of every scene takes. Each time term is a whole number of
/// turns in it, so the loop repeats without a seam.
pub const LOOP: f32 = 12.;

/// The most a single shape shows, whatever the theme: bright enough to read at
/// a glance, and still a wash where a shape is broad, so the rows over it keep
/// their contrast. Small shapes carry this; a field covering the panel stays
/// well under it.
pub const MAX_ALPHA: f32 = 0.6;

/// The old ceiling, kept to name what a scene has to beat: the first cut of
/// these scenes never rose past a wash this faint, and read as nothing at all.
pub const FAINT_CEILING: f32 = 0.26;

/// The glow every scene lays over the whole panel before anything else: no part
/// of it is left as flat background, and it is faint enough that the organic
/// shapes over it are what the eye finds.
pub const FLOOR: f32 = 0.05;

/// The cell a broad field is drawn in, in pixels: the field is smooth, and at
/// this step it fills the panel edge to edge in a bounded number of quads.
const WASH_STEP: f32 = 12.;

/// The panel's own colours, shown faintly: the muted ink for the stars and the
/// primary accent for the washes, the mesh and the orbits.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Ink {
    pub star: u32,
    pub accent: u32,
}

impl Ink {
    pub fn of(theme: &Theme) -> Self {
        Self {
            star: theme.muted,
            accent: theme.primary(),
        }
    }
}

/// One rectangle a scene paints, in pixels from the panel's top-left corner.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Mark {
    pub x: f32,
    pub y: f32,
    pub w: f32,
    pub h: f32,
    pub color: u32,
    pub alpha: f32,
}

/// The seconds of the loop `delta`, the share of it one animation frame has
/// run, has reached.
pub fn time(delta: f32) -> f32 {
    delta * LOOP
}

/// The loop every scene runs on: phase-locked to the app's clock so all of a
/// panel's shapes agree, at the ambient rate the window's motion budget sets.
pub fn animation() -> Animation {
    Animation::new(duration(Duration::from_secs_f32(LOOP)))
        .repeat_synced()
        .with_max_fps(AMBIENT_MAX_FPS)
}

/// The scene behind the sidebar's rows, filling the panel it is given, or
/// none when the ambient animation is off. It takes no pointer events and
/// makes no accessibility nodes.
pub fn layer(ambient: Ambient, ink: Ink) -> Option<impl IntoElement> {
    if ambient == Ambient::Off {
        return None;
    }
    let clock = Rc::new(Cell::new(0.));
    let reading = clock.clone();
    Some(
        div()
            .debug_selector(|| "sidebar-ambient".into())
            .absolute()
            .inset_0()
            .child(
                canvas(
                    |_, _, _| (),
                    move |bounds, _, window, _| paint(ambient, &ink, bounds, reading.get(), window),
                )
                .size_full()
                .with_animation(
                    "sidebar-ambient",
                    animation(),
                    move |layer, delta| {
                        clock.set(time(delta));
                        layer
                    },
                ),
            ),
    )
}

/// Paints the scene `bounds` covers, `t` seconds into the loop.
pub fn paint(ambient: Ambient, ink: &Ink, bounds: Bounds<Pixels>, t: f32, window: &mut Window) {
    let (width, height) = (f32::from(bounds.size.width), f32::from(bounds.size.height));
    for mark in marks(ambient, width, height, t, ink) {
        let at = bounds.origin + point(px(mark.x), px(mark.y));
        let quad = Bounds::new(at, size(px(mark.w), px(mark.h)));
        window.paint_quad(fill(quad, rgb(mark.color).opacity(mark.alpha)));
    }
}

/// Every shape the scene draws in a panel `width` by `height` pixels, `t`
/// seconds into the loop. Off draws nothing, and a panel with no room draws
/// nothing either.
pub fn marks(ambient: Ambient, width: f32, height: f32, t: f32, ink: &Ink) -> Vec<Mark> {
    if width <= 0. || height <= 0. {
        return Vec::new();
    }
    match ambient {
        Ambient::Off => Vec::new(),
        Ambient::Starfield => starfield::marks(width, height, t, ink),
        Ambient::Warp => warp::marks(width, height, t, ink),
        Ambient::Orbit => orbit::marks(width, height, t, ink),
        // The ported studies draw strokes and fills through the engine's
        // frame, not as marks: none of them is a quad.
        _ => Vec::new(),
    }
}

/// A number in 0..1 for `index` and `salt`, hashed from them alone: every
/// launch scatters the same field, and a test can name a shape's place.
fn scatter(index: usize, salt: u32) -> f32 {
    let mut hash = (index as u32)
        .wrapping_mul(0x9E37_79B9)
        .wrapping_add(salt.wrapping_mul(0x85EB_CA6B));
    hash ^= hash >> 15;
    hash = hash.wrapping_mul(0x2C1B_3C6D);
    hash ^= hash >> 12;
    (hash % 10_000) as f32 / 10_000.
}

/// The glow a scene paints over the whole panel before anything else, so no
/// part of it is left as flat background: the organic shapes read over this
/// floor, and the rows keep their contrast against it.
fn floor(width: f32, height: f32, color: u32, alpha: f32) -> Mark {
    Mark {
        x: 0.,
        y: 0.,
        w: width,
        h: height,
        color,
        alpha,
    }
}

/// The quads a broad field over a panel `width` by `height` makes, all of them
/// `color`: `field` reads each cell's middle, in shares of the panel, and
/// gives how strongly it shows, or `None` to leave the cell clear.
fn wash(
    width: f32,
    height: f32,
    color: u32,
    field: impl Fn((f32, f32)) -> Option<f32>,
) -> Vec<Mark> {
    let columns = (width / WASH_STEP).ceil().max(1.) as usize;
    let rows = (height / WASH_STEP).ceil().max(1.) as usize;
    let mut marks = Vec::with_capacity(columns * rows);
    for row in 0..rows {
        let top = row as f32 * WASH_STEP;
        let cell = (height - top).min(WASH_STEP);
        for column in 0..columns {
            let left = (column as f32 * WASH_STEP).min(width);
            let across = (width - left).min(WASH_STEP);
            let at = ((left + across / 2.) / width, (top + cell / 2.) / height);
            let Some(alpha) = field(at) else {
                continue;
            };
            marks.push(Mark {
                x: left,
                y: top,
                w: across,
                h: cell,
                color,
                alpha: alpha.clamp(0., MAX_ALPHA),
            });
        }
    }
    marks
}

/// A quad `w` by `h` pixels centred on `at`, or `None` when its middle falls
/// outside the panel: a shape leaving the edge is cut rather than dragged back
/// onto it, which would pile shapes along the border.
fn quad_at(
    at: (f32, f32),
    w: f32,
    h: f32,
    width: f32,
    height: f32,
    color: u32,
    alpha: f32,
) -> Option<Mark> {
    (at.0 >= 0. && at.0 <= width && at.1 >= 0. && at.1 <= height && alpha > 0.).then(|| Mark {
        x: (at.0 - w / 2.).clamp(0., (width - w).max(0.)),
        y: (at.1 - h / 2.).clamp(0., (height - h).max(0.)),
        w: w.min(width),
        h: h.min(height),
        color,
        alpha: alpha.clamp(0., MAX_ALPHA),
    })
}

#[cfg(test)]
mod tests;
