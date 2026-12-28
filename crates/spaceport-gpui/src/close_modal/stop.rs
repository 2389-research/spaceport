//! Where the keyboard rests in a close confirmation, and how Tab and the
//! arrow keys move it.
//!
//! Cancel starts selected. The checkbox is a stop only while the dialog
//! offers it. The arrows stay on Cancel and Close.

use gpui::accesskit::Live;

/// The control the close confirmation's keys act on.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum CloseStop {
    Cancel,
    OnlyWhenBusy,
    Confirm,
}

/// The warning captured when the dialog opened.
///
/// A later, different warning is a live announcement. The words already
/// showing at open are the dialog's description, so they are not announced
/// again. [`Self::Unrecorded`] is a confirmation that never went through the
/// dialog and has nothing to compare.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) enum ShownWarning {
    Unrecorded,
    AtOpen(Option<String>),
}

impl ShownWarning {
    /// Announce warnings that differ from the one read when the dialog opened.
    pub(super) fn live(&self, current: &str) -> Live {
        match self {
            Self::AtOpen(opened) if opened.as_deref() != Some(current) => Live::Polite,
            _ => Live::Off,
        }
    }
}

/// The stop Tab reaches next. `forward` is plain Tab; Shift+Tab is backward.
/// With no checkbox, Tab moves between the two buttons.
pub(super) fn after_tab(stop: CloseStop, checkbox: bool, forward: bool) -> CloseStop {
    let stop = match stop {
        CloseStop::OnlyWhenBusy if !checkbox => CloseStop::Cancel,
        other => other,
    };
    match (stop, checkbox, forward) {
        (CloseStop::Cancel, true, true) => CloseStop::OnlyWhenBusy,
        (CloseStop::Cancel, false, true) | (CloseStop::Cancel, _, false) => CloseStop::Confirm,
        (CloseStop::OnlyWhenBusy, _, true) => CloseStop::Confirm,
        (CloseStop::OnlyWhenBusy, _, false) => CloseStop::Cancel,
        (CloseStop::Confirm, true, false) => CloseStop::OnlyWhenBusy,
        (CloseStop::Confirm, false, false) | (CloseStop::Confirm, _, true) => CloseStop::Cancel,
    }
}

/// Left and right move between the two buttons. From the checkbox, left
/// lands on Cancel and right on Close.
pub(super) fn after_arrow(stop: CloseStop, left: bool) -> CloseStop {
    match (stop, left) {
        (CloseStop::OnlyWhenBusy, true) | (CloseStop::Confirm, _) => CloseStop::Cancel,
        (CloseStop::OnlyWhenBusy, false) | (CloseStop::Cancel, _) => CloseStop::Confirm,
    }
}
