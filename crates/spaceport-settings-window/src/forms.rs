//! Form pieces shared by the controls: a titled block under the shared section
//! heading, and the kit's labelled switch row.
use crate::look::SettingsLook;
use crate::ui::section;
use gpui::prelude::*;
use gpui::{Div, SharedString, Stateful, div, px};
use spaceport_widgets::controls::switch_row;

/// The kit's labelled switch row, its label drawn at the body size the page's
/// look draws, so a window set larger words it larger.
pub fn control_switch(
    look: SettingsLook<'_>,
    id: impl Into<SharedString>,
    label: impl Into<SharedString>,
    checked: bool,
    enabled: bool,
) -> Stateful<Div> {
    switch_row(&look, look.text(12.), id, label, checked, enabled)
}

/// A block of form content under a section heading; no card frame.
pub fn control_card(look: SettingsLook<'_>, title: &str) -> Div {
    div()
        .flex()
        .flex_col()
        .gap(px(10.))
        .min_w_0()
        .child(section(look, title, None))
}
