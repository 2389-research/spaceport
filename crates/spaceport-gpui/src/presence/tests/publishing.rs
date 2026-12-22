//! What one publish writes, what a refresh renews, and what turning sharing
//! off takes back.
use super::*;

#[test]
fn publishing_writes_a_signed_record_poll_lists_with_its_counts_instance_and_tier() {
    let state = State::new();
    let mut publisher = state.publisher();
    let found = counted(2, 1, 1, 2);

    assert_eq!(publisher.tick(true, found, NOW).unwrap(), Action::Published);

    let record = state.one(NOW);
    let presence = record.presence();
    assert_eq!(presence.instance, state.instance());
    assert_eq!(presence.tier, Tier::Presence);
    assert_eq!(presence.counts, found);
    assert_eq!(presence.issued_at, NOW);
    assert_eq!(presence.expires_at, NOW + WINDOW_SECS);
    assert!(presence.expires_at - presence.issued_at <= MAX_LIFETIME_SECS);
    assert_eq!(presence.sequence, 1);
    assert!(record.signature_matches());
}

#[test]
fn refresh_keeps_the_record_fresh_before_its_window_lapses() {
    let state = State::new();
    let mut publisher = state.publisher();
    let found = counted(1, 0, 0, 1);

    assert_eq!(publisher.tick(true, found, NOW).unwrap(), Action::Published);
    assert_eq!(
        publisher.tick(true, found, NOW + REFRESH_SECS - 1).unwrap(),
        Action::Idle
    );
    assert_eq!(state.one(NOW + REFRESH_SECS - 1).presence().sequence, 1);

    assert_eq!(
        publisher.tick(true, found, NOW + REFRESH_SECS).unwrap(),
        Action::Refreshed
    );
    let refreshed = state.one(NOW + REFRESH_SECS);
    assert_eq!(refreshed.presence().sequence, 2);
    assert_eq!(refreshed.presence().issued_at, NOW + REFRESH_SECS);
    assert_eq!(
        refreshed.presence().expires_at,
        NOW + REFRESH_SECS + WINDOW_SECS
    );
    // Past the first record's window, the renewed one still stands.
    assert_eq!(state.one(NOW + WINDOW_SECS + 1).presence().sequence, 2);
}

#[test]
fn changed_counts_are_published_at_a_bounded_cadence() {
    let state = State::new();
    let mut publisher = state.publisher();
    let first = counted(1, 0, 0, 1);
    let second = counted(0, 1, 0, 1);

    assert_eq!(publisher.tick(true, first, NOW).unwrap(), Action::Published);
    assert_eq!(
        publisher.tick(true, second, NOW + CHANGE_SECS - 1).unwrap(),
        Action::Idle
    );
    assert_eq!(state.one(NOW + CHANGE_SECS - 1).presence().counts, first);

    assert_eq!(
        publisher.tick(true, second, NOW + CHANGE_SECS).unwrap(),
        Action::Refreshed
    );
    let record = state.one(NOW + CHANGE_SECS);
    assert_eq!(record.presence().counts, second);
    assert_eq!(record.presence().sequence, 2);
}

#[test]
fn a_clock_that_steps_back_reissues_the_claim_at_once() {
    let state = State::new();
    let mut publisher = state.publisher();
    let found = counted(1, 0, 0, 1);
    assert_eq!(publisher.tick(true, found, NOW).unwrap(), Action::Published);

    let rolled_back = NOW - 5;
    assert_eq!(
        publisher.tick(true, found, rolled_back).unwrap(),
        Action::Refreshed,
        "a clock behind the issued-at moment renews instead of idling"
    );
    let record = state.one(rolled_back);
    assert_eq!(record.presence().sequence, 2);
    assert_eq!(record.presence().issued_at, rolled_back);
    assert_eq!(record.presence().expires_at, rolled_back + WINDOW_SECS);
}

#[test]
fn withdrawing_removes_the_record_and_keeps_the_private_key() {
    let state = State::new();
    let mut publisher = state.publisher();
    let found = counted(1, 0, 0, 1);

    assert_eq!(publisher.tick(true, found, NOW).unwrap(), Action::Published);
    let instance = state.instance();
    assert!(state.record_path(instance).exists());

    assert_eq!(
        publisher.tick(false, found, NOW + 1).unwrap(),
        Action::Withdrawn
    );
    assert!(state.poll(NOW + 1).records().is_empty());
    assert!(!state.record_path(instance).exists());
    assert!(
        state.key.exists(),
        "the private key survives turning sharing off"
    );
    assert_eq!(publisher.tick(false, found, NOW + 2).unwrap(), Action::Idle);
}

