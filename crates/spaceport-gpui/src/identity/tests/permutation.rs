//! The treatment permutation and the renderer inputs it feeds (§10 H-03, §11
//! H-05): the permutations the sheets print, and the dye → design-row map.

use super::*;

#[test]
fn the_sheets_print_these_permutations() {
    // §26–§30 print P as five digits, most significant position first.
    for (number, sheet) in [
        (1, [2, 4, 3, 1, 0]),
        (2, [2, 4, 3, 1, 0]),
        (3, [3, 2, 4, 1, 0]),
        (4, [1, 3, 4, 2, 0]),
        (5, [1, 4, 3, 2, 0]),
    ] {
        assert_eq!(
            permutation(treatment(number)),
            sheet,
            "treatment {number:02}"
        );
    }
}

#[test]
fn every_treatment_reorders_the_five_forms_and_repeats_itself() {
    for number in 1..=TREATMENTS {
        let chance = treatment(number);
        let drawn = permutation(chance);
        let mut positions = drawn;
        positions.sort_unstable();
        assert_eq!(positions, [0, 1, 2, 3, 4], "treatment {number:02}");
        assert_eq!(
            permutation(chance),
            drawn,
            "treatment {number:02} draws from its number alone"
        );
    }
}

#[test]
fn fixture_01_draws_the_row_the_callsign_sheet_prints() {
    let inputs = renderer_inputs(&FIXTURES[0].key(), treatment(1), FIXTURES[0].dye);
    assert_eq!(
        (
            inputs.dye,
            inputs.form,
            inputs.cut,
            inputs.entry,
            inputs.detail
        ),
        (0, 2, 0, 2, 315_680_141),
        "R=0 F=2 C=0 E=2 D=315680141"
    );
}

#[test]
fn each_dye_reaches_its_own_design_row() {
    let key = FIXTURES[0].key();
    for number in [1, 24, 75] {
        let mut entries: Vec<u8> = (0..DYES)
            .map(|dye| renderer_inputs(&key, treatment(number), dye).entry)
            .collect();
        entries.sort_unstable();
        assert_eq!(
            entries,
            (0..DYES).collect::<Vec<u8>>(),
            "treatment {number:02} gives every dye one (F, C) pair"
        );
    }
}
