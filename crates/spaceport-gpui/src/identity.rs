// ABOUTME: The session identity's model: owner keys, labels, states, requests, the two sizes and Callsign's art.
// ABOUTME: Holds GPUI types only in `sign` and `paint`, which draw what the model already decided.
//!
//! The session identity of PRD Draft 2.0 (§04, §05, §09, §10–§12, §15, §26) as
//! logic and Callsign's painter: no preference, no window and no motion. Each
//! module does one job, and every later slice reads them instead of recomputing
//! them.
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
//! - [`state`] is ID-03's one decision: given the presented frame's proof, the
//!   requested and committed owners, the connection and the corner's other
//!   claimants, which of the five states the corner is in, the one thing it
//!   paints and whether that may animate.
//! - [`request`] is ID-04's local generation: when it advances, and the
//!   predicate that discards a lookup, an art completion or a pointer release
//!   that comes back for a window that has moved on.
//! - [`display`] composes one identity at each of the two sizes VS-02 asks for,
//!   so a density change repaints the same resolved facts, and [`measure`] fits
//!   a list to the room a pane leaves by measuring its text, giving back the
//!   plate, the box the mark is clipped to and the hit geometry in one result.
//! - [`signs`] is §26's table of the 24 published sign paths, indexed directly by
//!   `sign`, and [`outline`] reads one into contours and fits its 32-unit view
//!   box into the mark's box without stretching. Data and plain geometry: no
//!   file is read, because the painter runs on the UI thread.
//! - [`sign`] builds the path those contours draw for GPUI, filled by the
//!   even-odd rule that keeps a hole a hole, and caches it per sign and box.
//! - [`palette`] is §15's colour: the 20 session dyes, Callsign's ground and its
//!   two inks, and the colour modes that re-derive them from the design's own
//!   tonal values, so a session never differs by hue alone.
//! - [`paint`] draws that plate, box and list as Callsign builds it: the washed
//!   plate, the sign in the dye on its opaque stock, the folded tab's bare
//!   silhouette and the shared text path. It holds GPUI types with [`sign`] and
//!   decides nothing — every colour, size and form was decided before it was
//!   called — and it moves nothing: the reveal, the fold handoff and the working
//!   bars are later slices'.
//!
//! Nothing here reads a clock, a title, a palette or a list position to decide
//! anything: `H`, `D` and `P` come from the scope, the ID, the salt and the
//! treatment alone, and the painter only draws what it is handed. The hash is a
//! visual seed and grants no authority over a session, and neither a state nor a
//! generation does: only a presented frame proves which pane the corner may
//! name.

// The identity layer lands before a window holds it: each piece says which
// slice reads it, so an allowance outlives only the wait it was written for.
// A4's display and measure and B2's painter are the first readers of several,
// and nothing outside this module calls the painter yet: the fit ladder (#1375)
// is what places the badge in a window, so an entry here keeps its allowance
// until that call lands.
#[allow(
    dead_code,
    reason = "2026-12-20: B2 draws the accepted slot's art; the window draws it (#1375)"
)]
pub(crate) mod allocator;
#[allow(
    dead_code,
    reason = "2026-12-19: A5 allocates the window's suffixes (#1372)"
)]
pub(crate) mod collision;
#[allow(
    dead_code,
    reason = "2026-12-19: A4 composes one identity at each of the two sizes (#1371)"
)]
pub(crate) mod display;
#[allow(
    dead_code,
    reason = "2026-12-19: A5 restores the window's saved identity map (#1372)"
)]
pub mod error;
#[allow(
    dead_code,
    reason = "2026-12-19: A5 hashes the owners whose slots and suffixes it allocates (#1372)"
)]
pub(crate) mod hash;
#[allow(
    dead_code,
    reason = "2026-12-19: A4 composes the headline, host, tab and compact name (#1371)"
)]
pub(crate) mod label;
#[allow(
    dead_code,
    reason = "2026-12-19: A4 and B2 fit the corner's list, plate and mask to a pane (#1371)"
)]
pub(crate) mod measure;
#[allow(
    dead_code,
    reason = "2026-12-20: B2 reads a sign's path data into the contours it fits (#1374)"
)]
pub(crate) mod outline;
#[allow(
    dead_code,
    reason = "2026-12-19: A5 binds a resolved owner to a presented pane (#1372)"
)]
pub(crate) mod owner;
#[allow(
    dead_code,
    reason = "2026-12-20: B2 draws Callsign's plate, sign and list; the window draws it (#1375)"
)]
pub(crate) mod paint;
#[allow(
    dead_code,
    reason = "2026-12-20: B2 derives the session's dye, ground and tinted stops (#1374)"
)]
pub(crate) mod palette;
#[allow(
    dead_code,
    reason = "2026-12-20: a treatment that reads F, C and E draws them; Callsign indexes the sign (#1374)"
)]
pub(crate) mod permutation;
#[allow(
    dead_code,
    reason = "2026-12-19: A5 advances the window's request generation (#1372)"
)]
pub(crate) mod request;
#[allow(
    dead_code,
    reason = "2026-12-20: B2 builds the sign's path for the box it is drawn in (#1374)"
)]
pub(crate) mod sign;
#[allow(
    dead_code,
    reason = "2026-12-20: B2 indexes the 24 signs by the sign a slot assigns (#1374)"
)]
pub(crate) mod signs;
#[allow(
    dead_code,
    reason = "2026-12-19: A5 asks the corner what it may claim, and paints that (#1372)"
)]
pub(crate) mod state;
#[cfg(test)]
mod tests;
