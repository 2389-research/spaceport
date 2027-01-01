//! Offline fixtures for the presence record: two instances that carry a
//! record each way, and every refusal this build gives one.
use super::*;

/// The moment the fixtures are issued and the window they claim.
const NOW: u64 = 1_700_000_000;
const WINDOW: u64 = 90;

fn signing() -> SigningKey {
    match SigningKey::generate() {
        Ok(key) => key,
        Err(error) => panic!("this machine's cryptography generated no key: {error}"),
    }
}

fn counts() -> Counts {
    Counts {
        working: 2,
        blocked: 1,
        done: 3,
        idle: 4,
        unknown: 5,
        sessions: 6,
    }
}

fn claim(key: &SigningKey, sequence: u64) -> Presence {
    Presence {
        instance: key.instance(),
        tier: Tier::Presence,
        counts: counts(),
        issued_at: NOW,
        expires_at: NOW + WINDOW,
        sequence,
    }
}

fn signed(key: &SigningKey, presence: Presence) -> PresenceRecord {
    match PresenceRecord::sign(presence, key) {
        Ok(record) => record,
        Err(error) => panic!("signing a record failed: {error}"),
    }
}

fn record(key: &SigningKey, sequence: u64) -> PresenceRecord {
    signed(key, claim(key, sequence))
}

fn read(bytes: &[u8]) -> PresenceRecord {
    match PresenceRecord::from_bytes(bytes) {
        Ok(read) => read,
        Err(error) => panic!("a record was not read at its bytes: {error}"),
    }
}

fn accepting(key: &SigningKey) -> KnownInstances {
    let mut known = KnownInstances::new();
    known.remember(key.instance());
    known
}

fn opened(record: &PresenceRecord, known: &mut KnownInstances, now: u64) -> Presence {
    match record.open(known, now) {
        Ok(presence) => *presence,
        Err(error) => panic!("a signed record was refused: {error}"),
    }
}

fn refused(record: &PresenceRecord, known: &mut KnownInstances, now: u64) -> Error {
    match record.open(known, now) {
        Ok(presence) => panic!("a record was believed: {presence:?}"),
        Err(error) => error,
    }
}

fn body_of(bytes: &[u8; MAX_BYTES]) -> [u8; BODY_BYTES] {
    let mut body = [0; BODY_BYTES];
    body.copy_from_slice(&bytes[..BODY_BYTES]);
    body
}

#[test]
fn one_claim_encodes_to_the_same_bytes_every_time() {
    let key = signing();
    let first = record(&key, 1);
    let second = record(&key, 1);

    assert_eq!(first.to_bytes(), second.to_bytes());
    assert_eq!(first.to_bytes().len(), MAX_BYTES);

    let reread = read(&first.to_bytes());
    assert_eq!(reread.presence(), &claim(&key, 1));
    assert_eq!(reread.to_bytes(), first.to_bytes());
}

#[test]
fn the_bytes_carry_the_version_the_tier_the_counts_and_the_times() {
    let key = signing();
    let bytes = record(&key, 7).to_bytes();
    let body = body_of(&bytes);

    assert_eq!(bytes[VERSION_AT], VERSION);
    assert_eq!(bytes[TIER_AT], Tier::Presence.byte());
    assert_eq!(read_u32(&body, COUNTS_AT), 2);
    assert_eq!(read_u32(&body, COUNTS_AT + 4), 1);
    assert_eq!(read_u32(&body, COUNTS_AT + 8), 3);
    assert_eq!(read_u32(&body, COUNTS_AT + 12), 4);
    assert_eq!(read_u32(&body, COUNTS_AT + 16), 5);
    assert_eq!(read_u32(&body, COUNTS_AT + 20), 6);
    assert_eq!(read_u64(&body, TIMES_AT), NOW);
    assert_eq!(read_u64(&body, TIMES_AT + 8), NOW + WINDOW);
    assert_eq!(read_u64(&body, TIMES_AT + 16), 7);
    assert_eq!(&bytes[INSTANCE_AT..TIER_AT], key.instance().as_bytes());
}

#[test]
fn two_instances_open_each_other_s_records() {
    let (mine, theirs) = (signing(), signing());
    let mut known = accepting(&theirs);
    known.remember(mine.instance());

    assert_eq!(
        opened(&record(&theirs, 1), &mut known, NOW + 1),
        claim(&theirs, 1)
    );
    assert_eq!(
        opened(&record(&mine, 1), &mut known, NOW + 1),
        claim(&mine, 1)
    );
    assert_eq!(known.newest(theirs.instance()), Some(1));
    assert_eq!(known.newest(mine.instance()), Some(1));
}

