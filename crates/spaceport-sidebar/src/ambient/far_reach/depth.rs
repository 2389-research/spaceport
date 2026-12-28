//! The Far Reach's way into the [solid figures'](crate::ambient::bench::solid)
//! shared marks, with its own bays fitted to them.

use super::support::Bay;
pub(super) use crate::ambient::bench::solid::{badge, glow, mix, seen};
use crate::ambient::bench::{Bench, solid};

/// How large a figure composed in a room `size` across and down is drawn in
/// `bay`.
pub(super) fn fitted(bench: Bench, bay: &Bay, size: (f64, f64)) -> f64 {
    solid::fitted(bench, bay.step, size)
}
