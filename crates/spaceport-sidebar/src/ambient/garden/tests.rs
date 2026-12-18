#![allow(clippy::unwrap_used, clippy::expect_used)]
use super::*;
use core::prelude::v1::test;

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
    let alone = played(&fleet_of(&[AgentStatus::Idle]), W, H, 0., BANDS, None, None);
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
        None,
        None,
    );
    assert_eq!(alone.glyphs[0], company.glyphs[0], "the agent moved");
}

/// The placement is pinned: a creature's place is the pane's hash in the gap,
/// so a change to the hash or to the gap arithmetic is a change to every frame
/// laid out from it. The constants in `hash_of` are the format.
#[test]
fn a_creature_lives_where_its_pane_places_it() {
    let drawn = played(&one(AgentStatus::Idle), W, H, 0., BANDS, None, None);
    let clip = drawn.frame.clip();
    assert_eq!((clip.y, clip.h), (312., 328.), "the gap the rows leave");
    let at = drawn.glyphs[0].at;
    assert!(
        (at.0 - 47.552).abs() < 0.01 && (at.1 - 589.62).abs() < 0.01,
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
        let drawn = played(&fleet, W, H, step as f32, BANDS, None, None);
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
        let drawn = played(&fleet, W, H, 0., BANDS, None, None);
        assert_eq!(drawn.glyphs.len(), count, "{count} agents");
        // The floor, and something for every creature.
        assert!(drawn.frame.draws.len() > count, "{count} agents");
    }
    let empty = played(&Fleet::default(), W, H, 0., BANDS, None, None);
    assert_eq!(
        empty.frame.draws.len(),
        1,
        "an empty garden washes the panel"
    );
    assert!(
        empty.frame.stage.animate,
        "an empty garden is still a garden"
    );
    assert!(empty.glyphs.is_empty());
}

/// A fleet past the cap draws the first creatures and no more, and forty
/// working agents stay a long way inside the ambient layer's draw ceilings.
#[test]
fn a_fleet_past_the_cap_stays_inside_the_ceilings() {
    let fleet = fleet_of(&[AgentStatus::Working; 40]);
    let narrow = played(&fleet, W, H, 0., BANDS, None, None);
    assert_eq!(narrow.glyphs.len(), MAX_CREATURES);
    assert!(
        narrow.frame.draws.len() < NARROW_CEILING,
        "{} draws in a narrow panel",
        narrow.frame.draws.len()
    );
    let wide = played(&fleet, 420., H, 0., BANDS, None, None);
    assert!(
        wide.frame.draws.len() < WIDE_CEILING,
        "{} draws in a wide panel",
        wide.frame.draws.len()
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

/// Every draw after the floor meets the gap the frame is cut to, at every
/// instant of the loop: the painter's clip is the only thing that ever removes
/// a shape, so no creature is ever drawn over a row.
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
        for draw in drawn.draws.iter().skip(1) {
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
    let nothing = played(&fleet, 0., H, 0., BANDS, None, None);
    assert!(nothing.frame.draws.is_empty(), "a panel with no area");
    assert!(nothing.glyphs.is_empty());
}

/// The pointer marks the creature it is on, and nothing else: a pointer over a
/// creature's spot draws a frame the garden at rest does not, and one clear of
/// every creature draws exactly the frame with no pointer at all.
#[test]
fn the_pointer_marks_only_the_creature_it_is_on() {
    let fleet = one(AgentStatus::Idle);
    let rest = played(&fleet, W, H, 0., BANDS, None, None);
    let spot = rest.glyphs[0].at;
    let on = played(&fleet, W, H, 0., BANDS, Some(spot), None);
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
        played(&fleet, W, H, 0., BANDS, Some(beside), None)
            .frame
            .draws,
        rest.frame.draws,
        "a pointer clear of every creature marked one"
    );
}

/// A creature holds the pointer within its own reach and no further, and the
/// playfield names the agent whose row a release opens.
#[test]
fn a_creature_holds_the_pointer_within_its_reach() {
    let rest = played(&one(AgentStatus::Idle), W, H, 0., BANDS, None, None);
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
