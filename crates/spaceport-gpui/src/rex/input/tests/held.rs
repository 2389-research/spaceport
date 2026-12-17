// ABOUTME: Check the sidebar's word for a pane that holds typing back.
// ABOUTME: Report the wait ahead of the live stream it has a frame for.
use super::*;

#[::std::prelude::v1::test]
fn the_sidebar_names_held_typing_apart_from_a_live_stream() {
    assert_eq!(input_message(true, true), fl!("sidebar-rex-input-held"));
    assert_eq!(input_message(false, true), fl!("sidebar-rex-input-live"));
    assert_eq!(input_message(false, false), fl!("sidebar-rex-input-start"));
}
