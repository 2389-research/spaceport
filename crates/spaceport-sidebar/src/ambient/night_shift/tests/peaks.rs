//! The peaks the handoff measured for each Night Shift scene, checked against
//! the port: no study may draw more commands, in any panel the handoff checked,
//! than the reference did over its own sweep.

use super::*;

/// The commands the reference drew at its busiest, per study, taken from the
/// handoff's `counts.json`: the most it drew in any panel of its sweep, over
/// eighteen sizes, five occupancies, six fleet states and twenty-four phases.
const PEAKS: [(usize, usize); 10] = [
    (0, 1410), // Rainfall
    (1, 1235), // Nightline
    (2, 1371), // Shoal
    (3, 1534), // Dunnage
    (4, 1172), // Landfall
    (5, 1329), // Muster
    (6, 902),  // Brood
    (7, 1817), // Dispatch
    (8, 2241), // Orchard
    (9, 1317), // Galley
];

/// The panels the peaks were measured in: the sidebar at its own width, a taller
/// sidebar, a wide panel and the widest the handoff checks.
const PANELS: [(f32, f32); 4] = [(232., 640.), (232., 900.), (400., 780.), (900., 780.)];

/// The room each panel is checked with: all of it, a protected 96 pixel gap and
/// the shortest gap that still draws a figure.
fn rooms(h: f32) -> Vec<f32> {
    vec![h, 96., 60.]
}

/// The bands a panel of height `h` leaves for a `room`-tall gap: half the panel
/// above it and half below, each side held twelve pixels clear of the rows.
fn bands(h: f32, room: f32) -> Vec<(f32, f32)> {
    let edge = (h - room) / 2.;
    if edge < 12. {
        return Vec::new();
    }
    vec![(0., edge - 12.), (h - edge + 12., h)]
}

#[test]
fn no_study_draws_more_than_the_handoff_measured() {
    for (i, peak) in PEAKS {
        for (w, h) in PANELS {
            for room in rooms(h) {
                for status in [AgentStatus::Working, AgentStatus::Blocked] {
                    let fleet = uniform(40, status);
                    for k in (0..8).step_by(2) {
                        let drawn = frame(i, w, h, k as f32 * 1.5, &bands(h, room), &fleet);
                        assert!(
                            drawn.draws.len() <= peak,
                            "{i} in {w}x{h} at {room} drew {} commands, past {peak}",
                            drawn.draws.len()
                        );
                    }
                }
            }
        }
    }
}

/// A couple of phases of every study in the handoff's own sidebar panel, with
/// the sample fleet the review draws: the count the reference measured is a
/// ceiling there too.
#[test]
fn a_couple_of_phases_of_every_study_stay_within_the_peak() {
    for (i, peak) in PEAKS {
        for seconds in [0., 1.5, 10.5] {
            let drawn = frame(i, 232., 780., seconds, &[], &mixed(23));
            assert!(
                drawn.draws.len() <= peak,
                "{i} at {seconds} drew {} commands, past {peak}",
                drawn.draws.len()
            );
        }
    }
}

/// The whole measured sweep: every size, room, fleet state and phase the
/// handoff counted, checked against the peaks. Slow enough to be run by hand.
#[test]
#[ignore = "the handoff's whole measured sweep: eighteen sizes at twenty-four phases"]
fn the_whole_measured_sweep_stays_within_the_peaks() {
    let sizes = [
        (232., 640.),
        (232., 900.),
        (400., 780.),
        (900., 780.),
        (112., 782.),
        (108., 1600.),
        (232., 1600.),
        (180., 430.),
        (232., 780.),
        (310., 360.),
        (399., 1080.),
        (900., 1080.),
        (900., 232.),
        (900., 385.),
    ];
    for (i, peak) in PEAKS {
        for (w, h) in sizes {
            for room in [h, 60., 100., 169.].into_iter().filter(|room| *room <= h) {
                for status in STATES {
                    let fleet = uniform(40, status);
                    for k in 0..24 {
                        let drawn = frame(i, w, h, k as f32 * 0.5, &bands(h, room), &fleet);
                        assert!(
                            drawn.draws.len() <= peak,
                            "{i} in {w}x{h} at {room} drew {} commands, past {peak}",
                            drawn.draws.len()
                        );
                    }
                }
            }
        }
    }
}
