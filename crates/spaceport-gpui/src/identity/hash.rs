//! The owner hash `H` and a treatment's detail seed `D` of §10 (H-01, H-02).
//!
//! Both read one byte encoding — the compact JSON array
//! `["sp-id-v1", scope, id, salt]` — through one arithmetic: FNV-1a over those
//! bytes, then the two avalanche multiplies. Only the salt separates them: `0`
//! for the owner hash, the published treatment number `1…75` for its detail
//! seed. Probing a slot never changes the salt.
//!
//! A port needs no JSON library. The escaping below is `JSON.stringify`'s for
//! a string, non-ASCII scalars stay UTF-8, and the salt is written as a plain
//! decimal integer. Every shift is logical and every multiply wraps at 32 bits,
//! so the same bytes give the same `u32` on every client.
//!
//! The hash is a visual seed and grants no authority over a session: keys
//! compare by scope and ID, never by their hash, and two keys may share one.

use std::cmp::Ordering;

/// The scheme tag every hash tuple starts with.
const SCHEME: &str = "sp-id-v1";

/// The published treatments, numbered `1…=75`.
pub(crate) const TREATMENTS: u8 = 75;

/// FNV-1a's 32-bit offset basis and prime (§10 H-02).
const FNV_OFFSET: u32 = 2_166_136_261;
const FNV_PRIME: u32 = 16_777_619;

/// The two avalanche multiplies of §10 H-02, each with the shift it XORs by.
const AVALANCHE: [(u32, u32); 2] = [(0x7feb_352d, 16), (0x846c_a68b, 15)];

/// The lowercase hex digits a control's `\u00xx` escape ends with.
const HEX: [u8; 16] = *b"0123456789abcdef";

/// A published treatment number, `1…=75`.
///
/// The number is both the salt of the treatment's detail seed and the input
/// its permutation is generated from, so it is checked once here instead of
/// being trusted at each use. Zero is not a treatment: it is the owner salt.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub(crate) struct Treatment(u8);

impl Treatment {
    /// The treatment numbered `number`, or `None` outside `1…=75`.
    pub(crate) fn new(number: u8) -> Option<Self> {
        (1..=TREATMENTS).contains(&number).then_some(Self(number))
    }

    /// The number the sheets, the picker and the settings file publish.
    pub(crate) fn number(self) -> u8 {
        self.0
    }
}

/// One owner: the stable scope and ID of §04, the pair every hash is taken
/// over. Two keys can share a hash; they are never equal, and the allocator
/// holds at most one slot for each.
#[derive(Clone, Debug, Hash, PartialEq, Eq)]
pub(crate) struct Key {
    scope: String,
    id: String,
}

impl Key {
    pub(crate) fn new(scope: impl Into<String>, id: impl Into<String>) -> Self {
        Self {
            scope: scope.into(),
            id: id.into(),
        }
    }

    pub(crate) fn scope(&self) -> &str {
        &self.scope
    }

    pub(crate) fn id(&self) -> &str {
        &self.id
    }

    /// The owner hash `H`: this key's tuple hashed with salt `0`.
    pub(crate) fn hash(&self) -> u32 {
        owner_hash(&self.scope, &self.id)
    }
}

impl Ord for Key {
    /// Canonical key order — the escaped bytes of the scope, then of the ID —
    /// so a simultaneous batch's order is the same on every client (§11 H-04)
    /// and does not depend on which characters JSON escaping rewrites.
    fn cmp(&self, other: &Self) -> Ordering {
        escaped(&self.scope)
            .chain(escaped(&self.id))
            .cmp(escaped(&other.scope).chain(escaped(&other.id)))
    }
}

impl PartialOrd for Key {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

/// The owner hash `H` of `scope` and `id` (§10 H-02): the tuple with salt `0`.
pub(crate) fn owner_hash(scope: &str, id: &str) -> u32 {
    hash(&tuple(scope, id, 0))
}

/// The detail seed `D` of one owner in one treatment (§11 H-05): the same
/// tuple with the published treatment number as its salt.
pub(crate) fn detail_seed(key: &Key, treatment: Treatment) -> u32 {
    hash(&tuple(key.scope(), key.id(), u32::from(treatment.number())))
}

/// The exact bytes hashed (§10 H-01): compact JSON in UTF-8, with no BOM,
/// spaces or trailing newline.
pub(crate) fn tuple(scope: &str, id: &str, salt: u32) -> Vec<u8> {
    let mut bytes = Vec::with_capacity(32 + scope.len() + id.len());
    bytes.extend_from_slice(b"[\"");
    bytes.extend_from_slice(SCHEME.as_bytes());
    bytes.extend_from_slice(b"\",\"");
    bytes.extend(escaped(scope));
    bytes.extend_from_slice(b"\",\"");
    bytes.extend(escaped(id));
    bytes.extend_from_slice(b"\",");
    bytes.extend_from_slice(salt.to_string().as_bytes());
    bytes.push(b']');
    bytes
}

/// FNV-1a over `bytes`, then the two avalanche multiplies, all wrapping at 32
/// bits and all shifting logically (§10 H-02).
fn hash(bytes: &[u8]) -> u32 {
    let mut h = bytes.iter().fold(FNV_OFFSET, |h, &byte| {
        (h ^ u32::from(byte)).wrapping_mul(FNV_PRIME)
    });
    for (multiplier, shift) in AVALANCHE {
        h = (h ^ (h >> shift)).wrapping_mul(multiplier);
    }
    h ^ (h >> 16)
}

/// The bytes `JSON.stringify` writes between the quotes of `value`.
///
/// A quote, a backslash and the five named escapes keep their two-character
/// form, the other C0 controls become `\u00xx`, and every other scalar — a
/// non-ASCII one included — is written as itself.
fn escaped(value: &str) -> Escaped<'_> {
    Escaped {
        chars: value.chars(),
        bytes: [0; 6],
        at: 0,
        len: 0,
    }
}

struct Escaped<'a> {
    chars: std::str::Chars<'a>,
    /// The bytes of the scalar being emitted, filled up to `len`.
    bytes: [u8; 6],
    at: usize,
    len: usize,
}

impl Escaped<'_> {
    fn fill(&mut self, bytes: &[u8]) -> usize {
        self.bytes[..bytes.len()].copy_from_slice(bytes);
        bytes.len()
    }
}

impl Iterator for Escaped<'_> {
    type Item = u8;

    fn next(&mut self) -> Option<u8> {
        while self.at == self.len {
            let scalar = self.chars.next()?;
            self.at = 0;
            self.len = match scalar {
                '"' => self.fill(b"\\\""),
                '\\' => self.fill(b"\\\\"),
                '\u{8}' => self.fill(b"\\b"),
                '\u{c}' => self.fill(b"\\f"),
                '\n' => self.fill(b"\\n"),
                '\r' => self.fill(b"\\r"),
                '\t' => self.fill(b"\\t"),
                control if u32::from(control) < 0x20 => {
                    let code = u32::from(control) as usize;
                    self.bytes = *b"\\u0000";
                    self.bytes[4] = HEX[code >> 4];
                    self.bytes[5] = HEX[code & 0xf];
                    self.bytes.len()
                }
                other => {
                    let mut utf8 = [0; 4];
                    self.fill(other.encode_utf8(&mut utf8).as_bytes())
                }
            };
        }
        let byte = self.bytes[self.at];
        self.at += 1;
        Some(byte)
    }
}
