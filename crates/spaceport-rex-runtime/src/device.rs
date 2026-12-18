// ABOUTME: Name one Rex device by the target its saved record holds, not by a label.
// ABOUTME: Keep the one key every generation, retry seed and handoff is spelled with.

use std::sync::Arc;

/// One Rex device. The saved target string is the device's only identity: a
/// label is display text that may repeat, so nothing routes by one, and a
/// report names a device to a person by its record instead.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct DeviceKey(Arc<str>);

impl DeviceKey {
    /// The device a saved record holds as `target`, or the address a fixture
    /// observatory was opened on. The string is kept verbatim: it is what a
    /// saved record is looked up by.
    pub fn new(target: &str) -> Self {
        Self(target.into())
    }
}

#[cfg(test)]
mod tests;
