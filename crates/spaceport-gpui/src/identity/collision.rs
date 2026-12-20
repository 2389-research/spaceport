// ABOUTME: ID-02's collision suffix: base-32 characters of the stable key, and their allocation.
// ABOUTME: One window keeps an allocated suffix while the pane that earned it exists.

//! The final visible labels of the reachable agent panes in one window —
//! folded groups included — compared on their normalized text alone, with no
//! colour and no ornament. A label that names its own pane, shows a tab number
//! and reads like nothing else holds no suffix; every other label, and every
//! one of a set that reads alike, takes a middle dot and at least two
//! unambiguous base-32 characters taken from the stable key, never from the
//! label, and the code extends while the collision persists.
//!
//! Two owners whose keys share a full 32-bit digest can never be told apart by
//! a derived code at any length, so they take an independent reserved local
//! code instead. A title that reads like another pane's finished label is only
//! visible once the suffix is on, so a last bounded pass compares the shown
//! texts and extends the later owner's code until they differ.
//!
//! [`Suffixes`] is the window's allocation. It answers the same set in any
//! order with the same codes, so reordering, resizing, filtering and folding
//! change no suffix, and an owner keeps the code it holds for as long as it
//! stays in the set: a collision going away does not take a suffix off the
//! screen, and a code is dropped only when its owner leaves.

use std::collections::{BTreeMap, BTreeSet};

use super::allocator::Owner;
use super::hash::owner_hash;
use super::label::{Label, normalize};

/// The base-32 alphabet a derived code is written in: no `I`, `L`, `O` or `U`,
/// so no two codes a reader sees are read alike.
const ALPHABET: &[u8; 32] = b"0123456789ABCDEFGHJKMNPQRSTVWXYZ";

/// The shortest code: two characters, as ID-02 requires.
pub(crate) const SHORTEST: usize = 2;

/// The longest code: seven characters carry 35 bits, so every bit of a 32-bit
/// digest is written before a code stops extending.
pub(crate) const LONGEST: usize = 7;

/// The lowercase letters a reserved local code is written with. No derived
/// code can be read as one, because every character of a derived code is an
/// upper-case base-32 digit.
const RESERVED_LETTERS: usize = 26;

/// The two-letter reserved codes one group of alike labels can hold. Past this
/// the group has more tied owners than any layout draws, and the last code is
/// repeated rather than the pass spinning.
const RESERVED_CODES: usize = RESERVED_LETTERS * RESERVED_LETTERS;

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

/// One window's suffixes: the code each owner holds while it stays in the entries.
#[derive(Clone, Debug, Default)]
pub(crate) struct Suffixes {
    /// The code each owner holds, by owner.
    held: BTreeMap<Owner, String>,
}

#[cfg(test)]
impl Suffixes {
    /// How many owners hold a suffix, so a test can prove a preview allocates
    /// none of its window's.
    pub(crate) fn count(&self) -> usize {
        self.held.len()
    }
}

impl Suffixes {
    /// A window that has allocated no suffix yet.
    pub(crate) fn new() -> Self {
        Self::default()
    }

    /// The code `owner` holds, while its pane stays in the entries.
    pub(crate) fn held(&self, owner: &Owner) -> Option<&str> {
        self.held.get(owner).map(String::as_str)
    }

    /// Holds `code` for `owner` so a later resolve keeps it, as when an
    /// elision recheck has to tell two visible labels apart (AX-02).
    pub(crate) fn hold(&mut self, owner: Owner, code: String) {
        self.held.insert(owner, code);
    }

    /// The code for every entry, in the order the entries are given, and
    /// `None` for a label that names its own pane, shows a tab number and
    /// reads like nothing else. An owner that already holds a code keeps it for
    /// as long as it stays in the entries, and a code is dropped only when its
    /// owner leaves.
    pub(crate) fn resolve(&mut self, entries: &[(Owner, Label)]) -> Vec<Option<String>> {
        let mut codes: Vec<Option<String>> = vec![None; entries.len()];
        for group in alike(entries) {
            place(entries, &group, &self.held, &mut codes);
        }
        settle(entries, &mut codes);
        for (index, (owner, _)) in entries.iter().enumerate() {
            if let Some(code) = &codes[index] {
                self.held.insert(owner.clone(), code.clone());
            }
        }
        let present: BTreeSet<&Owner> = entries.iter().map(|(owner, _)| owner).collect();
        self.held.retain(|owner, _| present.contains(owner));
        codes
    }
}

