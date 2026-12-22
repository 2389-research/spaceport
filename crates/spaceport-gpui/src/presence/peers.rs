//! The peer half of the presence snapshot: one tick's local and peer polls
//! merged into the rows the Settings Sharing page shows, and what has lapsed
//! since.
//!
//! The merge is pure: it reads no clock, opens no socket and touches no file,
//! so a test drives it with fixed polls and a fixed `now`. The worker binds
//! the endpoint and feeds these ticks off the UI thread.
use crate::presence::{ClaimRow, LapsedRow, PeersView};
use spaceport_client::LocalNetworkAccess;
use spaceport_constellation::EndpointAddr;
use spaceport_control_protocol::presence::{
    DirectoryError, InstanceKey, MAX_RECORDS, Poll, Presence, PresenceRecord,
};
use std::collections::{BTreeMap, BTreeSet};

/// What one tick's peer poll found.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) enum PeersPoll {
    /// No peer is configured, so no peer poll ran.
    Unconfigured,
    /// The peer poll answered with this poll.
    Answered(Poll),
    /// The peer poll failed: every configured peer is unreachable and no
    /// claim rows come from the failed poll.
    Unreachable(usize),
    /// Local Network access is denied, so the peer poll was skipped.
    Denied,
}

/// How long a lapsed peer row stays in the snapshot after its last record
/// expired before it is dropped.
pub(crate) const LAPSED_RETENTION_SECS: u64 = 300;

/// One worker tick's inputs for the snapshot merge.
pub(crate) struct Tick<'a> {
    pub connectivity: LocalNetworkAccess,
    pub instance: InstanceKey,
    pub local: &'a Poll,
    pub now: u64,
    pub peers: PeersPoll,
    pub sharing: bool,
    pub ticket: Option<String>,
}

/// The claims and lapses carried from earlier ticks, so a peer that leaves a
/// standing claim and reaches its expiry becomes a lapsed row.
#[derive(Debug, Default)]
pub(crate) struct PeerHistory {
    /// Each instance's last standing record's expiry, in Unix seconds.
    seen: BTreeMap<InstanceKey, u64>,
    /// Instances whose last record lapsed, by that record's expiry.
    lapsed: BTreeMap<InstanceKey, u64>,
}

/// The ticket text a bound endpoint hands out for copying.
pub(crate) fn bound_ticket(addr: &EndpointAddr) -> String {
    spaceport_constellation::ticket_text(addr)
}

/// Whether this tick may poll configured peers: denied Local Network access
/// skips the peer half, and everything else still tries.
pub(crate) fn peer_poll_allowed(connectivity: LocalNetworkAccess) -> bool {
    connectivity != LocalNetworkAccess::Denied
}

/// A peer directory poll's answer as the snapshot takes it. A failed poll
/// counts every configured peer unreachable and keeps no claim rows.
pub(crate) fn peers_poll(result: Result<Poll, DirectoryError>, configured: usize) -> PeersPoll {
    match result {
        Ok(poll) => PeersPoll::Answered(poll),
        Err(DirectoryError::Peer { .. } | DirectoryError::Io { .. }) => {
            PeersPoll::Unreachable(configured)
        }
    }
}

/// One tick's snapshot at `tick.now`, continuing from and updating `history`.
pub(crate) fn snapshot(history: &mut PeerHistory, tick: &Tick<'_>) -> PeersView {
    if !tick.sharing {
        history.seen.clear();
        history.lapsed.clear();
        return PeersView {
            sharing: false,
            instance: tick.instance,
            ticket: None,
            connectivity: tick.connectivity,
            claims: Vec::new(),
            lapsed: Vec::new(),
            unreachable: 0,
            unreadable: 0,
            skipped: 0,
        };
    }
    let answered = match &tick.peers {
        PeersPoll::Answered(poll) => Some(poll),
        PeersPoll::Unconfigured | PeersPoll::Unreachable(_) | PeersPoll::Denied => None,
    };
    let unreachable = match tick.peers {
        PeersPoll::Unreachable(count) => count,
        _ => 0,
    };
    let unreadable = tick.local.unreadable() + answered.map_or(0, Poll::unreadable);
    let mut skipped = tick.local.skipped() + answered.map_or(0, Poll::skipped);
    // This instance is not its own peer: its own record must never become a
    // claim row, a lapsed row, or one of the records past the limit.
    history.seen.remove(&tick.instance);
    history.lapsed.remove(&tick.instance);
    let (standing, overflow) = merge_records(
        tick.local.records(),
        answered.map(Poll::records),
        tick.now,
        tick.instance,
    );
    skipped += overflow;
    let standing_keys: BTreeSet<InstanceKey> =
        standing.iter().map(|(instance, _)| *instance).collect();
    let mut claims = Vec::with_capacity(standing.len());
    for (instance, presence) in standing {
        history.seen.insert(instance, presence.expires_at);
        history.lapsed.remove(&instance);
        claims.push(ClaimRow {
            instance,
            counts: presence.counts,
            renews_in: presence.expires_at.saturating_sub(tick.now),
        });
    }
    let lapsed_now: Vec<InstanceKey> = history
        .seen
        .iter()
        .filter(|(instance, expires_at)| {
            !standing_keys.contains(instance) && **expires_at <= tick.now
        })
        .map(|(instance, _)| *instance)
        .collect();
    for instance in lapsed_now {
        if let Some(expires_at) = history.seen.remove(&instance) {
            history.lapsed.insert(instance, expires_at);
        }
    }
    history
        .lapsed
        .retain(|_, expires_at| tick.now.saturating_sub(*expires_at) <= LAPSED_RETENTION_SECS);
    let lapsed = history
        .lapsed
        .iter()
        .map(|(instance, expires_at)| LapsedRow {
            instance: *instance,
            claimed_ago: tick.now.saturating_sub(*expires_at),
        })
        .collect();
    PeersView {
        sharing: true,
        instance: tick.instance,
        ticket: tick.ticket.clone(),
        connectivity: tick.connectivity,
        claims,
        lapsed,
        unreachable,
        unreadable,
        skipped,
    }
}

/// The records this tick may list: both polls merged by instance, newest
/// sequence winning, nothing past its window, and at most [`MAX_RECORDS`].
/// Returns the kept records in instance-key order and how many were left out.
fn merge_records(
    local: &[PresenceRecord],
    peer: Option<&[PresenceRecord]>,
    now: u64,
    own: InstanceKey,
) -> (Vec<(InstanceKey, Presence)>, usize) {
    let mut merged: BTreeMap<InstanceKey, Presence> = BTreeMap::new();
    let sources = local
        .iter()
        .chain(peer.into_iter().flat_map(|records| records.iter()));
    for record in sources {
        let presence = *record.presence();
        if presence.instance == own || presence.expires_at <= now {
            continue;
        }
        match merged.get(&presence.instance) {
            Some(held) if held.sequence >= presence.sequence => {}
            _ => {
                merged.insert(presence.instance, presence);
            }
        }
    }
    let overflow = merged.len().saturating_sub(MAX_RECORDS);
    let kept = merged.into_iter().take(MAX_RECORDS).collect();
    (kept, overflow)
}
