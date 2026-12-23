// ABOUTME: Check that an unreadable stretch becomes a gap and never an event.
// ABOUTME: Tell a restart, a fresh instance, a reconnect and a clock moved back apart.
use super::*;
use crate::rex::attention::store;

/// A directory the test owns, so nothing here reads or writes a user's state.
fn directory() -> tempfile::TempDir {
    tempfile::tempdir().expect("a temporary directory")
}

/// One device whose block `block` reports a finished child at `at`.
fn finished(target: &str, block: &str, at: u64) -> Device {
    device(
        target,
        vec![agent(
            block,
            vec![report("tests", State::Done, at, "finished")],
        )],
    )
}

#[test]
fn a_restart_past_the_retention_window_marks_a_gap() {
    let mut inbox = Inbox::default();
    inbox.observe_instance(&blocked("lab", NOW), "instance-1", NOW);
    let to = NOW + RETENTION_SECONDS + 1;
    inbox.observe_instance(&blocked("lab", NOW), "instance-1", to);
    assert_eq!(
        inbox.gaps(),
        [Gap {
            target: "lab".into(),
            from: NOW,
            to,
        }]
    );
    // The same record is still one event, and the gap did not make it unread
    // a second time.
    assert_eq!(inbox.items().len(), 1);
    assert_eq!(inbox.unread(to), 1);
}

#[test]
fn a_same_instance_reconnect_inside_the_window_marks_no_gap() {
    let mut inbox = Inbox::default();
    inbox.observe_instance(&blocked("lab", NOW), "instance-1", NOW);
    inbox.observe_instance(&blocked("lab", NOW), "instance-1", NOW + 60);
    // Even rows that are all new are no gap on the same instance: the history
    // was still readable, nothing was lost.
    inbox.observe_instance(&finished("lab", "b", NOW + 120), "instance-1", NOW + 120);
    assert!(inbox.gaps().is_empty());
    assert_eq!(inbox.items().len(), 2);
}

#[test]
fn a_clock_moved_backwards_marks_no_gap_and_keeps_the_reading() {
    let mut inbox = Inbox::default();
    inbox.observe_instance(&blocked("lab", NOW), "instance-1", NOW);
    inbox.observe_instance(&blocked("lab", NOW), "instance-1", NOW - 1_000);
    assert!(inbox.gaps().is_empty());
    assert_eq!(inbox.readings()[0].at, NOW);
    // A later reading at the true time is still a normal reconnect.
    inbox.observe_instance(&blocked("lab", NOW), "instance-1", NOW + 60);
    assert!(inbox.gaps().is_empty());
    assert_eq!(inbox.readings()[0].at, NOW + 60);
}

#[test]
fn a_fresh_instance_whose_rows_are_all_new_marks_a_gap() {
    let mut inbox = Inbox::default();
    inbox.observe_instance(&blocked("lab", NOW), "instance-1", NOW);
    inbox.observe_instance(&finished("lab", "b", NOW + 60), "instance-2", NOW + 60);
    assert_eq!(
        inbox.gaps(),
        [Gap {
            target: "lab".into(),
            from: NOW,
            to: NOW + 60,
        }]
    );
    // The event from before the restart stays history, and the fresh row is a
    // new event beside it.
    assert_eq!(inbox.items().len(), 2);

    // A fresh instance that re-reads a row the inbox keeps is no gap: its
    // history is still readable.
    let mut kept = Inbox::default();
    kept.observe_instance(&blocked("lab", NOW), "instance-1", NOW);
    kept.observe_instance(&blocked("lab", NOW), "instance-2", NOW + 60);
    assert!(kept.gaps().is_empty());
}

#[test]
fn a_gap_is_never_an_event_and_never_counted_unread() {
    let mut inbox = Inbox::default();
    // A device whose only row is working keeps no event, but its reading is
    // recorded all the same.
    let working = device(
        "lab",
        vec![agent(
            "a",
            vec![report("build", State::Working, NOW, "running")],
        )],
    );
    inbox.observe_instance(&working, "instance-1", NOW);
    let to = NOW + RETENTION_SECONDS + 1;
    inbox.observe_instance(&working, "instance-1", to);
    assert_eq!(inbox.gaps().len(), 1);
    assert!(inbox.items().is_empty());
    assert_eq!(inbox.unread(to), 0);
    let listing = inbox.select(
        &Filter {
            unread: true,
            ..Filter::default()
        },
        to,
    );
    assert_eq!(listing.unread, 0);
    assert!(listing.items.is_empty());
    assert_eq!(listing.gaps.len(), 1);
}

