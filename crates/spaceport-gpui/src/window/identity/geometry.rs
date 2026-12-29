// ABOUTME: The boxes the corner meets: the band it could occupy, the find bar, the recovery card.
// ABOUTME: Plain arithmetic in the frame's own coordinates: it measures nothing and paints nothing.

//! The rectangles the identity's placement is measured against (LY-01, LY-03),
//! in the window's own coordinates: the band the badge could occupy at its
//! largest rung, the box the find bar draws over its searched pane, and the
//! column the recovery card stands in. Each is what a surface's own box is
//! compared with, so the corner yields to a surface only where it would draw
//! over it.
//!
//! Nothing here decides a rung, reads a preference or paints: the caller asks
//! for a box and gets one, and [`measure`](crate::identity::measure) decides
//! what fits beside it.

use super::SpaceportWindow;
use crate::identity::display::Metrics;
use crate::identity::measure::{self, Rect};
use crate::terminal::CellMetrics;
use crate::window::find::{BAR_BUTTON, BAR_INSET, BAR_PADDING, BAR_WIDTH};

/// The widest the recovery card is laid out, and how far it stands off the
/// frame's edges (`window/reconnecting.rs`'s own `MAX_WIDTH`).
const CARD_WIDTH: f32 = 420.;
const CARD_INSET: f32 = 16.;

/// The find bar's own padding and border, and inside it the framed search
/// field's: 4 px and 1 px at each level around one line of interface text
/// (`window/find.rs`).
const FIND_BAR_CHROME: f32 = 20.;

/// The find bar's one-pixel border on each side (`window/find.rs`).
const FIND_BAR_BORDER: f32 = 1.;

impl SpaceportWindow {
    /// The box the find bar draws over its searched pane: the plate at the
    /// pane's upper right, `BAR_INSET` in from its edges, `BAR_WIDTH` wide or as
    /// narrow as the pane lets it flex, and one line of interface text inside
    /// its padding and border (`window/find.rs`). The plate clips its children
    /// and the count elides, so this box is the whole painted extent.
    pub(super) fn find_bar_box(
        &self,
        surface: &spaceport_client::protocol::PaneSurfaceFrame,
        metrics: CellMetrics,
    ) -> Option<Rect> {
        let bar = self.find.as_ref()?;
        let pane = surface
            .panes
            .iter()
            .find(|pane| pane.pane_id == bar.pane_id())?;
        let width =
            (f32::from(pane.rect.width) * metrics.width - 2. * BAR_INSET).clamp(0., BAR_WIDTH);
        let height = (self.config.ui.line_height() + FIND_BAR_CHROME)
            .max(BAR_BUTTON + 2. * BAR_PADDING + 2. * FIND_BAR_BORDER);
        Some(Rect::new(
            f32::from(pane.rect.x.saturating_add(pane.rect.width)) * metrics.width
                - BAR_INSET
                - width,
            f32::from(pane.rect.y) * metrics.height + BAR_INSET,
            width,
            height,
        ))
    }
}

/// The box the badge could occupy in `pane` at its largest rung, insets
/// included: what LY-03 and LY-01 subtract a surface from only when the corner
/// would draw over it. `plate` is the selected style's expanded geometry.
pub(super) fn corner_band(
    inner: spaceport_client::protocol::SurfaceRect,
    metrics: CellMetrics,
    plate: Metrics,
) -> Rect {
    Rect::new(
        f32::from(inner.x.saturating_add(inner.width)) * metrics.width
            - plate.width
            - measure::INSET,
        f32::from(inner.y) * metrics.height,
        plate.width + measure::INSET,
        plate.height + measure::INSET,
    )
}

/// The column the recovery card stands in. It is centred in the frame and its
/// height depends on words this window cannot measure before the card lays out,
/// so the corner treats the whole column as taken.
pub(super) fn card_column(
    surface: &spaceport_client::protocol::PaneSurfaceFrame,
    metrics: CellMetrics,
) -> Rect {
    let width = f32::from(surface.frame.width) * metrics.width;
    let column = CARD_WIDTH + 2. * CARD_INSET;
    Rect::new(
        (width - column) / 2.,
        0.,
        column,
        f32::from(surface.frame.height) * metrics.height,
    )
}

/// `bounds` as the corner's own rectangle.
pub(super) fn box_of(bounds: gpui::Bounds<gpui::Pixels>) -> Rect {
    Rect::new(
        f32::from(bounds.origin.x),
        f32::from(bounds.origin.y),
        f32::from(bounds.size.width),
        f32::from(bounds.size.height),
    )
}

/// Whether the two rectangles share any area at all.
pub(super) fn overlaps(left: Rect, right: Rect) -> bool {
    left.left < right.right
        && right.left < left.right
        && left.top < right.bottom
        && right.top < left.bottom
}
