//! Form pieces shared by the controls: a titled block under the shared section
//! heading, and the kit's labelled switch row.
use crate::ui::section;
use gpui::prelude::*;
use gpui::{Div, SharedString, Stateful, div, px};
use spaceport_settings::Theme;
use spaceport_widgets::controls::switch_row;

/// A block of form content under a section heading; no card frame.
pub fn control_card(theme: &Theme, title: &str) -> Div {
    div()
        .flex()
        .flex_col()
        .gap(px(10.))
        .min_w_0()
        .child(section(theme, title, None))
}

/// A clickable row with `label` and a switch; the caller adds `.on_click`
/// when `enabled`.
pub fn control_switch(
    theme: &Theme,
    id: impl Into<SharedString>,
    label: impl Into<SharedString>,
    checked: bool,
    enabled: bool,
) -> Stateful<Div> {
    switch_row(theme, id, label, checked, enabled)
}
