#![allow(clippy::unwrap_used, clippy::expect_used)]
use super::*;
use core::prelude::v1::test;

mod aim;
mod replay;

/// A panel the garden is pinned in, and the bands its rows leave: the gap
/// reaches 312..640 of it, 328 tall, which is the room a scene draws a figure
/// in at full strength.
const W: f32 = 232.;
const H: f32 = 640.;
const BANDS: &[(f32, f32)] = &[(0., 300.)];

/// The draw ceilings every ambient frame keeps: a narrow panel may not exceed
/// the first, and a panel past 400 pixels the second.
const NARROW_CEILING: usize = 3000;
const WIDE_CEILING: usize = 6000;

/// A fleet of one agent per `status`, at `p0`, `p1` and so on.
fn fleet_of(statuses: &[AgentStatus]) -> Fleet {
    Fleet::new(
        statuses
            .iter()
            .enumerate()
            .map(|(index, status)| Creature {
                endpoint: "local".into(),
                pane: format!("p{index}").into(),
                status: *status,
            })
            .collect(),
    )
}

/// One agent, at the pane the placement below is pinned on.
fn one(status: AgentStatus) -> Fleet {
    fleet_of(&[status])
}

/// The garden one fleet makes at the loop's start, in the pinned panel.
fn drawn(fleet: &Fleet) -> Frame {
    frame(fleet, W, H, 0., BANDS, None)
}

/// Equal inputs make equal frames: the same fleet at the same instant is one
/// frame, twice, so nothing in the garden is read from a clock or kept between
/// calls.
#[test]
fn the_same_fleet_at_the_same_second_is_the_same_frame() {
    let fleet = fleet_of(&[
        AgentStatus::Working,
        AgentStatus::Idle,
        AgentStatus::Blocked,
        AgentStatus::Done,
    ]);
    for step in [0., 1.5, 7.25] {
        assert_eq!(
            frame(&fleet, W, H, step, BANDS, None),
            frame(&fleet, W, H, step, BANDS, None),
            "at {step} seconds"
        );
    }
    assert_ne!(
        frame(&fleet, W, H, 0., BANDS, None),
        frame(&fleet, W, H, 3., BANDS, None),
        "the loop moves the garden"
    );
}

/// Two fleets the daemon reports differently are two frames: a creature that
/// changed state, and an agent that arrived or left.
#[test]
fn a_fleet_that_changed_draws_another_frame() {
    let working = drawn(&one(AgentStatus::Working));
    for status in [
        AgentStatus::Idle,
        AgentStatus::Blocked,
        AgentStatus::Done,
        AgentStatus::Unknown,
    ] {
        assert_ne!(drawn(&one(status)), working, "{status:?}");
    }
    assert_ne!(
        drawn(&fleet_of(&[AgentStatus::Idle, AgentStatus::Idle])),
        drawn(&one(AgentStatus::Idle)),
        "an agent that arrived moved nothing"
    );
}

/// A creature's place is hashed from the pane it stands for, so an agent keeps
/// it while other agents come and go: the fleet's order is the daemon's, and a
/// scene that cannot draw a list of it must not shuffle it either.
#[test]
fn an_agent_keeps_its_place_while_others_come_and_go() {
    let alone = played(
        &fleet_of(&[AgentStatus::Idle]),
        W,
        H,
        0.,
        BANDS,
        Input::default(),
        None,
    );
    let company = played(
        &fleet_of(&[
            AgentStatus::Idle,
            AgentStatus::Working,
            AgentStatus::Blocked,
        ]),
        W,
        H,
        0.,
        BANDS,
        Input::default(),
        None,
    );
    assert_eq!(alone.glyphs[0], company.glyphs[0], "the agent moved");
}

