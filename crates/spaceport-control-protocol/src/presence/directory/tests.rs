//! Two instances sharing one local directory: what a poll of it finds, and
//! every file it refuses to read as a record.
use super::*;
use crate::presence::{
    Counts, KnownInstances, MAX_CLOCK_SKEW_SECS, MAX_LIFETIME_SECS, Presence, SigningKey, Tier,
    VERSION,
};

/// The moment the fixtures are issued and the window they claim.
const NOW: u64 = 1_700_000_000;
const WINDOW: u64 = 90;

fn failed(what: &str, error: impl std::fmt::Display) -> ! {
    panic!("{what}: {error}")
}

fn signing() -> SigningKey {
    SigningKey::generate().unwrap_or_else(|error| failed("this machine made no key", error))
}

/// A directory in a temporary path, which is where a test's two instances meet.
fn directory() -> (tempfile::TempDir, RecordDirectory) {
    let temp = tempfile::tempdir().unwrap_or_else(|error| failed("no temp directory", error));
    let directory = RecordDirectory::in_directory(temp.path().join("share"));
    (temp, directory)
}

fn counts(working: u32, blocked: u32, sessions: u32) -> Counts {
    Counts {
        working,
        blocked,
        sessions,
        ..Counts::default()
    }
}

fn record(key: &SigningKey, sequence: u64, counts: Counts) -> PresenceRecord {
    let presence = Presence {
        instance: key.instance(),
        tier: Tier::Presence,
        counts,
        issued_at: NOW,
        expires_at: NOW + WINDOW,
        sequence,
    };
    PresenceRecord::sign(presence, key).unwrap_or_else(|error| failed("a record signed", error))
}

/// The same claim, standing until `expires_at` rather than the fixture's
/// window: one instance's record can lapse while a peer's still stands.
fn record_until(key: &SigningKey, counts: Counts, expires_at: u64) -> PresenceRecord {
    let mut presence = *record(key, 1, counts).presence();
    presence.expires_at = expires_at;
    PresenceRecord::sign(presence, key).unwrap_or_else(|error| failed("a record signed", error))
}

/// The file one instance's record is read from, named as a publish names it.
fn entry(directory: &RecordDirectory, instance: InstanceKey) -> PathBuf {
    directory.root().join(format!("{instance}{SUFFIX}"))
}

fn write(path: PathBuf, bytes: impl AsRef<[u8]>) {
    fs::write(path, bytes).unwrap_or_else(|error| failed("a file written", error));
}

fn publish(directory: &RecordDirectory, record: &PresenceRecord) {
    if let Err(error) = directory.publish(record) {
        failed("a record published", error);
    }
}

fn poll(directory: &dyn Directory) -> Poll {
    poll_at(directory, NOW)
}

/// A poll taken at `now`, which the fixtures set rather than the clock.
fn poll_at(directory: &dyn Directory, now: u64) -> Poll {
    match directory.poll(now) {
        Ok(poll) => poll,
        Err(error) => failed("a poll read the directory", error),
    }
}

/// Every record a poll found, as the instance each names and the counts it
/// claims: the whole of what a peer surface may show.
fn seen(poll: &Poll) -> Vec<(InstanceKey, Counts)> {
    let rows: Vec<(InstanceKey, Counts)> = poll
        .records()
        .iter()
        .map(|record| (record.presence().instance, record.presence().counts))
        .collect();
    sorted(rows)
}

/// Rows in the order a poll lists them, which is the instances' own order.
fn sorted(mut rows: Vec<(InstanceKey, Counts)>) -> Vec<(InstanceKey, Counts)> {
    rows.sort_by_key(|(instance, _)| *instance);
    rows
}

#[test]
fn two_instances_in_one_directory_list_each_other_by_counts_alone() {
    let (_temp, directory) = directory();
    let one = signing();
    let two = signing();
    let left = counts(2, 1, 2);
    let right = counts(1, 0, 1);
    publish(&directory, &record(&one, 1, left));
    publish(&directory, &record(&two, 1, right));

    let poll = poll(&directory);
    assert_eq!(
        seen(&poll),
        sorted(vec![(one.instance(), left), (two.instance(), right)])
    );
    assert_eq!(poll.unreadable(), 0);
    assert_eq!(poll.skipped(), 0);
    for record in poll.records() {
        // Presence alone: a peer's counts, and no wider tier's field.
        assert_eq!(record.presence().tier, Tier::Presence);
    }
}

