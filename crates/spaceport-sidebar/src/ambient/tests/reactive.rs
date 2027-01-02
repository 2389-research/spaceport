//! What a style does about the world round it: the machines' load, an agent that
//! has just changed state, and one that has long been as it is.

use super::*;
use crate::ambient::study::Study;
use crate::ambient::{
    draw::{Draw, Frame, Ink as Slot},
    fleet::{Surroundings, Turn},
};
use spaceport_client::protocol::AgentStatus;

const STATES: [AgentStatus; 5] = [
    AgentStatus::Blocked,
    AgentStatus::Working,
    AgentStatus::Working,
    AgentStatus::Idle,
    AgentStatus::Done,
];

fn agents(count: usize) -> Fleet {
    let states: Vec<AgentStatus> = STATES.iter().copied().cycle().take(count).collect();
    fleet_of(&states)
}

fn fleet_of(states: &[AgentStatus]) -> Fleet {
    Fleet::new(
        states
            .iter()
            .enumerate()
            .map(|(n, &status)| Creature {
                endpoint: "local".into(),
                pane: format!("p{n}").into(),
                status,
            })
            .collect(),
    )
}

fn turn(from: Option<AgentStatus>, age: f32) -> Option<Turn> {
    Some(Turn { from, age })
}

/// `count` agents under `load`, each having reached its state as `turn` says.
fn under(count: usize, load: f32, turn: Option<Turn>) -> Fleet {
    agents(count).among(Surroundings {
        load,
        turns: vec![turn; count],
    })
}

fn drawn(style: Ambient, fleet: &Fleet, seconds: f32) -> Frame {
    let scene = study::scene(style).unwrap();
    study::frame(scene, 232., 640., seconds, &[], fleet)
}

/// The brightest shape a frame draws in `ink`.
fn brightest(frame: &Frame, ink: Slot) -> f32 {
    let of = |draw: &Draw| match draw {
        Draw::Quad { ink, alpha, .. } | Draw::Path { ink, alpha, .. } => (*ink, *alpha),
    };
    frame
        .draws
        .iter()
        .map(of)
        .filter(|(used, _)| *used == ink)
        .map(|(_, alpha)| alpha)
        .fold(0., f32::max)
}

#[test]
fn load_and_changes_move_only_the_styles_built_to_react() {
    let still = agents(13);
    let busy = under(13, 0.9, None);
    let changed = under(13, 0., turn(Some(AgentStatus::Idle), 1.));
    let moved = |fleet: &Fleet| -> Vec<Ambient> {
        Ambient::ALL
            .iter()
            .copied()
            .filter(|&style| study::scene(style).is_some())
            .filter(|&style| drawn(style, fleet, 3.) != drawn(style, &still, 3.))
            .collect()
    };
    let straining: Vec<Ambient> = straining()
        .chain([Ambient::Garden, Ambient::Caldera, Ambient::Weather])
        .collect();
    let moving = moved(&busy);
    for style in Ambient::ALL {
        let moves = moving.contains(style);
        assert_eq!(moves, straining.contains(style), "{style:?}");
    }
    // Every style that draws a mark for each agent shows which one changed.
    let marks: Vec<Ambient> = marking()
        .chain([Ambient::Garden, Ambient::Weather])
        .collect();
    let moving = moved(&changed);
    for style in Ambient::ALL {
        let moves = moving.contains(style);
        assert_eq!(moves, marks.contains(style), "{style:?}");
    }
}

/// The styles whose own figure strains under the machines' load.
fn straining() -> impl Iterator<Item = Ambient> {
    family(|study| matches!(study, Study::Alien(_) | Study::Exo(_) | Study::DutyCycle(_)))
}

/// The styles that lay out a mark for each counted agent.
fn marking() -> impl Iterator<Item = Ambient> {
    family(|study| {
        matches!(
            study,
            Study::FarReach(_) | Study::NightShift(_) | Study::Nearfield(_)
        )
    })
}

/// The styles whose study is one `of` accepts.
fn family(of: fn(Study) -> bool) -> impl Iterator<Item = Ambient> {
    Ambient::ALL
        .iter()
        .copied()
        .filter(move |&style| matches!(study::scene(style), Some(Scene::Study(study)) if of(study)))
}

/// One agent changes at a time, to each state in turn and in a room of any size:
/// the style shows it, once, and is itself again when it is over.
fn shows_each_change(styles: impl Iterator<Item = Ambient>, crowds: [usize; 3]) {
    for style in styles {
        for (index, status) in [
            (0, AgentStatus::Blocked),
            (1, AgentStatus::Working),
            (3, AgentStatus::Idle),
            (4, AgentStatus::Done),
        ] {
            for count in crowds {
                let at = |age| {
                    let mut turns = vec![None; count];
                    turns[index] = turn(Some(AgentStatus::Unknown), age);
                    drawn(
                        style,
                        &agents(count).among(Surroundings { load: 0., turns }),
                        3.,
                    )
                };
                let calm = drawn(style, &agents(count), 3.);
                assert_ne!(at(0.5), calm, "{style:?} {status:?} of {count}");
                assert_eq!(at(3.9), calm, "{style:?} {status:?} of {count} lingers");
            }
        }
    }
}

