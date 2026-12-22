//! One state directory has one publisher: the lock, the sequence floor and the
//! record stay with the app that holds it.
use super::*;

#[test]
fn a_second_publisher_writes_nothing_while_the_first_holds_the_state_directory() {
    let state = State::new();
    let first_counts = counted(2, 0, 0, 2);
    let second_counts = counted(0, 3, 0, 3);
    let mut first = state.publisher();
    let mut second = state.publisher();

    assert_eq!(
        first.tick(true, first_counts, NOW).unwrap(),
        Action::Published
    );
    assert_eq!(
        second.tick(true, second_counts, NOW + 1).unwrap(),
        Action::Idle,
        "the lock keeps the second publisher out"
    );
    let record = state.one(NOW + 1);
    assert_eq!(record.presence().counts, first_counts);
    assert_eq!(record.presence().sequence, 1);
}

#[test]
fn a_non_owner_turning_sharing_off_leaves_the_owners_record_alone() {
    let state = State::new();
    let counts = counted(1, 0, 0, 1);
    let mut first = state.publisher();
    let mut second = state.publisher();
    assert_eq!(first.tick(true, counts, NOW).unwrap(), Action::Published);

    assert_eq!(
        second.tick(false, counts, NOW + 1).unwrap(),
        Action::Idle,
        "a publisher that never owned the directory withdraws nothing"
    );
    assert_eq!(state.one(NOW + 1).presence().counts, counts);
}

#[test]
fn a_second_publisher_takes_over_when_the_first_quits_and_keeps_the_sequence() {
    let state = State::new();
    let instance = state.instance();
    let first_counts = counted(1, 0, 0, 1);
    let second_counts = counted(2, 1, 0, 3);
    let mut first = state.publisher();
    let mut second = state.publisher();
    assert_eq!(
        first.tick(true, first_counts, NOW).unwrap(),
        Action::Published
    );
    assert_eq!(
        second.tick(true, second_counts, NOW + 1).unwrap(),
        Action::Idle
    );

    assert_eq!(first.withdraw().unwrap(), Action::Withdrawn);
    assert!(state.poll(NOW + 2).records().is_empty());

    assert_eq!(
        second.tick(true, second_counts, NOW + 2).unwrap(),
        Action::Published
    );
    let record = state.one(NOW + 2);
    assert_eq!(record.presence().instance, instance);
    assert_eq!(record.presence().counts, second_counts);
    assert_eq!(record.presence().sequence, 2);
}

#[test]
fn a_publisher_that_regains_the_lock_reads_the_sequence_the_other_one_persisted() {
    let state = State::new();
    let counts = counted(1, 0, 0, 1);
    let mut first = state.publisher();
    let mut second = state.publisher();

    assert_eq!(first.tick(true, counts, NOW).unwrap(), Action::Published);
    assert_eq!(first.withdraw().unwrap(), Action::Withdrawn);
    assert_eq!(
        second.tick(true, counts, NOW + 1).unwrap(),
        Action::Published
    );
    assert_eq!(state.one(NOW + 1).presence().sequence, 2);
    assert_eq!(second.withdraw().unwrap(), Action::Withdrawn);

    assert_eq!(
        first.tick(true, counts, NOW + 2).unwrap(),
        Action::Published
    );
    assert_eq!(
        state.one(NOW + 2).presence().sequence,
        3,
        "the returned publisher re-reads the floor under the lock, never its cached sequence"
    );
}

#[cfg(unix)]
#[test]
fn the_lock_file_is_private_and_holds_no_bytes() {
    let state = State::new();
    let mut publisher = state.publisher();
    assert_eq!(
        publisher.tick(true, counted(1, 0, 0, 1), NOW).unwrap(),
        Action::Published
    );

    let lock = state.lock_path();
    assert_eq!(mode(&lock), 0o600);
    assert_eq!(fs::read(&lock).unwrap(), b"");
}

#[cfg(unix)]
#[test]
fn an_existing_loose_lock_file_is_narrowed_to_private() {
    let state = State::new();
    fs::create_dir_all(&state.state).unwrap();
    fs::write(state.lock_path(), b"").unwrap();
    {
        use std::os::unix::fs::PermissionsExt as _;
        fs::set_permissions(state.lock_path(), fs::Permissions::from_mode(0o644)).unwrap();
    }

    let mut publisher = state.publisher();
    assert_eq!(
        publisher.tick(true, counted(1, 0, 0, 1), NOW).unwrap(),
        Action::Published
    );
    assert_eq!(mode(&state.lock_path()), 0o600);
}

#[test]
fn a_crashed_writes_staged_file_is_swept_when_the_key_state_loads() {
    let state = State::new();
    fs::create_dir_all(&state.state).unwrap();
    let leftover = state.state.join(".presence-key-leftover");
    fs::write(&leftover, b"stale key copy").unwrap();

    let mut publisher = state.publisher();
    assert_eq!(
        publisher.tick(true, counted(1, 0, 0, 1), NOW).unwrap(),
        Action::Published
    );
    assert!(!leftover.exists(), "the staged leftover is removed");
    assert!(state.key.exists(), "the key file itself stays");
}

#[cfg(unix)]
#[test]
fn a_link_is_not_a_lock_file() {
    let state = State::new();
    fs::create_dir_all(&state.state).unwrap();
    let target = state.state.join("real-file");
    fs::write(&target, b"other").unwrap();
    std::os::unix::fs::symlink(&target, state.lock_path()).unwrap();

    assert!(matches!(
        state.publisher().tick(true, counted(1, 0, 0, 1), NOW),
        Err(Error::NotFile { .. })
    ));
    assert_eq!(
        fs::read(&target).unwrap(),
        b"other",
        "nothing was written through the link"
    );
    assert!(!state.share.exists(), "no record was published");
}

#[test]
fn dropping_the_owner_releases_the_lock_while_a_copy_of_the_descriptor_is_open() {
    use super::super::owner::Owner;

    let state = State::new();
    let lock_path = state.lock_path();
    let owner = Owner::acquire(&lock_path).unwrap().unwrap();
    // A duplicate of the open file description, as a child forked by another
    // thread while the lock was open would hold. `flock` follows the
    // description, so closing this side's descriptor alone leaves the lock
    // held until the copy goes too; the owner's drop must unlock it outright.
    let copy = owner._lock.try_clone().unwrap();
    drop(owner);

    assert!(
        Owner::acquire(&lock_path).unwrap().is_some(),
        "the lock is free as soon as the owner drops, whatever holds a copy"
    );
    drop(copy);
}