#[test]
fn a_polled_record_still_needs_the_caller_to_accept_its_key() {
    let (_temp, directory) = directory();
    let stranger = signing();
    publish(&directory, &record(&stranger, 1, counts(1, 0, 1)));

    let poll = poll(&directory);
    let record = poll
        .records()
        .first()
        .unwrap_or_else(|| failed("the stranger's record is polled", "nothing"));
    // Reading is not believing: the file is one record, and the key in it is
    // still a key nothing here accepted.
    assert!(matches!(
        record.open(&mut KnownInstances::new(), NOW),
        Err(crate::presence::Error::UnknownInstance { instance })
            if instance == stranger.instance()
    ));
}

#[test]
fn withdrawing_leaves_no_row_in_the_next_poll() {
    let (_temp, directory) = directory();
    let one = signing();
    let two = signing();
    publish(&directory, &record(&one, 1, counts(1, 0, 1)));
    publish(&directory, &record(&two, 1, counts(2, 0, 2)));
    assert_eq!(poll(&directory).records().len(), 2);

    // The switch turned off: this instance takes its own record back, and one
    // poll later it is gone from the directory.
    if let Err(error) = directory.withdraw(one.instance()) {
        failed("a record withdrawn", error);
    }
    let poll = poll(&directory);
    assert_eq!(seen(&poll), vec![(two.instance(), counts(2, 0, 2))]);
    // Withdrawing again is the state asked for, not a failure.
    assert!(directory.withdraw(one.instance()).is_ok());
}

#[test]
fn a_record_whose_signature_fails_never_reaches_a_poll() {
    let (_temp, directory) = directory();
    let one = signing();
    let two = signing();
    publish(&directory, &record(&one, 1, counts(1, 0, 1)));
    publish(&directory, &record(&two, 1, counts(2, 0, 2)));

    // One byte of the signature changed: the record still reads, and no longer
    // matches its own bytes.
    let path = entry(&directory, one.instance());
    let mut bytes = fs::read(&path).unwrap_or_else(|error| failed("a record read", error));
    let last = bytes.len().saturating_sub(1);
    bytes[last] ^= 0xFF;
    write(path, bytes);

    let poll = poll(&directory);
    assert_eq!(seen(&poll), vec![(two.instance(), counts(2, 0, 2))]);
    assert_eq!(poll.unreadable(), 1);
}

#[test]
fn a_file_that_is_not_a_record_is_counted_and_the_rest_still_listed() {
    let (_temp, directory) = directory();
    let one = signing();
    publish(&directory, &record(&one, 1, counts(1, 0, 1)));
    let truncated = record(&signing(), 1, counts(3, 0, 3));
    write(
        entry(&directory, truncated.presence().instance),
        &truncated.to_bytes()[..8],
    );
    // A version this build does not read: the first byte is the version.
    let mut future = truncated.to_bytes();
    future[0] = VERSION.wrapping_add(1);
    write(
        directory
            .root()
            .join(format!("{}.presence", "0".repeat(64))),
        future,
    );
    // Files that are not records at all: a publish in flight is skipped, and a
    // name without the suffix is no entry of this directory.
    write(directory.root().join(".staging.presence"), b"half");
    write(directory.root().join("notes.txt"), b"not a record");

    let poll = poll(&directory);
    assert_eq!(seen(&poll), vec![(one.instance(), counts(1, 0, 1))]);
    assert_eq!(poll.unreadable(), 2);
}

#[test]
fn a_publish_replaces_what_the_instance_left_before() {
    let (_temp, directory) = directory();
    let one = signing();
    publish(&directory, &record(&one, 1, counts(1, 0, 1)));
    publish(&directory, &record(&one, 2, counts(4, 2, 5)));

    let poll = poll(&directory);
    assert_eq!(seen(&poll), vec![(one.instance(), counts(4, 2, 5))]);
    assert_eq!(
        poll.records()
            .first()
            .map(|record| record.presence().sequence),
        Some(2)
    );
}

#[test]
fn two_files_naming_one_instance_leave_the_newest_sequence_standing() {
    let (_temp, directory) = directory();
    let one = signing();
    let older = record(&one, 1, counts(1, 0, 1));
    let newer = record(&one, 2, counts(2, 0, 2));
    fs::create_dir_all(directory.root())
        .unwrap_or_else(|error| failed("the directory made", error));
    write(
        directory
            .root()
            .join(format!("{}a.presence", "1".repeat(63))),
        older.to_bytes(),
    );
    write(
        directory
            .root()
            .join(format!("{}a.presence", "2".repeat(63))),
        newer.to_bytes(),
    );

    let poll = poll(&directory);
    assert_eq!(seen(&poll), vec![(one.instance(), counts(2, 0, 2))]);
    assert_eq!(poll.unreadable(), 0);
}

