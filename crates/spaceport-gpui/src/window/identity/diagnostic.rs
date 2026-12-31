// ABOUTME: What a test reads off the identity corner: the governor's rung and the changes it recorded.
// ABOUTME: MT-02's diagnostic surface (issue #1850), kept out of the corner's own module.
//!
//! The governor counts what the corner's frames cost and sheds decoration for
//! it (MT-02). These are the questions a test asks of it: which rung it stands
//! at, what changes it recorded under the diagnostic, and how to turn that
//! diagnostic on, which a test has to do because no test build reads an
//! environment.

use super::super::SpaceportWindow;
use crate::identity::trace::Trace;

impl SpaceportWindow {
    /// The rung the corner draws at now (MT-02).
    pub(crate) fn identity_level(&self) -> crate::identity::degrade::Level {
        self.identity.load.level()
    }

    /// The rung changes this window recorded under the MT-02 diagnostic
    /// (issue #1850): the level it moved to, the cost of the frame that moved
    /// it, how many frames the rung before it drew and the heaviest of them,
    /// and when, from the first frame the record saw. Empty when the record is
    /// off, which is every release build. A native trace reads the same
    /// changes as `spaceport::identity::governor` log lines.
    pub(crate) fn identity_transitions(&self) -> Vec<crate::identity::trace::Transition> {
        self.identity.trace.records().copied().collect()
    }

    /// Turns the MT-02 governor diagnostic on for this window, which a test
    /// needs because no test build reads an environment (#1850).
    pub(crate) fn identity_record_transitions(&mut self) {
        self.identity.trace = Trace::new(true);
    }

    /// Whether this window is recording the governor's rung changes (issue
    /// #1850).
    pub(crate) fn identity_recording(&self) -> bool {
        self.identity.trace.is_on()
    }
}
