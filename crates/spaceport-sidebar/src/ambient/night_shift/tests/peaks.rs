//! The peaks the handoff measured for each Night Shift scene, checked against
//! the port: no study may draw more commands, in any panel the handoff checked,
//! than the reference did over its own sweep, and none may hold more quads,
//! paths or path vertices than the busiest frame of that sweep.

use super::*;

/// The counts the handoff's `counts.json` records for one study: the most
/// commands it drew in a frame of its own sweep (`commands`, the `total` row),
/// the most it drew through the sidebar's 400 pixel panel (`sidebar`), and the
/// most quads, paths and path vertices those commands ever held.
#[derive(Clone, Copy, Debug)]
struct Peak {
    commands: usize,
    sidebar: usize,
    quads: usize,
    paths: usize,
    vertices: usize,
}

/// One study's ceiling, from the handoff's `counts.json`: its `total`, `quads`,
/// `paths` and `vertices`, each a maximum of its own over eighteen sizes, five
/// occupancies, six fleet states and twenty-four phases. The port is held to
/// them, and the in-tree sweep below is a part of that same space, so a frame it
/// draws may not exceed one.
const PEAKS: [(usize, Peak); 9] = [
    (
        1,
        Peak {
            commands: 1235,
            sidebar: 1235,
            quads: 582,
            paths: 715,
            vertices: 5123,
        },
    ), // Nightline
    (
        2,
        Peak {
            commands: 1371,
            sidebar: 1371,
            quads: 481,
            paths: 1011,
            vertices: 6637,
        },
    ), // Shoal
    (
        3,
        Peak {
            commands: 1534,
            sidebar: 1534,
            quads: 370,
            paths: 1264,
            vertices: 4832,
        },
    ), // Dunnage
    (
        4,
        Peak {
            commands: 1172,
            sidebar: 1172,
            quads: 691,
            paths: 635,
            vertices: 2110,
        },
    ), // Landfall
    (
        5,
        Peak {
            commands: 1329,
            sidebar: 1329,
            quads: 750,
            paths: 687,
            vertices: 6187,
        },
    ), // Muster
    (
        6,
        Peak {
            commands: 902,
            sidebar: 902,
            quads: 260,
            paths: 762,
            vertices: 7978,
        },
    ), // Brood
    (
        7,
        Peak {
            commands: 1817,
            sidebar: 1615,
            quads: 1089,
            paths: 800,
            vertices: 2622,
        },
    ), // Dispatch
    (
        8,
        Peak {
            commands: 2241,
            sidebar: 1791,
            quads: 425,
            paths: 1976,
            vertices: 11496,
        },
    ), // Orchard
    (
        9,
        Peak {
            commands: 1317,
            sidebar: 1317,
            quads: 664,
            paths: 813,
            vertices: 7746,
        },
    ), // Galley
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

/// What one frame draws, counted the way the handoff counts it: every command,
/// the quads among them, the paths, and every vertex those paths hold.
#[derive(Clone, Copy, Debug, Default)]
struct Counts {
    commands: usize,
    quads: usize,
    paths: usize,
    vertices: usize,
}

impl Counts {
    /// The draws of one frame, counted.
    fn of(drawn: &Frame) -> Self {
        let mut counts = Self {
            commands: drawn.draws.len(),
            ..Self::default()
        };
        for draw in &drawn.draws {
            match draw {
                Draw::Quad { .. } => counts.quads += 1,
                Draw::Path { points, .. } => {
                    counts.paths += 1;
                    counts.vertices += points.len();
                }
            }
        }
        counts
    }

    /// The larger of each of these counts, so a walk over a sweep keeps the
    /// busiest frame's.
    fn max(self, other: Self) -> Self {
        Self {
            commands: self.commands.max(other.commands),
            quads: self.quads.max(other.quads),
            paths: self.paths.max(other.paths),
            vertices: self.vertices.max(other.vertices),
        }
    }

    /// The fields of these counts that outgrew the handoff's, if any: a study
    /// that drew one more shape than the reference ever did has gained a figure
    /// the handoff never drew.
    fn past(&self, peak: Peak) -> Vec<(&'static str, usize, usize)> {
        [
            ("commands", self.commands, peak.commands),
            ("quads", self.quads, peak.quads),
            ("paths", self.paths, peak.paths),
            ("vertices", self.vertices, peak.vertices),
        ]
        .into_iter()
        .filter(|(_, found, ceiling)| found > ceiling)
        .collect()
    }
}

/// The busiest frame study `i` draws over `sizes`, each panel's `rooms` and
/// `phases`, for every fleet in `fleets`: the maxima the handoff's `counts.json`
/// keeps for it.
fn busiest(
    i: usize,
    sizes: &[(f32, f32)],
    rooms: &dyn Fn(f32) -> Vec<f32>,
    phases: &[f32],
    fleets: &[Fleet],
) -> Counts {
    let mut peak = Counts::default();
    for (w, h) in sizes.iter().copied() {
        for room in rooms(h) {
            let bands = bands(h, room);
            for fleet in fleets {
                for seconds in phases.iter().copied() {
                    peak = peak.max(Counts::of(&frame(i, w, h, seconds, &bands, fleet)));
                }
            }
        }
    }
    peak
}

/// The ceiling `w` wide a panel answers to: the handoff's `sidebar` figure for
/// the sidebar's own widths and the `wide` one beyond them, since a 900 pixel
/// panel holds more marks than a 400 pixel one and the handoff counted them
/// apart.
fn ceiling(peak: Peak, w: f32) -> Peak {
    if w <= 400. {
        Peak {
            commands: peak.sidebar,
            ..peak
        }
    } else {
        peak
    }
}

/// No panel, occupancy, phase or fleet this family tests draws more commands,
/// quads, paths or path vertices than the handoff measured for the study.
#[test]
fn no_study_draws_more_than_the_handoff_measured() {
    let phases = [0., 3., 6., 9.];
    let fleets = [
        uniform(40, AgentStatus::Working),
        uniform(40, AgentStatus::Blocked),
    ];
    for (i, peak) in PEAKS {
        for panel in PANELS {
            let found = busiest(i, &[panel], &rooms, &phases, &fleets);
            let held = ceiling(peak, panel.0);
            let past = found.past(held);
            assert!(
                past.is_empty(),
                "{i} at {}x{} past the handoff's {held:?}: {past:?}",
                panel.0,
                panel.1
            );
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
            let found = Counts::of(&frame(i, 232., 780., seconds, &[], &mixed(23)));
            let past = found.past(ceiling(peak, 232.));
            assert!(past.is_empty(), "{i} at {seconds} past {past:?}");
        }
    }
}

/// The whole measured sweep: every size, room, fleet state and phase the
/// handoff counted, checked against the peaks. Slow enough to be run by hand.
#[test]
#[ignore = "the handoff's whole measured sweep: fourteen sizes at twenty-four phases"]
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
    let phases = (0..24).map(|k| k as f32 * 0.5).collect::<Vec<_>>();
    let fleets = STATES.map(|status| uniform(40, status));
    // The rooms the handoff's own sweep leaves: the whole panel, and the
    // shortest, a protected one and the tallest a study still draws in.
    let sweep_rooms = |h: f32| {
        [h, 60., 100., 169.]
            .into_iter()
            .filter(|room| *room <= h)
            .collect::<Vec<_>>()
    };
    for (i, peak) in PEAKS {
        for size in sizes {
            let found = busiest(i, &[size], &sweep_rooms, &phases, &fleets);
            let held = ceiling(peak, size.0);
            let past = found.past(held);
            assert!(
                past.is_empty(),
                "{i} at {}x{} past the handoff's {held:?}: {past:?}",
                size.0,
                size.1
            );
        }
    }
}

/// A study rebuilt in 3D answers to the layer's own budget, because its solids
/// are its design and the handoff drew none: the most shapes and points a frame
/// of it may hold with a full fleet, in the sidebar's own widths and beyond them.
#[test]
fn a_frame_of_a_rebuilt_study_keeps_to_the_layers_budget() {
    const DRAWS: (usize, usize) = (2_600, 5_000);
    const POINTS: (usize, usize) = (11_000, 21_000);
    let fleets = STATES.map(|status| uniform(40, status));
    for i in REBUILT {
        for panel in PANELS.into_iter().chain([(400., 1200.), (900., 232.)]) {
            let found = busiest(
                i,
                &[panel],
                &rooms,
                &[0., 1.5, 3., 6.1, 7.5, 9., 10.5],
                &fleets,
            );
            let (draws, points) = if panel.0 < 400. {
                (DRAWS.0, POINTS.0)
            } else {
                (DRAWS.1, POINTS.1)
            };
            assert!(
                found.commands <= draws && found.vertices <= points,
                "{i} at {panel:?}: {found:?}"
            );
        }
    }
}
