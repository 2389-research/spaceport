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
use super::waybill::{self, Shape};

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
    path(window, u16::from(sign), mask, 0.)
}

/// The sign's path stroked `width` wide, for the contour VS-05 puts on a pale
/// field; `None` as [`filled`] gives one.
pub(crate) fn outlined(window: u64, sign: u8, mask: Rect, width: f32) -> Option<Path> {
    path(window, u16::from(sign), mask, width)
}

/// One shape of Waybill's die cut for `(form, cut)`, filled into `mask` and
/// cached beside the published signs under an id past their 24.
pub(crate) fn waybill_filled(
    window: u64,
    form: u8,
    cut: u8,
    shape: Shape,
    mask: Rect,
) -> Option<Path> {
    let id = waybill::shape_id(form, cut, shape)?;
    path(window, id, mask, 0.)
}

/// What one cached path is: which artwork, at which box, at which stroke width.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
struct Key {
    /// The artwork's id: a published sign 0 through 23, or a Waybill shape
    /// past 24.
    id: u16,
    /// The box's four edges, as the bits they are drawn at.
    mask: [u32; 4],
    /// The stroke width in bits, zero for a fill.
    width: u32,
}

/// The path for artwork `id` at `mask`, at `width`, in `window`: the cached one
/// when this thread built it before for that window, and a fresh one otherwise,
/// held while both of [`cache`]'s ceilings allow it.
fn path(window: u64, id: u16, mask: Rect, width: f32) -> Option<Path> {
    let key = Key {
        id,
        mask: [
            mask.bottom.to_bits(),
            mask.left.to_bits(),
            mask.right.to_bits(),
            mask.top.to_bits(),
        ],
        width: width.to_bits(),
    };
    ART.with(|art| {
        let mut art = art.borrow_mut();
        if art.budget.touch(window, &key) {
            return art.paths.get(&(window, key)).cloned();
        }
        let built = build(id, mask, width)?;
        let charged = art.budget.charge(window, key, cost(id));
        for (window, gone) in charged.dropped {
            art.paths.remove(&(window, gone));
        }
        if charged.held {
            art.paths.insert((window, key), built.clone());
        }
        Some(built)
    })
}

/// What holding artwork `id` costs: the path's own data, which is the buffer
/// this cache keeps, and nothing on the GPU, because the window bins a path into
/// its frame rather than holding a texture for it. A treatment that keeps a
/// raster charges its allocation through [`Cost::gpu`].
fn cost(id: u16) -> Cost {
    Cost {
        cpu: source(id).map_or(0, |artwork| artwork.data.len() as u64),
        gpu: 0,
    }
}

/// The artwork `id` names: a published sign, or a Waybill shape in the atlas's
/// own 30-unit view box.
fn source(id: u16) -> Option<Artwork> {
    if let Some(sign) = u8::try_from(id).ok().and_then(signs::sign) {
        return Some(Artwork {
            data: sign.path,
            origin: outline::Point::default(),
            view: outline::VIEW,
        });
    }
    waybill::path_data(id).map(|data| Artwork {
        data,
        origin: waybill::ORIGIN,
        view: waybill::VIEW,
    })
}

/// One cached path's source data and the view box it is drawn in.
#[derive(Clone, Copy)]
struct Artwork {
    /// The path data.
    data: &'static str,
    /// The view box's upper left corner in the data's own coordinates.
    origin: outline::Point,
    /// The view box's side in the data's units.
    view: f32,
}

/// The path for artwork `id` at `mask`, built from the sign table or Waybill's
/// die-cut atlas.
fn build(id: u16, mask: Rect, width: f32) -> Option<Path> {
    let artwork = source(id)?;
    let outline = Outline::parse(artwork.data)?.fitted_in(mask, artwork.view, artwork.origin);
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