#[test]
fn a_gap_and_the_reading_it_used_survive_a_save_and_read() {
    let mut inbox = Inbox::default();
    inbox.observe_instance(&blocked("lab", NOW), "instance-1", NOW);
    let to = NOW + RETENTION_SECONDS + 1;
    inbox.observe_instance(&blocked("lab", NOW), "instance-1", to);
    let dir = directory();
    let path = dir.path().join(store::FILE);
    spaceport_state_file::write(&path, &store::Saved::of(&inbox)).expect("the inbox is written");
    let read = store::read(&path).expect("the inbox is read").into_inbox();
    assert_eq!(read.gaps(), inbox.gaps());
    assert_eq!(read.readings(), inbox.readings());
    assert_eq!(read.unread(to), inbox.unread(to));
}

#[test]
fn an_older_v1_file_still_loads_with_no_gaps_or_readings() {
    let dir = directory();
    let path = dir.path().join(store::FILE);
    std::fs::write(&path, br#"{"schema":"rex.attention.v1","items":[]}"#)
        .expect("an older v1 file");
    let read = store::read(&path)
        .expect("the older file is read")
        .into_inbox();
    assert!(read.gaps().is_empty());
    assert!(read.readings().is_empty());
}

#[test]
fn a_listing_narrows_gaps_by_target_and_keeps_them_visible_as_unread() {
    let mut inbox = Inbox::default();
    inbox.observe_instance(&blocked("lab", NOW), "instance-1", NOW);
    inbox.observe_instance(&blocked("laptop", NOW), "instance-1", NOW);
    let to = NOW + RETENTION_SECONDS + 1;
    inbox.observe_instance(&blocked("lab", NOW), "instance-1", to);
    inbox.observe_instance(&blocked("laptop", NOW), "instance-1", to);
    // Newest first, and a target filter keeps only its own gaps.
    let unfiltered = inbox.select(
        &Filter {
            unread: true,
            ..Filter::default()
        },
        to,
    );
    assert_eq!(unfiltered.gaps.len(), 2);
    let narrowed = inbox.select(
        &Filter {
            target: Some("laptop".into()),
            ..Filter::default()
        },
        to,
    );
    assert_eq!(
        narrowed.gaps,
        [Gap {
            target: "laptop".into(),
            from: NOW,
            to,
        }]
    );
}

#[test]
fn a_gap_ends_with_its_retention_and_an_earlier_reading_prunes_nothing() {
    let mut inbox = Inbox::default();
    inbox.observe_instance(&blocked("lab", NOW), "instance-1", NOW);
    let to = NOW + RETENTION_SECONDS + 1;
    inbox.observe_instance(&blocked("lab", NOW), "instance-1", to);
    inbox.prune(to - 1_000);
    assert_eq!(inbox.gaps().len(), 1, "an earlier reading prunes nothing");
    inbox.prune(to + RETENTION_SECONDS + 1);
    assert!(inbox.gaps().is_empty());
}

#[test]
fn a_gap_no_reading_could_have_carried_is_refused() {
    let dir = directory();
    let path = dir.path().join(store::FILE);
    for broken in [
        // No target to name the device by.
        br#"{"schema":"rex.attention.v1","gaps":[{"target":"","from":1,"to":2}]}"#.as_slice(),
        // A span that runs backwards.
        br#"{"schema":"rex.attention.v1","gaps":[{"target":"lab","from":2,"to":1}]}"#.as_slice(),
        // A control character in the target.
        br#"{"schema":"rex.attention.v1","gaps":[{"target":"l\u001bab","from":1,"to":2}]}"#
            .as_slice(),
        // A bidi control in the target, which the write path strips.
        br#"{"schema":"rex.attention.v1","gaps":[{"target":"l\u202aab","from":1,"to":2}]}"#
            .as_slice(),
    ] {
        std::fs::write(&path, broken).expect("a hand-edited file");
        assert!(
            matches!(store::read(&path), Err(Error::Invalid)),
            "{broken:?}"
        );
    }
}