// The two checks over every style are the slow ones, so each family runs as a
// test of its own and they share the machine's cores.

#[test]
fn far_reach_shows_each_change_on_the_mark_it_added() {
    shows_each_change(
        family(|study| matches!(study, Study::FarReach(_))),
        [5, 13, 40],
    );
}

#[test]
fn night_shift_shows_each_change_on_the_mark_it_added() {
    shows_each_change(
        family(|study| matches!(study, Study::NightShift(_))),
        [5, 13, 40],
    );
}

#[test]
fn nearfield_shows_each_change_on_the_mark_it_added() {
    shows_each_change(
        family(|study| matches!(study, Study::Nearfield(_))),
        [5, 13, 40],
    );
}

#[test]
fn the_weather_shows_each_change_on_the_system_it_added() {
    // Its map has 24 places, and past that the idle and the done may have none.
    shows_each_change([Ambient::Weather].into_iter(), [5, 13, 24]);
}

#[test]
fn far_reach_first_half_stays_inside_the_budget_with_everything_at_once() {
    stays_inside_the_budget(family(|study| matches!(study, Study::FarReach(0..10))));
}

#[test]
fn far_reach_second_half_stays_inside_the_budget_with_everything_at_once() {
    stays_inside_the_budget(family(|study| matches!(study, Study::FarReach(10..))));
}

#[test]
fn night_shift_stays_inside_the_budget_with_everything_at_once() {
    stays_inside_the_budget(family(|study| matches!(study, Study::NightShift(_))));
}

#[test]
fn nearfield_stays_inside_the_budget_with_everything_at_once() {
    stays_inside_the_budget(family(|study| matches!(study, Study::Nearfield(_))));
}

#[test]
fn the_alien_instruments_and_the_garden_stay_inside_the_budget_with_everything_at_once() {
    let alien = family(|study| matches!(study, Study::Alien(_)));
    stays_inside_the_budget(alien.chain([Ambient::Garden]));
}

#[test]
fn the_duty_cycle_and_the_weather_stay_inside_the_budget_with_everything_at_once() {
    let duty = family(|study| matches!(study, Study::DutyCycle(_)));
    stays_inside_the_budget(duty.chain([Ambient::Weather]));
}

#[test]
fn the_exo_array_first_half_stays_inside_the_budget_with_everything_at_once() {
    stays_inside_the_budget(family(|study| matches!(study, Study::Exo(0..8))));
}

#[test]
fn the_exo_array_second_half_stays_inside_the_budget_with_everything_at_once() {
    stays_inside_the_budget(family(|study| matches!(study, Study::Exo(8..))));
}

/// A strained figure is a loop still: the frame it ends on is the one it began
/// with, but for the last hundredth of a second between them. Each shape counts
/// for as much as it shows, since one that fades out to start over is not drawn
/// at all in the frame where it is dark.
#[test]
fn a_strained_figure_closes_its_loop() {
    let middle = |frame: Frame| -> (f32, f32) {
        let shown = |draw: &Draw| match draw {
            Draw::Quad { x, y, alpha, .. } => ((*x, *y), *alpha),
            Draw::Path { points, alpha, .. } => {
                (points.last().copied().unwrap_or_default(), *alpha)
            }
        };
        let (x, y, all) = frame
            .draws
            .iter()
            .map(shown)
            .fold((0., 0., 0.), |sum, (p, a)| {
                (sum.0 + p.0 * a, sum.1 + p.1 * a, sum.2 + a)
            });
        (x / all, y / all)
    };
    let busy = under(13, 1., None);
    for style in straining().chain([Ambient::Weather]) {
        let (a, b) = (
            middle(drawn(style, &busy, 0.)),
            middle(drawn(style, &busy, 11.99)),
        );
        assert!(
            (a.0 - b.0).abs() < 2. && (a.1 - b.1).abs() < 2.,
            "{style:?}: {a:?} {b:?}"
        );
    }
}

fn stays_inside_the_budget(styles: impl Iterator<Item = Ambient>) {
    let cases = [
        (13, under(13, 1., turn(Some(AgentStatus::Working), 0.7))),
        (40, under(40, 1., turn(Some(AgentStatus::Working), 0.7))),
        (40, under(40, 1., turn(Some(AgentStatus::Working), 90_000.))),
    ];
    let mut over = Vec::new();
    for style in styles {
        let scene = study::scene(style).unwrap();
        for (w, h, most) in [
            (232., 80., 3_000),
            (232., 640., 3_000),
            (232., 1_300., 3_000),
            (380., 720., 3_000),
            (900., 900., 6_000),
        ] {
            for (count, fleet) in &cases {
                let peak = |fleet: &Fleet| {
                    (0..24)
                        .map(|n| study::frame(scene, w, h, n as f32 / 2., &[], fleet))
                        .map(|frame| frame.draws.len())
                        .max()
                        .unwrap()
                };
                let full = peak(fleet);
                if full > most {
                    let calm = peak(&agents(*count));
                    over.push(format!(
                        "{style:?} {w}x{h}, {count} agents: {full}, {calm} calm"
                    ));
                }
            }
        }
    }
    assert!(over.is_empty(), "{}", over.join("\n"));
}

