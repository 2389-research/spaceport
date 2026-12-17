//! A host's state in words: what a command prints, and what the device picker
//! shows, including the refusal a detached host still carries.

use super::Endpoint;
use crate::i18n::fl;

impl Endpoint {
    /// The endpoint's state as `herdr-gpui` commands report it, in English.
    /// A detached host that still knows why it cannot connect names that
    /// reason after `detached`, as its picker row does.
    pub fn status(&self) -> String {
        let phase = self.phase();
        match self.host.detached_reason() {
            Some(reason) => format!("{}: {}", phase.status(), reason.status()),
            None => phase.status().to_owned(),
        }
    }

    /// The endpoint's state as the device picker shows it.
    pub fn status_label(&self) -> String {
        match self.host.detached_reason() {
            Some(reason) => fl!(
                "endpoint-status-detached-because",
                reason = fl!("endpoint-status", state = reason.as_str())
            ),
            None => fl!("endpoint-status", state = self.phase().as_str()),
        }
    }
}
