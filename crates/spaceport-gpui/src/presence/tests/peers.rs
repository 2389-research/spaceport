//! The peer snapshot merge: claims, expiry, reconnects, unreadable and skipped
//! counts, failed peer polls and the local-network answer. Pure: fixed polls
//! and a fixed clock, no sockets, no files and no sleeps.
use super::*;
use crate::presence::peers::{self as merge, PeerHistory, PeersPoll, Tick};
use crate::presence::{ClaimRow, LapsedRow};
use spaceport_client::LocalNetworkAccess;
use spaceport_constellation::{EndpointAddr, EndpointId};
use spaceport_control_protocol::presence::{DirectoryError, MAX_RECORDS, Presence, SigningKey};

fn signing() -> SigningKey {
    SigningKey::generate().unwrap()
}

fn record(key: &SigningKey, sequence: u64, counts: Counts, expires_at: u64) -> PresenceRecord {
    let presence = Presence {
        instance: key.instance(),
        tier: Tier::Presence,
        counts,
        issued_at: NOW,
        expires_at,
        sequence,
    };
    PresenceRecord::sign(presence, key).unwrap()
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
        vec![record(&key, 2, counted(3, 0, 0, 3), NOW + 190)],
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
