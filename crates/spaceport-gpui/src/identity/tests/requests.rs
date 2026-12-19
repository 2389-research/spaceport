// ABOUTME: Pins ID-04's generation: when it advances, and which late answers it discards.
// ABOUTME: Every case is the model alone: a request, what the window is on now, and the verdict.
use super::*;

use allocator::Owner;
use request::{Current, Generation, Requests};
use spaceport_endpoint::LOCAL;

/// The owner of the Core terminal at `address` on this machine's daemon.
fn pane(address: &str) -> Owner {
    owner::core(LOCAL, "w0", address).owner().clone()
}

#[test]
fn a_focus_change_advances_the_generation_and_a_redraw_does_not() {
    let (a, b) = (pane("t7"), pane("t8"));
    let mut requests = Requests::new();
    assert_eq!(requests.generation().get(), 0);

    let asked = requests
        .focus("boot", Some(&a))
        .expect("a focus change requests");
    assert_eq!(asked.generation.get(), 1);
    assert_eq!(asked.owner, a);
    assert_eq!(asked.boot_id, "boot");

    // A metadata-only redraw of the proven owner requests nothing and advances
    // nothing, so the corner keeps the mark it has.
    assert_eq!(requests.focus("boot", Some(&a)), None);
    assert_eq!(requests.generation(), asked.generation);

    // The owner changed: a new generation, and a request for the new one.
    let moved = requests
        .focus("boot", Some(&b))
        .expect("an owner change requests");
    assert_eq!(moved.generation.get(), 2);
    assert_eq!(moved.owner, b);
    assert_ne!(moved.generation, asked.generation);
}

#[test]
fn an_absent_corner_requests_nothing_and_advances_nothing() {
    let a = pane("t7");
    let mut requests = Requests::new();
    assert_eq!(requests.focus("boot", None), None);
    assert_eq!(requests.generation(), Generation::START);

    // A parked group, an unsupported view and a window on no eligible agent all
    // arrive here, and a focus that leaves one asks for no artwork either.
    let asked = requests
        .focus("boot", Some(&a))
        .expect("a focus change requests");
    assert_eq!(requests.focus("boot", None), None);
    assert_eq!(requests.generation(), asked.generation);
}

#[test]
fn an_answer_for_the_owner_the_window_is_on_is_kept() {
    let a = pane("t7");
    let mut requests = Requests::new();
    let asked = requests
        .focus("boot", Some(&a))
        .expect("a focus change requests");
    let now = Current {
        boot_id: Some("boot"),
        generation: requests.generation(),
        owner: Some(&a),
    };
    assert!(!asked.is_discarded(&now));
}

#[test]
fn an_answer_for_a_retired_generation_is_discarded() {
    let (a, b) = (pane("t7"), pane("t8"));
    let mut requests = Requests::new();
    let for_a = requests
        .focus("boot", Some(&a))
        .expect("a focus change requests");
    let for_b = requests
        .focus("boot", Some(&b))
        .expect("an owner change requests");
    let now = Current {
        boot_id: Some("boot"),
        generation: requests.generation(),
        owner: Some(&b),
    };
    assert!(for_a.is_discarded(&now));
    assert!(!for_b.is_discarded(&now));
}

#[test]
fn a_pointer_release_for_an_owner_the_window_left_is_discarded() {
    let a = pane("t7");
    let mut requests = Requests::new();
    let pressed = requests
        .focus("boot", Some(&a))
        .expect("a focus change requests");

    // The corner went to no owner before the pointer came up.
    assert_eq!(requests.focus("boot", None), None);
    let now = Current {
        boot_id: Some("boot"),
        generation: requests.generation(),
        owner: None,
    };
    assert!(pressed.is_discarded(&now));
}

#[test]
fn an_answer_from_a_lost_connection_is_discarded() {
    let a = pane("t7");
    let mut requests = Requests::new();
    let for_a = requests
        .focus("boot-1", Some(&a))
        .expect("a focus change requests");

    // Reconnecting to the same proven owner keeps the generation and requests
    // nothing, so the connection is what fences the lost connection's answers.
    assert_eq!(requests.focus("boot-2", Some(&a)), None);
    assert_eq!(requests.generation(), for_a.generation);

    let resumed = Current {
        boot_id: Some("boot-2"),
        generation: requests.generation(),
        owner: Some(&a),
    };
    assert!(for_a.is_discarded(&resumed));

    // A connection that reports no boot proves nothing, so its answers are
    // dropped as well.
    let unknown = Current {
        boot_id: None,
        generation: requests.generation(),
        owner: Some(&a),
    };
    assert!(for_a.is_discarded(&unknown));
}
