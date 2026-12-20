// ABOUTME: The slot allocator: one accepted slot per owner, probed from H and kept for its lifetime.
// ABOUTME: Restores saved records before allocating, and never rewrites a survivor (PRD H-04, H-06).

//! A raw hash modulo 20 can collide, so the collision is resolved before
//! anything is drawn and the result is kept for the owner's lifetime.
//!
//! One allocator belongs to one workspace and is written by one writer across
//! windows. For probe `p` from 0 through 1535 it computes
//! `slot = (H + 197p) mod 1536`, `sign = slot mod 24` and `R = sign mod 20`;
//! it refuses a slot already held, refuses an `R` already in use while fewer
//! than 20 `R` values are in use, and refuses a `sign` already in use while
//! fewer than 24 signs are in use. The stride visits every slot, so 1536 held
//! slots is the only way a probe runs out, and then the caller keeps its
//! unique text and static fallback art.
//!
//! A record outlives a view of it: mirror views of one terminal share one
//! allocation, and an owner detached but still resumable stays reserved. Only
//! a definitive retirement frees a slot, and freeing one never moves the
//! owners that survive it.

use std::cmp::Ordering;
use std::collections::{BTreeMap, BTreeSet};

use super::error::Error;
use super::hash::owner_hash;

/// The bookkeeping slots a workspace allocates from (PRD H-04).
pub(crate) const SLOTS: u16 = 1536;

/// The probe stride. 197 is prime and does not divide 1536, so the probe
/// visits every slot.
pub(crate) const STRIDE: u16 = 197;

/// The signs the allocator keeps apart while fewer than 24 are in use.
pub(crate) const SIGNS: u8 = 24;

/// The forms — dye indices — the allocator keeps apart while fewer than 20 are
/// in use. Past 20 owners a form may repeat.
pub(crate) const FORMS: u8 = 20;

/// The scheme version every saved record carries (PRD H-06).
pub(crate) const SCHEME_VERSION: u32 = 1;

/// One owner in the shared session store: the scope and the opaque ID.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub(crate) struct Owner {
    /// The durable session UUID, or the pane ID and creation generation.
    pub(crate) id: String,
    /// The runtime, endpoint and workspace the owner belongs to, or the
    /// literal `spaceport-demo` for the §12 fixtures.
    pub(crate) scope: String,
}

impl Owner {
    /// The owner named by `scope` and `id`.
    pub(crate) fn new(scope: &str, id: &str) -> Self {
        Self {
            id: id.to_owned(),
            scope: scope.to_owned(),
        }
    }
}

/// Owners order by their canonical key bytes: the scope, then the ID, compared
/// byte for byte. A simultaneous batch is registered in this order so every
/// client picks the same collision winner (PRD H-04).
impl Ord for Owner {
    fn cmp(&self, other: &Self) -> Ordering {
        (self.scope.as_str(), self.id.as_str()).cmp(&(other.scope.as_str(), other.id.as_str()))
    }
}

impl PartialOrd for Owner {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

/// What the allocator accepts for one owner (PRD H-04, H-05).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct Assignment {
    /// `R`: the dye index, `sign mod 20`, 0 through 19.
    pub(crate) dye: u8,
    /// The sign, `slot mod 24`, 0 through 23.
    pub(crate) sign: u8,
    /// The accepted slot, 0 through 1535.
    pub(crate) slot: u16,
}

impl Assignment {
    /// The accepted assignment for `slot`, or `None` for a slot the allocator
    /// does not have.
    pub(crate) fn of(slot: u16) -> Option<Self> {
        if slot >= SLOTS {
            return None;
        }
        let sign = (slot % u16::from(SIGNS)) as u8;
        Some(Self {
            dye: sign % FORMS,
            sign,
            slot,
        })
    }
}

