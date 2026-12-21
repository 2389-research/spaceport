use super::*;
use crate::{Error, daemon::Error as DaemonError};
use std::{path::PathBuf, process::ExitStatus};

#[cfg(unix)]
fn exit_status() -> ExitStatus {
    use std::os::unix::process::ExitStatusExt;
    ExitStatus::from_raw(256)
}

#[cfg(windows)]
fn exit_status() -> ExitStatus {
    use std::os::windows::process::ExitStatusExt;
    ExitStatus::from_raw(1)
}

#[test]
fn every_daemon_variant_shows_its_display() {
    let errors = every_daemon_error();
    assert_verbatim(&errors);
    assert_no_wire_words(&errors);
}

/// Every variant of the daemon's error, for the checks above.
fn every_daemon_error() -> Vec<Error> {
    [
        DaemonError::Cancelled,
        DaemonError::Exited(exit_status()),
        DaemonError::Spawn {
            source: std::io::Error::other("no such file"),
        },
        DaemonError::Timeout(PathBuf::from("/tmp/herdr.sock")),
    ]
    .map(Error::Daemon)
    .into_iter()
    .collect()
}
