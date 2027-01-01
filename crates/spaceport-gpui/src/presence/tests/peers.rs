//! The peer snapshot merge: claims, expiry, reconnects, unreadable and skipped
//! counts, failed peer polls and the local-network answer. Pure: fixed polls
//! and a fixed clock, no sockets, no files and no sleeps.
use super::*;
use crate::presence::cadence::{
    self, BIND_RETRY_FIRST_TICKS, BIND_RETRY_MAX_TICKS, PEER_POLL_TICKS, Schedule,
};
use crate::presence::peers::{self as merge, PeerHistory, PeersPoll, Tick};
use crate::presence::{ClaimRow, LapsedRow};
use spaceport_client::LocalNetworkAccess;
use spaceport_constellation::{EndpointAddr, EndpointId};
use spaceport_control_protocol::presence::{
    DirectoryError, MAX_CLOCK_SKEW_SECS, MAX_RECORDS, Presence, SigningKey,
};

fn signing() -> SigningKey {
    SigningKey::generate().unwrap()
}

fn record_at(
    key: &SigningKey,
    sequence: u64,
    counts: Counts,
    issued_at: u64,
    expires_at: u64,
) -> PresenceRecord {
    let presence = Presence {
        instance: key.instance(),
        tier: Tier::Presence,
        counts,
        issued_at,
        expires_at,
        sequence,
    };
    PresenceRecord::sign(presence, key).unwrap()
}

fn record(key: &SigningKey, sequence: u64, counts: Counts, expires_at: u64) -> PresenceRecord {
    record_at(key, sequence, counts, NOW, expires_at)
}

fn poll(records: Vec<PresenceRecord>, unreadable: usize, expired: usize, skipped: usize) -> Poll {
    Poll::new(records, unreadable, expired, skipped)
}

fn me() -> InstanceKey {
    InstanceKey::from_bytes([7; 32])
}

fn tick<'a>(local: &'a Poll, peers: PeersPoll, now: u64) -> Tick<'a> {
    Tick {
        connectivity: LocalNetworkAccess::Allowed,
        instance: me(),
        local,
        now,
        peers,
        sharing: true,
        ticket: None,
    }
}

#[test]
fn a_new_record_claims_a_row_with_the_time_until_it_lapses() {
    let key = signing();
    let found = counted(2, 1, 0, 2);
    let local = poll(vec![record(&key, 1, found, NOW + 90)], 0, 0, 0);
    let mut history = PeerHistory::default();

    let view = merge::snapshot(&mut history, &tick(&local, PeersPoll::Unconfigured, NOW));
    assert!(view.sharing);
    assert_eq!(view.instance, me());
    assert_eq!(
        view.claims,
        [ClaimRow {
            instance: key.instance(),
            counts: found,
            renews_in: 90,
        }]
    );
    assert!(view.lapsed.is_empty());
    assert_eq!(view.unreachable, 0);
    assert_eq!(view.unreadable, 0);
    assert_eq!(view.skipped, 0);
}

#[test]
fn a_peer_that_expires_becomes_a_lapsed_row_with_the_time_since() {
    let key = signing();
    let local = poll(
        vec![record(&key, 1, counted(1, 0, 0, 1), NOW + 90)],
        0,
        0,
        0,
    );
    let mut history = PeerHistory::default();
    let first = merge::snapshot(&mut history, &tick(&local, PeersPoll::Unconfigured, NOW));
    assert_eq!(first.claims.len(), 1);

    let expired = poll(Vec::new(), 0, 1, 0);
    let view = merge::snapshot(
        &mut history,
        &tick(&expired, PeersPoll::Unconfigured, NOW + 100),
    );
    assert!(view.claims.is_empty());
    assert_eq!(
        view.lapsed,
        [LapsedRow {
            instance: key.instance(),
            claimed_ago: 10,
        }]
    );
}