/// The placement is pinned: a creature's place is the lattice cell the pane's
/// hash lands in, nudged only where another creature already holds it, so a
/// change to the hash or to the lattice arithmetic is a change to every frame
/// laid out from it. The constants in `hash_of` are the format.
#[test]
fn a_creature_lives_where_its_pane_places_it() {
    let drawn = played(
        &one(AgentStatus::Idle),
        W,
        H,
        0.,
        BANDS,
        Input::default(),
        None,
    );
    let clip = drawn.frame.clip();
    assert_eq!((clip.y, clip.h), (312., 328.), "the gap the rows leave");
    let at = drawn.glyphs[0].at;
    assert!(
        (at.0 - 45.).abs() < 0.01 && (at.1 - 577.).abs() < 0.01,
        "p0 lives at {at:?}"
    );
    // Every creature is inside the gap the frame is cut to, held clear of its
    // own edges.
    for step in 0..8 {
        let fleet = fleet_of(&[
            AgentStatus::Working,
            AgentStatus::Idle,
            AgentStatus::Blocked,
            AgentStatus::Done,
            AgentStatus::Unknown,
            AgentStatus::Working,
            AgentStatus::Idle,
            AgentStatus::Blocked,
        ]);
        let drawn = played(&fleet, W, H, step as f32, BANDS, Input::default(), None);
        for glyph in drawn.glyphs.iter() {
            assert!(
                glyph.at.0 >= clip.x + EDGE - 6. && glyph.at.0 <= clip.x + clip.w - EDGE + 6.,
                "{:?} sits outside the gap across",
                glyph.pane
            );
            assert!(
                glyph.at.1 >= clip.y + EDGE - 6. && glyph.at.1 <= clip.y + clip.h - EDGE + 6.,
                "{:?} sits outside the gap down",
                glyph.pane
            );
        }
    }
}

/// One creature for each agent, and none for a fleet with none: a garden with
/// nothing in it keeps its floor and takes no pointer.
#[test]
fn one_creature_for_each_agent() {
    for count in 1..=8 {
        let fleet = fleet_of(&[AgentStatus::Working; 8][..count]);
        let drawn = played(&fleet, W, H, 0., BANDS, Input::default(), None);
        assert_eq!(drawn.glyphs.len(), count, "{count} agents");
        // The floor, and something for every creature.
        assert!(drawn.frame.draws.len() > count, "{count} agents");
    }
    let empty = played(&Fleet::default(), W, H, 0., BANDS, Input::default(), None);
    assert_eq!(
        empty.frame.draws.len(),
        1,
        "an empty garden washes the panel"
    );
    assert!(
        !empty.frame.stage.animate,
        "an empty garden has nothing to animate"
    );
    assert!(empty.glyphs.is_empty());
}

/// No two creatures of a full fleet share a cell, however full the gap is: two
/// bodies merging, or a dozing creature's z landing on a neighbour's dust, is
/// what this style must never draw.
#[test]
fn no_two_creatures_share_a_cell() {
    /// The small gap a full sidebar of rows leaves the garden.
    const CROWDED: &[(f32, f32)] = &[(0., 500.)];
    for agents in [8, MAX_CREATURES, 40] {
        let fleet = fleet_of(&[AgentStatus::Working; 40][..agents]);
        for (w, h, bands) in [(W, H, BANDS), (232., 640., CROWDED)] {
            let drawn = played(&fleet, w, h, 0., bands, Input::default(), None);
            assert!(!drawn.glyphs.is_empty(), "{agents} agents in {w}x{h}");
            for (index, left) in drawn.glyphs.iter().enumerate() {
                for right in drawn.glyphs.iter().skip(index + 1) {
                    let gap = ((left.at.0 - right.at.0).powi(2) + (left.at.1 - right.at.1).powi(2))
                        .sqrt();
                    assert!(
                        gap >= PITCH - 0.01,
                        "{:?} and {:?} are {gap} apart in {w}x{h}: {agents} agents merge",
                        left.pane,
                        right.pane
                    );
                }
            }
        }
    }
}

