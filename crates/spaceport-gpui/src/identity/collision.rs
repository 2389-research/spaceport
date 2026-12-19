// ABOUTME: ID-02's collision suffix: base-32 characters of the stable key, and their allocation.
// ABOUTME: One window keeps an allocated suffix while the pane that needs it exists.

//! The final visible labels of the reachable agent panes in one window —
//! folded groups included — compared on their normalized text alone, with no
//! colour and no ornament. A label nothing reads alike holds no suffix; two
//! that do take a middle dot and at least two unambiguous base-32 characters
//! taken from the stable key, never from the label, and the code extends while
//! the collision persists.
//!
//! Two owners whose keys share a full 32-bit digest can never be told apart by
//! a derived code at any length, so they take an independent reserved local
//! code instead.
//!
//! [`Suffixes`] is the window's allocation. It answers the same set in any
//! order with the same codes, so reordering, resizing, filtering and folding
//! change no suffix, and an owner keeps the code it holds for as long as it
//! needs one.

use std::collections::{BTreeMap, BTreeSet};

use super::allocator::Owner;
use super::hash::owner_hash;
use super::label::Label;

/// The base-32 alphabet a derived code is written in: no `I`, `L`, `O` or `U`,
/// so no two codes a reader sees are read alike.
const ALPHABET: &[u8; 32] = b"0123456789ABCDEFGHJKMNPQRSTVWXYZ";

/// The shortest code: two characters, as ID-02 requires.
pub(crate) const SHORTEST: usize = 2;

/// The longest code: seven characters carry 35 bits, so every bit of a 32-bit
/// digest is written before a code stops extending.
const LONGEST: usize = 7;

/// The lowercase letters a reserved local code is written with. No derived
/// code can be read as one, because every character of a derived code is an
/// upper-case base-32 digit.
const RESERVED_LETTERS: usize = 26;

/// `length` base-32 characters of `hash`, least significant digit first, so a
/// code that extends keeps the characters it already had. A request shorter
/// than [`SHORTEST`] is answered at two and one past [`LONGEST`] at seven.
pub(crate) fn code(hash: u32, length: usize) -> String {
    (0..length.clamp(SHORTEST, LONGEST))
        .map(|index| {
            let digit = (hash >> (5 * index)) & 0x1f;
            char::from(ALPHABET[digit as usize])
        })
        .collect()
}

/// One window's suffixes: the code each owner holds while its label reads like
/// another's.
#[derive(Debug, Default)]
pub(crate) struct Suffixes {
    /// The code each owner holds, by owner.
    held: BTreeMap<Owner, String>,
}

impl Suffixes {
    /// A window that has allocated no suffix yet.
    pub(crate) fn new() -> Self {
        Self::default()
    }

    /// The code for every entry, in the order the entries are given, and
    /// `None` for a label that reads like nothing else and names its own pane.
    /// An owner that has gone, or that no longer needs a code, gives its own
    /// up.
    pub(crate) fn resolve(&mut self, entries: &[(Owner, Label)]) -> Vec<Option<String>> {
        let mut codes: Vec<Option<String>> = vec![None; entries.len()];
        for group in alike(entries) {
            self.place(entries, &group, &mut codes);
        }
        let mut needed: BTreeSet<Owner> = BTreeSet::new();
        for (index, (owner, _)) in entries.iter().enumerate() {
            if codes[index].is_some() {
                needed.insert(owner.clone());
            }
        }
        self.held.retain(|owner, _| needed.contains(owner));
        codes
    }

    /// Gives every entry of one group of alike labels its code. The group is
    /// answered in canonical key order, so the same set always hands out the
    /// same codes, and a code held already is kept.
    fn place(&mut self, entries: &[(Owner, Label)], group: &[usize], codes: &mut [Option<String>]) {
        if group.len() == 1 && !entries[group[0]].1.unnamed {
            return;
        }
        let mut order = group.to_vec();
        order.sort_by(|&left, &right| entries[left].0.cmp(&entries[right].0));
        let digests: Vec<u32> = order
            .iter()
            .map(|&index| digest(&entries[index].0))
            .collect();
        let mut taken: BTreeSet<String> = BTreeSet::new();
        for (&index, &digest) in order.iter().zip(&digests) {
            if shared(&digests, digest) {
                continue;
            }
            let Some(held) = self.held.get(&entries[index].0) else {
                continue;
            };
            if taken.insert(held.clone()) {
                codes[index] = Some(held.clone());
            }
        }
        let mut ties = 0;
        for (&index, &digest) in order.iter().zip(&digests) {
            if codes[index].is_some() {
                continue;
            }
            let code = if shared(&digests, digest) {
                ties += 1;
                reserved(ties - 1)
            } else {
                free(digest, &taken)
            };
            taken.insert(code.clone());
            codes[index] = Some(code.clone());
            self.held.insert(entries[index].0.clone(), code);
        }
    }
}

/// The entries that read alike, by normalized label, in the order their
/// entries were given.
fn alike(entries: &[(Owner, Label)]) -> Vec<Vec<usize>> {
    let mut groups: BTreeMap<String, Vec<usize>> = BTreeMap::new();
    for (index, (_, label)) in entries.iter().enumerate() {
        groups.entry(label.normalized()).or_default().push(index);
    }
    groups.into_values().collect()
}

/// One owner's stable hash, which a suffix is derived from. Never the label.
fn digest(owner: &Owner) -> u32 {
    owner_hash(&owner.scope, &owner.id)
}

/// Whether two owners of one group share `digest`, so no code derived from it
/// can tell them apart whatever its length.
fn shared(digests: &[u32], digest: u32) -> bool {
    digests.iter().filter(|other| **other == digest).count() > 1
}

/// The shortest code of `digest` that no other owner of the group holds. Seven
/// characters hold the whole digest, so two different digests never share one.
fn free(digest: u32, taken: &BTreeSet<String>) -> String {
    (SHORTEST..=LONGEST)
        .map(|length| code(digest, length))
        .find(|candidate| !taken.contains(candidate))
        .unwrap_or_else(|| code(digest, LONGEST))
}

/// The reserved local code a full digest tie takes: two lowercase letters,
/// counted in canonical key order among the tied owners of one label.
fn reserved(index: usize) -> String {
    let first = char::from(b'a' + ((index / RESERVED_LETTERS) % RESERVED_LETTERS) as u8);
    let second = char::from(b'a' + (index % RESERVED_LETTERS) as u8);
    [first, second].into_iter().collect()
}
