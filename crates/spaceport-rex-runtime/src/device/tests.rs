// ABOUTME: Check that a device is its saved target and nothing else.
// ABOUTME: Keep labels out of the key routing uses.
use super::*;

#[test]
fn a_key_is_the_saved_target_verbatim() {
    assert_eq!(DeviceKey::new("local://"), DeviceKey::new("local://"));
    // A label is not an address, and two devices may share one.
    assert_ne!(DeviceKey::new("Lab"), DeviceKey::new("local://"));
}