/// Two bodies stand clear of each other, even at the instant two working
/// neighbours run past: a creature keeps to its own cell, so a full gap is a
/// crowd rather than a set of two-headed blobs.
#[test]
fn no_two_bodies_merge_at_any_instant() {
    let fleet = fleet_of(&[AgentStatus::Working; MAX_CREATURES]);
    for step in 0..48 {
        let drawn = played(
            &fleet,
            W,
            H,
            step as f32 / 4.,
            BANDS,
            Input::default(),
            None,
        );
        let bodies = bodies(&drawn.frame, &drawn.glyphs);
        assert_eq!(bodies.len(), MAX_CREATURES, "at {step} quarter seconds");
        assert!(apart(&bodies), "two merged at {step} quarter seconds");
    }
}

/// A fleet past the cap shows every host's agents rather than the first host's
/// filling the gap: the hosts take turns.
#[test]
fn a_fleet_past_the_cap_shows_every_host() {
    let fleet = Fleet::new(
        (0..MAX_CREATURES + 8)
            .map(|index| Creature {
                endpoint: if index % 2 == 0 { "a" } else { "b" }.into(),
                pane: format!("p{index}").into(),
                status: AgentStatus::Idle,
            })
            .collect(),
    );
    let drawn = played(&fleet, W, H, 0., BANDS, Input::default(), None);
    assert_eq!(drawn.glyphs.len(), MAX_CREATURES);
    let showing = |endpoint: &str| {
        drawn
            .glyphs
            .iter()
            .filter(|glyph| glyph.endpoint == endpoint)
            .count()
    };
    assert_eq!(
        (showing("a"), showing("b")),
        (MAX_CREATURES / 2, MAX_CREATURES / 2),
        "one host filled the gap"
    );
}

/// A gap with fewer cells than the cap shows as many creatures as it has room
/// for rather than a crowd past what the gap holds.
#[test]
fn a_gap_with_few_cells_shows_only_what_it_has_room_for() {
    let fleet = fleet_of(&[AgentStatus::Idle; 40]);
    let drawn = played(&fleet, 60., 200., 0., &[(0., 60.)], Input::default(), None);
    assert!(
        !drawn.glyphs.is_empty() && drawn.glyphs.len() < MAX_CREATURES,
        "{} creatures",
        drawn.glyphs.len()
    );
}

/// A blocked agent is never the one a small gap leaves out, wherever its host
/// lists it: it is the one creature that asks for something.
#[test]
fn a_gap_with_few_cells_keeps_every_blocked_agent() {
    let mut statuses = [AgentStatus::Idle; 40];
    statuses[8] = AgentStatus::Blocked;
    statuses[39] = AgentStatus::Blocked;
    let fleet = fleet_of(&statuses);
    let drawn = played(&fleet, 130., 80., 0., &[], Input::default(), None);
    assert!(
        drawn.glyphs.len() < 9,
        "the gap has room for the whole fleet"
    );
    for pane in [8, 39].map(|index| &fleet.agents()[index].pane) {
        assert!(
            drawn.glyphs.iter().any(|glyph| glyph.pane == *pane),
            "{pane} is blocked and missing"
        );
    }
}

/// A fleet past the cap draws as many creatures as the gap holds cells for and
/// no more, and forty working agents stay a long way inside the ambient layer's
/// draw ceilings.
#[test]
fn a_fleet_past_the_cap_stays_inside_the_ceilings() {
    let fleet = fleet_of(&[AgentStatus::Working; 40]);
    let narrow = played(&fleet, W, H, 0., BANDS, Input::default(), None);
    assert_eq!(narrow.glyphs.len(), MAX_CREATURES);
    assert!(
        narrow.frame.draws.len() < NARROW_CEILING,
        "{} draws in a narrow panel",
        narrow.frame.draws.len()
    );
    let wide = played(&fleet, 420., H, 0., BANDS, Input::default(), None);
    assert!(
        wide.frame.draws.len() < WIDE_CEILING,
        "{} draws in a wide panel",
        wide.frame.draws.len()
    );
}

