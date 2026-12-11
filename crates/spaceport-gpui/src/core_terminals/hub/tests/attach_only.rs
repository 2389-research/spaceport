// ABOUTME: Keeps an explicit socket attach-only, so a probe never becomes a start.
// ABOUTME: Covers the join decision against decision D58.

use super::*;

/// Decision D58: `HC_SOCKET` or the config's `socket` may forward a core on
/// another machine, so a window joining one never starts a core behind it.
#[test]
fn an_explicit_socket_is_never_started() {
    assert_eq!(may_start(Start::IfMissing, false), Start::Join);
}

#[test]
fn a_session_may_start_a_core() {
    assert_eq!(may_start(Start::IfMissing, true), Start::IfMissing);
    assert_eq!(may_start(Start::Join, true), Start::Join);
}
