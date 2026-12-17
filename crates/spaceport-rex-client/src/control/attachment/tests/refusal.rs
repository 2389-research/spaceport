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
    // A correlated reply is the host answering, whatever status it chose: the
    // channel is alive, so the size is all that failed and the pane stays. #1152
    // left this ending the pane because no name covers the status.
    assert_eq!(
        refusal(&crate::Error::Control(Error::Refused(500))),
        Some(Refusal::Denied)
    );
    assert_eq!(
        refusal(&crate::Error::Control(Error::Refused(422))),
        Some(Refusal::Denied)
    );
}

#[test]
fn a_lost_or_unreadable_channel_is_not_a_refusal() {
    assert_eq!(refusal(&crate::Error::Disconnected), None);
    assert_eq!(refusal(&crate::Error::Control(Error::Correlation)), None);
    assert_eq!(refusal(&crate::Error::Control(Error::Invalid)), None);
    // A view that no longer matches the server is not a refusal either: the
    // attachment reattaches rather than fitting a pane it can no longer see.
    assert_eq!(refusal(&crate::Error::Control(Error::Moving)), None);
}