/// The loop closes without a seam and still moves in between: a creature at the
/// instant before the wrap is where the loop's start leaves it, so the fade of a
/// done creature and the breath of a dozing one do not pop every twelve
/// seconds. Both terms are whole turns of the loop; a half-turn term inverts at
/// the wrap and a countdown snaps back.
#[test]
fn the_loop_closes_without_a_seam() {
    let fleet = fleet_of(&[
        AgentStatus::Idle,
        AgentStatus::Done,
        AgentStatus::Idle,
        AgentStatus::Done,
    ]);
    assert_eq!(
        frame(&fleet, W, H, 0., BANDS, None),
        frame(&fleet, W, H, crate::ambient::LOOP, BANDS, None),
        "the loop repeats"
    );
    let alphas = |drawn: &Frame| -> Vec<f32> {
        let mut alphas: Vec<f32> = drawn
            .draws
            .iter()
            .skip(1)
            .map(|draw| match draw {
                Draw::Quad { alpha, .. } | Draw::Path { alpha, .. } => *alpha,
            })
            .collect();
        // Two marks at one depth may trade places in the order; their light may not.
        alphas.sort_by(f32::total_cmp);
        alphas
    };
    let before = alphas(&frame(
        &fleet,
        W,
        H,
        crate::ambient::LOOP - 0.001,
        BANDS,
        None,
    ));
    let after = alphas(&frame(&fleet, W, H, 0.001, BANDS, None));
    assert_eq!(before.len(), after.len(), "the cast changed at the wrap");
    for (index, (left, right)) in before.iter().zip(after.iter()).enumerate() {
        assert!(
            (left - right).abs() < 0.01,
            "draw {index} stepped {left} -> {right} at the wrap"
        );
    }
}

/// The held frame's hierarchy reads: at the loop's start a finished creature
/// rests dimmer than a dozing one, so a reduced-motion hold does not put done
/// above idle.
#[test]
fn a_done_creature_rests_below_a_dozing_one_when_held() {
    let body = |status: AgentStatus| -> f32 {
        let held = drawn(&one(status));
        held.draws
            .iter()
            .filter(|draw| is_creatures(draw))
            .map(|(Draw::Quad { alpha, .. } | Draw::Path { alpha, .. })| *alpha)
            .fold(0., f32::max)
    };
    assert!(
        body(AgentStatus::Done) < body(AgentStatus::Idle),
        "done {} is not below idle {}",
        body(AgentStatus::Done),
        body(AgentStatus::Idle)
    );
}

/// A held frame still reads as a garden: at the loop's start — the frame a
/// reduced-motion hold keeps — every state draws its own shape, so the four are
/// told apart with nothing moving.
#[test]
fn a_held_frame_tells_the_states_apart() {
    let held: Vec<(AgentStatus, Frame)> = [
        AgentStatus::Working,
        AgentStatus::Idle,
        AgentStatus::Blocked,
        AgentStatus::Done,
    ]
    .into_iter()
    .map(|status| (status, drawn(&one(status))))
    .collect();
    for (status, frame) in &held {
        assert!(
            frame.draws.len() > 1,
            "{status:?} drew nothing above its floor"
        );
    }
    for (index, (status, frame)) in held.iter().enumerate() {
        for (other, other_frame) in held.iter().skip(index + 1) {
            assert_ne!(
                frame.draws, other_frame.draws,
                "{status:?} and {other:?} draw the same held frame"
            );
        }
    }
}

/// Every creature stays inside the gap the frame is cut to, at every instant of
/// the loop, so none is ever drawn over a row. The lawn runs on past the gap's
/// sides, where the painter's clip cuts it.
#[test]
fn no_creature_is_drawn_over_a_row() {
    let fleet = fleet_of(&[
        AgentStatus::Working,
        AgentStatus::Idle,
        AgentStatus::Blocked,
        AgentStatus::Done,
        AgentStatus::Unknown,
    ]);
    for step in 0..12 {
        let drawn = frame(&fleet, W, H, step as f32, BANDS, None);
        let clip = drawn.clip();
        for draw in drawn.draws.iter().filter(|draw| is_creatures(draw)) {
            let (left, right, top, bottom) = match draw {
                Draw::Quad { x, y, w, h, .. } => (*x, *x + *w, *y, *y + *h),
                Draw::Path { points, .. } => points.iter().fold(
                    (f32::MAX, f32::MIN, f32::MAX, f32::MIN),
                    |(left, right, top, bottom), &(x, y)| {
                        (left.min(x), right.max(x), top.min(y), bottom.max(y))
                    },
                ),
            };
            assert!(top >= clip.y - 0.01, "{draw:?} reaches above the gap");
            assert!(
                bottom <= clip.y + clip.h + 0.01,
                "{draw:?} reaches below the gap"
            );
            assert!(left >= clip.x - 0.01, "{draw:?} reaches past the gap");
            assert!(
                right <= clip.x + clip.w + 0.01,
                "{draw:?} reaches past the gap"
            );
        }
    }
}

