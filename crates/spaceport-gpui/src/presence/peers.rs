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
    DirectoryError, InstanceKey, KnownInstances, MAX_CLOCK_SKEW_SECS, MAX_RECORDS, Poll, Presence,
    PresenceRecord,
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

/// The claims, lapses and accepted sequence floors carried from earlier
/// ticks, so a peer that leaves a standing claim and reaches its expiry
/// becomes a lapsed row, an older sequence replayed across ticks is refused,
/// and every table stays bounded.
#[derive(Debug, Default)]
pub(crate) struct PeerHistory {
    /// Accepted instances and the newest sequence opened from each.
    known: KnownInstances,
    /// Each instance's last opened standing claim, so the same claim polled
    /// again while still in its window stands without re-opening.
    seen: BTreeMap<InstanceKey, Presence>,
    /// Instances whose last record lapsed, by that record's expiry.
    lapsed: BTreeMap<InstanceKey, u64>,
}

#[cfg(test)]
impl PeerHistory {
    pub(crate) fn seen_len(&self) -> usize {
        self.seen.len()
    }

    pub(crate) fn lapsed_len(&self) -> usize {
        self.lapsed.len()
    }

    pub(crate) fn known_len(&self) -> usize {
        self.known.len()
    }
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
        history.known = KnownInstances::new();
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
    let mut unreadable = tick.local.unreadable() + answered.map_or(0, Poll::unreadable);
    let mut skipped = tick.local.skipped() + answered.map_or(0, Poll::skipped);
    // This instance is not its own peer: its own record must never become a
    // claim row, a lapsed row, or one of the records past the limit.
    history.seen.remove(&tick.instance);
    history.lapsed.remove(&tick.instance);
    history.known.forget(tick.instance);
    let merged = merge_records(
        history,
        tick.local.records(),
        answered.map(Poll::records),
        tick.now,
        tick.instance,
    );
    unreadable += merged.rejected;
    skipped += merged.overflow;
    let standing_keys: BTreeSet<InstanceKey> = merged
        .standing
        .iter()
        .map(|(instance, _)| *instance)
        .collect();
    let mut claims = Vec::with_capacity(merged.standing.len());
    for (instance, presence) in merged.standing {
        history.seen.insert(instance, presence);
        history.lapsed.remove(&instance);
        claims.push(ClaimRow {
            instance,
            counts: presence.counts,
            renews_in: presence.expires_at.saturating_sub(tick.now),
        });
    }
    update_history(history, &standing_keys, tick.now);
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

/// The result of verifying and merging one tick's local and peer records.
struct Merged {
    standing: Vec<(InstanceKey, Presence)>,
    rejected: usize,
    overflow: usize,
}

/// The records this tick may list: both polls merged by instance, newest
/// sequence winning, verified through [`PresenceRecord::open`] against
/// `history.known` so tampered, over-long, future-skewed, or replayed records
/// are rejected, nothing past its window, and at most [`MAX_RECORDS`].
fn merge_records(
    history: &mut PeerHistory,
    local: &[PresenceRecord],
    peer: Option<&[PresenceRecord]>,
    now: u64,
    own: InstanceKey,
) -> Merged {
    let mut candidates: BTreeMap<InstanceKey, PresenceRecord> = BTreeMap::new();
    let mut rejected = 0;
    let sources = local
        .iter()
        .chain(peer.into_iter().flat_map(|records| records.iter()));
    for record in sources {
        let presence = record.presence();
        if presence.instance == own {
            continue;
        }
        if !record.signature_matches() || !record.lifetime_valid() {
            rejected += 1;
            continue;
        }
        if !record.issued_within_skew(now) {
            tracing::warn!(
                instance = %presence.instance,
                issued_at = presence.issued_at,
                now,
                max_clock_skew_secs = MAX_CLOCK_SKEW_SECS,
                "rejected presence record issued too far ahead of local clock"
            );
            rejected += 1;
            continue;
        }
        if presence.expires_at <= now {
            continue;
        }
        match candidates.get(&presence.instance) {
            Some(held) if held.presence().sequence > presence.sequence => {}
            Some(held)
                if held.presence().sequence == presence.sequence
                    && history.seen.get(&presence.instance) != Some(presence) => {}
            _ => {
                candidates.insert(presence.instance, *record);
            }
        }
    }
    let mut standing = Vec::new();
    let mut overflow = 0;
    for (instance, record) in candidates {
        if standing.len() >= MAX_RECORDS {
            overflow += 1;
            continue;
        }
        if history.seen.get(&instance) == Some(record.presence()) {
            standing.push((instance, *record.presence()));
            continue;
        }
        match open_candidate(&mut history.known, &record, now) {
            Some(presence) => standing.push((instance, presence)),
            None => rejected += 1,
        }
    }
    Merged {
        standing,
        rejected,
        overflow,
    }
}

/// Verifies `record` through [`PresenceRecord::open`], remembering a brand-new
/// instance only if the record actually passes every check.
fn open_candidate(
    known: &mut KnownInstances,
    record: &PresenceRecord,
    now: u64,
) -> Option<Presence> {
    let instance = record.presence().instance;
    let was_known = known.newest(instance).is_some();
    if !was_known {
        known.remember(instance);
    }
    match record.open(known, now) {
        Ok(presence) => Some(*presence),
        Err(_) => {
            if !was_known {
                known.forget(instance);
            }
            None
        }
    }
}

/// Transitions expired claims from `seen` to `lapsed`, drops stale lapsed rows,
/// and bounds `seen`, `lapsed`, and `known` so untrusted peers cannot grow
/// memory without bound.
fn update_history(history: &mut PeerHistory, standing_keys: &BTreeSet<InstanceKey>, now: u64) {
    let lapsed_now: Vec<InstanceKey> = history
        .seen
        .iter()
        .filter(|(instance, presence)| {
            !standing_keys.contains(instance) && presence.expires_at <= now
        })
        .map(|(instance, _)| *instance)
        .collect();
    for instance in lapsed_now {
        if let Some(presence) = history.seen.remove(&instance) {
            history.lapsed.insert(instance, presence.expires_at);
        }
    }
    bound_seen(&mut history.seen, standing_keys);
    history
        .lapsed
        .retain(|_, expires_at| now.saturating_sub(*expires_at) <= LAPSED_RETENTION_SECS);
    bound_lapsed(&mut history.lapsed);
    history.known.retain(|instance, _| {
        history.seen.contains_key(&instance) || history.lapsed.contains_key(&instance)
    });
}

/// Keeps `seen` within [`MAX_RECORDS`], preserving every key standing on this
/// tick and evicting the earliest-expiring non-standing keys first.
fn bound_seen(seen: &mut BTreeMap<InstanceKey, Presence>, standing_keys: &BTreeSet<InstanceKey>) {
    if seen.len() <= MAX_RECORDS {
        return;
    }
    let excess = seen.len() - MAX_RECORDS;
    let mut evictable: Vec<(u64, InstanceKey)> = seen
        .iter()
        .filter(|(instance, _)| !standing_keys.contains(instance))
        .map(|(instance, presence)| (presence.expires_at, *instance))
        .collect();
    evictable.sort_unstable();
    for (_, instance) in evictable.into_iter().take(excess) {
        seen.remove(&instance);
    }
}

/// Keeps `lapsed` within [`MAX_RECORDS`], evicting the oldest lapsed rows first.
fn bound_lapsed(lapsed: &mut BTreeMap<InstanceKey, u64>) {
    if lapsed.len() <= MAX_RECORDS {
        return;
    }
    let excess = lapsed.len() - MAX_RECORDS;
    let mut oldest: Vec<(u64, InstanceKey)> = lapsed
        .iter()
        .map(|(instance, expires_at)| (*expires_at, *instance))
        .collect();
    oldest.sort_unstable();
    for (_, instance) in oldest.into_iter().take(excess) {
        lapsed.remove(&instance);
    }
}