/// The entries that read alike, by normalized label, each group in the order
/// its entries were given. This is the label before a suffix; the texts a
/// reader finally sees are settled afterwards.
fn alike(entries: &[(Owner, Label)]) -> Vec<Vec<usize>> {
    let mut groups: BTreeMap<String, Vec<usize>> = BTreeMap::new();
    for (index, (_, label)) in entries.iter().enumerate() {
        groups.entry(label.normalized()).or_default().push(index);
    }
    groups.into_values().collect()
}

/// Gives every entry of one group of alike labels its code. A group is
/// answered in canonical key order, so the same set always hands out the same
/// codes, and an owner that already holds one keeps it: that is what keeps a
/// suffix on the screen after its collision goes away.
fn place(
    entries: &[(Owner, Label)],
    group: &[usize],
    held: &BTreeMap<Owner, String>,
    codes: &mut [Option<String>],
) {
    if group.len() == 1 {
        let index = group[0];
        if !entries[index].1.needs_suffix() && !held.contains_key(&entries[index].0) {
            return;
        }
    }
    let mut order = group.to_vec();
    order.sort_by(|&left, &right| entries[left].0.cmp(&entries[right].0));
    let digests: Vec<u32> = order
        .iter()
        .map(|&index| digest(&entries[index].0))
        .collect();
    let mut taken: BTreeSet<String> = BTreeSet::new();
    for &index in &order {
        let Some(code) = held.get(&entries[index].0) else {
            continue;
        };
        if taken.insert(code.clone()) {
            codes[index] = Some(code.clone());
        }
    }
    for (&index, &digest) in order.iter().zip(&digests) {
        if codes[index].is_some() {
            continue;
        }
        let code = if shared(&digests, digest) {
            next_reserved(&taken)
        } else {
            free(digest, &taken)
        };
        taken.insert(code.clone());
        codes[index] = Some(code);
    }
}

/// The texts a reader finally sees, made distinct. A label is compared with
/// the labels around it before a suffix is added, so a title that reads like
/// another pane's finished label is visible only here: the later owner's code
/// extends until the two texts differ. Canonical key order and the stable key
/// decide every answer, and each round can only extend a code, so one round per
/// entry settles the set.
pub(super) fn settle(entries: &[(Owner, Label)], codes: &mut [Option<String>]) {
    let mut order: Vec<usize> = (0..entries.len()).collect();
    order.sort_by(|&left, &right| entries[left].0.cmp(&entries[right].0));
    for _ in 0..entries.len() {
        let mut shown: BTreeSet<String> = BTreeSet::new();
        let mut changed = false;
        for &index in &order {
            let text = shown_text(&entries[index].1, codes[index].as_deref());
            if shown.insert(text) {
                continue;
            }
            let Some(extended) = extend(
                &entries[index].0,
                &entries[index].1,
                codes[index].as_deref(),
                &shown,
            ) else {
                continue;
            };
            shown.insert(shown_text(&entries[index].1, Some(&extended)));
            codes[index] = Some(extended);
            changed = true;
        }
        if !changed {
            break;
        }
    }
}

/// The text ID-02 compares for one entry: the label with the code the window
/// gave it, its whitespace collapsed and its letters lowercased.
fn shown_text(label: &Label, code: Option<&str>) -> String {
    normalize(&label.shown(code))
}

/// The first code of `owner`'s key, longer than the one it holds, whose text no
/// entry of `shown` already reads. `None` once the whole digest is written.
fn extend(
    owner: &Owner,
    label: &Label,
    held: Option<&str>,
    shown: &BTreeSet<String>,
) -> Option<String> {
    let digest = digest(owner);
    let shortest = held.map_or(SHORTEST, |code| code.chars().count() + 1);
    (shortest..=LONGEST)
        .map(|length| code(digest, length))
        .find(|candidate| !shown.contains(&shown_text(label, Some(candidate))))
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

/// The first reserved local code the group has not taken, counted in canonical
/// key order among the tied owners of one label.
fn next_reserved(taken: &BTreeSet<String>) -> String {
    (0..RESERVED_CODES)
        .map(reserved)
        .find(|candidate| !taken.contains(candidate))
        .unwrap_or_else(|| reserved(0))
}

/// The reserved local code a full digest tie takes: two lowercase letters,
/// counted in canonical key order among the tied owners of one label.
fn reserved(index: usize) -> String {
    let first = char::from(b'a' + ((index / RESERVED_LETTERS) % RESERVED_LETTERS) as u8);
    let second = char::from(b'a' + (index % RESERVED_LETTERS) as u8);
    [first, second].into_iter().collect()
}
