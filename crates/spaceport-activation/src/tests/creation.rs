// ABOUTME: Checks the destination returned by a workspace creation receipt.
// ABOUTME: Keeps input fenced until the new workspace has focus.
use super::{snapshot, surface};
use crate::{Fence, OwnedNavigationTarget, SurfaceActivation, Transition};

#[test]
fn creation_waits_for_the_workspace_named_in_the_receipt() {
    let mut fence = Fence::for_test(
        SurfaceActivation {
            request: "barrier".into(),
            boot: "boot-v1".into(),
            focus: None,
            active: true,
        },
        None,
    );
    fence.transition(Transition::Created(OwnedNavigationTarget::Workspace(
        "w2".into(),
    )));
    let ack = super::acknowledgement(true, 7);
    fence.transition(Transition::Response {
        request: "barrier",
        result: Some(&ack),
    });
    let mut current = snapshot();
    assert!(!fence.ready(&current, &surface(7)));
    current.focused_workspace_id = Some("w2".into());
    assert!(fence.ready(&current, &surface(7)));
}
