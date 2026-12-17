//! Form pieces shared by the controls: a titled block under the shared section
//! heading, and the kit's labelled switch row.
use crate::look::SettingsLook;
use crate::ui::section;
use gpui::prelude::*;
use gpui::{Div, div, px};
pub use spaceport_widgets::controls::switch_row as control_switch;

/// A block of form content under a section heading; no card frame.
pub fn control_card(look: SettingsLook<'_>, title: &str) -> Div {
    div()
        .flex()
        .flex_col()
        .gap(px(10.))
        .min_w_0()
        .child(section(look, title, None))
}
