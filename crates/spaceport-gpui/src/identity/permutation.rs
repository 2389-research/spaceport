//! A treatment's permutation `P` and the renderer inputs it feeds (§10 H-03,
//! §11 H-05).
//!
//! `P` reorders a treatment's five forms, and its two tables are read by index
//! from the owner's dye. Everything here is derived from the published
//! treatment number alone: no time, title, palette or list position reseeds
//! it, so the same owner draws the same form, cut and design row on every
//! client and every launch. A renderer that draws several values from the
//! stream must keep its call order, because the stream is the atlas's, not a
//! general-purpose random source.

use super::hash::{Key, Treatment, detail_seed};

/// The order one treatment draws its five forms in (§10 H-03): `P[i]` is the
/// form drawn at position `i`.
pub(crate) type Permutation = [u8; 5];

/// How many forms a treatment offers, and so how many positions `P` reorders.
pub(crate) const FORMS: u8 = 5;

/// How many cuts a form offers (§11 H-05).
pub(crate) const CUTS: u8 = 4;

/// The stream's first state and the state each later treatment adds (§10).
const FIRST_STATE: u64 = 13_071;
const STATE_PER_TREATMENT: u64 = 107;

/// The generator's multiplier and modulus (§10 H-03): Lehmer's minimal
/// standard, `2^31 - 1`, so every state is below a signed 32-bit integer.
const MULTIPLIER: u64 = 16_807;
const MODULUS: u64 = 2_147_483_647;

/// The form order of one treatment (§10 H-03): Fisher–Yates over five
/// positions, drawing from a stream seeded by the treatment number.
pub(crate) fn permutation(treatment: Treatment) -> Permutation {
    let mut stream = Stream {
        state: FIRST_STATE + STATE_PER_TREATMENT * u64::from(treatment.number() - 1),
    };
    let mut permutation = [0, 1, 2, 3, 4];
    for position in (1..FORMS).rev() {
        let drawn = stream.below(u32::from(position) + 1);
        permutation.swap(usize::from(position), drawn as usize);
    }
    permutation
}

/// The five inputs a treatment draws from for one owner (§11 H-05): `R`, `F`,
/// `C`, `E` and `D`.
///
/// `R` is the owner's dye `Allocation::dye`, which no treatment changes; `F`,
/// `C` and `E` follow from the treatment's permutation; `D` is the treatment's
/// own salt. `E` addresses a 20-entry design table, and each `(F, C)` pair
/// occurs exactly once for `R = 0…19`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct RendererInputs {
    /// `C`: the cut of the form, `0…=3`.
    pub(crate) cut: u8,
    /// `D`: the fine-detail seed, `Hash(scope, id, T)`.
    pub(crate) detail: u32,
    /// `R`: the dye index, the same in every treatment.
    pub(crate) dye: u8,
    /// `E`: the design-table row, `F + 5C`.
    pub(crate) entry: u8,
    /// `F`: the form, `P[R mod 5]`.
    pub(crate) form: u8,
}

/// The renderer inputs of one owner in one treatment (§11 H-05).
pub(crate) fn renderer_inputs(key: &Key, treatment: Treatment, dye: u8) -> RendererInputs {
    let form = permutation(treatment)[usize::from(dye % FORMS)];
    let cut = (dye / FORMS + dye % FORMS) % CUTS;
    RendererInputs {
        cut,
        detail: detail_seed(key, treatment),
        dye,
        entry: form + FORMS * cut,
        form,
    }
}

/// The atlas's 31-bit stream, `n = (n × 16807) mod 2147483647` (§10 H-03).
///
/// The product is widened to 64 bits and the draw is `floor((n - 1) /
/// 2147483646 × span)`, so a port matches the atlas without floating point. A
/// zero state would repeat itself forever, so it draws zero — a constant
/// stream, which is what keeps a port's permutation equal to the atlas's.
struct Stream {
    state: u64,
}

impl Stream {
    /// The next integer in `0..span`.
    fn below(&mut self, span: u32) -> u32 {
        self.state = (self.state * MULTIPLIER) % MODULUS;
        if self.state == 0 {
            return 0;
        }
        let span = u64::from(span);
        ((self.state - 1) * span / (MODULUS - 1)) as u32
    }
}
