//! The layer's budget for a fleet of any size and make-up. A figure that spreads
//! its agents over several bays draws each bay in less detail once the panel
//! holds a crowd, and the count where it does is where it draws the most, so
//! both sides of those counts are asked here.

use super::*;
use crate::ambient::{
    fleet::{Surroundings, Turn},
    study::Study,
};
use spaceport_client::protocol::AgentStatus::{self, Blocked, Done, Idle, Unknown, Working};

/// What the agents of a fleet are doing, over and over down its list.
const MIXES: [&[AgentStatus]; 6] = [
    &[Blocked, Working, Working, Idle, Done],
    &[Blocked],
    &[Working],
    &[Idle],
    &[Done],
    &[Unknown],
];

/// Fleets either side of the counts where a figure sheds detail, up to the most
/// marks a census lays out.
const CROWDS: [usize; 8] = [12, 13, 16, 17, 24, 25, 32, 40];

/// The panels, and the most shapes a frame may hold in each.
const PANELS: [(f32, f32, usize); 4] = [
    (232., 640., 3_000),
    (232., 1_300., 3_000),
    (380., 720., 3_000),
    (900., 900., 6_000),
];

fn crowd(mix: &[AgentStatus], count: usize) -> Fleet {
    Fleet::new(
        (0..count)
            .map(|n| Creature {
                endpoint: "local".into(),
                pane: format!("p{n}").into(),
                status: mix[n % mix.len()],
            })
            .collect(),
    )
}

/// The same fleet on its busiest, when it draws the most: full load, and every agent
/// new to its state.
fn at_once(fleet: Fleet) -> Fleet {
    let turn = Turn {
        from: Some(Unknown),
        age: 0.4,
    };
    let turns = vec![Some(turn); fleet.agents().len()];
    fleet.among(Surroundings { load: 1., turns })
}

/// Every crowd in every panel, all of it changing at once.
fn keep_to_the_budget(of: impl Fn(Scene) -> bool) {
    let fleets: Vec<(&[AgentStatus], usize, Fleet)> = MIXES
        .iter()
        .flat_map(|&mix| {
            CROWDS
                .iter()
                .map(move |&count| (mix, count, at_once(crowd(mix, count))))
        })
        .collect();
    let mut over = Vec::new();
    for &style in Ambient::ALL {
        let Some(scene) = study::scene(style).filter(|&scene| of(scene)) else {
            continue;
        };
        for (w, h, most) in PANELS {
            for (mix, count, fleet) in &fleets {
                let (peak, at) = SECONDS
                    .iter()
                    .map(|&s| (study::frame(scene, w, h, s, &[], fleet).draws.len(), s))
                    .max_by_key(|&(drawn, _)| drawn)
                    .unwrap();
                if peak > most {
                    over.push(format!(
                        "{style:?} {w}x{h}, {count} {mix:?} at {at} s: {peak}"
                    ));
                }
            }
        }
    }
    assert!(over.is_empty(), "{}", over.join("\n"));
}

/// The moments a crowded figure was found to draw the most, out of ten in every
/// second of the loop.
const SECONDS: [f32; 6] = [1., 2.3, 5.5, 6., 8.2, 9.4];

#[test]
fn a_crowd_in_far_reach_habitats_keeps_to_the_budget() {
    keep_to_the_budget(|scene| matches!(scene, Scene::Study(Study::FarReach(0..5))));
}

#[test]
fn a_crowd_in_far_reach_workshop_keeps_to_the_budget() {
    keep_to_the_budget(|scene| matches!(scene, Scene::Study(Study::FarReach(5..10))));
}

#[test]
fn a_crowd_in_far_reach_commons_keeps_to_the_budget() {
    keep_to_the_budget(|scene| matches!(scene, Scene::Study(Study::FarReach(10..15))));
}

#[test]
fn a_crowd_in_far_reach_exterior_keeps_to_the_budget() {
    keep_to_the_budget(|scene| matches!(scene, Scene::Study(Study::FarReach(15..))));
}

#[test]
fn a_crowd_on_the_night_shift_keeps_to_the_budget() {
    keep_to_the_budget(|scene| matches!(scene, Scene::Study(Study::NightShift(_))));
}

#[test]
fn a_crowd_in_the_nearfield_keeps_to_the_budget() {
    keep_to_the_budget(|scene| matches!(scene, Scene::Study(Study::Nearfield(_))));
}

#[test]
fn a_crowd_in_the_garden_or_the_weather_keeps_to_the_budget() {
    keep_to_the_budget(|scene| !matches!(scene, Scene::Study(_)));
}
