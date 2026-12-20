//! Where residue burns on Burn Rate: the spark origin an incoming anchor becomes.
//!
//! The scene's §03 extension turns incoming anchors into spark origins. The scene's
//! own 24 sparks launch from a band of [`burn::SPARK_SPAN`] units at
//! [`burn::SPARK_ORIGIN`] and climb [`burn::SPARK_CLIMB`] rows above it, and an
//! anchor is drawn onto that band: its saved column across the art is read across
//! the band, and its saved height over the rows the sparks climb — so the whole art
//! maps onto the spark field and no two anchors collapse onto one place. The
//! direction it carries is the spark's own stroke, two units right and five up
//! ([`burn::spark_light`]) — though the drawing of a residue spark is that same
//! fixed stroke and does not turn with it, so the direction is the model's to carry
//! and is not read back by the scene.
//!
//! The band stands still as the scene runs — the sparks of the scene climb on their
//! own turns of the clock, the band they climb through does not — so an anchor stays
//! where it was placed for the whole of its batch's life, and only the arrival moves
//! it there.

use super::Point;
use super::receipt::Ride;
use crate::about::render::burn;
use crate::about::render::vector::Pos;

/// Where a mark's spark launches from: its saved place read onto the band the
/// scene's sparks launch inside and the rows they climb between — the whole art
/// across the band's width, the whole art down the climb's own height, the art's
/// own top at the band's top. It is a read onto the band, not a projection, and it
/// does not turn the art over.
pub(super) fn origin(at: Point) -> Pos {
    let across = at.x.clamp(0., 1.);
    let down = at.y.clamp(0., 1.);
    Pos {
        x: burn::SPARK_LEFT + across * burn::SPARK_SPAN,
        y: burn::SPARK_ORIGIN - burn::SPARK_CLIMB + down * burn::SPARK_CLIMB,
    }
}

/// Which way a spark's own stroke runs: two units right and five up from where it
/// burns, read off [`burn::spark_light`].
pub(super) fn heading() -> f32 {
    burn::SPARK_STROKE_Y.atan2(burn::SPARK_STROKE_X)
}

/// Where the anchor `at` burns.
pub(super) fn ride(at: Point, _born: f32, _clock: f32) -> Ride {
    Ride {
        tangent: heading(),
        target: origin(at),
    }
}
