//! The editor a Keyboard Shortcuts row opens: what it says, the four buttons
//! that save a draft, unbind it, reset it or close it, and — in [`render`] —
//! how it draws them. The app keeps the keymap, the capture field, its focus
//! and every save, and words every line the editor says.

pub mod render;

#[cfg(test)]
mod tests;

/// What the editor's buttons say and the lines it explains itself with, as the
/// app worded them.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Words {
    /// The button that closes the editor, keeping the draft unsaved.
    pub cancel: String,
    /// Under the field: how a shortcut is written.
    pub hint: String,
    /// Under the field: the keys Herdr still sets for the command, so a later
    /// change there reaches it; empty when it sets none.
    pub inherited: String,
    /// Under the hint: what a shortcut replaces.
    pub note: String,
    /// The button that drops the command's own binding, so the default returns.
    pub reset: String,
    /// The button that saves the draft as the command's binding.
    pub save: String,
    /// What the editor says beside its buttons while a save is on its way.
    pub saving: String,
    /// The heading, naming the command whose shortcut it edits.
    pub title: String,
    /// The button that leaves the command bound to nothing.
    pub unbind: String,
}

/// What pressing one of the editor's controls asks the window to do.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Action {
    /// Close the editor, keeping the keymap as it was.
    Cancel,
    /// Drop the command's own binding, so the catalog's default returns.
    Reset,
    /// Save the draft as the command's binding.
    Save,
    /// Bind the command to nothing.
    Unbind,
}

/// What the window offers the editor for one call: what the draft last earned,
/// whether a save is on its way, and the editor's words.
#[derive(Clone, Copy, Debug)]
pub struct Hosts<'a> {
    /// Why the last save was refused, drawn under the note in the danger
    /// colour; nothing while the draft is untouched or after it is saved.
    pub error: Option<&'a str>,
    /// Whether a save the editor began is still on its way, which keeps its
    /// three editing buttons inert until it lands; Cancel still closes.
    pub saving: bool,
    /// The editor's words.
    pub words: &'a Words,
}
