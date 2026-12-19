//! The ten modules against the kit's `spec/score.json`: a loop length and four
//! periods a row, for each of them.
//!
//! The spec is the file the About renderer compiles in, borrowed here rather
//! than copied, so the strips the scenes draw and the music they play read the
//! same periods.

use super::*;
use crate::tracker::module::{CHANNELS, Module};
use serde::Deserialize;

/// The kit's `spec/score.json`, compiled into the About renderer verbatim.
const SPEC: &str = include_str!("../../../../spaceport-gpui/src/about/render/score.json");

/// One track of the spec: its name, its loop, and four periods a row.
#[derive(Deserialize)]
struct Track {
    name: String,
    loop_samples_32000: usize,
    periods: Vec<[u16; CHANNELS]>,
}

/// The spec, parsed.
fn spec() -> Vec<Track> {
    serde_json::from_str(SPEC).unwrap()
}

/// The spec's track for a module, by the title the module writes.
fn track<'a>(spec: &'a [Track], bytes: &[u8]) -> &'a Track {
    let name = title(bytes);
    spec.iter()
        .find(|track| track.name == name)
        .unwrap_or_else(|| panic!("the spec has no track named {name}"))
}

#[test]
fn the_spec_covers_every_module_the_box_ships() {
    let spec = spec();
    assert_eq!(spec.len(), bundled().len());
    for (file, bytes) in bundled() {
        let track = track(&spec, bytes);
        assert_eq!(track.periods.len(), 256, "{file}");
    }
}

#[test]
fn every_module_loops_for_the_length_the_spec_gives() {
    let spec = spec();
    for (file, bytes) in bundled() {
        let track = track(&spec, bytes);
        let loop_decoded = decode(bytes).unwrap();
        assert_eq!(
            loop_decoded.frames(),
            track.loop_samples_32000,
            "{file} loops for a different length"
        );
        assert_eq!(loop_decoded.left.len(), loop_decoded.right.len());
        assert!(
            loop_decoded
                .left
                .iter()
                .chain(&loop_decoded.right)
                .all(|sample| sample.is_finite()),
            "{file} mixes a sample that is not finite"
        );
    }
}

#[test]
fn every_module_reads_the_periods_the_spec_lists() {
    let spec = spec();
    for (file, bytes) in bundled() {
        let track = track(&spec, bytes);
        let module = Module::read(bytes).unwrap();
        assert_eq!(module.cells.len(), track.periods.len() * CHANNELS, "{file}");
        let rows = module.cells.as_chunks::<CHANNELS>().0;
        for (row, (cells, periods)) in rows.iter().zip(&track.periods).enumerate() {
            let read = [
                cells[0].period,
                cells[1].period,
                cells[2].period,
                cells[3].period,
            ];
            assert_eq!(&read, periods, "{file} disagrees on row {row}");
        }
    }
}
