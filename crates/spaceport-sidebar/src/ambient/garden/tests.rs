#![allow(clippy::unwrap_used, clippy::expect_used)]
use super::*;
use core::prelude::v1::test;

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

/// The placement is pinned: a creature's place is the lattice cell the pane's
/// hash lands in, nudged only where another creature already holds it, so a
/// change to the hash or to the lattice arithmetic is a change to every frame
/// laid out from it. The constants in `hash_of` are the format.
#[test]
fn a_creature_lives_where_its_pane_places_it() {
    let drawn = played(&one(AgentStatus::Idle), W, H, 0., BANDS, None, None);
    let clip = drawn.frame.clip();
    assert_eq!((clip.y, clip.h), (312., 328.), "the gap the rows leave");
    let at = drawn.glyphs[0].at;
    assert!(
        (at.0 - 42.).abs() < 0.01 && (at.1 - 582.).abs() < 0.01,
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
            let drawn = played(&fleet, w, h, 0., bands, None, None);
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

/// Two bodies never overlap, even at the instant two working neighbours scurry
/// past each other: a creature stays inside its own cell, so a full gap is a
/// crowd rather than a set of two-headed blobs.
#[test]
fn no_two_bodies_overlap_at_any_instant() {
    let fleet = fleet_of(&[AgentStatus::Working; MAX_CREATURES]);
    for step in 0..12 {
        let drawn = frame(&fleet, W, H, step as f32, BANDS, None);
        // The bodies are the quads a whole body wide: a dust mote is not one.
        let bodies: Vec<(f32, f32)> = drawn
            .draws
            .iter()
            .skip(1)
            .filter_map(|draw| match draw {
                Draw::Quad { x, y, w, .. } if (*w - BODY * 2.).abs() < 0.01 => {
                    Some((x + w / 2., y + w / 2.))
                }
                _ => None,
            })
            .collect();
        assert_eq!(bodies.len(), MAX_CREATURES, "at {step} seconds");
        for (index, left) in bodies.iter().enumerate() {
            for right in bodies.iter().skip(index + 1) {
                let over = ((left.0 - right.0).abs() < BODY * 2. - 0.01)
                    && ((left.1 - right.1).abs() < BODY * 2. - 0.01);
                assert!(!over, "{left:?} and {right:?} overlap at {step} seconds");
            }
        }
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
    let drawn = played(&fleet, W, H, 0., BANDS, None, None);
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
    let drawn = played(&fleet, 60., 200., 0., &[(0., 60.)], None, None);
    assert!(
        !drawn.glyphs.is_empty() && drawn.glyphs.len() < MAX_CREATURES,
        "{} creatures",
        drawn.glyphs.len()
    );
}

/// A fleet past the cap draws as many creatures as the gap holds cells for and
/// no more, and forty working agents stay a long way inside the ambient layer's
/// draw ceilings.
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
        drawn
            .draws
            .iter()
            .skip(1)
            .map(|draw| match draw {
                Draw::Quad { alpha, .. } | Draw::Path { alpha, .. } => *alpha,
            })
            .collect()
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
        let last = held.draws.last().expect("a creature draws a body");
        match last {
            Draw::Quad { alpha, .. } => *alpha,
            Draw::Path { alpha, .. } => *alpha,
        }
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
/// playfield names the agent whose row a click opens.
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
