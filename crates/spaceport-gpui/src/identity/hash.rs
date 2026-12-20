// ABOUTME: The session identity hashes: the owner hash H and the detail seed D (PRD H-01, H-02).
// ABOUTME: One FNV-1a pass over the compact JSON tuple, then the two avalanche multiplies.

//! The same tuple must give the same unsigned 32-bit result on every client.
//!
//! The tuple is `["sp-id-v1",scope,id,salt]`, encoded as UTF-8 with no BOM, no
//! spaces and no trailing newline, and string-escaped exactly as
//! `JSON.stringify` escapes it. The salt is 0 for the owner hash `H` and the
//! published treatment number for its detail seed `D`; probing never changes
//! the salt.

/// The scheme tag every tuple starts with (PRD H-01).
pub(crate) const SCHEME: &str = "sp-id-v1";

/// FNV-1a's 32-bit offset basis.
const OFFSET_BASIS: u32 = 2_166_136_261;

/// FNV-1a's 32-bit prime.
const PRIME: u32 = 16_777_619;

/// The first avalanche multiplier: `h ^= h >> 16`, then multiply.
const AVALANCHE_HIGH: u32 = 0x7feb_352d;

/// The second avalanche multiplier: `h ^= h >> 15`, then multiply.
const AVALANCHE_LOW: u32 = 0x846c_a68b;

/// The owner hash `H`: the tuple with salt 0 (PRD H-01, H-02).
pub(crate) fn owner_hash(scope: &str, id: &str) -> u32 {
    hash(scope, id, 0)
}

/// The detail seed `D` for `treatment`: the tuple with the published
/// treatment number as its salt (PRD H-01).
pub(crate) fn detail_seed(scope: &str, id: &str, treatment: u8) -> u32 {
    hash(scope, id, u32::from(treatment))
}

/// The compact JSON array of `fields`, as `JSON.stringify` writes it: no
/// spaces, the same string escaping, and every non-ASCII scalar kept whole. A
/// production adapter writes its scope this way, so the runtime, the endpoint
/// and the workspace cannot run into one another (PRD H-01).
pub(crate) fn json_array(fields: &[&str]) -> String {
    let mut array = String::new();
    array.push('[');
    for (index, field) in fields.iter().enumerate() {
        if index > 0 {
            array.push(',');
        }
        write_json_string(&mut array, field);
    }
    array.push(']');
    array
}

/// The bytes the hash consumes: `["sp-id-v1",scope,id,salt]` as
/// `JSON.stringify` writes it, in UTF-8 with no BOM and no trailing newline.
pub(crate) fn tuple_bytes(scope: &str, id: &str, salt: u32) -> Vec<u8> {
    let mut tuple = String::with_capacity(SCHEME.len() + scope.len() + id.len() + 32);
    tuple.push('[');
    write_json_string(&mut tuple, SCHEME);
    tuple.push(',');
    write_json_string(&mut tuple, scope);
    tuple.push(',');
    write_json_string(&mut tuple, id);
    tuple.push(',');
    tuple.push_str(&salt.to_string());
    tuple.push(']');
    tuple.into_bytes()
}

/// FNV-1a over the tuple, then the two avalanche multipliers, wrapping all the
/// way; every shift is logical because the working type is unsigned.
fn hash(scope: &str, id: &str, salt: u32) -> u32 {
    let mut h = OFFSET_BASIS;
    for byte in tuple_bytes(scope, id, salt) {
        h = (h ^ u32::from(byte)).wrapping_mul(PRIME);
    }
    h = (h ^ (h >> 16)).wrapping_mul(AVALANCHE_HIGH);
    h = (h ^ (h >> 15)).wrapping_mul(AVALANCHE_LOW);
    h ^ (h >> 16)
}

/// Appends `value` inside JSON quotes as `JSON.stringify` writes them: the
/// quote and the backslash escaped, the five short escapes, `\u00xx` for every
/// other control character, and every other scalar — non-ASCII included — kept
/// as the UTF-8 it already is.
fn write_json_string(out: &mut String, value: &str) {
    out.push('"');
    for ch in value.chars() {
        match ch {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            '\u{0008}' => out.push_str("\\b"),
            '\u{000c}' => out.push_str("\\f"),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            '\t' => out.push_str("\\t"),
            control if u32::from(control) < 0x20 => {
                out.push_str(&format!("\\u{:04x}", u32::from(control)));
            }
            other => out.push(other),
        }
    }
    out.push('"');
}
