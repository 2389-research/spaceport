// ABOUTME: Builds a sign's gpui path, filled or outlined, in the box the measure step returned.
// ABOUTME: Caches the built path per window, sign and box (PRD §26) inside MT-02's ceilings.

//! §26 asks for the filled path to be cached at both sizes, and this is the one
//! place where the sign table meets GPUI: it reads the path data, fits the
//! contours into the mark's box and hands back a [`Path`] the painter fills.
//!
//! The cache is keyed by the window that paints, the sign, the box's four edges
//! exactly and the stroke width, because a path fitted elsewhere is a different
//! path while a badge that has not moved hits the same entry every frame. Each
//! window's share is charged to [`cache::Budget`] in the bytes that entry costs,
//! so the 8 MiB a window and the 32 MiB the process may spend (MT-02) are
//! counted rather than assumed, and the least recently used path is what goes
//! when either ceiling is reached. Paths are cached on the thread that paints
//! them, which is the UI thread, so nothing here locks or crosses a thread.
//!
//! Nothing here chooses a colour, a size or a form: a sign number and a box come
//! in, and a path or nothing comes out.

use std::cell::RefCell;
use std::collections::HashMap;

use gpui::{Path, PathBuilder, Pixels, Point, point, px};

use super::cache::{Budget, Cost};
use super::measure::Rect;
use super::outline::{self, Outline, Segment};
use super::signs;

thread_local! {
    /// The paths this thread paints with, and the budget they are charged to.
    static ART: RefCell<Art> = RefCell::default();
}

/// One thread's cached paths: the budget accounting, and the paths it holds.
#[derive(Default)]
struct Art {
    /// Which window holds what, and what it costs.
    budget: Budget<Key>,
    /// The paths themselves, by the window that paints them and their own key.
    paths: HashMap<(u64, Key), Path>,
}

/// The sign's path, filled by the even-odd rule that keeps a hole a hole (PRD
/// §26), fitted into `mask` and cached for `window`, the window painting it;
/// `None` for a sign the table does not hold or data this build cannot read.
pub(crate) fn filled(window: u64, sign: u8, mask: Rect) -> Option<Path> {
    path(window, sign, mask, 0.)
}

/// The sign's path stroked `width` wide, for the contour VS-05 puts on a pale
/// field; `None` as [`filled`] gives one.
pub(crate) fn outlined(window: u64, sign: u8, mask: Rect, width: f32) -> Option<Path> {
    path(window, sign, mask, width)
}

/// What one cached path is: which sign, at which box, at which stroke width.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
struct Key {
    /// The box's four edges, as the bits they are drawn at.
    mask: [u32; 4],
    /// The sign the accepted slot indexes.
    sign: u8,
    /// The stroke width in bits, zero for a fill.
    width: u32,
}

/// The path for `sign` at `mask`, at `width`, in `window`: the cached one when
/// this thread built it before for that window, and a fresh one otherwise, held
/// while both of [`cache`]'s ceilings allow it.
fn path(window: u64, sign: u8, mask: Rect, width: f32) -> Option<Path> {
    let key = Key {
        mask: [
            mask.bottom.to_bits(),
            mask.left.to_bits(),
            mask.right.to_bits(),
            mask.top.to_bits(),
        ],
        sign,
        width: width.to_bits(),
    };
    ART.with(|art| {
        let mut art = art.borrow_mut();
        if art.budget.touch(window, &key) {
            return art.paths.get(&(window, key)).cloned();
        }
        let built = build(sign, mask, width)?;
        let charged = art.budget.charge(window, key, cost(sign));
        for (window, gone) in charged.dropped {
            art.paths.remove(&(window, gone));
        }
        if charged.held {
            art.paths.insert((window, key), built.clone());
        }
        Some(built)
    })
}

/// What holding `sign`'s path costs: the path's own data, which is the buffer
/// this cache keeps, and nothing on the GPU, because the window bins a path into
/// its frame rather than holding a texture for it. A treatment that keeps a
/// raster charges its allocation through [`Cost::gpu`].
fn cost(sign: u8) -> Cost {
    Cost {
        cpu: signs::sign(sign).map_or(0, |data| data.path.len() as u64),
        gpu: 0,
    }
}

/// The path for `sign` at `mask`, built from the sign table.
fn build(sign: u8, mask: Rect, width: f32) -> Option<Path> {
    let data = signs::sign(sign)?;
    let outline = Outline::parse(data.path)?.fitted(mask);
    let mut builder = if width > 0. {
        PathBuilder::stroke(px(width))
    } else {
        // `PathBuilder::fill()` fills by the even-odd rule, which is what keeps
        // Orbit's hole and Stack's split open (PRD §26).
        PathBuilder::fill()
    };
    for subpath in &outline.subpaths {
        builder.move_to(at(subpath.start));
        for segment in &subpath.segments {
            match *segment {
                Segment::Line { to } => builder.line_to(at(to)),
                Segment::Quadratic { control, to } => builder.curve_to(at(to), at(control)),
                Segment::Cubic {
                    control_a,
                    control_b,
                    to,
                } => builder.cubic_bezier_to(at(to), at(control_a), at(control_b)),
            }
        }
        builder.close();
    }
    builder.build().ok()
}

/// One point of a sign's contour as the renderer's.
fn at(vertex: outline::Point) -> Point<Pixels> {
    point(px(vertex.x), px(vertex.y))
}
