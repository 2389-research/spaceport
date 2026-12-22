//! The Settings pages, one module per page, each rebuilt from the row and
//! control builders in [`crate::ui`].
//!
//! A page draws the values it is handed and reports what a control asks the
//! window to do; the window that owns those values and their saves answers it.

pub mod backdrop;
pub mod configuration;
pub mod fonts;
pub mod general;
pub mod indicators;
pub mod language;
pub mod notifications;
pub mod session_identity;
pub mod sharing;
pub mod sidebar;
pub mod status_bar;
pub mod tabs;
pub mod theme;
pub mod window;
