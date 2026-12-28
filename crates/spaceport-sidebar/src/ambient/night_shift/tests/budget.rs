//! The budget a Night Shift frame keeps to: how many shapes and how many path
//! points the busiest frame of any study may hold with a full fleet aboard, in
//! the sidebar's own widths and beyond them.

use super::*;

/// The panels the budget is checked in: the sidebar at its own width, a taller
/// one, wide ones and a long shallow one.
const PANELS: [(f32, f32); 6] = [
    (232., 640.),
    (232., 900.),
    (400., 780.),
    (400., 1200.),
    (900., 232.),
    (900., 780.),
];

/// The most shapes and the most path points a frame may hold, under 400 pixels
/// wide and from there up.
const NARROW: Counts = Counts {
    draws: 2_600,
    points: 11_000,
};
const BROAD: Counts = Counts {
    draws: 5_000,
    points: 21_000,
};

/// The bands a panel of height `h` leaves for a `room`-tall gap: half the panel
/// above it and half below, each side held twelve pixels clear of the rows.
fn bands(h: f32, room: f32) -> Vec<(f32, f32)> {
    let edge = (h - room) / 2.;
    if edge < 12. {
        return Vec::new();
    }
    vec![(0., edge - 12.), (h - edge + 12., h)]
}

/// What a frame costs the painter.
#[derive(Clone, Copy, Debug, Default)]
struct Counts {
    draws: usize,
    points: usize,
}

impl Counts {
    fn of(drawn: &Frame) -> Self {
        let points = |draw: &Draw| match draw {
            Draw::Quad { .. } => 0,
            Draw::Path { points, .. } => points.len(),
        };
        Self {
            draws: drawn.draws.len(),
            points: drawn.draws.iter().map(points).sum(),
        }
    }

    fn within(&self, budget: Self) -> bool {
        self.draws <= budget.draws && self.points <= budget.points
    }
}

/// Every study keeps to the budget with forty agents of any one status, in the
/// whole panel, in a protected gap and in the shortest one that still draws.
#[test]
fn a_full_fleet_keeps_every_study_within_the_budget() {
    let fleets = STATES.map(|status| uniform(40, status));
    for i in studies() {
        for (w, h) in PANELS {
            let budget = if w < 400. { NARROW } else { BROAD };
            for room in [h, 96., 60.] {
                for fleet in &fleets {
                    for seconds in [0., 1.5, 3., 6.1, 7.5, 9., 10.5] {
                        let found = Counts::of(&frame(i, w, h, seconds, &bands(h, room), fleet));
                        let at = format!("{i} {w}x{h} with {room} at {seconds}");
                        assert!(found.within(budget), "{at}: {found:?}");
                    }
                }
            }
        }
    }
}
