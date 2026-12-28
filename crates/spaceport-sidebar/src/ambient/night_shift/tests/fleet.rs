//! What a Night Shift study reads of the fleet: the census counts every agent
//! whatever order the daemon reports them in, an empty fleet draws nothing but
//! the floor, and a fuller or busier fleet draws more and brighter.

use super::*;

/// The ink a draw is painted in.
fn tint(draw: &Draw) -> Ink {
    match draw {
        Draw::Quad { ink, .. } | Draw::Path { ink, .. } => *ink,
    }
}

#[test]
fn an_empty_fleet_draws_only_the_floor() {
    let none = fleet_of(&[]);
    for i in studies() {
        for (w, h) in [(232., 640.), (400., 1200.)] {
            let drawn = frame(i, w, h, 3., &[], &none);
            assert_eq!(drawn.draws.len(), 1, "{i} in {w}x{h}");
            assert_eq!(drawn.draws[0].part(), Part::Floor, "{i}");
        }
    }
}

/// A mark stands for a counted agent and never for one in particular, so a fleet
/// the daemon reports in the opposite order draws the same frame.
#[test]
fn the_census_is_invariant_under_a_permutation_of_the_records() {
    let fleet = mixed(13);
    let mut reversed = fleet.agents().to_vec();
    reversed.reverse();
    let backwards = Fleet::new(reversed);
    for i in studies() {
        for seconds in [0., 4.5] {
            assert_eq!(
                frame(i, 240., 900., seconds, &[], &fleet),
                frame(i, 240., 900., seconds, &[], &backwards),
                "{i} at {seconds}"
            );
        }
    }
}

/// The handoff's three fleet sizes: none, the sample thirteen and the counted
/// forty, each drawn at every phase of the loop.
#[test]
fn zero_thirteen_and_forty_agents_all_draw_and_keep_the_contract() {
    for n in [0, 13, 40] {
        let fleet = mixed(n);
        for i in studies() {
            for k in (0..96).step_by(16) {
                check(i, 232., 780., &[], k as f32 / 8., &fleet);
            }
        }
    }
}

/// Every agent a study counts shows as a mark: a fleet of one status draws that
/// status ink, for each of the five.
#[test]
fn every_status_the_daemon_reports_reaches_a_mark() {
    for status in STATES {
        let fleet = uniform(12, status);
        for i in studies() {
            let drawn = frame(i, 240., 900., 3., &[], &fleet);
            let wanted = support::ink(status);
            assert!(
                drawn.draws.iter().skip(1).any(|draw| tint(draw) == wanted),
                "{i} draws no {status:?} mark"
            );
        }
    }
}

/// A study names the blocked state in its own way, and none of them draws that
/// ink for a fleet with nothing blocked in it.
#[test]
fn only_a_blocked_fleet_draws_the_blocked_ink() {
    for i in studies() {
        for status in [
            AgentStatus::Working,
            AgentStatus::Idle,
            AgentStatus::Done,
            AgentStatus::Unknown,
        ] {
            let drawn = frame(i, 240., 900., 3., &[], &uniform(13, status));
            assert!(
                !drawn
                    .draws
                    .iter()
                    .skip(1)
                    .any(|draw| tint(draw) == Ink::Blocked),
                "{i} drew the blocked ink for a {status:?} fleet"
            );
        }
        let blocked = frame(i, 240., 900., 3., &[], &uniform(13, AgentStatus::Blocked));
        assert!(
            blocked
                .draws
                .iter()
                .skip(1)
                .any(|draw| tint(draw) == Ink::Blocked),
            "{i} draws no blocked mark for a blocked fleet"
        );
    }
}

/// The more agents a study is given, the more of the figure it draws: nothing is
/// copied to fill a bay the fleet does not fill. The fleets are all working, so
/// the marks are the only thing that changes with the size.
#[test]
fn a_fuller_fleet_draws_more_of_the_figure() {
    for i in studies() {
        let counts: Vec<usize> = [1, 5, 13, 40]
            .into_iter()
            .map(|n| {
                frame(i, 232., 780., 3., &[], &uniform(n, AgentStatus::Working))
                    .draws
                    .len()
            })
            .collect();
        for (at, n) in counts.windows(2).zip([1, 5, 13]) {
            assert!(at[0] < at[1], "{i}: a fleet of {n} drew {at:?}");
        }
    }
}

/// The fleet's load lifts the structure it does not own: a busy room draws its
/// figure brighter than a still one of the same size.
#[test]
fn a_busy_fleet_draws_brighter_structure_than_a_still_one() {
    for i in studies() {
        let light = frame(i, 240., 900., 3., &[], &uniform(13, AgentStatus::Idle));
        let busy = frame(i, 240., 900., 3., &[], &uniform(13, AgentStatus::Working));
        let sum = |frame: &Frame| {
            frame
                .draws
                .iter()
                .skip(1)
                .map(|draw| match draw {
                    Draw::Quad { alpha, .. } | Draw::Path { alpha, .. } => *alpha,
                })
                .sum::<f32>()
        };
        assert!(sum(&busy) > sum(&light), "{i}");
    }
}

/// How many marks of `status` a frame shows inside its gap, told by the stroke
/// only a mark draws in that status ink: a figure tints its faces and its lamps,
/// and leaves its strokes in its own inks.
fn marks(drawn: &Frame, status: AgentStatus) -> usize {
    let (wanted, corners, each) = match status {
        AgentStatus::Blocked => (Ink::Blocked, 2, 2),
        AgentStatus::Working => (Ink::Working, 3, 1),
        AgentStatus::Idle => (Ink::Idle, 2, 1),
        AgentStatus::Done => (Ink::Done, 5, 1),
        AgentStatus::Unknown => (Ink::Unknown, 0, 1),
    };
    let clip = drawn.clip();
    let shown = drawn.draws.iter().filter(|draw| match draw {
        Draw::Path {
            points,
            width,
            ink,
            alpha,
            ..
        } => {
            let (x, y) = points
                .iter()
                .fold((0., 0.), |sum, p| (sum.0 + p.0, sum.1 + p.1));
            let n = points.len() as f32;
            let within =
                (0. ..=clip.w).contains(&(x / n)) && (clip.y..=clip.y + clip.h).contains(&(y / n));
            // The study's own strength fades a mark in a short gap, and no more.
            let bright = *alpha >= 0.5 * drawn.stage.strength;
            *width > 0. && *ink == wanted && points.len() == corners && within && bright
        }
        Draw::Quad { ink, .. } => corners == 0 && *ink == wanted,
    });
    shown.count() / each
}

/// Every counted agent has exactly one mark in its own ink and shape, inside the
/// gap and at full opacity, all through the loop and in every shape of panel.
#[test]
fn every_counted_agent_keeps_one_readable_mark_all_through_the_loop() {
    for i in studies() {
        for (w, h) in [(232., 484.), (232., 210.), (380., 484.), (900., 780.)] {
            for (status, n) in STATES.into_iter().zip([13, 40, 9, 24, 1]) {
                let fleet = uniform(n, status);
                for k in 0..24 {
                    let seconds = 0.5 * k as f32;
                    let drawn = frame(i, w, h, seconds, &[], &fleet);
                    assert_eq!(
                        marks(&drawn, status),
                        n,
                        "{i} in {w}x{h} at {seconds}: {status:?}"
                    );
                }
            }
        }
    }
}
