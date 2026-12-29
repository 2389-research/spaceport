//! Which creature a click picks: the one that is drawn under the pointer, at rest
//! and while it jumps, however far it stands out of its own spot.

use super::*;
use crate::ambient::fleet::{Surroundings, Turn};

/// Two creatures of a 232 by 640 panel, one below the other: `front` is `p15` and
/// `back` is `p648`, whose spot is just over it.
fn pair(front: AgentStatus, back: AgentStatus, age: Option<f32>) -> Fleet {
    let creature = |pane: &'static str, status| Creature {
        endpoint: "local".into(),
        pane: pane.into(),
        status,
    };
    let turn = |age| Turn {
        from: Some(AgentStatus::Unknown),
        age,
    };
    Fleet::new(vec![creature("p15", front), creature("p648", back)]).among(Surroundings {
        load: 0.,
        turns: vec![age.map(turn), None],
    })
}

fn garden(fleet: &Fleet, seconds: f32) -> Garden {
    played(fleet, 232., 640., seconds, &[], Input::default(), None)
}

/// The pane a click at `point` opens in the frame.
fn opens(garden: &Garden, point: (f32, f32)) -> Option<String> {
    let playfield = Playfield::default();
    playfield.note(garden.glyphs.clone());
    playfield.under(point).map(|glyph| glyph.pane.to_string())
}

/// The middles of the rings a frame outlines bodies and heads with in `ink`: the
/// only strokes of fifteen points.
fn outlined(garden: &Garden, ink: Ink) -> Vec<(f32, f32)> {
    let middle = |points: &[(f32, f32)]| {
        let ring = &points[..points.len() - 1];
        let sum = ring
            .iter()
            .fold((0., 0.), |sum, p| (sum.0 + p.0, sum.1 + p.1));
        (sum.0 / ring.len() as f32, sum.1 / ring.len() as f32)
    };
    garden
        .frame
        .draws
        .iter()
        .filter_map(|draw| match draw {
            Draw::Path {
                points,
                width,
                ink: used,
                ..
            } if *width > 0. && points.len() == 15 && *used == ink => Some(middle(points)),
            _ => None,
        })
        .collect()
}

#[test]
fn a_click_on_a_blocked_head_opens_the_blocked_pane() {
    let garden = garden(&pair(AgentStatus::Blocked, AgentStatus::Idle, None), 0.);
    let head = (177.55, 603.16);
    assert_eq!(opens(&garden, head).as_deref(), Some("p15"));
    // The sleeper behind it still answers for itself, and for its own spot.
    let behind = &garden.glyphs[1];
    assert_eq!(opens(&garden, behind.at).as_deref(), Some("p648"));
    let above = (behind.at.0, behind.at.1 - HIT + 0.5);
    assert_eq!(opens(&garden, above).as_deref(), Some("p648"));
}

#[test]
fn a_click_picks_the_body_or_head_that_is_drawn_there() {
    let states = [
        (AgentStatus::Blocked, Ink::Blocked),
        (AgentStatus::Done, Ink::Done),
        (AgentStatus::Working, Ink::Working),
        (AgentStatus::Unknown, Ink::Unknown),
    ];
    for (status, ink) in states {
        // At rest, and all the way through a jump.
        for age in [None]
            .into_iter()
            .chain((0..22).map(|n| Some(0.1 * n as f32)))
        {
            for seconds in [0., 3.3, 7.] {
                let garden = garden(&pair(status, AgentStatus::Idle, age), seconds);
                let middles = outlined(&garden, ink);
                assert!(!middles.is_empty(), "{status:?} has no outline");
                for middle in middles {
                    assert_eq!(
                        opens(&garden, middle).as_deref(),
                        Some("p15"),
                        "{status:?} at {seconds} s, {age:?} s after its change: {middle:?}"
                    );
                }
            }
        }
    }
}

/// A creature hidden behind another is not picked through it, and shows wherever
/// the front one leaves it to be seen.
#[test]
fn a_full_gap_opens_the_creature_in_front() {
    let fleet = fleet_of(&[AgentStatus::Blocked; MAX_CREATURES]);
    let garden = garden(&fleet, 2.);
    for glyph in garden.glyphs.iter() {
        for oval in &glyph.drawn {
            let opened = opens(&garden, oval.at).unwrap();
            let front = garden.glyphs.iter().find(|one| one.pane == opened).unwrap();
            assert!(
                front.at.1 >= glyph.at.1,
                "{opened} is behind {}",
                glyph.pane
            );
            assert!(front.shows(oval.at));
        }
    }
}
