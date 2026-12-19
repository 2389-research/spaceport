//! The slot allocator of §11 (H-04, H-06): one accepted slot per owner, kept
//! for that owner's lifetime.
//!
//! A raw hash modulo the dye count collides, so the collision is resolved
//! before anything is drawn and the winner is kept. The probe steps a stride
//! coprime with the slot count, so it visits every slot, and it stops at the
//! first slot that is free, whose dye is free while fewer than all dyes are in
//! use, and whose sign is free while fewer than all signs are in use. Past
//! twenty owners the dyes repeat — the 1,536 bookkeeping slots never implied
//! 1,536 recognizable pictures — and the visible disambiguator separates them.
//!
//! One writer per workspace across windows owns an `Allocator`. A key that is
//! already known — the same terminal mirrored in a second window — gets its
//! saved slot back instead of a second probe, a restored record keeps its slot
//! whatever order the records arrive in, and releasing one owner never rewrites
//! another's slot. Inside this type those rules are structural: every mutation
//! is one `&mut self` call that commits the first survivor before returning.

use super::hash::Key;
use std::collections::BTreeMap;

/// The bookkeeping slots a probe may visit (§11 H-04).
pub(crate) const SLOTS: u16 = 1536;

/// The probe stride: coprime with `SLOTS`, so the probe visits every slot.
const STRIDE: u64 = 197;

/// The signs a treatment draws, `sign = slot mod SIGNS` (§11 H-04).
pub(crate) const SIGNS: u8 = 24;

/// The dyes an owner may use, `R = sign mod DYES` (§11 H-04).
pub(crate) const DYES: u8 = 20;

/// The version of this assignment scheme, saved with each record so a later
/// algorithm migrates explicitly instead of reassigning live owners (§11 H-06).
pub(crate) const SCHEME_VERSION: u8 = 1;

/// An owner's accepted slot and the two indices every view of it reads.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct Allocation {
    dye: u8,
    sign: u8,
    slot: u16,
}

impl Allocation {
    /// The allocation a slot implies: the sign and the dye are derived from
    /// it, so a saved record needs only its slot.
    fn of(slot: u16) -> Self {
        let sign = (slot % u16::from(SIGNS)) as u8;
        Self {
            dye: sign % DYES,
            sign,
            slot,
        }
    }

    /// `R`: the dye index, distinct for every owner until the dyes run out.
    pub(crate) fn dye(self) -> u8 {
        self.dye
    }

    /// The sign index into a treatment's sign table.
    pub(crate) fn sign(self) -> u8 {
        self.sign
    }

    /// The bookkeeping slot, unique among the owners this allocator holds.
    pub(crate) fn slot(self) -> u16 {
        self.slot
    }

    /// The record to keep with the owner's active session state (§11 H-06).
    pub(crate) fn saved(self) -> Saved {
        Saved {
            scheme: SCHEME_VERSION,
            slot: self.slot,
        }
    }
}

/// A saved assignment: the scheme it was allocated under and the accepted
/// slot, from which the sign and the dye derive (§11 H-06).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct Saved {
    pub(crate) scheme: u8,
    pub(crate) slot: u16,
}

/// The accepted slots of one workspace's owners, and the occupancy the probe
/// reads (§11 H-04, H-06).
#[derive(Debug, Default)]
pub(crate) struct Allocator {
    /// How many records hold each dye `R`; past twenty owners a dye repeats.
    dyes: BTreeMap<u8, usize>,
    /// Saved records in canonical key order: one per owner, kept for as long
    /// as the owner is live or detached but resumable.
    records: BTreeMap<Key, Saved>,
    /// How many records hold each sign.
    signs: BTreeMap<u8, usize>,
    /// How many records hold each bookkeeping slot. A count rather than a
    /// flag, so a mirrored view of one terminal and the view it mirrors do not
    /// release each other's claim.
    slots: BTreeMap<u16, usize>,
}

impl Allocator {
    /// The accepted slot of `key`, probing for one first if the key is new.
    ///
    /// `None` only when all 1,536 slots are held; the caller then keeps unique
    /// text and static fallback art, as §11 H-06 asks.
    pub(crate) fn claim(&mut self, key: &Key) -> Option<Allocation> {
        self.claim_hashed(key, key.hash())
    }

