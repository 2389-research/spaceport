//! The gallery's grid: how many tiles a row of it holds and how wide each one is
//! drawn, from the width the panel leaves — the arithmetic the arrow keys step by
//! and the row is painted with, in one place, so the two never disagree.

use super::{BORDER, GAP, GRID_PAD, INSET, NAV, PADDING, TILE};

/// How many tiles a grid `grid` pixels wide lays on one row: the count the
/// arrow keys step a row at a time, which is the wrap the grid draws, since
/// every tile is at least [`TILE`] wide with a [`GAP`] between two.
pub(super) fn columns_in(grid: f32) -> usize {
    if !(grid.is_finite() && grid > 0.) {
        return 1;
    }
    (((grid + GAP) / (TILE + GAP)).floor() as usize).max(1)
}

/// The width one tile takes in a grid `grid` pixels wide: the columns it fits
/// share the grid between them, so a row fills the panel the way the mockup's
/// `minmax(104px, 1fr)` tracks do, and no tile is drawn narrower than [`TILE`].
pub(super) fn tile_in(grid: f32) -> f32 {
    let columns = columns_in(grid) as f32;
    let grid = grid.max(TILE);
    ((grid - GAP * (columns - 1.)) / columns).max(TILE)
}

/// How many tiles a Settings window `width` pixels wide lays on one row: the
/// count the arrow keys step a row at a time, which is the wrap the grid draws,
/// since every tile is at least [`TILE`] wide with a [`GAP`] between two.
pub fn columns(width: f32) -> usize {
    columns_in(grid_width(width))
}

/// The width one tile takes in a Settings window `width` pixels wide.
pub fn tile_width(width: f32) -> f32 {
    tile_in(grid_width(width))
}

/// The width the gallery's grid has in a Settings window `width` pixels wide:
/// the nav, the panel's insets, border and padding, and the grid's own padding
/// taken off. The columns and the tile width both come from it, so the row the
/// grid draws is the row the keys step.
pub(super) fn grid_width(width: f32) -> f32 {
    width - NAV - INSET * 2. - BORDER * 2. - PADDING * 2. - GRID_PAD * 2.
}
