#![allow(clippy::unwrap_used, clippy::expect_used)]
use super::*;

mod accessibility;
mod broadside;
mod broadside_cases;
mod broadside_colours;
mod broadside_painting;
mod cache;
mod callsign;
mod cassette;
mod cassette_cases;
mod cassette_colours;
mod cassette_painting;
mod collisions;
mod colours;
mod degrade;
mod departures;
mod departures_colours;
mod departures_painting;
mod displays;
mod exlibris;
mod exlibris_cases;
mod exlibris_colours;
mod exlibris_painting;
mod fit;
mod fixtures;
mod flyback;
mod flyback_cases;
mod flyback_colours;
mod flyback_painting;
mod gesture;
mod governor_trace;
mod gridline;
mod gridline_cases;
mod gridline_colours;
mod gridline_painting;
mod handoff;
mod harness;
mod hashing;
mod labels;
mod marks;
mod matrix;
mod measuring;
mod orrery;
mod owners;
mod painting;
mod pennant;
mod pilot;
mod primary;
mod primary_painting;
mod punchcard;
mod punchcard_painting;
mod qa20;
mod relief;
mod requests;
mod rosewindow;
mod rosewindow_cases;
mod rosewindow_colours;
mod rosewindow_painting;
mod sheet;
mod shipped;
mod silk;
mod slots;
mod sprite;
mod sprite_painting;
mod states;
mod treatments;
mod truss;
mod truss_cases;
mod truss_colours;
mod truss_painting;
mod waterfall;
mod waterfall_cases;
mod waterfall_colours;
mod waterfall_painting;
mod waybill;

/// The assignment the PRD's §12 table states for row `index` of the golden
/// fixtures, counted from zero in the table's order.
fn expected(index: usize) -> allocator::Assignment {
    let fixture = &fixtures::FIXTURES[index];
    allocator::Assignment {
        dye: fixture.dye,
        sign: fixture.sign,
        slot: fixture.slot,
    }
}