#[test]
fn a_returning_record_clears_its_lapsed_row() {
    let key = signing();
    let local = poll(
        vec![record(&key, 1, counted(1, 0, 0, 1), NOW + 90)],
        0,
        0,
        0,
    );
    let mut history = PeerHistory::default();
    merge::snapshot(&mut history, &tick(&local, PeersPoll::Unconfigured, NOW));
    let expired = poll(Vec::new(), 0, 1, 0);
    let lapsed = merge::snapshot(
        &mut history,
        &tick(&expired, PeersPoll::Unconfigured, NOW + 100),
    );
    assert_eq!(lapsed.lapsed.len(), 1);

    let renewed = poll(
        vec![record_at(
            &key,
            2,
            counted(3, 0, 0, 3),
            NOW + 100,
            NOW + 190,
        )],
        0,
        0,
        0,
    );
    let view = merge::snapshot(
        &mut history,
        &tick(&renewed, PeersPoll::Unconfigured, NOW + 101),
    );
    assert_eq!(
        view.claims,
        [ClaimRow {
            instance: key.instance(),
            counts: counted(3, 0, 0, 3),
            renews_in: 89,
        }]
    );
    assert!(view.lapsed.is_empty());
}

#[test]
fn a_failed_peer_poll_reports_every_configured_peer_unreachable_and_keeps_no_peer_claims() {
    let key = signing();
    let local = poll(Vec::new(), 0, 0, 0);
    let remote = poll(
        vec![record(&key, 1, counted(1, 0, 0, 1), NOW + 90)],
        0,
        0,
        0,
    );
    let mut history = PeerHistory::default();
    let first = merge::snapshot(
        &mut history,
        &tick(&local, PeersPoll::Answered(remote.clone()), NOW),
    );
    assert_eq!(first.claims.len(), 1);

    let failure: Result<Poll, DirectoryError> = Err(DirectoryError::Peer {
        action: "poll",
        peer: "configured-peer".into(),
        source: Box::new(std::io::Error::other("no route")),
    });
    let outcome = merge::peers_poll(failure, 2);
    assert_eq!(outcome, PeersPoll::Unreachable(2));
    let view = merge::snapshot(&mut history, &tick(&local, outcome, NOW + 1));
    assert!(view.claims.is_empty());
    assert_eq!(view.unreachable, 2);
    assert!(view.lapsed.is_empty(), "a failed poll is not an expiry");

    let recovered = merge::snapshot(
        &mut history,
        &tick(&local, PeersPoll::Answered(remote), NOW + 2),
    );
    assert_eq!(recovered.claims.len(), 1);
    assert_eq!(recovered.unreachable, 0);
}

#[test]
fn unreadable_and_skipped_counts_add_both_polls() {
    let local = poll(Vec::new(), 1, 0, 2);
    let peer = poll(Vec::new(), 3, 1, 4);
    let mut history = PeerHistory::default();

    let view = merge::snapshot(&mut history, &tick(&local, PeersPoll::Answered(peer), NOW));
    assert_eq!(view.unreadable, 4);
    assert_eq!(view.skipped, 6);
    assert_eq!(view.unreachable, 0);
}

#[test]
fn records_past_the_limit_are_skipped_in_instance_order() {
    let local_records: Vec<PresenceRecord> = (0..MAX_RECORDS)
        .map(|_| {
            let key = signing();
            record(&key, 1, counted(1, 0, 0, 1), NOW + 90)
        })
        .collect();
    let peer_key = signing();
    let peer = poll(
        vec![record(&peer_key, 1, counted(1, 0, 0, 1), NOW + 90)],
        0,
        0,
        0,
    );
    let local = poll(local_records, 0, 0, 0);
    let mut history = PeerHistory::default();

    let view = merge::snapshot(&mut history, &tick(&local, PeersPoll::Answered(peer), NOW));
    assert_eq!(view.claims.len(), MAX_RECORDS);
    assert_eq!(view.skipped, 1);
}