#[test]
fn a_directory_nothing_published_to_holds_no_peers() {
    let (_temp, directory) = directory();
    // Neither the directory nor a poll of it exists yet: neither is a failure.
    let empty = poll(&directory);
    assert!(empty.records().is_empty());
    assert_eq!(empty.unreadable(), 0);
    publish(&directory, &record(&signing(), 1, counts(1, 0, 1)));
    assert_eq!(poll(&directory).records().len(), 1);
}

#[test]
fn a_directory_past_the_limit_is_read_up_to_it_and_the_rest_counted() {
    let (_temp, directory) = directory();
    publish(&directory, &record(&signing(), 1, counts(1, 0, 1)));
    for index in 0..MAX_RECORDS {
        write(
            directory.root().join(format!("{index:064x}.presence")),
            b"not a record",
        );
    }

    let poll = poll(&directory);
    assert_eq!(poll.skipped(), 1);
    assert_eq!(poll.records().len() + poll.unreadable(), MAX_RECORDS);
}

#[test]
fn a_record_whose_window_has_passed_is_counted_and_left_out() {
    let (_temp, directory) = directory();
    let one = signing();
    let two = signing();
    publish(&directory, &record(&one, 1, counts(1, 0, 1)));
    publish(
        &directory,
        &record_until(&two, counts(2, 0, 2), NOW + MAX_LIFETIME_SECS),
    );

    // A second before the first window closes, both claims stand.
    assert_eq!(poll_at(&directory, NOW + WINDOW - 1).records().len(), 2);
    // At that second silence is revocation: the lapsed claim is counted, never
    // listed, and the record beside it still stands.
    let poll = poll_at(&directory, NOW + WINDOW);
    assert_eq!(seen(&poll), vec![(two.instance(), counts(2, 0, 2))]);
    assert_eq!(poll.expired(), 1);
    assert_eq!(poll.unreadable(), 0);
}

/// A file that leaves between listing the directory and opening it fails to
/// open with `NotFound`: it is gone, not unreadable. A dangling link is that
/// race made deterministic.
#[cfg(unix)]
#[test]
fn a_record_that_leaves_between_listing_and_opening_is_gone_not_unreadable() {
    let (_temp, directory) = directory();
    let one = signing();
    publish(&directory, &record(&one, 1, counts(1, 0, 1)));
    std::os::unix::fs::symlink(
        directory.root().join("gone"),
        directory
            .root()
            .join(format!("{}.presence", "f".repeat(64))),
    )
    .unwrap_or_else(|error| failed("a dangling entry", error));

    let poll = poll(&directory);
    assert_eq!(seen(&poll), vec![(one.instance(), counts(1, 0, 1))]);
    assert_eq!(poll.unreadable(), 0);
    assert_eq!(poll.expired(), 0);
}

#[test]
fn a_peer_failure_names_the_action_and_the_peer_addr() {
    let error = Error::Peer {
        action: "poll",
        peer: "8a1b2c".to_owned(),
        source: Box::new(io::Error::other("connection lost")),
    };
    assert_eq!(
        error.to_string(),
        "Could not poll peer 8a1b2c: connection lost"
    );
}

#[test]
fn records_with_excessive_lifetime_or_future_issued_at_are_unreadable() {
    let (_temp, directory) = directory();
    let valid = signing();
    let max_expiry = signing();
    let empty_window = signing();
    let future = signing();
    publish(&directory, &record(&valid, 1, counts(1, 0, 1)));
    publish(
        &directory,
        &record_until(&max_expiry, counts(2, 0, 2), u64::MAX),
    );
    publish(
        &directory,
        &record_until(&empty_window, counts(2, 0, 2), NOW),
    );
    let future_issued = NOW + MAX_CLOCK_SKEW_SECS + 1;
    let future_presence = Presence {
        instance: future.instance(),
        tier: Tier::Presence,
        counts: counts(3, 0, 3),
        issued_at: future_issued,
        expires_at: future_issued + WINDOW,
        sequence: 1,
    };
    let future_record = PresenceRecord::sign(future_presence, &future)
        .unwrap_or_else(|error| failed("a future record signed", error));
    publish(&directory, &future_record);

    let poll = poll(&directory);
    assert_eq!(seen(&poll), vec![(valid.instance(), counts(1, 0, 1))]);
    assert_eq!(poll.unreadable(), 3);
    assert_eq!(poll.expired(), 0);
}
