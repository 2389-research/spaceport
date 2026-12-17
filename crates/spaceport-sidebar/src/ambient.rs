//! An optional ambient scene behind the sidebar's rows: drifting stars, a
//! receding warp grid, and a set of orbits swept by a riding light. Each scene
//! is a pure function of the panel's size and the loop's time, so a frame
//! depends on nothing before it and a test can pin the shapes rather than the
//! pixels. Every shape is a faint axis-aligned rectangle: rows stay readable,
//! nothing takes the pointer, and no accessibility node is made.
//!
//! The app drives the loop on the synced motion clock at [`AMBIENT_MAX_FPS`],
//! so QA > Slow Animations slows it with every other motion and GPUI holds
//! the first frame under reduced motion. Off by default; while a style is on,
//! the sidebar's cached view rebuilds a frame per tick.

mod orbit;
mod starfield;
mod warp;

use gpui::{prelude::*, *};
use spaceport_motion::{AMBIENT_MAX_FPS, duration};
use spaceport_settings::{Ambient, Theme};
use std::{cell::Cell, rc::Rc, time::Duration};

/// Seconds one turn of every scene takes. Each time term is a whole number of
/// turns in it, so the loop repeats without a seam.
pub const LOOP: f32 = 12.;

/// The most a single shape shows, whatever the theme: a wash, never a fill, so
/// the rows over it keep their contrast.
pub const MAX_ALPHA: f32 = 0.26;

/// The panel's own colours, shown faintly: the muted ink for the stars and the
/// primary accent for the grid and the orbits.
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
    }
}

/// A number in 0..1 for `index` and `salt`, hashed from them alone: every
/// launch scatters the same field, and a test can name a mark's place.
fn scatter(index: usize, salt: u32) -> f32 {
    let mut hash = (index as u32)
        .wrapping_mul(0x9E37_79B9)
        .wrapping_add(salt.wrapping_mul(0x85EB_CA6B));
    hash ^= hash >> 15;
    hash = hash.wrapping_mul(0x2C1B_3C6D);
    hash ^= hash >> 12;
    (hash % 10_000) as f32 / 10_000.
}

#[cfg(test)]
mod tests;
