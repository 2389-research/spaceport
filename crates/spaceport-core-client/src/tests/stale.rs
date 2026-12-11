//! `stale_core`: the refusal of a core whose executable was replaced while it
//! ran reads as stale, in either wording, and nothing else does.
use crate::{Error, Method};

/// herdr-core 0.1.22's refusal once its executable was replaced under it.
const STALE: &str = "no holder: holder build 16777231:678097906:1796151995:14016656 / login \
    Some(LoginSession { id: 100022, user: 501, gui: Some(true) }) is not current for core build \
    16777231:678097776:1796151991:14089472 / login Some(LoginSession { id: 100022, user: 501, \
    gui: Some(true) }) (draining=false)";

/// herdr-core 0.1.13's wording of the same refusal.
const STALE_0_1_13: &str = "no holder: holder build 16777230:299824:1796165328:5000064 differs \
    from core build 16777230:299800:1796165300:5000064";

fn refused(method: Method, kind: Option<&str>, message: &str) -> Error {
    Error::Refused {
        method,
        kind: kind.map(str::to_owned),
        message: message.to_owned(),
        hint: None,
    }
}

#[test]
fn a_holder_of_another_build_reads_as_a_stale_core() {
    assert!(refused(Method::TerminalRun, Some("unavailable"), STALE).stale_core());
    assert!(refused(Method::TerminalRun, Some("unavailable"), STALE_0_1_13).stale_core());
}

#[test]
fn other_refusals_are_not_a_stale_core() {
    for error in [
        refused(
            Method::TerminalRun,
            Some("unavailable"),
            "no holder: the holder disconnected",
        ),
        // Both words, but no holder: another refusal's text is not this one.
        refused(
            Method::TerminalRun,
            Some("unavailable"),
            "a core build differs from core build",
        ),
        refused(Method::TerminalRun, Some("spawn_failed"), STALE),
        refused(Method::TerminalRun, None, STALE),
        refused(Method::TerminalAttach, Some("unavailable"), STALE),
        Error::Lost,
    ] {
        assert!(!error.stale_core(), "{error:?}");
    }
}
