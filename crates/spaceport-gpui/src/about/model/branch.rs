//! What a seed grows on Deep Packet's fibres: the side branches a reader can
//! recognise from one drawing in the next, and the four bundles the seed never
//! touches.
//!
//! This is the one place B1 varies a scene's own geometry, and it is deliberately
//! narrow, because a preset has to stay recognisable across seeds: the four
//! bundles leaving the nameplate are the picture — their routes, their packets,
//! the plug and the shutter all come from the scene's own equations and know
//! nothing of a seed — while the branches put out from the late fibres are what
//! answers the seed. A seed that moved a bundle would change the silhouette a
//! reader identifies the scene by, which is exactly what the recognition test
//! forbids.
//!
//! A plan is a pure function of the scene key: the same key grows the same
//! branches on every frame and on every launch that pinned the same seed, and
//! the choices it draws are numbered rather than drawn afresh.

use super::{feature, sample};

/// The bundles that leave Deep Packet's nameplate: the silhouette every seed
/// keeps, whatever it grows off them.
pub(in crate::about) const BUNDLES: u8 = 4;

/// The stretch of a bundle's route a branch may leave from: the late fibres,
/// past the nameplate's plug and short of the shutter.
const ROOTS: (f32, f32) = (0.60, 0.78);

/// The most angular levels one branch opens — the PRD's "one or two angular
/// levels" — and the number of short segments one level is drawn with. The
/// segment count is provisional: the PRD caps a plan at [`MOST`] and fixes the
/// root interval and the level count, but does not fix how many short segments
/// a level is drawn with, so #1410 (the transition, which draws them) may retune
/// it.
const LEVELS: u8 = 2;
pub(in crate::about) const SEGMENTS: usize = 6;

/// The most short segments the branches of one plan may add up to: the kit's cap
/// on a variation that must not bury the drawing it varies.
pub(in crate::about) const MOST: usize = 2048;

/// One branch a seed grows off a bundle.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct Branch {
    /// The bundle it leaves.
    pub(crate) channel: u8,
    /// How many angular levels it opens: one or two.
    pub(crate) levels: u8,
    /// How far along the bundle's route its root sits, 0 at the nameplate and 1
    /// at the shutter.
    pub(crate) root: f32,
}

impl Branch {
    /// The short segments the branch adds to the drawing.
    pub(crate) fn segments(&self) -> usize {
        SEGMENTS * usize::from(self.levels)
    }
}

/// The branches `key` grows, bundle by bundle and root by root: every bundle
/// grows one or two off the late fibres, each opening one or two angular levels,
/// and the plan stops short of [`MOST`] segments.
///
/// Provisional in one respect, flagged for #1410: the PRD fixes the root
/// interval ([`ROOTS`]), "one or two angular levels" ([`LEVELS`]) and the
/// [`MOST`] cap, and says incoming residual points anchor branch roots — it
/// does not fix how many roots a bundle grows, so "one or two" here is this
/// model's reading until #1410 anchors them on the residue. A plan is pure in
/// the key, so it cannot express that anchoring today.
pub(in crate::about) fn plan(key: u32) -> Vec<Branch> {
    let mut branches: Vec<Branch> = Vec::new();
    let mut choice = 0;
    let mut segments = 0;
    for channel in 0..BUNDLES {
        let roots = 1 + pick(key, &mut choice, 2);
        for _ in 0..roots {
            let branch = Branch {
                channel,
                levels: 1 + pick(key, &mut choice, u32::from(LEVELS)) as u8,
                root: ROOTS.0 + (ROOTS.1 - ROOTS.0) * roll(key, &mut choice),
            };
            if segments + branch.segments() > MOST {
                return branches;
            }
            segments += branch.segments();
            branches.push(branch);
        }
    }
    branches
}

/// The share the next decision behind `key` gives, and the count it leaves for
/// the one after it.
fn roll(key: u32, choice: &mut u32) -> f32 {
    let at = *choice;
    *choice += 1;
    sample(feature(key, at))
}

/// One of `count` the next decision behind `key` picks.
fn pick(key: u32, choice: &mut u32, count: u32) -> u32 {
    (roll(key, choice) * count as f32) as u32
}