#[test]
fn a_lapsed_row_older_than_the_retention_window_leaves_while_a_fresh_one_stays() {
    let old = signing();
    let fresh = signing();
    let local = poll(
        vec![
            record(&old, 1, counted(1, 0, 0, 1), NOW + 90),
            record(&fresh, 1, counted(1, 0, 0, 1), NOW + 90),
        ],
        0,
        0,
        0,
    );
    let mut history = PeerHistory::default();
    let first = merge::snapshot(&mut history, &tick(&local, PeersPoll::Unconfigured, NOW));
    assert_eq!(first.claims.len(), 2);

    let renewed_fresh = poll(
        vec![record_at(
            &fresh,
            2,
            counted(1, 0, 0, 1),
            NOW + 300,
            NOW + 390,
        )],
        0,
        1,
        0,
    );
    let mid = merge::snapshot(
        &mut history,
        &tick(&renewed_fresh, PeersPoll::Unconfigured, NOW + 300),
    );
    assert_eq!(mid.claims.len(), 1);
    assert_eq!(mid.lapsed.len(), 1);

    let expired = poll(Vec::new(), 0, 2, 0);
    let later = NOW + 500;
    let view = merge::snapshot(
        &mut history,
        &tick(&expired, PeersPoll::Unconfigured, later),
    );
    assert!(view.claims.is_empty());
    assert_eq!(
        view.lapsed,
        [LapsedRow {
            instance: fresh.instance(),
            claimed_ago: 110,
        }]
    );

    let past_retention = NOW + 390 + merge::LAPSED_RETENTION_SECS + 1;
    let view = merge::snapshot(
        &mut history,
        &tick(&expired, PeersPoll::Unconfigured, past_retention),
    );
    assert!(
        view.lapsed.is_empty(),
        "a lapsed row older than {}s leaves the snapshot",
        merge::LAPSED_RETENTION_SECS
    );
}

#[test]
fn this_instance_is_not_a_peer_claim_and_is_not_counted_as_skipped() {
    let own = signing();
    let local_records: Vec<PresenceRecord> =
        std::iter::once(record(&own, 1, counted(1, 0, 0, 1), NOW + 90))
            .chain((0..MAX_RECORDS - 1).map(|_| {
                let key = signing();
                record(&key, 1, counted(1, 0, 0, 1), NOW + 90)
            }))
            .collect();
    let local = poll(local_records, 0, 0, 0);
    let peer_key = signing();
    let peer = poll(
        vec![
            record(&own, 2, counted(1, 0, 0, 1), NOW + 90),
            record(&peer_key, 1, counted(2, 0, 0, 2), NOW + 90),
        ],
        0,
        0,
        0,
    );
    let mut history = PeerHistory::default();
    let view = merge::snapshot(
        &mut history,
        &Tick {
            connectivity: LocalNetworkAccess::Allowed,
            instance: own.instance(),
            local: &local,
            now: NOW,
            peers: PeersPoll::Answered(peer),
            sharing: true,
            ticket: None,
        },
    );
    assert_eq!(view.claims.len(), MAX_RECORDS);
    assert_eq!(view.skipped, 0, "our own record is not past the limit");
    assert!(view.claims.iter().all(|row| row.instance != own.instance()));
    assert!(
        view.claims
            .iter()
            .any(|row| row.instance == peer_key.instance())
    );
    assert!(view.lapsed.is_empty());
}

#[test]
fn the_newest_sequence_wins_across_local_and_peer_polls() {
    let key = signing();
    let older = poll(
        vec![record(&key, 1, counted(1, 0, 0, 1), NOW + 90)],
        0,
        0,
        0,
    );
    let newer = poll(
        vec![record(&key, 2, counted(3, 1, 0, 2), NOW + 90)],
        0,
        0,
        0,
    );
    for (local, peer) in [(&older, &newer), (&newer, &older)] {
        let mut history = PeerHistory::default();
        let view = merge::snapshot(
            &mut history,
            &tick(local, PeersPoll::Answered(peer.clone()), NOW),
        );
        assert_eq!(view.claims.len(), 1);
        assert_eq!(view.claims[0].counts, counted(3, 1, 0, 2));
    }
}

