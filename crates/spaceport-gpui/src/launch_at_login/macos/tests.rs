use super::*;

/// The system's own status decides what the row shows: a login item it holds
/// enabled, one waiting for the user's approval, and anything else as off. It
/// never reads as on without the system saying so.
#[::std::prelude::v1::test]
fn the_login_items_own_status_decides_the_row() {
    assert_eq!(state_of(ENABLED), State::On);
    assert_eq!(state_of(REQUIRES_APPROVAL), State::Disabled);
    // Not found and not registered, and any status a later system adds.
    for status in [0, 3, -1] {
        assert_eq!(state_of(status), State::Off, "{status}");
    }
}
