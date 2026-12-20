// ABOUTME: Builds a sign's gpui path, filled or outlined, in the box the measure step returned.
// ABOUTME: Caches the built path per sign and box (PRD §26), so a frame re-parses nothing.

//! §26 asks for the filled path to be cached at both sizes, and this is the one
//! place where the sign table meets GPUI: it reads the path data, fits the
//! contours into the mark's box and hands back a [`Path`] the painter fills.
//!
//! The cache is keyed by the sign, the box's four edges exactly and the stroke
//! width, because a path fitted elsewhere is a different path while a badge that
//! has not moved hits the same entry every frame. Paths are cached on the thread
//! that paints them, which is the UI thread, so nothing here locks or crosses a
//! thread.
//!
//! Nothing here chooses a colour, a size or a form: a sign number and a box come
//! in, and a path or nothing comes out.

use std::cell::RefCell;
use std::collections::HashMap;

use gpui::{Path, PathBuilder, Pixels, Point, point, px};

use super::measure::Rect;
use super::outline::{self, Outline, Segment};
use super::signs;

/// How many paths one thread keeps: 24 signs at a handful of boxes, so a resize
/// storm cannot grow the cache without bound.
const CACHED: usize = 96;

/// The sign's path, filled by the even-odd rule that keeps a hole a hole (PRD
/// §26), fitted into `mask`; `None` for a sign the table does not hold or data
/// this build cannot read.
pub(crate) fn filled(sign: u8, mask: Rect) -> Option<Path> {
    path(sign, mask, 0.)
}

/// The sign's path stroked `width` wide, for the contour VS-05 puts on a pale
/// field; `None` as [`filled`] gives one.
pub(crate) fn outlined(sign: u8, mask: Rect, width: f32) -> Option<Path> {
    path(sign, mask, width)
}

thread_local! {
    static PATHS: RefCell<HashMap<Key, Path>> = RefCell::default();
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

/// The path for `sign` at `mask`, at `width`: the cached one when this thread
/// built it before, and a fresh one otherwise.
fn path(sign: u8, mask: Rect, width: f32) -> Option<Path> {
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
    if let Some(path) = PATHS.with(|paths| paths.borrow().get(&key).cloned()) {
        return Some(path);
    }
    let built = build(sign, mask, width)?;
    PATHS.with(|paths| {
        let mut paths = paths.borrow_mut();
        if paths.len() >= CACHED {
            paths.clear();
        }
        paths.insert(key, built.clone());
    });
    Some(built)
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
