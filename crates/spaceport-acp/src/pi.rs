//! pi without an ACP adapter. `pi --mode rpc` speaks JSON lines on its
//! standard input and output, documented in pi's `docs/rpc.md`, and this
//! module translates between them and the session's ACP. pi has no tool
//! approval of its own; an extension's questions become permission
//! requests. One extension of this module's own is written for each run, so
//! a request's pictures stay inside the bytes pi's provider accepts.

mod bridge;
mod extension;
mod long;
mod pictures;
mod tools;

use std::ffi::OsString;

use crate::harness::{Reach, Translated};

/// The program this module starts.
pub(crate) const PROGRAM: &str = "pi";

/// The arguments that start pi's RPC mode, continuing session `load` when
/// set, with the extension that bounds a request's pictures.
pub(crate) fn args(load: Option<&str>) -> crate::Result<Vec<OsString>> {
    let mut args: Vec<OsString> = vec!["--mode".into(), "rpc".into()];
    args.push("--extension".into());
    args.push(
        extension::path()
            .map_err(crate::Error::PiExtension)?
            .into_os_string(),
    );
    if let Some(session) = load {
        args.push("--session".into());
        args.push(session.into());
    }
    Ok(args)
}

/// How the session reaches `pi --mode rpc`.
pub(crate) fn reach() -> Box<dyn Reach> {
    Box::new(Translated(bridge::Bridge::default()))
}

#[cfg(test)]
mod tests;
