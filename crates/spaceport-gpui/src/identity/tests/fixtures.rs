// ABOUTME: The PRD's §12 golden session fixtures: 20 owners and their published hashes and slots.
// ABOUTME: The table every identity test reads, in the row order the atlas loads it.
use super::*;

/// The scope every §12 fixture is loaded under (PRD H-01).
pub(super) const SCOPE: &str = "spaceport-demo";

/// One row of the PRD's §12 golden fixtures: the owner, and what it hashes
/// and allocates to when the 20 rows load in order.
pub(super) struct Fixture {
    /// `R`, the accepted dye index, `sign mod 20`.
    pub(super) dye: u8,
    /// `H`, the published owner hash.
    pub(super) hash: u32,
    /// The owner's opaque ID: the session UUID.
    pub(super) id: &'static str,
    /// The accepted sign, `slot mod 24`.
    pub(super) sign: u8,
    /// The accepted slot.
    pub(super) slot: u16,
}

/// The §12 fixtures, row 01 through row 20.
pub(super) const FIXTURES: [Fixture; 20] = [
    Fixture {
        dye: 0,
        hash: 2_563_757_760,
        id: "2c274234-e054-59b9-b23f-ea0fcc19552a",
        sign: 0,
        slot: 192,
    },
    Fixture {
        dye: 1,
        hash: 861_446_809,
        id: "d8ddc4ae-f645-53fe-8ec8-002a0614bfa0",
        sign: 1,
        slot: 1177,
    },
    Fixture {
        dye: 2,
        hash: 2_337_263_690,
        id: "70ed287e-05b7-5772-a03c-1403ec34e00c",
        sign: 2,
        slot: 74,
    },
    Fixture {
        dye: 4,
        hash: 35_573_284,
        id: "eff47677-8ef6-5c0d-a4af-6b62f262113d",
        sign: 4,
        slot: 1060,
    },
    Fixture {
        dye: 3,
        hash: 205_575_603,
        id: "1c3d5ca4-e0ad-540f-bb98-07896ac2c51c",
        sign: 3,
        slot: 435,
    },
    Fixture {
        dye: 8,
        hash: 3_811_392_363,
        id: "98f0caea-86ed-5903-af62-4026237d1677",
        sign: 8,
        slot: 560,
    },
    Fixture {
        dye: 9,
        hash: 581_532_225,
        id: "c40e6ba5-60c5-5e46-a77c-069d8c4cf8a4",
        sign: 9,
        slot: 1089,
    },
    Fixture {
        dye: 13,
        hash: 3_234_164_734,
        id: "828d4f99-6203-5959-84cb-9d9736d9732f",
        sign: 13,
        slot: 589,
    },
    Fixture {
        dye: 16,
        hash: 3_162_017_776,
        id: "ce9f7579-0717-52d1-a9cf-883b86463bf8",
        sign: 16,
        slot: 496,
    },
    Fixture {
        dye: 6,
        hash: 3_012_217_902,
        id: "9fa0dc40-1610-5234-a58b-44bc88aa4886",
        sign: 6,
        slot: 558,
    },
    Fixture {
        dye: 18,
        hash: 1_654_245_776,
        id: "6b511dbf-2c02-5bec-bb66-750ffc94c73b",
        sign: 18,
        slot: 282,
    },
    Fixture {
        dye: 5,
        hash: 1_601_530_872,
        id: "55d785d1-59d1-5842-95f3-86a9e0cbcb16",
        sign: 5,
        slot: 701,
    },
    Fixture {
        dye: 14,
        hash: 3_080_004_470,
        id: "88768de5-f56a-5bb4-9904-4f2d94a3ed25",
        sign: 14,
        slot: 374,
    },
    Fixture {
        dye: 7,
        hash: 2_188_187_767,
        id: "c6582b60-40f4-5d94-9bd7-bb7dfab2cefa",
        sign: 7,
        slot: 631,
    },
    Fixture {
        dye: 11,
        hash: 4_240_021_854,
        id: "19a2120b-9717-5194-96da-bf8d25e0673c",
        sign: 11,
        slot: 35,
    },
    Fixture {
        dye: 12,
        hash: 3_346_295_281,
        id: "8e9c479b-1bf2-5943-a75c-64cefc56a822",
        sign: 12,
        slot: 852,
    },
    Fixture {
        dye: 17,
        hash: 28_019_037,
        id: "d69de3df-033d-5dcc-8c68-6c06c3b829bf",
        sign: 17,
        slot: 113,
    },
    Fixture {
        dye: 10,
        hash: 3_082_756_738,
        id: "6179013a-94e6-5a1c-95cb-2891d1458fcb",
        sign: 10,
        slot: 130,
    },
    Fixture {
        dye: 19,
        hash: 1_102_779_093,
        id: "3c8288d6-2da5-5ab1-b5e4-2ed29dfeafb8",
        sign: 19,
        slot: 1435,
    },
    Fixture {
        dye: 15,
        hash: 3_122_672_159,
        id: "91680b65-b858-5324-a230-53925ae1f0d4",
        sign: 15,
        slot: 1095,
    },
];

/// The owner of row `index`, counted from zero in the table's order.
pub(super) fn owner(index: usize) -> allocator::Owner {
    allocator::Owner::new(SCOPE, FIXTURES[index].id)
}

/// The identity A3 prepared for row `index`: a label reading `headline` on
/// `host` in tab `tab` — `None` when the sidebar shows no number, which takes a
/// suffix instead — the accepted slot the row states, and the `code` ID-02
/// allocated it.
pub(super) fn commit(
    index: usize,
    headline: &str,
    host: &str,
    tab: Option<usize>,
    code: Option<&str>,
) -> state::Commit {
    commit_at(
        index,
        headline,
        host,
        tab,
        code,
        spaceport_settings::Treatment::CALLSIGN,
    )
}

/// The identity A3 prepared for row `index` at `treatment`: as [`commit`], for
/// the treatment the caller asks for instead of Callsign.
pub(super) fn commit_at(
    index: usize,
    headline: &str,
    host: &str,
    tab: Option<usize>,
    code: Option<&str>,
    treatment: spaceport_settings::Treatment,
) -> state::Commit {
    let owner = owner(index);
    let slot = allocator::Assignment::of(FIXTURES[index].slot);
    state::Commit {
        art: state::Art::of(&owner, slot, treatment),
        label: label::Label {
            compact: label::compact(headline, None),
            headline: headline.to_owned(),
            host: host.to_owned(),
            tab,
            unnamed: false,
        },
        owner,
        slot,
        suffix: code.map(str::to_owned),
    }
}

/// Row 01: the fixture the sheets print their worked examples for.
pub(super) const FIRST: usize = 0;

/// Row 05: holds sign 3 at slot 435, the sign row 06's first probe slot 363
/// would have taken.
pub(super) const COLLIDING_OWNER: usize = 4;

/// Row 06: the collision example, accepted at slot 560, sign 8.
pub(super) const COLLIDING: usize = 5;