#[test]
fn denied_local_network_access_skips_the_peer_poll_and_unknown_still_polls() {
    assert!(!merge::peer_poll_allowed(LocalNetworkAccess::Denied));
    assert!(merge::peer_poll_allowed(LocalNetworkAccess::Allowed));
    assert!(merge::peer_poll_allowed(LocalNetworkAccess::Unknown));

    let key = signing();
    let local = poll(
        vec![record(&key, 1, counted(1, 0, 0, 1), NOW + 90)],
        0,
        0,
        0,
    );
    let mut history = PeerHistory::default();
    let denied = merge::snapshot(
        &mut history,
        &Tick {
            connectivity: LocalNetworkAccess::Denied,
            instance: me(),
            local: &local,
            now: NOW,
            peers: PeersPoll::Denied,
            sharing: true,
            ticket: Some("ticket".into()),
        },
    );
    assert_eq!(denied.connectivity, LocalNetworkAccess::Denied);
    assert_eq!(denied.claims.len(), 1);
    assert_eq!(denied.unreachable, 0);

    let peer = poll(
        vec![record(&key, 2, counted(2, 0, 0, 2), NOW + 90)],
        0,
        0,
        0,
    );
    let unknown = merge::snapshot(
        &mut history,
        &Tick {
            connectivity: LocalNetworkAccess::Unknown,
            instance: me(),
            local: &local,
            now: NOW + 1,
            peers: PeersPoll::Answered(peer),
            sharing: true,
            ticket: Some("ticket".into()),
        },
    );
    assert_eq!(unknown.connectivity, LocalNetworkAccess::Unknown);
    assert_eq!(unknown.claims.len(), 1);
    assert_eq!(unknown.claims[0].counts, counted(2, 0, 0, 2));
}

#[test]
fn a_bound_ticket_travels_in_the_snapshot_and_leaves_when_sharing_is_off() {
    let key = signing();
    let id = EndpointId::from_bytes(key.instance().as_bytes()).unwrap();
    let addr = EndpointAddr::new(id).with_ip_addr(([127, 0, 0, 1], 4242).into());
    let ticket = merge::bound_ticket(&addr);
    assert_eq!(
        spaceport_constellation::parse_ticket(&ticket).unwrap(),
        addr
    );

    let local = poll(Vec::new(), 0, 0, 0);
    let mut history = PeerHistory::default();
    let view = merge::snapshot(
        &mut history,
        &Tick {
            connectivity: LocalNetworkAccess::Allowed,
            instance: me(),
            local: &local,
            now: NOW,
            peers: PeersPoll::Unconfigured,
            sharing: true,
            ticket: Some(ticket.clone()),
        },
    );
    assert_eq!(view.ticket, Some(ticket));
    assert!(view.claims.is_empty());

    let off = merge::snapshot(
        &mut history,
        &Tick {
            connectivity: LocalNetworkAccess::Allowed,
            instance: me(),
            local: &local,
            now: NOW,
            peers: PeersPoll::Unconfigured,
            sharing: false,
            ticket: Some("ignored".into()),
        },
    );
    assert!(!off.sharing);
    assert_eq!(off.ticket, None);
}

#[test]
fn peer_work_runs_on_the_slower_cadence_not_every_tick() {
    let mut schedule = Schedule::default();
    let mut due = Vec::new();
    for _ in 0..PEER_POLL_TICKS * 3 {
        due.push(schedule.begin_tick().peers);
    }
    for (tick, peers) in due.iter().enumerate() {
        assert_eq!(
            *peers,
            (tick as u64).is_multiple_of(PEER_POLL_TICKS),
            "tick {tick}"
        );
    }
    assert_eq!(due.iter().filter(|peers| **peers).count(), 3);
}

#[test]
fn a_peer_change_polls_again_on_the_next_tick() {
    let mut schedule = Schedule::default();
    assert!(schedule.begin_tick().peers);
    assert!(!schedule.begin_tick().peers);
    schedule.peer_poll_soon();
    assert!(schedule.begin_tick().peers);
}

#[test]
fn a_failed_bind_backs_off_and_its_wait_grows_to_a_cap() {
    let mut schedule = Schedule::default();
    let mut gaps = Vec::new();
    let mut last_failure = None;
    let mut tick = 0u64;
    while gaps.len() < 8 {
        let due = schedule.begin_tick();
        if due.bind {
            if let Some(last) = last_failure {
                gaps.push(tick - last);
            }
            schedule.bind_failed();
            last_failure = Some(tick);
        }
        tick += 1;
    }
    assert_eq!(gaps[0], BIND_RETRY_FIRST_TICKS);
    assert_eq!(gaps[1], BIND_RETRY_FIRST_TICKS * 2);
    assert_eq!(gaps[2], BIND_RETRY_FIRST_TICKS * 4);
    assert_eq!(gaps[3], BIND_RETRY_FIRST_TICKS * 8);
    assert!(
        gaps[4..].iter().all(|gap| *gap == BIND_RETRY_MAX_TICKS),
        "{gaps:?}"
    );
}