#[test]
fn an_edited_count_is_tampered_and_remembers_nothing() {
    let key = signing();
    let mut bytes = record(&key, 1).to_bytes();
    bytes[COUNTS_AT + 5] ^= 0x01;
    let mut known = accepting(&key);

    assert!(matches!(
        refused(&read(&bytes), &mut known, NOW + 1),
        Error::Tampered
    ));
    assert_eq!(known.newest(key.instance()), Some(0));
}

#[test]
fn an_edited_signature_is_tampered() {
    let key = signing();
    let mut bytes = record(&key, 1).to_bytes();
    bytes[MAX_BYTES - 1] ^= 0x80;

    assert!(matches!(
        refused(&read(&bytes), &mut accepting(&key), NOW + 1),
        Error::Tampered
    ));
}

#[test]
fn a_truncated_record_is_refused() {
    let key = signing();
    let bytes = record(&key, 1).to_bytes();

    for len in [0, 1, INSTANCE_BYTES, BODY_BYTES, MAX_BYTES - 1] {
        assert!(
            matches!(
                PresenceRecord::from_bytes(&bytes[..len]),
                Err(Error::Truncated { len: refused, expected: MAX_BYTES }) if refused == len
            ),
            "{len} bytes were not refused as truncated"
        );
    }
}

#[test]
fn an_over_long_input_is_refused() {
    let key = signing();
    let bytes = record(&key, 1).to_bytes();

    let mut one_more = bytes.to_vec();
    one_more.push(0);
    assert!(matches!(
        PresenceRecord::from_bytes(&one_more),
        Err(Error::TooLong { len, limit: MAX_BYTES }) if len == MAX_BYTES + 1
    ));

    let mut far_too_long = bytes.to_vec();
    far_too_long.resize(4096, 0);
    assert!(matches!(
        PresenceRecord::from_bytes(&far_too_long),
        Err(Error::TooLong {
            len: 4096,
            limit: MAX_BYTES
        })
    ));
}

#[test]
fn an_unknown_version_is_refused() {
    let key = signing();
    let mut bytes = record(&key, 1).to_bytes();
    bytes[VERSION_AT] = VERSION + 1;

    assert!(matches!(
        PresenceRecord::from_bytes(&bytes),
        Err(Error::UnsupportedVersion { found, supported })
            if found == VERSION + 1 && supported == VERSION
    ));
}

#[test]
fn an_unknown_tier_is_refused() {
    let key = signing();
    let mut body = body_of(&record(&key, 1).to_bytes());
    body[TIER_AT] = 3;

    assert!(matches!(
        Presence::read(&body),
        Err(Error::UnsupportedTier { found: 3 })
    ));
}

#[test]
fn a_record_from_a_stranger_is_unknown_and_not_a_forgery() {
    let (mine, stranger) = (signing(), signing());
    let mut known = accepting(&mine);

    match refused(&record(&stranger, 1), &mut known, NOW + 1) {
        Error::UnknownInstance { instance } => assert_eq!(instance, stranger.instance()),
        error => panic!("a stranger's valid record was refused as {error}"),
    }
    assert_eq!(known.newest(stranger.instance()), None);
    assert_eq!(known.newest(mine.instance()), Some(0));
}

#[test]
fn an_expired_record_is_refused() {
    let key = signing();

    assert_eq!(
        opened(&record(&key, 1), &mut accepting(&key), NOW + WINDOW - 1),
        claim(&key, 1)
    );
    assert!(matches!(
        refused(&record(&key, 2), &mut accepting(&key), NOW + WINDOW),
        Error::Expired { expired_at, now } if expired_at == NOW + WINDOW && now == NOW + WINDOW
    ));
}

#[test]
fn a_validity_outside_the_ceiling_is_refused() {
    let key = signing();
    let mut longer = claim(&key, 1);
    longer.expires_at = NOW + MAX_LIFETIME_SECS + 1;
    let mut empty = claim(&key, 2);
    empty.expires_at = NOW;

    assert!(matches!(
        refused(&signed(&key, longer), &mut accepting(&key), NOW + 1),
        Error::Lifetime { seconds, limit }
            if seconds == MAX_LIFETIME_SECS + 1 && limit == MAX_LIFETIME_SECS
    ));
    assert!(matches!(
        refused(&signed(&key, empty), &mut accepting(&key), NOW),
        Error::Lifetime {
            seconds: 0,
            limit: MAX_LIFETIME_SECS
        }
    ));
}