/// A record as H-06 persists it: the scheme version, the opaque owner
/// reference and the accepted slot.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct SavedRecord {
    /// The owner's opaque ID.
    pub(crate) id: String,
    /// The scheme version that wrote the record.
    pub(crate) scheme: u32,
    /// The owner's scope.
    pub(crate) scope: String,
    /// The slot the owner accepted.
    pub(crate) slot: u16,
}

/// One owner's accepted slot and how many views hold it.
#[derive(Clone, Debug)]
struct Entry {
    /// Mirror views of the terminal plus the owner itself.
    references: u32,
    /// The accepted slot.
    slot: u16,
}

/// The slots one workspace's live owners hold.
#[derive(Clone, Debug, Default)]
pub(crate) struct Allocator {
    owners: BTreeMap<Owner, Entry>,
}

impl Allocator {
    /// An allocator that holds no owner yet: the cold start before any saved
    /// record is restored.
    pub(crate) fn new() -> Self {
        Self::default()
    }

    /// Rebuilds the allocator from saved records: each owner comes back
    /// holding its accepted slot, and the occupancy is counted from the
    /// records themselves rather than trusted from an index (PRD H-06).
    /// Only a map that cannot be represented is refused: another scheme
    /// version, a slot past the last one, two records on one slot and one
    /// owner twice. Everything else the records state is kept as written — a
    /// saved slot is never reassigned.
    pub(crate) fn restore(records: &[SavedRecord]) -> Result<Self, Error> {
        let mut allocator = Self::new();
        for record in records {
            if record.scheme != SCHEME_VERSION {
                return Err(Error::Scheme {
                    found: record.scheme,
                    wanted: SCHEME_VERSION,
                });
            }
            let assignment = Assignment::of(record.slot).ok_or(Error::Slot {
                slot: record.slot,
                slots: SLOTS,
            })?;
            let owner = Owner::new(&record.scope, &record.id);
            if allocator.owners.contains_key(&owner) {
                return Err(Error::Duplicate {
                    id: record.id.clone(),
                    scope: record.scope.clone(),
                });
            }
            if allocator
                .owners
                .values()
                .any(|entry| entry.slot == assignment.slot)
            {
                return Err(Error::Taken {
                    slot: assignment.slot,
                });
            }
            allocator.owners.insert(
                owner,
                Entry {
                    references: 1,
                    slot: assignment.slot,
                },
            );
        }
        Ok(allocator)
    }

    /// The records to persist for the owners held now, in canonical key order.
    pub(crate) fn save(&self) -> Vec<SavedRecord> {
        self.owners
            .iter()
            .map(|(owner, entry)| SavedRecord {
                id: owner.id.clone(),
                scheme: SCHEME_VERSION,
                scope: owner.scope.clone(),
                slot: entry.slot,
            })
            .collect()
    }

    /// The accepted assignment for `owner`: an owner already held keeps the
    /// slot it has, and a new owner takes the first slot the probe accepts.
    /// `None` only when every slot is held (PRD H-06: the caller then keeps
    /// unique text and static fallback art).
    pub(crate) fn allocate(&mut self, owner: &Owner) -> Option<Assignment> {
        let hash = owner_hash(&owner.scope, &owner.id);
        self.place(owner, hash)
    }

    /// Allocates for `owner` from a caller's chosen hash instead of its own.
    /// This is the test double for two unequal owners that share `H`: the
    /// probe, not the hash, is what keeps them apart (PRD H-02).
    #[cfg(test)]
    pub(crate) fn allocate_with_hash(&mut self, owner: &Owner, hash: u32) -> Option<Assignment> {
        self.place(owner, hash)
    }

    /// Registers owners that arrived together and carry no timestamps: the
    /// batch is ordered by canonical key bytes first, so every client gives
    /// the same owner the same collision winner (PRD H-04). The answers come
    /// back in the order the batch was given.
    pub(crate) fn allocate_simultaneous(&mut self, owners: &[Owner]) -> Vec<Option<Assignment>> {
        let mut order: Vec<usize> = (0..owners.len()).collect();
        order.sort_by(|left, right| owners[*left].cmp(&owners[*right]));
        let mut answers = vec![None; owners.len()];
        for index in order {
            answers[index] = self.allocate(&owners[index]);
        }
        answers
    }

