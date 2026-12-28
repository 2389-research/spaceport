//! Landfall's anchorage: the beams go once round and light what they cross, the
//! first tenders lie nearest, and the sea breaks once and is gone.

use super::*;
use crate::ambient::night_shift::support::marks;

fn lot(n: usize) -> Lot {
    Lot {
        i: 0,
        at: (0., 0.),
        half: (116., 242.),
        c: marks(&vec![AgentStatus::Blocked; n], 0, 1),
    }
}

#[test]
fn a_tender_is_lit_as_a_beam_crosses_it_and_dark_in_between() {
    let lit: Vec<f32> = (0..240)
        .map(|n| Anchorage::at(n as f32 / 240., 0., &lot(1)).lit(30., 60.))
        .collect();
    let crossings = (0..240)
        .filter(|&n| lit[n] < 0.5 && lit[(n + 1) % 240] >= 0.5)
        .count();
    assert_eq!(crossings, 2, "two beams, each once round");
    assert!(lit.iter().any(|a| *a > 0.98) && lit.iter().any(|a| *a < 0.01));
}

/// The census lists blocked agents first, so the first rows have to be the ones
/// closest to the viewer, and every tender has water of its own.
#[test]
fn tenders_listed_first_lie_nearest_and_none_shares_a_mooring() {
    for n in [1, 5, 13, 40] {
        let bay = Anchorage::at(0., 0., &lot(n));
        let moored: Vec<(f32, f32, f32)> = (0..n).map(|j| bay.mooring(j, n)).collect();
        for pair in moored.windows(2) {
            assert!(pair[0].1 >= pair[1].1, "{n}: {pair:?}");
            let apart = (pair[0].0 - pair[1].0).hypot(pair[0].1 - pair[1].1);
            assert!(apart > 10., "{n}: {pair:?}");
        }
    }
}
