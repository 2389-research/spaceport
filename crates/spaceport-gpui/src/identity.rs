//! Session identity: the owner hash `H`, the treatment permutation `P` and the
//! slot allocator that gives one owner one accepted slot (PRD §10–§12,
//! H-01…H-06).
//!
//! The whole layer is pure logic. Nothing here paints, reads a preference or
//! names a GPUI type, so the same values can be lifted into a lower crate once
//! a second consumer needs them. Every later sub-slice — the backend adapters,
//! the state machine, the display lists and the treatments themselves — reads
//! these three values instead of recomputing them.
//!
//! What is stable for an owner, and what changes around it: the hash `H` comes
//! from the scoped key alone, the accepted slot — and so the sign and the dye
//! `R` — from the allocator that saw the owner first, and the form `F`, cut
//! `C`, design row `E` and detail seed `D` from the treatment the operator
//! picked. Choosing another treatment reinterprets the same slot; it never
//! reallocates it.

#![allow(
    dead_code,
    unused_imports,
    reason = "2026-12-19: A2–D7 import this layer; #1368 lands its logic first"
)]

mod allocator;
mod hash;
mod permutation;

pub(crate) use allocator::{Allocation, Allocator, DYES, SCHEME_VERSION, SIGNS, SLOTS, Saved};
pub(crate) use hash::{Key, TREATMENTS, Treatment, detail_seed};
pub(crate) use permutation::{permutation, renderer_inputs};
#[cfg(test)]
mod tests;
