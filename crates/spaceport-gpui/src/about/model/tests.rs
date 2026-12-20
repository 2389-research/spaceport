//! What B1's model is pinned on: the kit's own golden vectors for the scene
//! keys, the ring-gap remapping, the fade weights and the interpolation; the
//! pointer's admission rule and its bounds; the residue a committed switch
//! carries; and the branches a seed grows without touching the bundles under
//! them.

#![allow(clippy::expect_used)]

use super::*;

mod branches;
mod check;
mod echo;
mod key;
mod orbit;
mod pointer;
mod receipt;
mod reflector;
mod residue;
mod ribbon;
mod root;
mod sky;
mod spark;
mod stake;
mod strand;

/// The seed `spec/geometry.json` pins, which every golden here is measured
/// against.
const SEED: u32 = 0x2389;

/// A model with B1 running on that seed, with its frame moving: the state a
/// session hands the model once a reader has asked for the model at all.
fn generative() -> Model {
    Model::new(Mode::Generative(Seed::fixed(SEED)), false)
}

/// A point of the geometry a scene put on the stage, at `index` of the run a
/// test presents: every field of a [`Sample`] answers its index, so a test can
/// say which point went where.
fn point_at(index: usize) -> Sample {
    Sample {
        channel: index as u8 % 4,
        feature: index as u32,
        point: Point {
            x: index as f32 / 100.,
            y: index as f32 / 200.,
        },
        tangent: index as f32 / 10.,
    }
}
