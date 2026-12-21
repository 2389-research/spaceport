//! The About box's plain fallback: the credits alone, with the margin they
//! stand at and the frame budget the box's motion is measured against.
//!
//! The legacy stage — the demo's canvas painted behind the credits and the
//! marquee riding over them — went in the 2026-12-20 audit trim (SIFT-A1-02):
//! it was a development-only route a release build never drew. The document
//! route ([`super::document`]) draws the live stage in a box of its own, so
//! what is left here is the plain route's margin and the one home for the
//! box's frame budget ([`FPS`]).

use super::demos::Demo;

/// The stage's room below the credits.
pub(super) const ROOM_BOTTOM: f32 = 12.;
/// The room the plain credits leave above the mark, so it sits off the panel's
/// own edge.
const BAND_TOP: f32 = 2.;
/// The most frames a second the box asks for: one home for its frame budget.
pub(super) const FPS: f32 = 30.;

/// The room the plain credits leave above the mark, in whole pixels at a window
/// text size of `text`: the band the marquee used to ride at the smallest of
/// the pool's heights, so the mark stands where it did. A whole number of
/// pixels keeps the mark on the pixel grid, so a test can name it exactly.
pub(super) fn margin(_demo: Demo, text: f32) -> f32 {
    (text * 1.45).round() + BAND_TOP
}
