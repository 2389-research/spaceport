//! `spaceport-widgets` uses the current language to place the start of a row
//! on the left in English and on the right in Arabic. The sidebar passes the
//! direction explicitly. Both use the same rules in `spaceport-icons::direction`.
//!
//! `i18n` publishes the shown locale's direction as it switches the catalog, so
//! a locale switch mirrors whatever is built after it. The terminal grid and its
//! content never mirror: panes, splits, and tab strips are the daemon's geometry.

pub(crate) use spaceport_widgets::direction::*;
