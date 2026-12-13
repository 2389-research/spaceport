//! Why Windows denied this process access to something its own user owns
//! (#521). A process below medium integrity (one started from an executable
//! with a low integrity label, or by a low integrity parent) may not write to
//! objects at the default medium label: the daemon's pipe and the settings
//! files both refuse it with `ERROR_ACCESS_DENIED`, while a shell of the same
//! user opens them. The bare error says nothing of that, so it is named here.

use std::io;

/// `SECURITY_MANDATORY_MEDIUM_RID`: an ordinary, unelevated user process.
const MEDIUM: u32 = 0x2000;

/// An access denial this process's integrity level explains.
#[derive(Debug, thiserror::Error)]
#[error(
    "Windows denied access because Spaceport runs below medium integrity (level {rid:#06x}); \
     start it normally from a folder without a low integrity label"
)]
pub(crate) struct LowIntegrity {
    rid: u32,
    #[source]
    source: io::Error,
}

/// `error`, explained when it is a denial and `rid` reports a level below
/// medium. Anything else, including a level that cannot be read, passes
/// through untouched, keeping its native code.
pub(crate) fn explain(error: io::Error, rid: impl FnOnce() -> io::Result<u32>) -> io::Error {
    if error.kind() != io::ErrorKind::PermissionDenied {
        return error;
    }
    match rid() {
        Ok(rid) if rid < MEDIUM => {
            tracing::warn!(
                integrity_rid = rid,
                raw_os_error = ?error.raw_os_error(),
                "Windows access denied below medium integrity"
            );
            io::Error::new(
                io::ErrorKind::PermissionDenied,
                LowIntegrity { rid, source: error },
            )
        }
        _ => error,
    }
}

/// [`explain`] with this process's integrity level.
#[cfg(windows)]
pub(crate) fn explain_denial(error: io::Error) -> io::Error {
    explain(error, crate::private_endpoint::integrity_rid)
}

#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::expect_used)]
mod tests;
