//! **Launch at login** on macOS: the app's own login item, registered with
//! `SMAppService.mainAppService` in `ServiceManagement` (macOS 13 and later).
//!
//! Signed and unsigned builds behave differently. The main app's service is
//! the app bundle itself, so macOS registers it without a helper; a build the
//! system does not trust is refused, and the row then shows what the system
//! said rather than pretending the switch moved. The user can also switch the
//! item off in **System Settings > General > Login Items**, which reads back
//! as needing approval until they allow it.
#![allow(unsafe_code)] // 2026-12-08: ServiceManagement has no Rust binding in this workspace; msg_send! reaches it, and this file holds the only calls.

use super::State;
use objc2::msg_send;
use objc2::rc::{Retained, autoreleasepool};
use objc2::runtime::{AnyClass, AnyObject, Bool};
use objc2_foundation::NSError;

// The class lives in this framework, which the linker loads with the app.
#[link(name = "ServiceManagement", kind = "framework")]
unsafe extern "C" {}

#[derive(Debug, thiserror::Error)]
pub enum Error {
    #[error("Launch at login needs macOS 13 or later")]
    TooOld,
    #[error("The system did not answer about the login item")]
    Unavailable,
    #[error("The system refused to add the login item: {reason}")]
    AddRefused { reason: String },
    #[error("The system refused to remove the login item: {reason}")]
    RemoveRefused { reason: String },
}

/// `SMAppServiceStatus`: enabled, or registered but waiting for the user's
/// approval in Login Items.
const ENABLED: isize = 1;
const REQUIRES_APPROVAL: isize = 2;

/// The main app's login item. The class arrives with macOS 13.
fn service() -> Result<Retained<AnyObject>, Error> {
    let class = AnyClass::get(c"SMAppService").ok_or(Error::TooOld)?;
    // SAFETY: `mainAppService` is a class method returning the shared
    // service, and retaining a non-null object keeps it for this call.
    let service: Option<Retained<AnyObject>> = unsafe {
        let service: *mut AnyObject = msg_send![class, mainAppService];
        Retained::retain(service)
    };
    service.ok_or(Error::Unavailable)
}

/// What the login item says about itself now. System access, so the caller
/// runs it off the UI thread, as it does the Windows registry read.
pub(crate) fn state() -> Result<State, Error> {
    // The caller runs this on a background executor thread, which owns no
    // autorelease pool of its own, so this drains what the replies autorelease.
    autoreleasepool(|_| {
        let service = service()?;
        // SAFETY: `status` takes no arguments and returns an integer.
        let status: isize = unsafe { msg_send![&*service, status] };
        Ok(state_of(status))
    })
}

/// The row `status`, an `SMAppServiceStatus`, asks for.
fn state_of(status: isize) -> State {
    match status {
        ENABLED => State::On,
        REQUIRES_APPROVAL => State::Disabled,
        _ => State::Off,
    }
}

/// Registers or unregisters the app's login item. System access, so the
/// caller runs it off the UI thread.
pub(crate) fn set(enabled: bool) -> Result<(), Error> {
    // The caller runs this on a background executor thread, which owns no
    // autorelease pool of its own, so this drains the `NSError` a refusal
    // hands back rather than leaving it to a pool that never comes.
    autoreleasepool(|_| {
        let service = service()?;
        let mut error: *mut NSError = std::ptr::null_mut();
        // SAFETY: each selector takes an `NSError**` this passes, and returns
        // whether it registered or unregistered the item.
        let done: Bool = unsafe {
            if enabled {
                msg_send![&*service, registerAndReturnError: &mut error]
            } else {
                msg_send![&*service, unregisterAndReturnError: &mut error]
            }
        };
        if done.as_bool() {
            return Ok(());
        }
        // SAFETY: the call set `error` only when it failed, and its description
        // is copied out here while the object is alive, inside the pool the
        // failure autoreleased it into.
        let reason = unsafe { error.as_ref() }.map_or_else(
            || "no reason given".to_owned(), // i18n: data
            |error| error.localizedDescription().to_string(),
        );
        Err(if enabled {
            Error::AddRefused { reason }
        } else {
            Error::RemoveRefused { reason }
        })
    })
}

#[cfg(test)]
mod tests;