/// A panel with no room for a figure keeps the floor alone, and so does a panel
/// with no area at all.
#[test]
fn a_panel_with_no_room_keeps_only_the_floor() {
    let fleet = one(AgentStatus::Working);
    let crowded = frame(&fleet, W, H, 0., &[(0., H)], None);
    assert_eq!(crowded.draws.len(), 1);
    assert!(!crowded.stage.animate);
    let nothing = played(&fleet, 0., H, 0., BANDS, Input::default(), None);
    assert!(nothing.frame.draws.is_empty(), "a panel with no area");
    assert!(nothing.glyphs.is_empty());
}

/// The pointer marks the creature it is on, and nothing else: a pointer over a
/// creature's spot draws a frame the garden at rest does not, and one clear of
/// every creature draws exactly the frame with no pointer at all.
#[test]
fn the_pointer_marks_only_the_creature_it_is_on() {
    let fleet = one(AgentStatus::Idle);
    let rest = played(&fleet, W, H, 0., BANDS, Input::default(), None);
    let spot = rest.glyphs[0].at;
    let on = played(
        &fleet,
        W,
        H,
        0.,
        BANDS,
        Input {
            at: Some(spot),
            touch: None,
            ..Input::default()
        },
        None,
    );
    assert_ne!(
        on.frame.draws, rest.frame.draws,
        "the pointer marked nothing"
    );
    assert_eq!(
        on.glyphs, rest.glyphs,
        "the pointer moved a creature from its place"
    );
    let beside = (spot.0 + HIT * 2., spot.1);
    assert_eq!(
        played(
            &fleet,
            W,
            H,
            0.,
            BANDS,
            Input {
                at: Some(beside),
                touch: None,
                ..Input::default()
            },
            None
        )
        .frame
        .draws,
        rest.frame.draws,
        "a pointer clear of every creature marked one"
    );
}

/// A creature holds the pointer within its own reach and no further, and the
/// playfield names the agent whose row a click opens.
#[test]
fn a_creature_holds_the_pointer_within_its_reach() {
    let rest = played(
        &one(AgentStatus::Idle),
        W,
        H,
        0.,
        BANDS,
        Input::default(),
        None,
    );
    let glyph = rest.glyphs[0].clone();
    assert!(glyph.holds(glyph.at), "a creature holds its own spot");
    assert!(glyph.holds((glyph.at.0 + HIT - 0.1, glyph.at.1)));
    assert!(!glyph.holds((glyph.at.0 + HIT + 0.1, glyph.at.1)));

    let playfield = Playfield::default();
    playfield.note(rest.glyphs.clone());
    assert_eq!(playfield.under(glyph.at), Some(glyph.clone()));
    assert_eq!(playfield.under((glyph.at.0 + HIT * 3., glyph.at.1)), None);
    assert_eq!(playfield.at(), None, "nothing has moved the pointer yet");
}