#[test]
fn sharing_off_writes_nothing_at_all() {
    let state = State::new();
    let mut publisher = state.publisher();

    assert_eq!(
        publisher.tick(false, counted(1, 0, 0, 1), NOW).unwrap(),
        Action::Idle
    );
    assert!(!state.state.exists(), "no state directory is created");
    assert!(!state.share.exists(), "no share directory is created");
    assert!(!state.key.exists(), "no key file is created");
}

#[test]
fn a_record_past_its_window_is_left_expired_and_a_poll_never_refreshes_it() {
    let state = State::new();
    let mut publisher = state.publisher();
    assert_eq!(
        publisher.tick(true, counted(1, 0, 0, 1), NOW).unwrap(),
        Action::Published
    );
    let path = state.record_path(state.instance());
    let before = fs::read(&path).unwrap();

    let poll = state.poll(NOW + WINDOW_SECS);
    assert!(poll.records().is_empty());
    assert_eq!(poll.expired(), 1);
    assert_eq!(
        fs::read(&path).unwrap(),
        before,
        "an expired record is not rewritten by reading it"
    );
}

#[test]
fn a_lapsed_record_is_replaced_by_a_fresh_claim_not_extended() {
    let state = State::new();
    let mut publisher = state.publisher();
    let found = counted(1, 0, 0, 1);
    assert_eq!(publisher.tick(true, found, NOW).unwrap(), Action::Published);

    let lapse = NOW + WINDOW_SECS + 10;
    assert_eq!(
        publisher.tick(true, found, lapse).unwrap(),
        Action::Refreshed
    );
    let fresh = state.one(lapse);
    assert_eq!(fresh.presence().sequence, 2);
    assert_eq!(fresh.presence().issued_at, lapse);
    assert_eq!(fresh.presence().expires_at, lapse + WINDOW_SECS);
}

#[test]
fn a_second_launch_reuses_the_instance_and_advances_the_sequence() {
    let state = State::new();
    let found = counted(1, 0, 0, 1);
    {
        let mut first = state.publisher();
        assert_eq!(first.tick(true, found, NOW).unwrap(), Action::Published);
    }
    let instance = state.instance();
    let mut second = state.publisher();
    let later = NOW + WINDOW_SECS + 20;

    assert_eq!(second.tick(true, found, later).unwrap(), Action::Published);
    let record = state.one(later);
    assert_eq!(record.presence().instance, instance);
    assert_eq!(record.presence().sequence, 2);
}

#[test]
fn a_publish_failure_keeps_its_source_and_retries_once_the_directory_is_free() {
    let state = State::new();
    fs::create_dir_all(&state.state).unwrap();
    fs::write(&state.share, b"not a directory").unwrap();
    let mut publisher = state.publisher();
    let found = counted(1, 0, 0, 1);

    let error = publisher.tick(true, found, NOW).unwrap_err();
    assert!(matches!(
        error,
        Error::Record {
            action: "publish",
            ..
        }
    ));
    assert!(
        std::error::Error::source(&error).is_some(),
        "the directory failure keeps its source"
    );

    fs::remove_file(&state.share).unwrap();
    assert_eq!(
        publisher.tick(true, found, NOW + 1).unwrap(),
        Action::Published
    );
    assert_eq!(state.one(NOW + 1).presence().counts, found);
}

#[test]
fn a_stale_record_left_on_disk_is_not_refreshed_when_sharing_is_off() {
    let state = State::new();
    let found = counted(1, 0, 0, 1);
    {
        let mut before = state.publisher();
        assert_eq!(before.tick(true, found, NOW).unwrap(), Action::Published);
    }
    let path = state.record_path(state.instance());
    let bytes = fs::read(&path).unwrap();

    let mut relaunched = state.publisher();
    let past_window = NOW + WINDOW_SECS + 1;
    assert_eq!(
        relaunched.tick(false, found, past_window).unwrap(),
        Action::Idle
    );
    assert_eq!(fs::read(&path).unwrap(), bytes, "nothing rewrote it");
    let poll = state.poll(past_window);
    assert_eq!(poll.expired(), 1);
    assert!(poll.records().is_empty());
}
