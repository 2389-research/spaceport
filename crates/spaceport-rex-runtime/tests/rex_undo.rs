// ABOUTME: End and undo a workspace through the runtime, against a private real Rex server.
// ABOUTME: Release the finished request first, as the app does, and hold for the whole offer.
#![cfg(any(target_os = "macos", target_os = "linux"))]
#![allow(clippy::unwrap_used, clippy::expect_used)]

#[allow(
    dead_code,
    reason = "2026-12-25: this suite never restarts the shared fixture"
)]
#[path = "../../test-support/rex.rs"]
mod rex;

use rex::RexFixture;
use spaceport_rex_client::{
    control::{Pin, create_session},
    device, local,
};
use spaceport_rex_runtime::operation::{Holding, Intent, Order, Undone, end};
use std::{
    sync::{Arc, mpsc},
    time::{Duration, Instant},
};

/// End one new workspace and let go of the request that asked for it.
fn held(fixture: &mut RexFixture) -> Holding {
    fixture.start();
    let owner = Arc::new(());
    let address = fixture.address();
    let pin = device::connect_pending(&address, Arc::downgrade(&owner))
        .unwrap()
        .pin;
    let stream = local::connect(&fixture.socket()).unwrap();
    let created = create_session(stream, &pin, Some("fixture"), None, || false).unwrap();
    let subject: Arc<str> = created.session_id.into();
    let intent = Intent::record_end(
        address,
        Arc::new(Pin::decode(&pin).unwrap()),
        subject.clone(),
        std::iter::once(subject.clone()),
    );
    let ended = end(&intent, &Arc::downgrade(&owner)).unwrap();
    assert_eq!(ended.subject, subject);
    ended.holding.expect("this build can hold a workspace")
}

#[test]
#[ignore = "requires SPACEPORT_REX_TEST_BINARY naming a disposable rex server"]
fn an_undo_after_the_request_is_released_brings_the_workspace_back() {
    let mut fixture = RexFixture::new();
    let holding = held(&mut fixture);
    let (send, orders) = mpsc::channel();
    send.send(Order::Undo).unwrap();
    assert_eq!(holding.follow(&orders), Undone::Back);
}

/// Takes the whole offer, because the connection's setup deadline is shorter.
#[test]
#[ignore = "requires SPACEPORT_REX_TEST_BINARY naming a disposable rex server"]
fn an_offer_stands_until_its_own_time_runs_out() {
    let mut fixture = RexFixture::new();
    let holding = held(&mut fixture);
    let (_send, orders) = mpsc::channel();
    let began = Instant::now();
    assert_eq!(holding.follow(&orders), Undone::Expired);
    assert!(began.elapsed() > Duration::from_secs(48), "{began:?}");
}

#[test]
#[ignore = "requires SPACEPORT_REX_TEST_BINARY naming a disposable rex server"]
fn a_stopped_server_ends_the_offer() {
    let mut fixture = RexFixture::new();
    let holding = held(&mut fixture);
    let (_send, orders) = mpsc::channel();
    fixture.stop();
    assert_eq!(holding.follow(&orders), Undone::Lost);
}
