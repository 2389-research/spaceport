//! A deadline the device CLI missed is an unknown outcome, not a failure.
//! The words promise that the device list answers, and say it may still run.
use super::*;

#[test]
fn a_missed_deadline_is_the_commands_own_unknown_outcome() {
    for (unknown, words) in [
        (Error::RemoveTimeout, "Removing the device timed out"),
        (Error::RenameTimeout, "Renaming the device timed out"),
    ] {
        let mapped = timeout(Error::SetupTimeout, unknown);
        assert!(mapped.outcome_unknown(), "{mapped}");
        let said = mapped.to_string();
        assert!(said.starts_with(words), "{said}");
        assert!(said.contains("may still finish"), "{said}");
    }
}

/// A command that ran and failed, as the CLI reports one.
fn failed() -> ExitStatus {
    #[cfg(unix)]
    use std::os::unix::process::ExitStatusExt;
    #[cfg(windows)]
    use std::os::windows::process::ExitStatusExt;
    ExitStatus::from_raw(1)
}

#[test]
fn a_failure_the_cli_reported_stays_a_failure() {
    let reported = || Error::Remove {
        status: failed(),
        detail: "machine profile missing was not found".into(),
    };
    let unchanged = timeout(reported(), Error::RemoveTimeout);
    assert!(!unchanged.outcome_unknown(), "{unchanged}");
    assert_eq!(unchanged.to_string(), reported().to_string());
    // Device setup's own deadline is not a saved-device edit.
    assert!(!Error::SetupTimeout.outcome_unknown());
}
