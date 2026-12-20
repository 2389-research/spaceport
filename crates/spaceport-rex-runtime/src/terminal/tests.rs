// ABOUTME: Check a terminal attachment opens only under the generation the device holds.
// ABOUTME: Keep a stale generation, a wrong role or block and a dead ticket from dialling.
#![allow(
    clippy::unwrap_used,
    reason = "2026-12-19: fixture setup and assertions must fail on unexpected errors"
)]
use super::*;
use crate::{device::DeviceKey, recovery::Disposition, subscription::open};
use spaceport_control_protocol::protocol::rex::Failure;
use std::{
    sync::{Arc, mpsc},
    time::{Duration, Instant},
};

/// A target nothing listens on: an attachment that dialled it would fail with a
/// stream error, so the guard's own refusals cannot be mistaken for a dial.
const UNREACHABLE: &str = "unix:///nonexistent/rex/server.sock";

fn lab() -> DeviceKey {
    DeviceKey::new("local://")
}

fn pin() -> Arc<Pin> {
    let bytes = serde_json::to_vec(&serde_json::json!({
        "account":"fixture", "endpoint":"unix:///run/user/501/rex/server.sock", "rex_version":"1.0.1",
        "api_revision":31, "host_id":"host", "instance_id":"instance",
        "principal":{"kind":"peer","transport":"unix","uid":501,"gid":20}
    }))
    .unwrap();
    Arc::new(Pin::decode(&bytes).unwrap())
}

fn key() -> SessionKey {
    ("s".into(), "b".into())
}

fn block() -> TerminalId {
    TerminalId::new("b").unwrap()
}

/// One attachment for `epoch` and the unreachable target, with no guard yet.
fn attachment(epoch: Epoch, cancel: Weak<()>) -> Attachment {
    Attachment::new(UNREACHABLE.into(), pin(), key(), "w1".into(), epoch, cancel)
}

/// A device record holding `epoch` as its current generation.
fn holding(epoch: Epoch) -> Session {
    let mut session = Session::new(lab());
    session.connect(epoch);
    session
}

/// The refusal `Attachment::open` answers with; an opened stream fails the test.
fn refused(attachment: &Attachment, session: &Session, id: &TerminalId, role: Role) -> Error {
    match attachment.open(session, id, role) {
        Ok(_) => panic!("an attachment opened a stream it should have refused"),
        Err(error) => error,
    }
}

#[test]
fn a_stale_generation_is_refused_before_anything_is_dialled() {
    let (epoch, _publish, _feed) = open::<u32, ()>(lab());
    let (other, _publish, _feed) = open::<u32, ()>(lab());
    let owner = Arc::new(());
    let attachment = attachment(epoch.clone(), Arc::downgrade(&owner));
    let session = holding(other.clone());
    let error = refused(&attachment, &session, &block(), Role::Active);
    assert!(
        matches!(
            error,
            Error::Stale { expected, current }
                if expected == epoch && current.as_ref() == Some(&other)
        ),
        "a replaced generation is refused as stale"
    );
    assert!(
        attachment.guard.get().is_none(),
        "a stale generation dialled nothing"
    );
}

#[test]
fn an_ended_session_refuses_the_attachment_it_was_opened_for() {
    let (epoch, _publish, _feed) = open::<u32, ()>(lab());
    let mut session = holding(epoch.clone());
    session.verified();
    assert_eq!(session.ended(Failure::StaleRoster), Disposition::Retry);
    let owner = Arc::new(());
    let attachment = attachment(epoch.clone(), Arc::downgrade(&owner));
    let error = refused(&attachment, &session, &block(), Role::Active);
    assert!(
        matches!(error, Error::Stale { expected, current: None } if expected == epoch),
        "a session with no generation is refused as stale"
    );
    assert!(
        attachment.guard.get().is_none(),
        "an ended session dialled nothing"
    );
}

#[test]
fn a_live_generation_reaches_the_dial() {
    let (epoch, _publish, _feed) = open::<u32, ()>(lab());
    let session = holding(epoch.clone());
    let owner = Arc::new(());
    let attachment = attachment(epoch, Arc::downgrade(&owner));
    let error = refused(&attachment, &session, &block(), Role::Active);
    // The generation guard let the attachment through: what refused it is the
    // unreachable target the dial tried.
    assert!(
        matches!(error, Error::Client(_)),
        "the current generation reached the dial"
    );
    assert!(attachment.guard.get().is_none());
}

#[test]
fn a_wrong_role_or_block_is_refused_as_an_identity_error() {
    let (epoch, _publish, _feed) = open::<u32, ()>(lab());
    let session = holding(epoch.clone());
    let owner = Arc::new(());
    let attachment = attachment(epoch, Arc::downgrade(&owner));
    let other = TerminalId::new("c").unwrap();
    for (id, role) in [(&block(), Role::Observer), (&other, Role::Active)] {
        let error = refused(&attachment, &session, id, role);
        assert!(
            matches!(error, Error::Client(spaceport_rex_client::Error::Identity)),
            "a wrong role or block is the identity refusal"
        );
    }
    assert!(
        attachment.guard.get().is_none(),
        "a wrong role or block dialled nothing"
    );
}

#[test]
fn a_cancelled_ticket_writes_nothing() {
    let (epoch, _publish, _feed) = open::<u32, ()>(lab());
    let session = holding(epoch.clone());
    let owner = Arc::new(());
    let attachment = attachment(epoch, Arc::downgrade(&owner));
    drop(owner);
    let error = refused(&attachment, &session, &block(), Role::Active);
    assert!(
        matches!(
            error,
            Error::Client(spaceport_rex_client::Error::Disconnected)
        ),
        "a dead ticket refuses before the target is read"
    );
    assert!(attachment.guard.get().is_none());
}

#[test]
fn dropping_an_attachment_drops_the_guard_it_holds() {
    struct Streams(mpsc::Sender<()>);
    impl Drop for Streams {
        fn drop(&mut self) {
            let _ = self.0.send(());
        }
    }

    let (dropped, wait_for_drop) = mpsc::channel();
    let owner = Arc::new(());
    let guard = ssh::Guard::own(
        Streams(dropped),
        Arc::downgrade(&owner),
        Instant::now() + Duration::from_secs(16),
    )
    .unwrap();
    let (epoch, _publish, _feed) = open::<u32, ()>(lab());
    let attachment = attachment(epoch, Arc::downgrade(&owner));
    // Opening a real stream needs a live server; the guard is placed directly.
    assert!(attachment.guard.set(guard).is_ok());
    assert!(
        wait_for_drop.try_recv().is_err(),
        "the guard still holds its streams"
    );
    drop(attachment);
    assert!(
        wait_for_drop.recv_timeout(Duration::from_secs(5)).is_ok(),
        "the guard dropped its streams with the attachment"
    );
}
