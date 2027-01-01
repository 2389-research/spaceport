//! Two constellation endpoints on loopback with explicit tickets: one
//! publishes a signed presence record, the other polls and reads it, withdraw
//! takes it back, and forged or unaccepted keys never pass the existing
//! `PresenceRecord::open` path.
//!
//! This is an integration target that uses loopback networking: each endpoint
//! binds `127.0.0.1` and exchanges UDP datagrams on this host, with no relay
//! and no address lookup. The two-machine, relay and NAT acceptance leg is not
//! exercised here (see docs/spaceport/evidence/constellation-transport.md).

use spaceport_constellation::{Bind, EndpointAddr, Options, PeerDirectory, RelayMode};
use spaceport_control_protocol::presence::{
    Counts, Directory, DirectoryError, Error as PresenceError, KnownInstances, MAX_CLOCK_SKEW_SECS,
    MAX_RECORDS, Poll, Presence, PresenceRecord, SigningKey, Tier,
};

const NOW: u64 = 1_700_000_000;
const WINDOW: u64 = 90;

fn failed(what: &str, error: impl std::fmt::Display) -> ! {
    panic!("{what}: {error}")
}

fn signing() -> SigningKey {
    SigningKey::generate().unwrap_or_else(|error| failed("this machine made no key", error))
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

fn record_until(key: &SigningKey, expires_at: u64) -> PresenceRecord {
    let mut presence = *record(key, 1, counts(1, 0, 1)).presence();
    presence.expires_at = expires_at;
    PresenceRecord::sign(presence, key).unwrap_or_else(|error| failed("a record signed", error))
}

/// An endpoint bound on loopback only, with no relay and no address lookup.
fn loopback(peers: Vec<EndpointAddr>) -> PeerDirectory {
    PeerDirectory::bind(Options {
        bind: Bind::Loopback,
        peers,
        relay_mode: RelayMode::Disabled,
    })
    .unwrap_or_else(|error| failed("an endpoint bound on loopback", error))
}

fn publish(directory: &PeerDirectory, record: &PresenceRecord) {
    if let Err(error) = directory.publish(record) {
        failed("a record published", error);
    }
}

fn poll_at(directory: &PeerDirectory, now: u64) -> Poll {
    match directory.poll(now) {
        Ok(poll) => poll,
        Err(error) => failed("a poll answered", error),
    }
}

#[test]
fn a_peer_polls_the_published_record_and_reads_the_counts_alone() {
    let server = loopback(Vec::new());
    let ticket = server.ticket();
    let direct: Vec<_> = ticket.ip_addrs().collect();
    assert!(
        !direct.is_empty(),
        "a loopback bind lists an address: {ticket:?}"
    );
    assert!(
        direct.iter().all(|addr| addr.ip().is_loopback()),
        "a loopback bind lists only loopback addresses: {ticket:?}"
    );

    let key = signing();
    let claimed = counts(2, 1, 2);
    publish(&server, &record(&key, 1, claimed));

    let client = loopback(vec![ticket]);
    let poll = poll_at(&client, NOW);
    assert_eq!(poll.records().len(), 1);
    assert_eq!(poll.unreadable(), 0);
    assert_eq!(poll.expired(), 0);
    assert_eq!(poll.skipped(), 0);

    let found = &poll.records()[0];
    assert_eq!(found.presence().instance, key.instance());
    assert_eq!(found.presence().counts, claimed);
    assert_eq!(found.presence().tier, Tier::Presence);

    // Reading is not believing: an unaccepted key is a stranger's claim.
    let mut unknown = KnownInstances::new();
    assert!(matches!(
        found.open(&mut unknown, NOW),
        Err(PresenceError::UnknownInstance { instance }) if instance == key.instance()
    ));

    // Once the key is accepted, the existing open path believes the record.
    let mut known = KnownInstances::new();
    known.remember(key.instance());
    let presence = found
        .open(&mut known, NOW)
        .unwrap_or_else(|error| failed("an accepted record opened", error));
    assert_eq!(presence.counts, claimed);
}

#[test]
fn withdrawing_the_record_takes_it_back_from_the_next_poll() {
    let server = loopback(Vec::new());
    let key = signing();
    publish(&server, &record(&key, 1, counts(1, 0, 1)));
    let client = loopback(vec![server.ticket()]);
    assert_eq!(poll_at(&client, NOW).records().len(), 1);

    if let Err(error) = server.withdraw(key.instance()) {
        failed("a withdraw left nothing behind", error);
    }
    let poll = poll_at(&client, NOW);
    assert!(poll.records().is_empty());
    assert_eq!(poll.unreadable(), 0);
    assert_eq!(poll.expired(), 0);
}

#[test]
fn a_forged_record_is_unreadable_over_the_wire_and_refused_by_open() {
    let server = loopback(Vec::new());
    let key = signing();
    let mut bytes = record(&key, 1, counts(1, 0, 1)).to_bytes();
    // The first count byte is inside the signed body, so the signature no
    // longer covers these bytes.
    bytes[34] ^= 0xff;
    let forged = PresenceRecord::from_bytes(&bytes)
        .unwrap_or_else(|error| failed("tampered bytes still parse as a record", error));
    assert!(!forged.signature_matches());

    let mut known = KnownInstances::new();
    known.remember(key.instance());
    assert!(matches!(
        forged.open(&mut known, NOW),
        Err(PresenceError::Tampered)
    ));

    publish(&server, &forged);
    let client = loopback(vec![server.ticket()]);
    let poll = poll_at(&client, NOW);
    assert!(poll.records().is_empty());
    assert_eq!(poll.unreadable(), 1);
}

#[test]
fn a_record_past_its_window_is_counted_and_not_listed() {
    let server = loopback(Vec::new());
    let key = signing();
    publish(&server, &record_until(&key, NOW + WINDOW));
    let client = loopback(vec![server.ticket()]);

    let poll = poll_at(&client, NOW + WINDOW);
    assert!(poll.records().is_empty());
    assert_eq!(poll.expired(), 1);
    assert_eq!(poll.unreadable(), 0);
}

#[test]
fn the_newest_sequence_is_the_one_a_poll_lists() {
    let server = loopback(Vec::new());
    let key = signing();
    publish(&server, &record(&key, 1, counts(1, 0, 1)));
    publish(&server, &record(&key, 2, counts(3, 1, 2)));
    let client = loopback(vec![server.ticket()]);

    let poll = poll_at(&client, NOW);
    assert_eq!(poll.records().len(), 1);
    let found = &poll.records()[0];
    assert_eq!(found.presence().instance, key.instance());
    assert_eq!(found.presence().sequence, 2);
    assert_eq!(found.presence().counts, counts(3, 1, 2));
}

#[test]
fn the_newer_sequence_wins_across_two_peers_holding_one_instance() {
    let key = signing();
    let older = loopback(Vec::new());
    let newer = loopback(Vec::new());
    publish(&older, &record(&key, 1, counts(1, 0, 1)));
    publish(&newer, &record(&key, 2, counts(3, 1, 2)));

    // Peer order must not decide the answer: an older record arriving second
    // yields to the newer one already held, and a newer one arriving second
    // replaces the older one.
    for peers in [
        vec![newer.ticket(), older.ticket()],
        vec![older.ticket(), newer.ticket()],
    ] {
        let client = loopback(peers);
        let poll = poll_at(&client, NOW);
        assert_eq!(poll.records().len(), 1);
        let found = &poll.records()[0];
        assert_eq!(found.presence().instance, key.instance());
        assert_eq!(found.presence().sequence, 2);
        assert_eq!(found.presence().counts, counts(3, 1, 2));
        assert_eq!(poll.unreadable(), 0);
        assert_eq!(poll.expired(), 0);
        assert_eq!(poll.skipped(), 0);
    }
}

#[test]
fn an_answer_stops_at_the_record_limit_and_the_rest_count_as_skipped() {
    let one = loopback(Vec::new());
    let two = loopback(Vec::new());
    // One instance more than an answer holds: the answerer sends the first
    // `MAX_RECORDS` by instance key and leaves the rest out, untold.
    for sequence in 1..=MAX_RECORDS as u64 + 1 {
        let key = signing();
        publish(&one, &record(&key, sequence, counts(1, 0, 1)));
    }
    // A second peer holds distinct instances again, so the merged poll passes
    // `MAX_RECORDS` and lists the first `MAX_RECORDS`, counting the rest
    // skipped.
    for sequence in 1..=MAX_RECORDS as u64 {
        let key = signing();
        publish(&two, &record(&key, sequence, counts(1, 0, 1)));
    }

    let client = loopback(vec![one.ticket(), two.ticket()]);
    let poll = poll_at(&client, NOW);
    assert_eq!(poll.records().len(), MAX_RECORDS);
    assert_eq!(poll.skipped(), MAX_RECORDS);
    assert_eq!(poll.unreadable(), 0);
    assert_eq!(poll.expired(), 0);
}

#[test]
fn an_endpoint_id_with_no_address_cannot_be_dialled() {
    let server = loopback(Vec::new());
    let id = server.ticket().id;
    let client = loopback(vec![EndpointAddr::new(id)]);

    let error = match client.poll(NOW) {
        Ok(_) => failed("a peer with only an id answered", "unexpectedly"),
        Err(error) => error,
    };
    assert!(matches!(
        &error,
        DirectoryError::Peer { action: "poll", peer, .. } if peer == &id.to_string()
    ));
    // The failure keeps the transport's own cause, not flattened text.
    assert!(std::error::Error::source(&error).is_some());
}

#[test]
fn a_peer_sending_max_expiry_or_future_issued_records_counts_them_unreadable() {
    let server = loopback(Vec::new());
    let valid = signing();
    let max_expiry = signing();
    let future = signing();
    publish(&server, &record(&valid, 1, counts(1, 0, 1)));
    publish(&server, &record_until(&max_expiry, u64::MAX));
    let future_issued = NOW + MAX_CLOCK_SKEW_SECS + 1;
    let future_record = PresenceRecord::sign(
        Presence {
            instance: future.instance(),
            tier: Tier::Presence,
            counts: counts(2, 0, 2),
            issued_at: future_issued,
            expires_at: future_issued + WINDOW,
            sequence: 1,
        },
        &future,
    )
    .unwrap_or_else(|error| failed("a future record signed", error));
    publish(&server, &future_record);

    let client = loopback(vec![server.ticket()]);
    let poll = poll_at(&client, NOW);
    assert_eq!(poll.records().len(), 1);
    assert_eq!(poll.records()[0].presence().instance, valid.instance());
    assert_eq!(poll.unreadable(), 2);
    assert_eq!(poll.expired(), 0);
}
