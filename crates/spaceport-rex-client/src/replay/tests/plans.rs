// ABOUTME: Draw faults from fixed seeds and reject plans a capture cannot carry.
// ABOUTME: Keep a named plan importable as a committed regression.

use super::*;

#[::std::prelude::v1::test]
fn a_seeded_plan_repeats_and_resolves_for_every_seed() -> crate::Result<()> {
    for fixture in corpus() {
        for seed in 0..64 {
            let plan = Plan::seeded(&fixture, seed)?;
            assert_eq!(plan, Plan::seeded(&fixture, seed)?, "seed {seed}");
            assert_eq!(plan.seed(), Some(seed));
            assert!(plan.injection(&fixture)?.is_some(), "seed {seed}");
        }
    }
    Ok(())
}

#[::std::prelude::v1::test]
fn a_plan_naming_no_checkpoint_is_rejected() {
    let fixture = capture("epoch-empty");
    let plan = Plan::at("absent", Fault::HalfOpen);
    assert!(matches!(
        plan.injection(&fixture),
        Err(Error::Unknown(name)) if name == "absent"
    ));
}

#[::std::prelude::v1::test]
fn a_fault_is_rejected_where_the_capture_cannot_carry_it() {
    let fixture = capture("epoch-empty");
    // Losing a write is only defined on the client's side of the exchange.
    let wrong_side = Plan::at("welcome", Fault::LossBeforeWrite);
    assert!(matches!(
        wrong_side.injection(&fixture),
        Err(Error::Inapplicable(Fault::LossBeforeWrite))
    ));
    // A reorder needs a second server frame behind its checkpoint.
    let last = Plan::at("list-reply", Fault::Reorder);
    assert!(matches!(
        last.injection(&fixture),
        Err(Error::Fault(Fault::Reorder))
    ));
    assert!(
        Plan::at("status-reply", Fault::Reorder)
            .injection(&fixture)
            .is_ok_and(|injection| injection.is_some())
    );
}

#[::std::prelude::v1::test]
fn every_drawable_fault_is_named_once() {
    let names: Vec<&str> = Fault::ALL.iter().copied().map(Fault::name).collect();
    let mut unique = names.clone();
    unique.sort_unstable();
    unique.dedup();
    assert_eq!(
        unique.len(),
        names.len(),
        "two drawable faults share a name"
    );
    for name in names {
        assert!(!name.is_empty(), "a drawable fault has an empty name");
        assert!(
            name.chars()
                .all(|letter| letter.is_ascii_lowercase() || letter == '-'),
            "{name} is not one lowercase word of dashes"
        );
    }
}

#[::std::prelude::v1::test]
fn a_clean_plan_injects_nothing() -> crate::Result<()> {
    for fixture in corpus() {
        assert_eq!(Plan::Clean.injection(&fixture)?, None);
        assert_eq!(Plan::Clean.seed(), None);
    }
    Ok(())
}
