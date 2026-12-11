//! The way out of the rail beside the entries: the header's panel button, and
//! only it. A rail that drew a close of its own would be a second button doing
//! what the header already does.

use super::{
    overlay::{attach_with, open, poll},
    timeline::conversation,
    *,
};
use gpui::{Modifiers, TestAppContext};
use spaceport_client::ConnectTarget;

#[gpui::test]
fn the_rail_draws_one_close_affordance(cx: &mut TestAppContext) {
    let (view, _peer, cx) = open(cx, ConnectTarget::Local);
    let program = Program::new();
    let _stream = attach_with(&view, &program, conversation(true), cx);
    assert!(cx.debug_bounds("chat-rail").is_some(), "the rail is open");
    assert!(
        cx.debug_bounds("chat-rail-close").is_none(),
        "the rail has no close of its own"
    );
    // The header's panel button is the one close affordance.
    let toggle = cx.debug_bounds("chat-rail-toggle").unwrap();
    cx.simulate_click(toggle.center(), Modifiers::default());
    poll(&view, &program, cx);
    assert!(cx.debug_bounds("chat-rail").is_none());
}
