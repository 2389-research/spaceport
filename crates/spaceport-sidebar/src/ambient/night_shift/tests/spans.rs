//! The span table the family is composed at, against the handoff's own study
//! table: the height each config is composed for, in the handoff's order. A port
//! that reads another study's row draws its figure at the wrong height, which no
//! frame-level test can see.

use super::*;

/// The config of each study and the height its figure is composed for, in the
/// handoff's order, from `palette.json`'s study table: the keys the Night Shift
/// keeps from the fleet designs — Dunnage, Muster and Brood — and the seven it
/// introduces.
const STUDIES: [(&str, f32); 10] = [
    ("rainfall", 246.),
    ("nightline", 244.),
    ("shoal", 254.),
    ("dunnage", 238.),
    ("landfall", 244.),
    ("muster", 258.),
    ("brood", 268.),
    ("dispatch", 250.),
    ("orchard", 266.),
    ("galley", 252.),
];

#[test]
fn the_span_table_is_the_handoffs_own() {
    let spans: Vec<f32> = STUDIES.into_iter().map(|(_, span)| span).collect();
    assert_eq!(SPANS.as_slice(), spans.as_slice());
}

/// The three watch designs the handoff's rework brought over are composed at the
/// heights their config keys keep, and each of them draws a figure rather than
/// the floor alone.
#[test]
fn the_three_watch_designs_keep_their_configs_and_heights() {
    for (config, i) in WATCH {
        assert!(PROGRAMS[i].is_some(), "{config} draws no figure");
        assert_eq!(SPANS[i], STUDIES[i].1, "{config}");
    }
}
