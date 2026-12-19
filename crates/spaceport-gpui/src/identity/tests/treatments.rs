// ABOUTME: Pins the per-treatment permutation P to the 75 printed sheets, and the renderer inputs to theirs.
// ABOUTME: Covers the treatment range, the design table bijection and the detail seed D.
use super::*;

use fixtures::{FIRST, FIXTURES, SCOPE};
use permutation::{Inputs, TREATMENTS, Treatment};

/// The permutation every printed sheet states, treatment 01 through 75, in
/// the PRD's sheet order. `24310` is `[2, 4, 3, 1, 0]`.
const SHEETS: [&str; 75] = [
    "24310", "24310", "32410", "13420", "14320", "14320", "24130", "42130", "21430", "21340",
    "21340", "31240", "31240", "42310", "24310", "32410", "13420", "14320", "14320", "34120",
    "42130", "42130", "21430", "21340", "31240", "31240", "42310", "24310", "32410", "32410",
    "13420", "14320", "14320", "42130", "42130", "21430", "21340", "31240", "31240", "32140",
    "24310", "24310", "32410", "13420", "14320", "14320", "24130", "42130", "21430", "21430",
    "21340", "31240", "31240", "24310", "24310", "32410", "13420", "14320", "14320", "34120",
    "42130", "42130", "21430", "21340", "31240", "31240", "24310", "24310", "32410", "32410",
    "13420", "14320", "14320", "42130", "42130",
];

/// A treatment's permutation as its sheet prints it: five digits, in order.
fn printed(treatment: Treatment) -> String {
    treatment
        .permutation()
        .iter()
        .map(|digit| char::from(b'0' + digit))
        .collect()
}

/// The assignment fixture row `FIRST` holds, for the sheet examples that state
/// only `R` and the treatment.
fn first_fixture() -> allocator::Assignment {
    let fixture = &FIXTURES[FIRST];
    allocator::Assignment {
        dye: fixture.dye,
        sign: fixture.sign,
        slot: fixture.slot,
    }
}

#[test]
fn every_sheet_prints_the_permutation_the_generator_draws() {
    assert_eq!(SHEETS.len(), usize::from(TREATMENTS));
    for (index, stated) in SHEETS.iter().enumerate() {
        let number = u8::try_from(index).unwrap() + 1;
        let treatment = Treatment::new(number).unwrap();
        assert_eq!(printed(treatment), *stated, "treatment {number:02}");
    }
}

#[test]
fn every_permutation_is_a_permutation_of_five() {
    for number in 1..=TREATMENTS {
        let mut seen = Treatment::new(number).unwrap().permutation();
        seen.sort_unstable();
        assert_eq!(seen, [0, 1, 2, 3, 4], "treatment {number:02}");
    }
}

#[test]
fn a_treatment_is_numbered_one_through_seventy_five() {
    assert!(Treatment::new(0).is_none());
    assert_eq!(Treatment::new(1).unwrap().number(), 1);
    assert_eq!(Treatment::new(TREATMENTS).unwrap().number(), 75);
    assert!(Treatment::new(TREATMENTS + 1).is_none());
    assert!(Treatment::new(u8::MAX).is_none());
}

/// The Callsign sheet's worked example: fixture 01 at treatment 01 has
/// `R=0 F=2 C=0 E=2 D=315680141`.
#[test]
fn the_callsign_sheet_inputs_hold() {
    let treatment = Treatment::new(1).unwrap();
    let inputs = Inputs::of(SCOPE, FIXTURES[FIRST].id, treatment, first_fixture());
    assert_eq!(
        inputs,
        Inputs {
            cut: 0,
            detail: 315_680_141,
            dye: 0,
            form: 2,
            index: 2,
        }
    );
}

/// The same fixture at treatment 59, where the PRD states `P = [1,4,3,2,0]`,
/// so the first element gives `F = 1`, `C = 0`, `E = 1` and `D = 2882989465`.
#[test]
fn the_silk_sheet_inputs_hold() {
    let treatment = Treatment::new(59).unwrap();
    let inputs = Inputs::of(SCOPE, FIXTURES[FIRST].id, treatment, first_fixture());
    assert_eq!(inputs.form, 1);
    assert_eq!(inputs.cut, 0);
    assert_eq!(inputs.index, 1);
    assert_eq!(inputs.detail, 2_882_989_465);
}

/// Every dye index addresses its own `(form, cut)` pair and its own design
/// table row: 20 dyes, 20 pairs, each exactly once (PRD H-05).
#[test]
fn the_twenty_dyes_cover_the_design_table_once() {
    for number in 1..=TREATMENTS {
        let treatment = Treatment::new(number).unwrap();
        let mut pairs = Vec::new();
        let mut indices = Vec::new();
        for dye in 0..20u8 {
            let assignment = allocator::Assignment {
                dye,
                sign: dye,
                slot: u16::from(dye),
            };
            let inputs = Inputs::of(SCOPE, FIXTURES[FIRST].id, treatment, assignment);
            assert_eq!(inputs.dye, dye);
            pairs.push((inputs.form, inputs.cut));
            indices.push(inputs.index);
        }
        pairs.sort_unstable();
        pairs.dedup();
        indices.sort_unstable();
        indices.dedup();
        assert_eq!(
            pairs.len(),
            20,
            "treatment {number:02} repeats an (F, C) pair"
        );
        assert_eq!(indices.len(), 20, "treatment {number:02} repeats an E");
    }
}

/// A treatment's inputs are stable: the same owner at the same treatment is
/// the same art, whichever renderer asks and however often.
#[test]
fn the_inputs_never_reseed() {
    let treatment = Treatment::new(7).unwrap();
    let once = Inputs::of(SCOPE, FIXTURES[FIRST].id, treatment, first_fixture());
    let twice = Inputs::of(SCOPE, FIXTURES[FIRST].id, treatment, first_fixture());
    assert_eq!(once, twice);
}

/// Two owners sharing a dye cannot share a detail seed.
#[test]
fn two_owners_at_one_treatment_get_their_own_detail_seed() {
    let treatment = Treatment::new(1).unwrap();
    let dye = FIXTURES[FIRST].dye;
    let assignment = allocator::Assignment {
        dye,
        sign: dye,
        slot: FIXTURES[FIRST].slot,
    };
    let left = Inputs::of(SCOPE, FIXTURES[FIRST].id, treatment, assignment);
    let right = Inputs::of(SCOPE, FIXTURES[FIRST + 1].id, treatment, assignment);
    assert_eq!(left.form, right.form);
    assert_ne!(left.detail, right.detail);
}

/// An owner read back from the store is the same owner: the same key gives the
/// same inputs, whichever spelling of it the caller holds.
#[test]
fn one_owner_under_one_scope_gives_one_input() {
    let treatment = Treatment::new(3).unwrap();
    let assignment = allocator::Assignment {
        dye: 0,
        sign: 0,
        slot: 192,
    };
    let owner = fixtures::owner(FIRST);
    assert_eq!(owner.scope, SCOPE);
    assert_eq!(
        Inputs::of(&owner.scope, &owner.id, treatment, assignment),
        Inputs::of(SCOPE, FIXTURES[FIRST].id, treatment, assignment)
    );
}