    /// `claim` for an owner whose owner hash `H` is already known.
    ///
    /// The hash is a parameter so a test can hold it equal for two unequal
    /// keys and show the probe separating what a raw modulo would not.
    pub(crate) fn claim_hashed(&mut self, key: &Key, hash: u32) -> Option<Allocation> {
        if let Some(saved) = self.records.get(key) {
            return Some(Allocation::of(saved.slot));
        }
        let allocation = self.probe(hash)?;
        self.hold(key.clone(), allocation.saved());
        Some(allocation)
    }

    /// Claims a simultaneous batch of new owners in canonical key order, the
    /// order §11 H-04 gives a batch that carries no timestamps.
    ///
    /// A key the workspace has no room left for is reported with `None`.
    pub(crate) fn claim_batch(
        &mut self,
        keys: impl IntoIterator<Item = Key>,
    ) -> Vec<(Key, Option<Allocation>)> {
        let mut keys: Vec<Key> = keys.into_iter().collect();
        keys.sort();
        let mut claimed = Vec::with_capacity(keys.len());
        for key in keys {
            let allocation = self.claim(&key);
            claimed.push((key, allocation));
        }
        claimed
    }

    /// Restores a saved record for a live owner (§11 H-06).
    ///
    /// `None` when the record names another scheme or a slot this one does not
    /// have; the caller claims instead, and a real migration stays an explicit
    /// version of its own.
    pub(crate) fn restore(&mut self, key: Key, saved: Saved) -> Option<Allocation> {
        if saved.scheme != SCHEME_VERSION || saved.slot >= SLOTS {
            return None;
        }
        self.hold(key, saved);
        Some(Allocation::of(saved.slot))
    }

    /// Releases an owner that has definitively retired (§11 H-06).
    ///
    /// Only that owner's record and its counts go; every other owner keeps the
    /// slot it was given.
    pub(crate) fn release(&mut self, key: &Key) -> Option<Saved> {
        let saved = self.records.remove(key)?;
        self.uncount(saved);
        Some(saved)
    }

    /// Every saved record, in canonical key order, for keeping with the
    /// workspace's active session state (§11 H-06).
    pub(crate) fn records(&self) -> impl Iterator<Item = (&Key, Saved)> {
        self.records.iter().map(|(key, saved)| (key, *saved))
    }

    /// The first slot the probe survives (§11 H-04).
    fn probe(&self, hash: u32) -> Option<Allocation> {
        (0..u64::from(SLOTS)).find_map(|step| {
            // Widen before the remainder: the step carries the sum past 32 bits.
            let slot = ((u64::from(hash) + STRIDE * step) % u64::from(SLOTS)) as u16;
            let candidate = Allocation::of(slot);
            let dyes =
                self.dyes.len() == usize::from(DYES) || !self.dyes.contains_key(&candidate.dye);
            let signs =
                self.signs.len() == usize::from(SIGNS) || !self.signs.contains_key(&candidate.sign);
            let free = !self.slots.contains_key(&slot) && dyes && signs;
            free.then_some(candidate)
        })
    }

    /// Records `key` at `saved` and counts the claim.
    fn hold(&mut self, key: Key, saved: Saved) {
        if let Some(previous) = self.records.insert(key, saved) {
            self.uncount(previous);
        }
        let allocation = Allocation::of(saved.slot);
        *self.slots.entry(allocation.slot).or_default() += 1;
        *self.signs.entry(allocation.sign).or_default() += 1;
        *self.dyes.entry(allocation.dye).or_default() += 1;
    }

    /// Drops one record's claim on its slot, sign and dye.
    fn uncount(&mut self, saved: Saved) {
        let allocation = Allocation::of(saved.slot);
        release_count(&mut self.slots, allocation.slot);
        release_count(&mut self.signs, allocation.sign);
        release_count(&mut self.dyes, allocation.dye);
    }
}

/// Drops one holder from `counts`, forgetting the key its last holder held.
fn release_count<K: Ord>(counts: &mut BTreeMap<K, usize>, key: K) {
    let Some(count) = counts.get_mut(&key) else {
        return;
    };
    *count -= 1;
    if *count == 0 {
        counts.remove(&key);
    }
}
