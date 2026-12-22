// ABOUTME: Check that the inbox reads back from its file, and refuses what it cannot use.
// ABOUTME: Keep a damaged, oversized or newer file from becoming events.
use super::*;
use crate::rex::attention::global::{REFRESH_SAVE_SECONDS, due};
use crate::rex::attention::store;
use std::io::Write as _;

/// A directory the test owns, so nothing here reads or writes a user's state.
fn directory() -> tempfile::TempDir {
    tempfile::tempdir().expect("a temporary directory")
}

#[test]
fn a_saved_inbox_reads_back_whole() {
    let mut inbox = Inbox::default();
    inbox.observe(&blocked("lab", NOW), NOW);
    let id = inbox.items()[0].id.clone();
    inbox.snooze(&id, 600, NOW);
    let dir = directory();
    let path = dir.path().join(store::FILE);
    spaceport_state_file::write(&path, &store::Saved::of(&inbox)).expect("the inbox is written");
    let read = store::read(&path).expect("the inbox is read").into_inbox();
    assert_eq!(read.items(), inbox.items());
}

#[test]
fn a_missing_file_starts_empty_and_a_damaged_one_is_refused() {
    let dir = directory();
    let path = dir.path().join(store::FILE);
    assert!(
        store::read(&path)
            .expect("no file yet")
            .into_inbox()
            .items()
            .is_empty()
    );
    std::fs::write(&path, b"{not json").expect("a damaged file");
    assert!(matches!(store::read(&path), Err(Error::Json(_))));
}

#[test]
fn another_schema_is_refused() {
    let dir = directory();
    let path = dir.path().join(store::FILE);
    std::fs::write(&path, br#"{"schema":"rex.attention.v2","items":[]}"#).expect("a newer file");
    assert!(matches!(store::read(&path), Err(Error::Invalid)));
}

#[test]
fn an_event_no_report_could_have_carried_is_refused() {
    let dir = directory();
    let path = dir.path().join(store::FILE);
    // A title with a terminal escape in it, and a state no agent reports.
    let escaped = br#"{"schema":"rex.attention.v1","items":[{"id":"a","target":"lab",
        "session_id":"s","block_id":"b","report_id":"r","state":"blocked",
        "title":"\u001b[31mred","first_seen":1,"last_seen":1}]}"#;
    std::fs::write(&path, escaped).expect("a hand-edited file");
    assert!(matches!(store::read(&path), Err(Error::Invalid)));
    let idle = br#"{"schema":"rex.attention.v1","items":[{"id":"a","target":"lab",
        "session_id":"s","block_id":"b","report_id":"r","state":"idle",
        "first_seen":1,"last_seen":1}]}"#;
    std::fs::write(&path, idle).expect("a hand-edited file");
    assert!(matches!(store::read(&path), Err(Error::Invalid)));
}

#[test]
fn a_file_past_its_bound_is_refused_whole() {
    let dir = directory();
    let path = dir.path().join(store::FILE);
    let mut file = std::fs::File::create(&path).expect("a file");
    file.write_all(&vec![b' '; store::MAX_FILE_BYTES as usize + 1])
        .expect("a file past its bound");
    assert!(matches!(store::read(&path), Err(Error::State(_))));
}

#[test]
fn two_windows_save_and_read_one_file() {
    let mut inbox = Inbox::default();
    inbox.observe(&blocked("lab", NOW), NOW);
    let dir = directory();
    let path = dir.path().join(store::FILE);
    spaceport_state_file::write(&path, &store::Saved::of(&inbox)).expect("the inbox is written");
    // The other window's write replaces the whole document, so a reader never
    // sees two versions of one event.
    spaceport_state_file::write(&path, &store::Saved::of(&inbox)).expect("the inbox is written");
    let read = store::read(&path).expect("the inbox is read").into_inbox();
    assert_eq!(read.items().len(), 1);
}

#[test]
fn a_new_event_is_saved_at_once_and_a_refresh_at_most_once_an_hour() {
    // An event just kept is worth a write whatever the last one was.
    assert!(due(1, 1, NOW, NOW));
    // Refreshing what is already kept waits an hour.
    assert!(!due(0, 1, NOW + 60, NOW));
    assert!(due(0, 1, NOW + REFRESH_SAVE_SECONDS, NOW));
    // An empty inbox is nothing to write.
    assert!(!due(0, 0, NOW + REFRESH_SAVE_SECONDS, NOW));
}

#[test]
fn a_forgotten_device_keeps_its_history_and_never_comes_back_unread() {
    let mut inbox = Inbox::default();
    inbox.observe(&blocked("lab", NOW), NOW);
    inbox.observe(&blocked("other", NOW), NOW);
    let lab = inbox
        .items()
        .iter()
        .find(|item| item.target == "lab")
        .expect("the lab event is kept")
        .id
        .clone();
    assert_eq!(inbox.unread(NOW), 2);
    assert!(inbox.acknowledge(&lab, NOW + 10));

    // The device leaves the fleet: every later reading holds only the other
    // one, which reports the same record it already did.
    assert_eq!(inbox.observe(&blocked("other", NOW), NOW + 20), 0);
    let history = inbox.select(
        &Filter {
            history: true,
            ..Filter::default()
        },
        NOW + 20,
    );
    assert!(
        history
            .items
            .iter()
            .any(|item| item.id == lab && item.acknowledged()),
        "the forgotten device's event stays in the history, settled"
    );
    assert_eq!(inbox.unread(NOW + 20), 1, "a settled event stays settled");

    // A later refresh of what the fleet still holds does not bring it back.
    assert_eq!(inbox.observe(&blocked("other", NOW), NOW + 30), 0);
    assert_eq!(inbox.unread(NOW + 30), 1);
    assert!(
        inbox.item(&lab).expect("the kept event").acknowledged(),
        "no refresh makes a forgotten device's settled event unread again"
    );

    // The history survives the file too, so a restart reads it the same way.
    let dir = directory();
    let path = dir.path().join(store::FILE);
    spaceport_state_file::write(&path, &store::Saved::of(&inbox)).expect("the inbox is written");
    let read = store::read(&path).expect("the inbox is read").into_inbox();
    assert_eq!(read.unread(NOW + 30), 1);
    assert!(read.item(&lab).expect("the kept event").acknowledged());
}