/// The still a thumbnail is composed from shows every state the garden draws,
/// so the settings window's preview says what the style looks like.
#[test]
fn the_preview_cast_shows_every_state() {
    let cast = preview_fleet();
    assert!(cast.agents().len() >= 4);
    for status in [
        AgentStatus::Working,
        AgentStatus::Idle,
        AgentStatus::Blocked,
        AgentStatus::Done,
    ] {
        assert!(
            cast.agents().iter().any(|agent| agent.status == status),
            "the still has no {status:?} creature"
        );
    }
    let still = frame(
        &cast,
        crate::ambient::PREVIEW_WIDTH,
        crate::ambient::PREVIEW_HEIGHT,
        0.,
        &[],
        None,
    );
    assert_eq!(
        still.stage.strength, 1.,
        "the still is drawn at full strength"
    );
    assert!(still.draws.len() > cast.agents().len());
}

/// The click a frame draws from, with the pointer off the garden.
fn clicked(touch: Touch) -> Input {
    Input {
        at: None,
        touch: Some(touch),
        ..Input::default()
    }
}

/// The click a creature was nudged by, landing at the loop's start.
fn nudge(pane: &str) -> Touch {
    Touch::Nudge {
        pane: pane.into(),
        since: 0.,
    }
}

/// The click a place clear of every creature left a ripple at, at the loop's
/// start.
fn ripple(place: (f32, f32)) -> Touch {
    Touch::Ripple { place, since: 0. }
}

/// Whether `draw` is a creature's: it is in a status ink, where the bed and what
/// grows in it are in the theme's own two.
fn is_creatures(draw: &Draw) -> bool {
    let (Draw::Quad { ink, .. } | Draw::Path { ink, .. }) = draw;
    !matches!(ink, Ink::Primary | Ink::Muted)
}

/// The middle of each creature's body in a frame, in the order of `glyphs`: the
/// mean of the lit faces drawn nearest its spot.
fn bodies(frame: &Frame, glyphs: &[Glyph]) -> Vec<(f32, f32)> {
    let mut sums = vec![(0., 0., 0.); glyphs.len()];
    for draw in frame.draws.iter().filter(|draw| is_creatures(draw)) {
        if let Draw::Path { points, width, .. } = draw
            && *width == 0.
        {
            let count = points.len() as f32;
            let sum = points
                .iter()
                .fold((0., 0.), |sum, p| (sum.0 + p.0, sum.1 + p.1));
            let middle = (sum.0 / count, sum.1 / count);
            let near = (0..glyphs.len())
                .min_by(|&a, &b| away(glyphs[a].at, middle).total_cmp(&away(glyphs[b].at, middle)))
                .expect("a frame with a body has a creature");
            sums[near].0 += middle.0;
            sums[near].1 += middle.1;
            sums[near].2 += 1.;
        }
    }
    sums.into_iter()
        .map(|(x, y, count)| {
            assert!(count > 0., "a creature drew no body");
            (x / count, y / count)
        })
        .collect()
}

/// Whether every pair of bodies stands clear of the other.
fn apart(bodies: &[(f32, f32)]) -> bool {
    bodies.iter().enumerate().all(|(index, left)| {
        bodies
            .iter()
            .skip(index + 1)
            .all(|right| away(*left, *right).sqrt() > 0.6 * PITCH)
    })
}

/// How far the ring a rippled frame draws reaches from `place`.
fn ring_reach(frame: &Frame, place: (f32, f32)) -> f32 {
    match frame
        .draws
        .last()
        .expect("the ripple draws after the garden")
    {
        Draw::Path { points, .. } => points.iter().fold(0., |reach, &(x, y)| {
            reach.max(((x - place.0).powi(2) + (y - place.1).powi(2)).sqrt())
        }),
        other => panic!("the ripple drew {other:?} rather than a ring"),
    }
}

