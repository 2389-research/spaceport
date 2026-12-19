// ABOUTME: The session identity's pure model: owner keys, labels, hash, permutation and slots.
// ABOUTME: Holds no GPUI type, so a later slice or a second consumer reads one assignment.
//!
//! The session identity of PRD Draft 2.0 (§04, §10–§12) as logic only: no
//! painting, no preference and no window. Five pieces do the work, and every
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
//! - [`owner`] turns a pane on either backend into one typed owner key: Herdr 1
//!   reads its agent record and Core reads its own terminal address, and the
//!   two key types never convert into one another.
//! - [`label`] is ID-01's precedence for the label a reader sees, read from the
//!   records the sidebar paints, and [`collision`] is ID-02's base-32 suffix
//!   telling two alike labels apart, allocated for the window lifetime.
//!
//! Nothing here reads a clock, a title, a palette or a list position: `H`,
//! `D` and `P` come from the scope, the ID, the salt and the treatment alone.
//! The hash is a visual seed and grants no authority over a session.

// The identity layer lands before a window holds it: each piece says which
// slice reads it, so an allowance outlives only the wait it was written for.
#[allow(
    dead_code,
    reason = "2026-12-19: A4 derives the artwork from the accepted slot (#1371)"
)]
pub(crate) mod allocator;
#[allow(
    dead_code,
    reason = "2026-12-19: A4 allocates the window's suffixes (#1371)"
)]
pub(crate) mod collision;
#[allow(
    dead_code,
    reason = "2026-12-19: A4 restores the window's saved identity map (#1371)"
)]
pub mod error;
#[allow(
    dead_code,
    reason = "2026-12-19: A4 hashes the owner it paints (#1371)"
)]
pub(crate) mod hash;
#[allow(
    dead_code,
    reason = "2026-12-19: A4 paints the headline, host, tab and compact name (#1371)"
)]
pub(crate) mod label;
#[allow(
    dead_code,
    reason = "2026-12-19: A3 binds a resolved owner to a presented pane (#1370)"
)]
pub(crate) mod owner;
#[allow(
    dead_code,
    reason = "2026-12-19: A4 draws the treatment's form and cut (#1371)"
)]
pub(crate) mod permutation;
#[cfg(test)]
mod tests;