    /// The slot `owner` already holds, without allocating one.
    pub(crate) fn assignment(&self, owner: &Owner) -> Option<Assignment> {
        let entry = self.owners.get(owner)?;
        Assignment::of(entry.slot)
    }

    /// How many views hold `owner`'s allocation, or `None` when it holds none.
    pub(crate) fn references(&self, owner: &Owner) -> Option<u32> {
        self.owners.get(owner).map(|entry| entry.references)
    }

    /// Adds a reference to an owner already allocated — a mirror view of the
    /// same terminal, or a session kept for resume — and gives the assignment
    /// it shares. `None` when the owner holds no slot.
    pub(crate) fn retain(&mut self, owner: &Owner) -> Option<Assignment> {
        let entry = self.owners.get_mut(owner)?;
        entry.references = entry.references.saturating_add(1);
        Assignment::of(entry.slot)
    }

    /// Drops one reference. A detached owner stays reserved, so this never
    /// frees its slot: only [`Self::retire`] does (PRD H-06). Gives whether
    /// the owner holds a slot at all.
    pub(crate) fn release(&mut self, owner: &Owner) -> bool {
        let Some(entry) = self.owners.get_mut(owner) else {
            return false;
        };
        entry.references = entry.references.saturating_sub(1);
        true
    }

    /// Retires an owner definitively: its slot is freed and every survivor
    /// keeps its own (PRD H-06). Gives whether the owner held a slot.
    pub(crate) fn retire(&mut self, owner: &Owner) -> bool {
        self.owners.remove(owner).is_some()
    }

    /// Holds `owner` at the first slot `hash`'s probe accepts, or answers the
    /// slot it already holds.
    fn place(&mut self, owner: &Owner, hash: u32) -> Option<Assignment> {
        if let Some(entry) = self.owners.get(owner) {
            return Assignment::of(entry.slot);
        }
        let assignment = self.probe(hash)?;
        self.owners.insert(
            owner.clone(),
            Entry {
                references: 1,
                slot: assignment.slot,
            },
        );
        Some(assignment)
    }

    /// The first slot the probe accepts for `hash` (PRD H-04).
    fn probe(&self, hash: u32) -> Option<Assignment> {
        let held = self.held();
        for step in 0..u32::from(SLOTS) {
            let slot =
                ((u64::from(hash) + u64::from(STRIDE) * u64::from(step)) % u64::from(SLOTS)) as u16;
            let sign = (slot % u16::from(SIGNS)) as u8;
            let dye = sign % FORMS;
            if held.slots.contains(&slot) {
                continue;
            }
            if held.dyes.len() < usize::from(FORMS) && held.dyes.contains(&dye) {
                continue;
            }
            if held.signs.len() < usize::from(SIGNS) && held.signs.contains(&sign) {
                continue;
            }
            return Some(Assignment { dye, sign, slot });
        }
        None
    }

    /// Which slots, signs and dye indices the owners held now occupy.
    fn held(&self) -> Held {
        let mut held = Held::default();
        for entry in self.owners.values() {
            held.slots.insert(entry.slot);
            let sign = (entry.slot % u16::from(SIGNS)) as u8;
            held.signs.insert(sign);
            held.dyes.insert(sign % FORMS);
        }
        held
    }
}

/// The occupancy of one workspace, counted from the owners it holds.
#[derive(Default)]
struct Held {
    /// The dye indices in use.
    dyes: BTreeSet<u8>,
    /// The signs in use.
    signs: BTreeSet<u8>,
    /// The slots in use.
    slots: BTreeSet<u16>,
}
