//! Shared desktop buttons, switches and checkbox rows ([`controls`]),
//! single-choice strips ([`choices`]), selection marks
//! ([`toggles`]), the keyboard focus ring the chrome draws ([`focus`]), the
//! metric a chat card and the Devices totals both draw
//! ([`metric`]), where a pointer sits along a slider's track ([`slider`]),
//! scroll thumbs ([`thumb`]), fonts ([`fonts`]), animations ([`motion`]) and
//! AccessKit helpers ([`accessibility`]).
//!
//! [`direction`] mirrors rows, spacing and alignment for right-to-left
//! languages. For example, a row starts on the left in English and on the
//! right in Arabic.
//!
//! No window, no message and no words: a caller owns the row, its label, its
//! click handler and every sentence it shows. The direction is the one thing
//! kept here, because an element is mirrored where it is built, without an app
//! context; the app publishes the shown locale's direction with
//! [`direction::set`] as it switches the catalog.

pub mod accessibility;
pub mod choices;
pub mod controls;
pub mod direction;
pub mod focus;
pub mod fonts;
pub mod metric;
pub mod motion;
pub mod slider;
pub mod thumb;
pub mod toggles;
