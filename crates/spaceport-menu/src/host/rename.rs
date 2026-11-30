//! The page that renames a saved device, as its menu opened it: whether the
//! name may be sent yet. The app keeps the field, the catalog write behind the
//! name and every word the page says.

/// A rename the page asked for and has not heard back from.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Form {
    /// A catalog write this page began, still running.
    writing: bool,
}

impl Form {
    /// Whether pressing the page's button renames the device now: a name
    /// already being written is not written twice, and a draft the input system
    /// is still composing is not sent at all.
    pub fn ready(&self, composing: bool) -> bool {
        !self.writing && !composing
    }

    /// Whether the write this page began is still running, so its button says
    /// it is renaming instead of offering it again.
    pub fn writing(&self) -> bool {
        self.writing
    }

    /// The page began writing the name: field and button stay inert until
    /// [`Self::written`].
    pub fn began(&mut self) {
        self.writing = true;
    }

    /// The write finished, whether or not the catalog took the name.
    pub fn written(&mut self) {
        self.writing = false;
    }
}