#[test]
fn an_older_sequence_is_a_replay() {
    let key = signing();
    let mut known = accepting(&key);

    assert_eq!(
        opened(&record(&key, 7), &mut known, NOW + 1),
        claim(&key, 7)
    );
    assert!(matches!(
        refused(&record(&key, 6), &mut known, NOW + 1),
        Error::Replayed {
            sequence: 6,
            newest: 7
        }
    ));
    assert!(matches!(
        refused(&record(&key, 7), &mut known, NOW + 1),
        Error::Replayed {
            sequence: 7,
            newest: 7
        }
    ));
    assert_eq!(known.newest(key.instance()), Some(7));
    assert_eq!(
        opened(&record(&key, 8), &mut known, NOW + 1),
        claim(&key, 8)
    );
    assert_eq!(known.newest(key.instance()), Some(8));
}

#[test]
fn a_record_naming_another_instance_s_key_is_refused_at_signing() {
    let (mine, theirs) = (signing(), signing());

    assert!(matches!(
        PresenceRecord::sign(claim(&mine, 1), &theirs),
        Err(Error::WrongKey { named, signing })
            if named == mine.instance() && signing == theirs.instance()
    ));
}

#[test]
fn a_private_key_round_trips_through_its_bytes() {
    let key = signing();
    let bytes = match key.private_bytes() {
        Ok(bytes) => bytes,
        Err(error) => panic!("a generated key exported no bytes: {error}"),
    };
    let reread = match SigningKey::from_private_bytes(&bytes) {
        Ok(reread) => reread,
        Err(error) => panic!("a key this build exported was not read: {error}"),
    };

    let body = claim(&key, 1).body();
    let (Ok(from_reread), Ok(original)) = (reread.sign(&body), key.sign(&body)) else {
        panic!("a key did not sign");
    };
    assert_eq!(reread.instance(), key.instance());
    assert_eq!(from_reread, original);
}

#[test]
fn bytes_that_are_not_a_private_key_are_refused() {
    assert!(matches!(
        SigningKey::from_private_bytes(&[0; 8]),
        Err(Error::PrivateKey { .. })
    ));
    assert!(matches!(
        SigningKey::from_private_bytes(&[0; INSTANCE_BYTES]),
        Err(Error::PrivateKey { .. })
    ));
}

#[test]
fn counts_take_the_status_the_daemon_reports() {
    let mut counts = Counts::default();
    for status in [
        AgentStatus::Working,
        AgentStatus::Blocked,
        AgentStatus::Done,
        AgentStatus::Idle,
        AgentStatus::Unknown,
        AgentStatus::Blocked,
    ] {
        counts.agent(status);
    }

    assert_eq!(
        counts,
        Counts {
            working: 1,
            blocked: 2,
            done: 1,
            idle: 1,
            unknown: 1,
            sessions: 0,
        }
    );
}

#[test]
fn a_future_issued_record_past_clock_skew_is_refused() {
    let key = signing();
    let mut at_boundary = claim(&key, 1);
    at_boundary.issued_at = NOW + MAX_CLOCK_SKEW_SECS;
    at_boundary.expires_at = at_boundary.issued_at + WINDOW;
    assert_eq!(
        opened(&signed(&key, at_boundary), &mut accepting(&key), NOW),
        at_boundary
    );

    let mut too_far = claim(&key, 2);
    too_far.issued_at = NOW + MAX_CLOCK_SKEW_SECS + 1;
    too_far.expires_at = too_far.issued_at + WINDOW;
    let mut known = accepting(&key);
    assert!(matches!(
        refused(&signed(&key, too_far), &mut known, NOW),
        Error::FutureIssued {
            issued_at,
            now: NOW,
            limit: MAX_CLOCK_SKEW_SECS,
        } if issued_at == NOW + MAX_CLOCK_SKEW_SECS + 1
    ));
    assert_eq!(known.newest(key.instance()), Some(0));
}

#[test]
fn a_record_with_max_expiry_is_refused_whether_backdated_or_postdated() {
    let key = signing();
    let mut stretched = claim(&key, 1);
    stretched.expires_at = u64::MAX;
    assert!(!signed(&key, stretched).lifetime_valid());
    assert!(matches!(
        refused(&signed(&key, stretched), &mut accepting(&key), NOW),
        Error::Lifetime {
            limit: MAX_LIFETIME_SECS,
            ..
        }
    ));

    let mut postdated = claim(&key, 2);
    postdated.issued_at = u64::MAX - WINDOW;
    postdated.expires_at = u64::MAX;
    assert!(matches!(
        refused(&signed(&key, postdated), &mut accepting(&key), NOW),
        Error::FutureIssued {
            limit: MAX_CLOCK_SKEW_SECS,
            ..
        }
    ));
}

#[test]
fn total_agents_widens_to_u64_without_overflow() {
    let counts = Counts {
        working: u32::MAX,
        blocked: 1,
        done: u32::MAX,
        idle: 0,
        unknown: 2,
        sessions: 0,
    };
    assert_eq!(
        counts.total_agents(),
        u64::from(u32::MAX) + 1 + u64::from(u32::MAX) + 2
    );
}
