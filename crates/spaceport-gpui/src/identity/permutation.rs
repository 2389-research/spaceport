// ABOUTME: The per-treatment permutation P and the renderer inputs R, F, C, E and D (PRD H-03, H-05).
// ABOUTME: P comes from one seeded five-element Fisher-Yates pass; nothing here reseeds.

//! One treatment is one published style, 1 through 75. For treatment `T` the
//! permutation `P` of `[0, 1, 2, 3, 4]` is drawn from the PRD's generator:
//! `n` starts at `13071 + 107k` with `k = T - 1`, and each draw advances
//! `n = (n × 16807) mod 2147483647` and takes `u = (n - 1) / 2147483646`.
//! The divide and the product are IEEE doubles, as the PRD's reference writes
//! them, and the product `n × 16807` is 64-bit.
//!
//! From an accepted dye index `R` (0 through 19) the renderer reads
//! `F = P[R mod 5]`, `C = (floor(R / 5) + R mod 5) mod 4` and `E = F + 5C`,
//! which addresses a 20-entry design table in which each `(F, C)` pair occurs
//! exactly once. `D` is the detail seed for the same owner at the same
//! treatment.

use super::allocator::Assignment;
use super::hash::detail_seed;

/// How many treatments the PRD publishes.
pub(crate) const TREATMENTS: u8 = 75;

/// Where treatment 1's generator starts, before any draw advances it.
const GENERATOR_START: u64 = 13_071;

/// The generator's step between treatments.
const GENERATOR_STEP: u64 = 107;

/// The generator's multiplier.
const GENERATOR_MULTIPLIER: u64 = 16_807;

/// The generator's modulus, `2^31 - 1`. The multiplier is coprime with it, so
/// the stream never reaches zero and visits every non-zero residue.
const GENERATOR_MODULUS: u64 = 2_147_483_647;

/// One of the 75 published treatments, 1 through 75 (PRD §10).
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub(crate) struct Treatment(u8);

impl Treatment {
    /// The treatment numbered `number`, or `None` outside 1 through 75.
    pub(crate) const fn new(number: u8) -> Option<Self> {
        if number >= 1 && number <= TREATMENTS {
            Some(Self(number))
        } else {
            None
        }
    }

    /// The published number, 1 through 75.
    pub(crate) const fn number(self) -> u8 {
        self.0
    }

    /// The permutation `P` this treatment draws (PRD H-03). Every client can
    /// use the same constant table instead; this is the derivation it comes
    /// from.
    pub(crate) fn permutation(self) -> [u8; 5] {
        let mut permutation = [0, 1, 2, 3, 4];
        let mut n = GENERATOR_START + GENERATOR_STEP * u64::from(self.0 - 1);
        for i in (1..=4usize).rev() {
            n = (n * GENERATOR_MULTIPLIER) % GENERATOR_MODULUS;
            let u = (n - 1) as f64 / (GENERATOR_MODULUS - 1) as f64;
            let j = (u * (i + 1) as f64).floor() as usize;
            permutation.swap(i, j);
        }
        permutation
    }
}

/// What one draw reads for an owner at one treatment (PRD H-05).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct Inputs {
    /// `C`: the cut, 0 through 3, which changes a second physical feature.
    pub(crate) cut: u8,
    /// `D`: the detail seed, `Hash(scope, id, T)`, for local grain and texture.
    pub(crate) detail: u32,
    /// `R`: the dye index, 0 through 19, reused in every treatment.
    pub(crate) dye: u8,
    /// `F`: the form, 0 through 4, read from `P[R mod 5]`.
    pub(crate) form: u8,
    /// `E`: the direct index `F + 5C` into a 20-entry design table.
    pub(crate) index: u8,
}

impl Inputs {
    /// The renderer inputs for `scope` and `id` at `treatment`, reading the
    /// dye index of the owner's accepted `assignment`.
    pub(crate) fn of(scope: &str, id: &str, treatment: Treatment, assignment: Assignment) -> Self {
        let permutation = treatment.permutation();
        let dye = assignment.dye;
        let form = permutation[usize::from(dye % 5)];
        let cut = (dye / 5 + dye % 5) % 4;
        Self {
            cut,
            detail: detail_seed(scope, id, treatment.number()),
            dye,
            form,
            index: form + 5 * cut,
        }
    }
}