#[test]
fn a_changed_peer_list_or_a_success_starts_the_bind_wait_over() {
    let mut schedule = Schedule::default();
    assert!(schedule.begin_tick().bind); // tick 0
    schedule.bind_failed();
    assert!(!schedule.begin_tick().bind); // tick 1, waiting two ticks
    assert!(schedule.begin_tick().bind); // tick 2
    schedule.bind_failed(); // now waiting four ticks, until tick 6
    assert!(!schedule.begin_tick().bind); // tick 3
    schedule.bind_changed();
    assert!(schedule.begin_tick().bind); // tick 4, at once

    schedule.bind_succeeded();
    schedule.bind_failed();
    assert!(!schedule.begin_tick().bind); // tick 5, waiting two ticks again
    assert!(schedule.begin_tick().bind); // tick 6
}

#[test]
fn the_local_network_answer_is_cached_between_peer_ticks_and_reprobed_each_time() {
    let mut cached = LocalNetworkAccess::Allowed;
    let mut probes = 0u32;
    assert_eq!(
        cadence::connectivity(&mut cached, false, || {
            probes += 1;
            LocalNetworkAccess::Denied
        }),
        LocalNetworkAccess::Allowed,
        "not due: no probe runs"
    );
    assert_eq!(probes, 0);
    assert_eq!(
        cadence::connectivity(&mut cached, true, || {
            probes += 1;
            LocalNetworkAccess::Denied
        }),
        LocalNetworkAccess::Denied
    );
    assert_eq!(probes, 1);
    assert_eq!(
        cadence::connectivity(&mut cached, false, || {
            probes += 1;
            LocalNetworkAccess::Allowed
        }),
        LocalNetworkAccess::Denied,
        "between peer ticks the denied answer is cached"
    );
    assert_eq!(probes, 1);
    assert_eq!(
        cadence::connectivity(&mut cached, true, || {
            probes += 1;
            LocalNetworkAccess::Allowed
        }),
        LocalNetworkAccess::Allowed,
        "a later probe recovers on its own"
    );
    assert_eq!(probes, 2);
}

#[test]
fn snapshot_rejects_future_issued_and_max_expiry_records_as_unreadable() {
    let future_key = signing();
    let stretched_key = signing();
    let valid_key = signing();
    let future_issued = NOW + MAX_CLOCK_SKEW_SECS + 1;
    let peer = poll(
        vec![
            record_at(
                &future_key,
                1,
                counted(1, 0, 0, 1),
                future_issued,
                future_issued + 90,
            ),
            record_at(&stretched_key, 1, counted(2, 0, 0, 2), NOW, u64::MAX),
            record(&valid_key, 1, counted(3, 0, 0, 3), NOW + 90),
        ],
        0,
        0,
        0,
    );
    let empty_local = poll(Vec::new(), 0, 0, 0);
    let mut history = PeerHistory::default();

    let view = merge::snapshot(
        &mut history,
        &tick(&empty_local, PeersPoll::Answered(peer), NOW),
    );
    assert_eq!(view.claims.len(), 1);
    assert_eq!(view.claims[0].instance, valid_key.instance());
    assert_eq!(view.unreadable, 2);
    assert_eq!(history.seen_len(), 1);
    assert_eq!(history.known_len(), 1);
}