/// A click on a creature is drawn as a nudge: the frame after it draws that
/// creature stepped off its spot and every other one where it lives, which the
/// next frames give back as the click settles. A click past its second, and one
/// naming a creature that has left the fleet, draw the garden as it stands.
#[test]
fn a_click_on_a_creature_nudges_it_and_settles() {
    let fleet = fleet_of(&[AgentStatus::Idle, AgentStatus::Idle]);
    let rest = played(&fleet, W, H, 0., BANDS, Input::default(), None);
    let nudged = played(&fleet, W, H, 0., BANDS, clicked(nudge("p0")), None);
    let places = |garden: &Garden| -> Vec<(f32, f32)> {
        garden.glyphs.iter().map(|glyph| glyph.at).collect()
    };
    assert_eq!(
        places(&nudged),
        places(&rest),
        "the click moved a creature from its place"
    );
    let (before, after) = (
        bodies(&rest.frame, &rest.glyphs),
        bodies(&nudged.frame, &rest.glyphs),
    );
    assert_eq!(after[1], before[1], "the click nudged another creature");
    assert!(
        (after[0].0 - before[0].0).abs() < 0.2,
        "the nudge moved the creature across"
    );
    assert!(
        (before[0].1 - after[0].1 - HOP).abs() < 0.4,
        "the nudge stepped {} pixels up",
        before[0].1 - after[0].1
    );
    // Half of its second in, half of the step is given back.
    let half = |input| {
        let drawn = played(&fleet, W, H, SETTLE / 2., BANDS, input, None);
        bodies(&drawn.frame, &rest.glyphs)[0].1
    };
    let still = half(Input::default());
    assert!(
        (still - half(clicked(nudge("p0"))) - HOP / 2.).abs() < 0.4,
        "the nudge did not come down as it settled"
    );
    assert_eq!(
        played(&fleet, W, H, SETTLE, BANDS, clicked(nudge("p0")), None)
            .frame
            .draws,
        played(&fleet, W, H, SETTLE, BANDS, Input::default(), None)
            .frame
            .draws,
        "the nudge outlived its second"
    );
    assert_eq!(
        played(&fleet, W, H, 0., BANDS, clicked(nudge("gone")), None)
            .frame
            .draws,
        rest.frame.draws,
        "a click nudged a creature that is not in the fleet"
    );
}

/// A click clear of every creature is drawn as a ripple: a ring where it landed
/// that widens and fades as the click settles, moving no creature and leaving
/// nothing of itself once it has settled.
#[test]
fn a_click_clear_of_every_creature_leaves_a_ripple_that_settles() {
    let fleet = one(AgentStatus::Idle);
    let rest = played(&fleet, W, H, 0., BANDS, Input::default(), None);
    let place = (rest.glyphs[0].at.0, rest.glyphs[0].at.1 + HIT * 3.);
    let early = played(&fleet, W, H, 0., BANDS, clicked(ripple(place)), None);
    let later = played(
        &fleet,
        W,
        H,
        SETTLE / 2.,
        BANDS,
        clicked(ripple(place)),
        None,
    );
    assert_eq!(early.glyphs, rest.glyphs, "the ripple moved a creature");
    assert_ne!(
        early.frame.draws, rest.frame.draws,
        "the click drew nothing"
    );
    assert!(
        ring_reach(&later.frame, place) > ring_reach(&early.frame, place),
        "the ripple did not widen as it settled"
    );
    assert_eq!(
        played(&fleet, W, H, SETTLE, BANDS, clicked(ripple(place)), None)
            .frame
            .draws,
        played(&fleet, W, H, SETTLE, BANDS, Input::default(), None)
            .frame
            .draws,
        "the ripple outlived its second"
    );
}

/// A ripple is drawn no further than the gap around the place it landed, so a
/// click near the gap's own edge does not reach past the box the rows leave.
#[test]
fn a_ripple_keeps_inside_the_gap_it_landed_in() {
    let fleet = one(AgentStatus::Idle);
    let rest = played(&fleet, W, H, 0., BANDS, Input::default(), None);
    let clip = rest.frame.clip();
    let place = (clip.x + 2., clip.y + 2.);
    let drawn = played(&fleet, W, H, 0., BANDS, clicked(ripple(place)), None);
    let (left, right, top, bottom) = match drawn.frame.draws.last() {
        Some(Draw::Path { points, .. }) => points.iter().fold(
            (f32::MAX, f32::MIN, f32::MAX, f32::MIN),
            |(left, right, top, bottom), &(x, y)| {
                (left.min(x), right.max(x), top.min(y), bottom.max(y))
            },
        ),
        other => panic!("the ripple drew {other:?} rather than a ring"),
    };
    assert!(
        left >= clip.x - 0.01 && right <= clip.x + clip.w + 0.01,
        "the ripple reached {left}..{right} past the gap {clip:?}"
    );
    assert!(
        top >= clip.y - 0.01 && bottom <= clip.y + clip.h + 0.01,
        "the ripple reached {top}..{bottom} past the gap {clip:?}"
    );
}

