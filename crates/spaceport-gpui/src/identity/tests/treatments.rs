// ABOUTME: Pins the per-treatment permutation P to the 75 printed sheets, and the renderer inputs to theirs.
// ABOUTME: Covers the treatment range, the design table bijection and the detail seed D.
use super::*;

use fixtures::{FIRST, FIXTURES, SCOPE};
use permutation::{Inputs, TREATMENTS};
use spaceport_settings::Treatment;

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
    permutation::permutation(treatment)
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

/// The detail seed every sheet prints for fixture 01, treatment 01 through 75,
/// in the PRD's sheet order. QA-20 asks for `P` and `D` to be compared for
/// fixture 01 at every treatment; `P` is pinned above and this is `D`.
const SHEET_DETAILS: [u32; 75] = [
    315_680_141,
    3_549_962_658,
    1_441_777_707,
    4_100_921_467,
    2_919_649_144,
    1_071_942_042,
    2_695_809_351,
    1_668_742_996,
    1_504_848_168,
    1_209_971_899,
    1_759_724_156,
    3_244_371_306,
    4_014_870_489,
    2_663_065_186,
    3_035_419_152,
    1_183_054_366,
    1_586_889_552,
    1_393_523_891,
    375_863_394,
    1_313_472_163,
    2_896_630_838,
    629_992_895,
    2_390_451_419,
    3_166_812_934,
    2_323_569_432,
    1_438_874_380,
    3_929_868_148,
    633_415_851,
    3_333_647_044,
    2_561_906_289,
    3_643_628_804,
    3_451_880_207,
    1_326_715_232,
    1_006_236_775,
    957_376_538,
    2_694_560_382,
    344_500_328,
    2_523_794_712,
    357_207_785,
    22_692_485,
    3_364_263_505,
    4_068_277_231,
    983_937_545,
    1_473_909_739,
    1_933_522_024,
    3_750_142_791,
    3_559_053_471,
    329_878_087,
    2_355_164_898,
    4_050_767_123,
    850_648_509,
    1_063_122_955,
    1_417_530_147,
    3_607_170_306,
    3_305_015_116,
    2_969_162_637,
    55_152_565,
    2_747_397_391,
    2_882_989_465,
    1_328_305_523,
    2_005_705_624,
    1_161_726_440,
    3_459_357_524,
    366_287_621,
    1_790_326_080,
    3_352_037_322,
    474_751_386,
    2_985_712_904,
    3_676_172_984,
    2_285_637_571,
    3_021_211_999,
    4_178_740_087,
    2_786_769_542,
    3_345_572_665,
    1_883_254_489,
];

#[test]
fn every_sheet_prints_the_detail_seed_of_fixture_one() {
    assert_eq!(SHEET_DETAILS.len(), usize::from(TREATMENTS));
    for (index, stated) in SHEET_DETAILS.iter().enumerate() {
        let number = u8::try_from(index).unwrap() + 1;
        assert_eq!(
            hash::detail_seed(SCOPE, FIXTURES[FIRST].id, number),
            *stated,
            "treatment {number:02}"
        );
    }
    let distinct: std::collections::BTreeSet<u32> = SHEET_DETAILS.iter().copied().collect();
    assert_eq!(distinct.len(), SHEET_DETAILS.len());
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
        let mut seen = permutation::permutation(Treatment::new(number).unwrap());
        seen.sort_unstable();
        assert_eq!(seen, [0, 1, 2, 3, 4], "treatment {number:02}");
    }
}

#[test]
fn a_treatment_is_numbered_one_through_seventy_five() {
    assert!(Treatment::new(0).is_none());
    assert_eq!(Treatment::new(1).unwrap().id(), 1);
    assert_eq!(Treatment::new(TREATMENTS).unwrap().id(), 75);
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

/// A treatment's inputs are pinned past the worked examples, on an owner whose
/// dye index is not zero: the same owner at the same treatment is the same art
/// whichever renderer asks, and the fine detail is the sheet's own `D`.
#[test]
fn the_eighth_sheet_inputs_hold() {
    let treatment = Treatment::new(7).unwrap();
    let inputs = Inputs::of(
        SCOPE,
        FIXTURES[FIRST + 1].id,
        treatment,
        expected(FIRST + 1),
    );
    assert_eq!(
        inputs,
        Inputs {
            cut: 1,
            detail: 3_079_356_559,
            dye: 1,
            form: 4,
            index: 9,
        }
    );
}

/// The PRD's walk through the first two sessions: fixture 02 at treatment 59
/// has `R=1`, `P[1]=4`, `C=1` and `E=9`. This is the only published golden
/// whose cut is not zero, so it is what pins `P` past its first element.
#[test]
fn the_walkthrough_inputs_for_fixture_two_hold() {
    let treatment = Treatment::new(59).unwrap();
    let inputs = Inputs::of(
        SCOPE,
        FIXTURES[FIRST + 1].id,
        treatment,
        expected(FIRST + 1),
    );
    assert_eq!(inputs.dye, 1);
    assert_eq!(inputs.form, 4);
    assert_eq!(inputs.cut, 1);
    assert_eq!(inputs.index, 9);
    assert_eq!(inputs.detail, 2_743_805_560);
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
