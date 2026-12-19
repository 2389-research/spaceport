// ABOUTME: Name one Rex device by the target its saved record holds, not by a label.
// ABOUTME: Keep the one key every generation, retry seed and handoff is spelled with.

use std::ops::Deref;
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

    /// The saved target string, as the record that holds it spells it.
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

impl Deref for DeviceKey {
    type Target = str;

    fn deref(&self) -> &str {
        &self.0
    }
}

impl From<&str> for DeviceKey {
    fn from(target: &str) -> Self {
        Self::new(target)
    }
}

impl std::fmt::Display for DeviceKey {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(&self.0)
    }
}

#[cfg(test)]
mod tests;
