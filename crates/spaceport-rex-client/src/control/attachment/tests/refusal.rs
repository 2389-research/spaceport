// ABOUTME: Check which Rex answers leave a terminal attached after a resize.
// ABOUTME: A refusal replies on a live channel; a lost one does not.
use super::*;

#[test]
fn only_a_reply_that_turns_the_size_down_is_a_refusal() {
    assert_eq!(
        refusal(&crate::Error::Control(Error::Unsupported)),
        Some(Refusal::Unsupported)
    );
    assert_eq!(
        refusal(&crate::Error::Control(Error::Denied)),
        Some(Refusal::Denied)
    );
}

#[test]
fn a_lost_or_unreadable_channel_is_not_a_refusal() {
    assert_eq!(refusal(&crate::Error::Disconnected), None);
    assert_eq!(refusal(&crate::Error::Control(Error::Correlation)), None);
    assert_eq!(refusal(&crate::Error::Control(Error::Invalid)), None);
    // The server answered, but with no status this client reads as a refusal.
    assert_eq!(refusal(&crate::Error::Control(Error::Refused(500))), None);
    assert_eq!(refusal(&crate::Error::Control(Error::Moving)), None);
}
