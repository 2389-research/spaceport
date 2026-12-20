//! The branches a seed grows, and the silhouette it may not touch: the
//! recognition test B1 exists for, read on the model's own output.

use super::*;
use crate::about::Scene;
use crate::about::model::branch;

/// The seed the kit pins, and one that differs from it in a single bit.
const OTHER: u32 = SEED ^ 1;

/// B1's recognition test: two seeds leave the four bundles the reader identifies
/// the scene by alone — the variation is confined to branches off them, each from
/// the late fibres and each opening one or two angular levels — while the branches
/// themselves answer the seed.
#[test]
fn the_bundles_hold_while_the_branches_answer_the_seed() {
    let one = generative().branches(Scene::DeepPacket);
    let other = Model::new(Mode::Generative(Seed::fixed(OTHER)), false).branches(Scene::DeepPacket);
    assert!(!one.is_empty(), "the seed grew nothing at all");
    assert_ne!(one, other, "the seed made no difference");
    for branch in one.iter().chain(other.iter()) {
        assert!(
            branch.channel < branch::BUNDLES,
            "a branch grew off bundle {}",
            branch.channel
        );
        assert!(
            (0.60..=0.78).contains(&branch.root),
            "a branch left the late fibres at {}",
            branch.root
        );
        assert!(
            (1..=2).contains(&branch.levels),
            "a branch opened {} levels",
            branch.levels
        );
    }
}

/// The same seed grows the same branches on every frame and on every launch:
/// nothing about the plan is drawn afresh, so a redraw never changes the picture.
#[test]
fn a_seed_grows_the_same_branches_every_time() {
    let model = generative();
    let first = model.branches(Scene::DeepPacket);
    for _ in 0..8 {
        assert_eq!(model.branches(Scene::DeepPacket), first);
    }
}

/// The plan spreads over all four bundles rather than leaving one bare, which
/// keeps the side branches a variation of the picture rather than a replacement
/// for part of it. This pins the plan `branch::plan` grows, not a PRD rule: the
/// PRD fixes the root interval, the level count and the segment cap, and leaves
/// how many roots a bundle grows to the drawing that grows them.
#[test]
fn every_bundle_grows_a_branch() {
    for seed in 0..16u32 {
        let plan = Model::new(Mode::Generative(Seed::fixed(SEED ^ seed)), false)
            .branches(Scene::DeepPacket);
        for channel in 0..branch::BUNDLES {
            assert!(
                plan.iter().any(|branch| branch.channel == channel),
                "seed {seed} left bundle {channel} bare"
            );
        }
    }
}

/// The cap the PRD sets holds for every seed: the branches of a plan add up to
/// no more short segments than the drawing may carry.
#[test]
fn a_plan_stays_inside_the_segment_cap() {
    for seed in 0..64u32 {
        let plan = Model::new(Mode::Generative(Seed::fixed(SEED ^ seed)), false)
            .branches(Scene::DeepPacket);
        let segments: usize = plan.iter().map(Branch::segments).sum();
        assert!(segments <= branch::MOST, "seed {seed} added {segments}");
    }
}

/// The baseline grows nothing: a box with B1 off draws the scene it always drew.
#[test]
fn the_baseline_grows_no_branches() {
    let model = Model::new(Mode::Baseline, false);
    for scene in Scene::ALL {
        assert!(model.branches(scene).is_empty(), "{scene:?} grew branches");
    }
}
