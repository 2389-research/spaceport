//! What the census does to a Nearfield frame: the same records in another order
//! draw the same machine, the marks saturate at forty in the handoff's priority
//! order while the load still reads the whole fleet, a status changes what is
//! drawn, and nothing about an agent but its state is reachable from the scene.

use super::*;

/// The census is invariant under the order the daemon's records arrive in, so a
/// fleet whose rows were shuffled draws the same machine: no station stands for a
/// particular agent.
#[test]
fn the_frame_is_the_same_whatever_order_the_records_arrive_in() {
    for i in ported() {
        let statuses = [
            AgentStatus::Blocked,
            AgentStatus::Working,
            AgentStatus::Unknown,
            AgentStatus::Idle,
            AgentStatus::Working,
            AgentStatus::Done,
            AgentStatus::Blocked,
            AgentStatus::Idle,
        ];
        let mut shuffled = statuses;
        shuffled.reverse();
        shuffled.swap(1, 5);
        for seconds in [0., 6.] {
            assert_eq!(
                frame(i, 240., 640., seconds, &[], &fleet(&statuses)),
                frame(i, 240., 640., seconds, &[], &fleet(&shuffled)),
                "{i} at {seconds}"
            );
        }
    }
}

/// A room of more than forty agents draws the marks of the forty the census
/// lists, in the handoff's priority order — blocked first, then working, idle,
/// done and unknown — so the figure is the same as the saturated room's.
#[test]
fn the_marks_saturate_at_forty_in_priority_order() {
    for i in ported() {
        // Every agent in one state, and a hundred of them: the load saturates
        // with the marks, so the frame is the forty-agent one's exactly.
        for status in [
            AgentStatus::Blocked,
            AgentStatus::Working,
            AgentStatus::Idle,
            AgentStatus::Done,
            AgentStatus::Unknown,
        ] {
            assert_eq!(
                frame(i, 240., 900., 4., &[], &uniform(100, status)),
                frame(i, 240., 900., 4., &[], &uniform(40, status)),
                "{i} in {status:?}"
            );
        }
        // The forty the census lists are the highest-priority ones: the agent
        // beyond the fortieth is the one the handoff's own order drops last.
        let mut crowded = vec![AgentStatus::Idle; 40];
        crowded.push(AgentStatus::Unknown);
        assert_eq!(
            frame(i, 240., 900., 4., &[], &fleet(&crowded)),
            frame(i, 240., 900., 4., &[], &fleet(&[AgentStatus::Idle; 40])),
            "{i}: the fortieth mark is not the handoff's"
        );
    }
}

/// A status reaches the machine: the same count of agents in another state draws
/// another frame, which is what makes the scene the roster's.
#[test]
fn every_status_reaches_the_machine() {
    for i in ported() {
        let states = [
            AgentStatus::Blocked,
            AgentStatus::Working,
            AgentStatus::Idle,
            AgentStatus::Done,
            AgentStatus::Unknown,
        ];
        for (place, status) in states.iter().enumerate() {
            // Idle is the baseline the others are measured against.
            if *status == AgentStatus::Idle {
                continue;
            }
            let mut shifted = [AgentStatus::Idle; 5];
            shifted[place] = *status;
            assert_ne!(
                frame(i, 240., 900., 3., &[], &fleet(&shifted)),
                frame(i, 240., 900., 3., &[], &fleet(&[AgentStatus::Idle; 5])),
                "{i}: {status:?} drew the idle room"
            );
        }
    }
}

/// Nothing about an agent but its state is reachable: a fleet whose rows were
/// renamed, and whose panes moved, draws the same frame, because the scene is
/// handed the census and never a row.
#[test]
fn no_name_a_title_or_a_pane_reaches_the_frame() {
    for i in ported() {
        let statuses = [
            AgentStatus::Blocked,
            AgentStatus::Working,
            AgentStatus::Idle,
            AgentStatus::Done,
            AgentStatus::Unknown,
            AgentStatus::Working,
            AgentStatus::Blocked,
        ];
        let named = Fleet::new(
            statuses
                .iter()
                .enumerate()
                .map(|(index, status)| Creature {
                    endpoint: format!("host-{index}").into(),
                    pane: format!("pane-{index}").into(),
                    status: *status,
                })
                .collect(),
        );
        let renamed = Fleet::new(
            statuses
                .iter()
                .enumerate()
                .map(|(index, status)| Creature {
                    endpoint: format!("another-host-{index}").into(),
                    pane: format!("a-private-terminal-{index}").into(),
                    status: *status,
                })
                .collect(),
        );
        for seconds in [0., 6.5] {
            assert_eq!(
                frame(i, 240., 640., seconds, &[], &named),
                frame(i, 240., 640., seconds, &[], &renamed),
                "{i} at {seconds}"
            );
        }
    }
}

/// A fuller fleet draws a brighter structure: the load lifts the glow a faint
/// structural mark is drawn at, which is what makes a busy room read as busy.
#[test]
fn a_harder_shift_draws_a_brighter_structure() {
    for i in ported() {
        let dim = frame(i, 240., 640., 3., &[], &shift(1));
        let busy = frame(i, 240., 640., 3., &[], &shift(40));
        // The brightest mark saturates in both rooms, so the light the whole
        // figure draws is what tells them apart.
        let light = |drawn: &Frame| {
            drawn
                .draws
                .iter()
                .skip(1)
                .map(|draw| match draw {
                    Draw::Quad { alpha, .. } | Draw::Path { alpha, .. } => *alpha,
                })
                .sum::<f32>()
        };
        assert!(
            light(&busy) > light(&dim),
            "{i}: {} against {}",
            light(&busy),
            light(&dim)
        );
    }
}

/// Every working count between a still room and a full one draws a bounded
/// frame: the load changes the handoff's own — the glow a faint structural mark
/// takes and the sway a phase crosses — and never the ceiling or the bounds.
#[test]
fn every_working_count_draws_a_bounded_frame() {
    for i in ported() {
        for working in 0..=40 {
            let mut agents = vec![AgentStatus::Idle; 40];
            for agent in &mut agents[..working] {
                *agent = AgentStatus::Working;
            }
            let drawn = frame(i, 240., 640., 3., &[], &fleet(&agents));
            assert!(drawn.draws.len() > 1, "{i} at {working} working");
            for draw in drawn.draws.iter().skip(1) {
                let alpha = match draw {
                    Draw::Quad { alpha, .. } | Draw::Path { alpha, .. } => *alpha,
                };
                assert!(
                    alpha > 0. && alpha <= crate::ambient::MAX_ALPHA,
                    "{i} at {working} working: {draw:?}"
                );
            }
        }
    }
}
