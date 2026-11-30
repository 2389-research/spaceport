//! The Settings pages, one module per page, each rebuilt from the row and
//! control builders in [`crate::ui`].
//!
//! A page draws the values it is handed and reports the preference a control
//! changes; the window that owns those values and their saves answers it.

pub mod language;
pub mod status_bar;
pub mod window;