/// One click at one second is one frame: the nudge and the ripple are read from
/// the click the playfield reports and the loop's own seconds, so nothing of
/// either is a clock or a count of frames.
#[test]
fn the_same_click_at_the_same_second_is_the_same_frame() {
    let fleet = one(AgentStatus::Working);
    let rest = played(&fleet, W, H, 0., BANDS, Input::default(), None);
    let spot = rest.glyphs[0].at;
    for touch in [nudge("p0"), ripple((spot.0, spot.1 + HIT * 3.))] {
        for step in [0., 0.25, 0.75, SETTLE] {
            assert_eq!(
                played(&fleet, W, H, step, BANDS, clicked(touch.clone()), None),
                played(&fleet, W, H, step, BANDS, clicked(touch.clone()), None),
                "{touch:?} at {step} seconds"
            );
        }
    }
}

/// A click settles within one second of the loop: it is at full strength in the
/// frame it landed on, half way through its second, and gone from every frame
/// past it — including the frames just after the loop's wrap, which a click that
/// landed just before it is still young on.
#[test]
fn a_click_settles_within_one_second_of_the_loop() {
    let click = nudge("p0");
    assert_eq!(click.left(0.), 1.);
    assert!((click.left(SETTLE / 2.) - 0.5).abs() < 0.001);
    assert_eq!(click.left(SETTLE), 0.);
    assert_eq!(click.left(SETTLE * 4.), 0.);
    let wrapped = Touch::Nudge {
        pane: "p0".into(),
        since: crate::ambient::LOOP - 0.25,
    };
    assert!(
        (wrapped.left(0.25) - 0.5).abs() < 0.001,
        "a click that landed before the wrap was spent at it"
    );
}

/// A click nudges the creature whose spot holds it — the nearest one, as a
/// hover does — and a click clear of every creature ripples where it landed
/// rather than pulling the nearest one across the gap.
#[test]
fn a_click_nudges_the_creature_under_it_and_ripples_clear_of_them() {
    let drawn = played(
        &one(AgentStatus::Idle),
        W,
        H,
        0.,
        BANDS,
        Input::default(),
        None,
    );
    let spot = drawn.glyphs[0].at;
    assert_eq!(playfield::touch_of(&drawn.glyphs, spot, 0.), nudge("p0"));
    assert_eq!(
        playfield::touch_of(&drawn.glyphs, (spot.0 + HIT - 0.1, spot.1), 0.),
        nudge("p0"),
        "a click inside a creature's reach is the creature's"
    );
    let beside = (spot.0 + HIT + 0.1, spot.1);
    assert_eq!(
        playfield::touch_of(&drawn.glyphs, beside, 0.),
        ripple(beside),
        "a click clear of the creature rippled"
    );
}

/// A nudged creature stays inside its own cell at every instant of its settle:
/// the step up is no wider than the slack the lattice leaves a body, so a click
/// never merges two creatures however full the gap is.
#[test]
fn a_nudged_creature_never_touches_a_neighbour() {
    let fleet = fleet_of(&[AgentStatus::Working; MAX_CREATURES]);
    for pane in ["p0", "p7", "p19"] {
        for step in 0..8 {
            let drawn = played(
                &fleet,
                W,
                H,
                step as f32 * SETTLE / 8.,
                BANDS,
                clicked(nudge(pane)),
                None,
            );
            let bodies = bodies(&drawn.frame, &drawn.glyphs);
            assert_eq!(bodies.len(), MAX_CREATURES, "{pane} at step {step}");
            assert!(
                apart(&bodies),
                "two merged with {pane} nudged at step {step}"
            );
        }
    }
}
