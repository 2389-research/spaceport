//! Where the close dialog's keyboard rests, and the warning it speaks.
//!
//! Cancel is the default stop on every confirmation; the "do not ask again"
//! checkbox is a stop only while the dialog offers it; the destructive button
//! is last. The warning read when the dialog opened is its description, and a
//! later, different warning is announced as an AccessKit live update.

use gpui::BoxShadow;
use gpui::accesskit::Live;

/// Which stop of the close dialog's keyboard holds focus: Cancel, the "do not
/// ask again" checkbox while the dialog offers it, or the destructive button.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum CloseStop {
    Cancel,
    OnlyWhenBusy,
    Confirm,
}

/// The warning the dialog showed when it opened: a later, different warning
/// is announced as an AccessKit live update, while the words already read as
/// the dialog's description are not repeated. A confirmation that never went
/// through the dialog (`present_close`) has nothing to compare against.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) enum ShownWarning {
    Unrecorded,
    AtOpen(Option<String>),
}

impl ShownWarning {
    /// How loudly the warning line speaks: politely when it changed since the
    /// dialog opened, silent otherwise.
    pub(crate) fn live(&self, current: &str) -> Live {
        match self {
            Self::AtOpen(opened) if opened.as_deref() != Some(current) => Live::Polite,
            _ => Live::Off,
        }
    }
}

/// The ring a focused stop draws, and nothing on the stops the dialog's
/// keyboard does not hold.
pub(crate) fn stop_ring(theme: &crate::config::Theme, focused: bool) -> Vec<BoxShadow> {
    if focused {
        spaceport_widgets::focus::ring(theme)
    } else {
        Vec::new()
    }
}