#[test]
fn a_blocked_agent_outshines_whatever_else_is_going_on() {
    for style in marking().chain([Ambient::Garden, Ambient::Weather]) {
        for age in [0.3, 1., 2., 600., 90_000.] {
            let fleet = under(13, 1., turn(Some(AgentStatus::Working), age));
            for seconds in 0..12 {
                let frame = drawn(style, &fleet, seconds as f32);
                let blocked = brightest(&frame, Slot::Blocked);
                for other in [Slot::Working, Slot::Idle, Slot::Done] {
                    let other = brightest(&frame, other);
                    assert!(
                        blocked >= other,
                        "{style:?} at {age}: {blocked} under {other}"
                    );
                }
            }
        }
    }
}

#[test]
fn a_change_is_news_for_a_moment_and_only_if_it_was_seen() {
    let news = |from, age| Turn { from, age }.news();
    assert_eq!(news(Some(AgentStatus::Working), 1.), Some(1.));
    assert_eq!(news(Some(AgentStatus::Working), 4.), None);
    assert_eq!(news(Some(AgentStatus::Working), -1.), None);
    assert_eq!(news(Some(AgentStatus::Working), f32::NAN), None);
    assert_eq!(news(None, 1.), None, "the first sight of an agent");
}

#[test]
fn a_load_that_is_no_share_is_held_to_one() {
    for (load, held) in [(-1., 0.), (0.4, 0.4), (7., 1.), (f32::NAN, 0.)] {
        assert_eq!(under(1, load, None).mood().load, held);
    }
}

#[test]
fn changes_are_heard_by_state_latest_first() {
    let states = [
        AgentStatus::Done,
        AgentStatus::Blocked,
        AgentStatus::Done,
        AgentStatus::Idle,
    ];
    let changed = |age| turn(Some(AgentStatus::Working), age);
    let fleet = fleet_of(&states).among(Surroundings {
        load: 0.,
        turns: vec![changed(2.), changed(1.), changed(0.5), None],
    });
    let news = fleet.mood().news;
    assert_eq!(news.of(AgentStatus::Done).collect::<Vec<_>>(), [0.5, 2.]);
    assert_eq!(news.of(AgentStatus::Blocked).collect::<Vec<_>>(), [1.]);
    assert_eq!(news.of(AgentStatus::Idle).count(), 0);

    let turns = (0..9).rev().map(|n| changed(0.1 * n as f32)).collect();
    let crowd = fleet_of(&[AgentStatus::Done; 9]).among(Surroundings { load: 0., turns });
    let heard: Vec<f32> = crowd.mood().news.of(AgentStatus::Done).collect();
    assert_eq!(heard, [0., 0.1, 0.2], "a crowd is heard by its latest");
}

/// How many shapes the changes of `states` add to a frame of `style`, each agent
/// having come to its state the seconds ago that `ages` says.
fn added(style: Ambient, states: &[AgentStatus], ages: &[Option<f32>]) -> usize {
    let fleet = fleet_of(states);
    let calm = drawn(style, &fleet, 3.).draws.len();
    let turns = ages
        .iter()
        .map(|age| age.and_then(|age| turn(Some(AgentStatus::Working), age)))
        .collect();
    let changed = fleet.among(Surroundings { load: 0., turns });
    drawn(style, &changed, 3.).draws.len() - calm
}

/// Work that finishes as another agent blocks leaves both to be seen, whichever
/// the daemon lists first and whichever came a little before the other.
#[test]
fn no_change_hides_another() {
    let (done, blocked, busy) = (
        AgentStatus::Done,
        AgentStatus::Blocked,
        AgentStatus::Working,
    );
    for style in marking().chain([Ambient::Weather]) {
        for states in [
            [busy, done, blocked, busy, busy],
            [busy, blocked, done, busy, busy],
            [busy, done, done, busy, busy],
            [busy, blocked, blocked, busy, busy],
        ] {
            for (first, second) in [(0.5, 0.5), (0.5, 0.9), (0.9, 0.5)] {
                let one = added(style, &states, &[None, Some(first)]);
                let other = added(style, &states, &[None, None, Some(second)]);
                let both = added(style, &states, &[None, Some(first), Some(second)]);
                let what = format!("{style:?}: {states:?} {first} and {second} s ago");
                assert!(one > 0 && other > 0, "{what}: {one} and {other}");
                // Caldera's mountain answers only the latest of each state, so two
                // alike add less there than they do apart.
                if style != Ambient::Caldera || states[1] != states[2] {
                    assert_eq!(both, one + other, "{what}");
                }
            }
        }
    }
}

#[test]
fn a_long_stay_shows_in_the_garden() {
    let at = |age| drawn(Ambient::Garden, &under(13, 0., turn(None, age)), 3.);
    assert_eq!(at(1.), at(30.), "a short stay is no stay");
    assert_ne!(at(30.), at(1_200.));
    assert_ne!(at(1_200.), at(20_000.));
}
