// ABOUTME: The session identity's pure model: owner hash, treatment permutation and slot allocator.
// ABOUTME: Holds no GPUI type, so a later slice or a second consumer reads one assignment.
//!
//! The session identity of PRD Draft 2.0 (§10–§12) as logic only: no
//! painting, no preference and no window. Three pieces do the work, and every
//! later slice reads them instead of recomputing them.
//!
//! - [`hash`] turns an owner's scope and opaque ID into the owner hash `H`,
//!   and into the detail seed `D` for one treatment. The tuple
//!   `["sp-id-v1",scope,id,salt]` is encoded exactly as `JSON.stringify`
//!   writes it, so every client hashes the same bytes.
//! - [`permutation`] turns a treatment number into the five-element
//!   permutation `P`, and from an accepted dye index `R` into the renderer
//!   inputs `F`, `C`, `E` and `D`.
//! - [`allocator`] gives one owner one accepted slot for its lifetime: the
//!   probe from `H`, the saved record and the occupancy of every slot now
//!   held. 20 owners take 20 distinct forms; after that a form may repeat,
//!   and a full workspace keeps its text and its fallback art.
//!
//! Nothing here reads a clock, a title, a palette or a list position: `H`,
//! `D` and `P` come from the scope, the ID, the salt and the treatment alone.
//! The hash is a visual seed and grants no authority over a session.

#![allow(
    dead_code,
    reason = "2026-12-19: A2 wires the identity layer in (#1369); A1 lands the pure model and its fixtures first (g1368)"
)]

pub(crate) mod allocator;
pub(crate) mod error;
pub(crate) mod hash;
pub(crate) mod permutation;
#[cfg(test)]
mod tests;
