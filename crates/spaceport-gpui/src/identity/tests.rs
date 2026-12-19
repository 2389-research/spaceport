//! Tests for the identity layer: the hash, the permutation and the allocator
//! against §12's golden fixtures and the continuity rules of §11 H-04–H-06.
#![allow(clippy::unwrap_used)]

use super::*;

/// The scope §12 loads the golden fixtures under.
const SCOPE: &str = "spaceport-demo";

/// One row of §12's golden fixtures: the owner's ID under `SCOPE`, its owner
/// hash `H`, the slot the allocator gives it when the twenty load in row
/// order, the sign and dye `R` that follow from the slot, and the detail seed
/// of treatment 01.
struct Fixture {
    detail: u32,
    dye: u8,
    hash: u32,
    id: &'static str,
    sign: u8,
    slot: u16,
}

impl Fixture {
    /// This row's owner key.
    fn key(&self) -> Key {
        Key::new(SCOPE, self.id)
    }
}

/// §12's twenty fixtures, in the row order the atlas loads them.
const FIXTURES: [Fixture; 20] = [
    Fixture {
        detail: 315_680_141,
        dye: 0,
        hash: 2_563_757_760,
        id: "2c274234-e054-59b9-b23f-ea0fcc19552a",
        sign: 0,
        slot: 192,
    },
    Fixture {
        detail: 2_700_062_693,
        dye: 1,
        hash: 861_446_809,
        id: "d8ddc4ae-f645-53fe-8ec8-002a0614bfa0",
        sign: 1,
        slot: 1177,
    },
    Fixture {
        detail: 608_529_117,
        dye: 2,
        hash: 2_337_263_690,
        id: "70ed287e-05b7-5772-a03c-1403ec34e00c",
        sign: 2,
        slot: 74,
    },
    Fixture {
        detail: 3_886_493_747,
        dye: 4,
        hash: 35_573_284,
        id: "eff47677-8ef6-5c0d-a4af-6b62f262113d",
        sign: 4,
        slot: 1060,
    },
    Fixture {
        detail: 1_837_020_587,
        dye: 3,
        hash: 205_575_603,
        id: "1c3d5ca4-e0ad-540f-bb98-07896ac2c51c",
        sign: 3,
        slot: 435,
    },
    Fixture {
        detail: 4_123_141_532,
        dye: 8,
        hash: 3_811_392_363,
        id: "98f0caea-86ed-5903-af62-4026237d1677",
        sign: 8,
        slot: 560,
    },
    Fixture {
        detail: 272_872_760,
        dye: 9,
        hash: 581_532_225,
        id: "c40e6ba5-60c5-5e46-a77c-069d8c4cf8a4",
        sign: 9,
        slot: 1089,
    },
    Fixture {
        detail: 3_762_261_465,
        dye: 13,
        hash: 3_234_164_734,
        id: "828d4f99-6203-5959-84cb-9d9736d9732f",
        sign: 13,
        slot: 589,
    },
    Fixture {
        detail: 419_806_447,
        dye: 16,
        hash: 3_162_017_776,
        id: "ce9f7579-0717-52d1-a9cf-883b86463bf8",
        sign: 16,
        slot: 496,
    },
    Fixture {
        detail: 147_315_449,
        dye: 6,
        hash: 3_012_217_902,
        id: "9fa0dc40-1610-5234-a58b-44bc88aa4886",
        sign: 6,
        slot: 558,
    },
    Fixture {
        detail: 2_281_119_528,
        dye: 18,
        hash: 1_654_245_776,
        id: "6b511dbf-2c02-5bec-bb66-750ffc94c73b",
        sign: 18,
        slot: 282,
    },
    Fixture {
        detail: 268_849_548,
        dye: 5,
        hash: 1_601_530_872,
        id: "55d785d1-59d1-5842-95f3-86a9e0cbcb16",
        sign: 5,
        slot: 701,
    },
    Fixture {
        detail: 2_524_226_687,
        dye: 14,
        hash: 3_080_004_470,
        id: "88768de5-f56a-5bb4-9904-4f2d94a3ed25",
        sign: 14,
        slot: 374,
    },
    Fixture {
        detail: 1_224_375_076,
        dye: 7,
        hash: 2_188_187_767,
        id: "c6582b60-40f4-5d94-9bd7-bb7dfab2cefa",
        sign: 7,
        slot: 631,
    },
    Fixture {
        detail: 3_794_223_386,
        dye: 11,
        hash: 4_240_021_854,
        id: "19a2120b-9717-5194-96da-bf8d25e0673c",
        sign: 11,
        slot: 35,
    },
    Fixture {
        detail: 1_522_019_070,
        dye: 12,
        hash: 3_346_295_281,
        id: "8e9c479b-1bf2-5943-a75c-64cefc56a822",
        sign: 12,
        slot: 852,
    },
    Fixture {
        detail: 2_499_319_697,
        dye: 17,
        hash: 28_019_037,
        id: "d69de3df-033d-5dcc-8c68-6c06c3b829bf",
        sign: 17,
        slot: 113,
    },
    Fixture {
        detail: 4_223_716_028,
        dye: 10,
        hash: 3_082_756_738,
        id: "6179013a-94e6-5a1c-95cb-2891d1458fcb",
        sign: 10,
        slot: 130,
    },
    Fixture {
        detail: 3_941_682_056,
        dye: 19,
        hash: 1_102_779_093,
        id: "3c8288d6-2da5-5ab1-b5e4-2ed29dfeafb8",
        sign: 19,
        slot: 1435,
    },
    Fixture {
        detail: 2_909_729_833,
        dye: 15,
        hash: 3_122_672_159,
        id: "91680b65-b858-5324-a230-53925ae1f0d4",
        sign: 15,
        slot: 1095,
    },
];

/// The treatment numbered `number`, which every published one is.
fn treatment(number: u8) -> Treatment {
    Treatment::new(number).unwrap()
}

/// Every fixture's saved record, taken from a forward load in row order.
fn loaded(allocator: &mut Allocator) -> Vec<(Key, Saved)> {
    FIXTURES
        .iter()
        .map(|fixture| {
            let key = fixture.key();
            let allocation = allocator.claim(&key).unwrap();
            (key, allocation.saved())
        })
        .collect()
}

mod allocation;
mod collision;
mod continuity;
mod golden;
mod hashing;
mod permutation;
