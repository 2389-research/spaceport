//! **Launch at login**, where each platform keeps it: the `Spaceport` value
//! under the current user's `Run` key on Windows, and the app's own login item
//! through `SMAppService` on macOS. The platform's record is the setting:
//! nothing is kept in the config file, so an entry removed by an uninstall, or
//! by hand, reads as off. Linux has no such setting yet.
//!
//! On Windows, Task Manager's **Startup apps** and **Settings > Apps >
//! Startup** turn an entry off without deleting it, by marking it in
//! `StartupApproved\Run`, and on macOS the user can switch the login item off
//! in **System Settings > General > Login Items**. The app reads that and
//! never clears it: switching the entry back on there stays the user's
//! choice. Turning the setting off removes the platform's record.

#[cfg(target_os = "macos")]
mod macos;
#[cfg(windows)]
mod windows;

#[cfg(target_os = "macos")]
pub(crate) use macos::{Error, set, state};
#[cfg(windows)]
pub(crate) use windows::{Error, set, state};

/// What the startup entry looks like now.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum State {
    Off,
    On,
    /// Present, but turned off outside the app, which the system honors at
    /// sign-in: Startup apps on Windows, Login Items on macOS.
    Disabled,
}