#[test]
fn replaying_an_older_sequence_or_equivocating_across_ticks_is_rejected() {
    let key = signing();
    let empty_local = poll(Vec::new(), 0, 0, 0);
    let seq2 = record(&key, 2, counted(3, 1, 0, 2), NOW + 90);
    let seq1 = record(&key, 1, counted(1, 0, 0, 1), NOW + 90);
    let equivocated_seq2 = record(&key, 2, counted(9, 0, 0, 9), NOW + 90);
    let mut history = PeerHistory::default();

    // Open sequence 2 on tick 0.
    let first = merge::snapshot(
        &mut history,
        &tick(
            &empty_local,
            PeersPoll::Answered(poll(vec![seq2], 0, 0, 0)),
            NOW,
        ),
    );
    assert_eq!(first.claims.len(), 1);
    assert_eq!(first.claims[0].counts, counted(3, 1, 0, 2));
    assert_eq!(first.unreadable, 0);

    // Repeating the exact same standing claim on tick 1 keeps it standing.
    let same = merge::snapshot(
        &mut history,
        &tick(
            &empty_local,
            PeersPoll::Answered(poll(vec![seq2], 0, 0, 0)),
            NOW + 5,
        ),
    );
    assert_eq!(same.claims.len(), 1);
    assert_eq!(same.claims[0].renews_in, 85);
    assert_eq!(same.unreadable, 0);

    // Replaying older sequence 1 on tick 2 is rejected as unreadable.
    let replayed = merge::snapshot(
        &mut history,
        &tick(
            &empty_local,
            PeersPoll::Answered(poll(vec![seq1], 0, 0, 0)),
            NOW + 10,
        ),
    );
    assert!(replayed.claims.is_empty());
    assert_eq!(replayed.unreadable, 1);

    // Equivocating with different counts at sequence 2 is also rejected.
    let equivocated = merge::snapshot(
        &mut history,
        &tick(
            &empty_local,
            PeersPoll::Answered(poll(vec![equivocated_seq2], 0, 0, 0)),
            NOW + 11,
        ),
    );
    assert!(equivocated.claims.is_empty());
    assert_eq!(equivocated.unreadable, 1);

    // Advancing to sequence 3 succeeds.
    let seq3 = record_at(&key, 3, counted(4, 0, 0, 3), NOW + 12, NOW + 102);
    let advanced = merge::snapshot(
        &mut history,
        &tick(
            &empty_local,
            PeersPoll::Answered(poll(vec![seq3], 0, 0, 0)),
            NOW + 12,
        ),
    );
    assert_eq!(advanced.claims.len(), 1);
    assert_eq!(advanced.claims[0].counts, counted(4, 0, 0, 3));
    assert_eq!(advanced.unreadable, 0);
}

#[test]
fn peer_history_stays_bounded_under_rotating_distinct_keys() {
    let empty_local = poll(Vec::new(), 0, 0, 0);
    let mut history = PeerHistory::default();

    // Feed three disjoint waves of MAX_RECORDS + 8 distinct keys across ticks
    // before any wave expires, then let them expire into lapsed.
    for wave in 0..3u64 {
        let now = NOW + wave * 5;
        let records: Vec<PresenceRecord> = (0..MAX_RECORDS + 8)
            .map(|_| {
                let key = signing();
                record_at(&key, 1, counted(1, 0, 0, 1), now, now + 90)
            })
            .collect();
        let view = merge::snapshot(
            &mut history,
            &tick(
                &empty_local,
                PeersPoll::Answered(poll(records, 0, 0, 0)),
                now,
            ),
        );
        assert_eq!(view.claims.len(), MAX_RECORDS);
        assert_eq!(view.skipped, 8);
        assert!(history.seen_len() <= MAX_RECORDS);
        assert!(history.lapsed_len() <= MAX_RECORDS);
        assert!(history.known_len() <= MAX_RECORDS * 2);
    }

    // Expire the standing wave and rotate another wave to exercise lapsed cap.
    for wave in 0..3u64 {
        let now = NOW + 120 + wave * 100;
        let records: Vec<PresenceRecord> = (0..MAX_RECORDS)
            .map(|_| {
                let key = signing();
                record_at(&key, 1, counted(1, 0, 0, 1), now, now + 90)
            })
            .collect();
        merge::snapshot(
            &mut history,
            &tick(
                &empty_local,
                PeersPoll::Answered(poll(records, 0, 0, 0)),
                now,
            ),
        );
        let expired_view = merge::snapshot(
            &mut history,
            &tick(&empty_local, PeersPoll::Unconfigured, now + 95),
        );
        assert!(expired_view.lapsed.len() <= MAX_RECORDS);
        assert!(history.seen_len() <= MAX_RECORDS);
        assert!(history.lapsed_len() <= MAX_RECORDS);
        assert!(history.known_len() <= MAX_RECORDS * 2);
    }
}
