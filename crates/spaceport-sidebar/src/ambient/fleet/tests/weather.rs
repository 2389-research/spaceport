//! What the fleet weather promises: one node for each counted agent on a fixed
//! lattice, in the ink of its state, the frame a pure function of its own
//! arguments, the twelve-second loop closing with no seam, the floor first, no
//! agent's weather drawn outside the gap the rows leave, nothing above the
//! ambient ceiling — and a draw count that is the lattice's, never the fleet's.
#![allow(clippy::unwrap_used, clippy::expect_used)]

use super::*;
use crate::ambient::fleet::weather::Weather;
use crate::ambient::{FLOOR, LOOP, MAX_ALPHA, stage::StageKind};
use core::prelude::v1::test;

/// The sidebar's own width in a window tall enough for the lattice to draw at
/// full strength, with a heading and a list above the gap.
const W: f32 = 232.;
const H: f32 = 640.;
const BANDS: &[(f32, f32)] = &[(0., 300.)];

/// The panels the weather is checked in: the sidebar at its own width, a little
/// wider, short and wide, tall and narrow, large, and two far wider than any
/// sidebar, where the lattice has room to spread across the gap.
const SIZES: [(f32, f32); 7] = [
    (232., 640.),
    (240., 640.),
    (320., 420.),
    (160., 900.),
    (400., 1200.),
    (600., 1200.),
    (900., 1200.),
];

/// The occupied bands each size is tried with: none, one pinned block at the
/// top, two blocks with a gap between them, and the whole panel.
fn occupancies(h: f32) -> [Vec<(f32, f32)>; 4] {
    let mid = (0.48 * h).round();
    [
        Vec::new(),
        vec![(0., 155.)],
        vec![(0., 126.), (mid, mid + 126.)],
        vec![(0., h)],
    ]
}

/// Every size, in every occupancy.
fn panels() -> impl Iterator<Item = (f32, f32, Vec<(f32, f32)>)> {
    SIZES
        .into_iter()
        .flat_map(|(w, h)| occupancies(h).into_iter().map(move |bands| (w, h, bands)))
}

/// A fleet with the given number of agents in each state.
fn counted(blocked: u32, working: u32, idle: u32, done: u32, unknown: u32) -> FleetCounts {
    FleetCounts {
        blocked,
        done,
        idle,
        unknown,
        working,
    }
}

/// `count` agents of `status` alone and none of any other.
fn counts_with(status: AgentStatus, count: u32) -> FleetCounts {
    match status {
        AgentStatus::Blocked => counted(count, 0, 0, 0, 0),
        AgentStatus::Working => counted(0, count, 0, 0, 0),
        AgentStatus::Idle => counted(0, 0, count, 0, 0),
        AgentStatus::Done => counted(0, 0, 0, count, 0),
        AgentStatus::Unknown => counted(0, 0, 0, 0, count),
    }
}

/// The fleets a frame is checked at: a house with nobody in it, one agent of
/// every state, the small mixed cast the picker poses, a sixty-four-agent fleet
/// and sixty-four blocked agents, so the sweep crosses an empty lattice, a
/// part-full one and one past its slots in every state.
fn fleets() -> [(&'static str, FleetCounts); 5] {
    [
        ("empty", counted(0, 0, 0, 0, 0)),
        ("one-each", counted(1, 1, 1, 1, 1)),
        ("mixed", counted(2, 2, 2, 1, 0)),
        ("fleet-64", counted(2, 40, 14, 8, 0)),
        ("blocked-64", counted(64, 0, 0, 0, 0)),
    ]
}

/// The marks of `frame`: everything after the floor.
fn mark(frame: &Frame) -> impl Iterator<Item = &Draw> {
    frame.draws.iter().skip(1)
}

/// The opacity `draw` shows.
fn alpha(draw: &Draw) -> f32 {
    match draw {
        Draw::Quad { alpha, .. } | Draw::Path { alpha, .. } => *alpha,
    }
}

/// The ink `draw` is drawn in.
fn ink_of(draw: &Draw) -> Ink {
    match draw {
        Draw::Quad { ink, .. } | Draw::Path { ink, .. } => *ink,
    }
}

/// Whether `draw` stands for an agent: it is in a status ink, where the country
/// and the wind over it are in the study's own two.
fn counts_an_agent(draw: &Draw) -> bool {
    !matches!(ink_of(draw), Ink::Primary | Ink::Muted)
}

/// The opacity `draw` shows in `ink`, or none while it is drawn in another.
fn tint(draw: &Draw, ink: Ink) -> Option<f32> {
    if ink_of(draw) == ink {
        Some(alpha(draw))
    } else {
        None
    }
}

/// The left, right, top and bottom of `draw`'s own points.
fn bounds(draw: &Draw) -> (f32, f32, f32, f32) {
    match draw {
        Draw::Quad { x, y, w, h, .. } => (*x, x + w, *y, y + h),
        Draw::Path { points, .. } => points.iter().fold(
            (f32::MAX, f32::MIN, f32::MAX, f32::MIN),
            |(left, right, top, bottom), &(x, y)| {
                (left.min(x), right.max(x), top.min(y), bottom.max(y))
            },
        ),
    }
}

/// The scene is a function of its arguments, and its loop closes: the same
/// instant and a whole turn later give the same frame.
#[test]
fn the_same_arguments_give_the_same_frame_and_the_loop_closes() {
    for (w, h, bands) in panels() {
        for (name, fleet) in fleets() {
            for seconds in [0., 1.25, 5.5, 11.9] {
                let drawn = frame(w, h, seconds, &bands, fleet);
                let at = format!("{w}x{h} {bands:?} {name} at {seconds}");
                assert_eq!(drawn, frame(w, h, seconds, &bands, fleet), "{at}");
                assert_eq!(drawn, frame(w, h, seconds + LOOP, &bands, fleet), "{at}");
            }
        }
    }
}

/// Every frame opens with the floor over the whole panel and never moves it:
/// the panel is lit before anything is drawn over it, and only the floor is
/// the whole panel's.
#[test]
fn every_frame_lays_its_floor_first_and_never_moves_it() {
    let floor = Draw::Quad {
        x: 0.,
        y: 0.,
        w: W,
        h: H,
        ink: Ink::Primary,
        alpha: FLOOR,
        part: Part::Floor,
    };
    for (name, fleet) in fleets() {
        for step in 0..12 {
            let drawn = frame(W, H, step as f32, BANDS, fleet);
            assert_eq!(drawn.draws.first(), Some(&floor), "{name} at {step}");
        }
    }
}

/// Only the wind and the rain are ornaments, so `ambient_ornaments = "none"`
/// keeps the country and every agent's weather.
#[test]
fn ornaments_off_keeps_the_country_and_every_agents_weather() {
    for (name, fleet) in fleets() {
        for k in 0..24 {
            let drawn = frame(W, H, k as f32 / 2., BANDS, fleet);
            for draw in mark(&drawn) {
                assert!(
                    draw.part() == Part::Figure
                        || (draw.part() == Part::Atmosphere && !counts_an_agent(draw)),
                    "{name}: {draw:?}"
                );
            }
        }
    }
}

/// A house with nobody in it keeps the floor alone and does not tick, and a
/// panel with no room for a figure keeps the floor alone too: neither draws a
/// node to cut a gap around.
#[test]
fn an_empty_fleet_and_a_quiet_panel_keep_only_their_floor() {
    let busy = counted(1, 2, 1, 1, 0);
    for (w, h, bands) in panels() {
        let empty = frame(w, h, 0., &bands, FleetCounts::default());
        assert_eq!(
            empty.draws.len(),
            1,
            "{w}x{h} {bands:?} drew a fleet it had not"
        );
        assert!(
            !empty.stage.animate,
            "{w}x{h} {bands:?} ticked an empty field"
        );
        let crowded = frame(w, h, 0., &[(0., h)], busy);
        assert_eq!(crowded.draws.len(), 1, "{w}x{h} drew into a full panel");
        assert!(!crowded.stage.animate, "{w}x{h}");
        assert_eq!(crowded.stage.kind, StageKind::Quiet, "{w}x{h}");
    }
    assert!(
        frame(W, H, 0., BANDS, busy).draws.len() > 1,
        "the busy panel drew nothing"
    );
    assert!(frame(W, 0., 0., BANDS, busy).draws.is_empty());
    assert!(frame(0., H, 0., BANDS, busy).draws.is_empty());
    assert!(frame(-W, H, 0., BANDS, busy).draws.is_empty());
}

/// The clip a frame reports is the gap across the whole panel: the rectangle
/// the painter cuts everything but the floor to.
#[test]
fn the_clip_is_the_gap_across_the_whole_panel() {
    let fleet = counted(1, 2, 1, 1, 0);
    for (w, h, bands) in panels() {
        let drawn = frame(w, h, 3., &bands, fleet);
        let clip = drawn.clip();
        let at = format!("{w}x{h} {bands:?}");
        assert_eq!(clip.x, 0., "{at}");
        assert_eq!(clip.y, drawn.stage.top, "{at}");
        assert_eq!(clip.w, w, "{at}");
        assert_eq!(clip.h, drawn.stage.room, "{at}");
    }
}

/// Every agent's weather lies inside the gap the frame is cut to, at every
/// instant of the loop. The ground may run on past the gap's edge, where the
/// painter's clip cuts it.
#[test]
fn no_node_is_drawn_over_a_row() {
    for (w, h, bands) in panels() {
        for (name, fleet) in fleets() {
            for k in (0..96).step_by(6) {
                let seconds = k as f32 / 8.;
                let drawn = frame(w, h, seconds, &bands, fleet);
                let clip = drawn.clip();
                let at = format!("{w}x{h} {bands:?} {name} at {seconds}");
                for draw in mark(&drawn).filter(|draw| counts_an_agent(draw)) {
                    let (left, right, top, bottom) = bounds(draw);
                    assert!(
                        left.is_finite()
                            && right.is_finite()
                            && top.is_finite()
                            && bottom.is_finite(),
                        "{at}: {draw:?}"
                    );
                    assert!(top >= clip.y - 0.01, "{at} above the gap: {draw:?}");
                    assert!(
                        bottom <= clip.y + clip.h + 0.01,
                        "{at} below the gap: {draw:?}"
                    );
                    assert!(left >= clip.x - 0.01, "{at} left of the gap: {draw:?}");
                    assert!(
                        right <= clip.x + clip.w + 0.01,
                        "{at} right of the gap: {draw:?}"
                    );
                }
            }
        }
    }
}

/// Nothing shows more than the ambient layer's ceiling, and nothing shows
/// nothing: every shape in a frame is one the rows can be read over.
#[test]
fn no_draw_shows_more_than_the_ceiling() {
    for (w, h, bands) in panels() {
        for (name, fleet) in fleets() {
            for k in (0..96).step_by(6) {
                let seconds = k as f32 / 8.;
                let drawn = frame(w, h, seconds, &bands, fleet);
                let at = format!("{w}x{h} {bands:?} {name} at {seconds}");
                for draw in &drawn.draws {
                    let alpha = alpha(draw);
                    assert!(
                        alpha > 0. && alpha <= MAX_ALPHA,
                        "{at}: {draw:?} shows {alpha}"
                    );
                }
                for draw in mark(&drawn) {
                    if let Draw::Path { points, width, .. } = draw {
                        assert!(*width >= 0., "{at}: {draw:?}");
                        assert!(points.len() >= 2, "{at}: {draw:?}");
                    }
                }
            }
        }
    }
}

/// A frame stays within the review app's draw ceiling at a sidebar's width and
/// at a wide one, and the lattice is the real ceiling: no fleet, however large,
/// draws more than the country and each slot's own weather.
#[test]
fn a_frame_stays_within_the_review_apps_draw_count() {
    for (w, h, bands) in panels() {
        let ceiling = if w < 400. { 3000 } else { 6000 };
        for (name, fleet) in fleets() {
            for k in (0..96).step_by(4) {
                let seconds = k as f32 / 8.;
                let drawn = frame(w, h, seconds, &bands, fleet);
                let at = format!("{w}x{h} {bands:?} {name} at {seconds}");
                assert!(
                    drawn.draws.len() < ceiling,
                    "{at} drew {} shapes",
                    drawn.draws.len()
                );
                assert!(
                    drawn.draws.len() <= 1_300 + SLOTS * 50,
                    "{at} drew {} shapes, past the country and the lattice's own",
                    drawn.draws.len()
                );
            }
        }
    }
}

/// Every state lays its nodes in its own ink, and one node of a state draws
/// something above the floor: the status inks mean what a row's dot means.
#[test]
fn every_state_lays_its_nodes_in_its_own_ink() {
    for (status, ink) in [
        (AgentStatus::Blocked, Ink::Blocked),
        (AgentStatus::Working, Ink::Working),
        (AgentStatus::Idle, Ink::Idle),
        (AgentStatus::Done, Ink::Done),
        (AgentStatus::Unknown, Ink::Unknown),
    ] {
        for seconds in [0., 2.5, 7.75] {
            let drawn = frame(W, H, seconds, BANDS, counts_with(status, 3));
            let marks: Vec<&Draw> = mark(&drawn).filter(|draw| counts_an_agent(draw)).collect();
            assert!(!marks.is_empty(), "{status:?} at {seconds} drew nothing");
            for draw in marks {
                assert_eq!(ink_of(draw), ink, "{status:?} at {seconds}: {draw:?}");
            }
        }
    }
}

/// Every state keeps its own shape at every instant, whether the loop moves or
/// a reduced-motion hold keeps its first frame: a working node's plume and a
/// blocked node's ring are drawn in every frame, and a finished node is never
/// brighter than a dozing one.
#[test]
fn every_state_keeps_its_shape_through_the_loop() {
    let mixed = counted(1, 1, 1, 1, 1);
    for k in 0..96 {
        let seconds = k as f32 / 8.;
        let drawn = frame(W, H, seconds, BANDS, mixed);
        let marks: Vec<&Draw> = mark(&drawn).collect();
        let working = marks
            .iter()
            .filter(|draw| ink_of(draw) == Ink::Working)
            .count();
        assert!(
            working >= 2,
            "{seconds}: the working node drew {working} marks"
        );
        assert!(
            marks.iter().any(|draw| matches!(
                draw,
                Draw::Path {
                    ink: Ink::Blocked,
                    ..
                }
            )),
            "{seconds}: the blocked node drew no ring"
        );
        let done = marks
            .iter()
            .filter_map(|draw| tint(draw, Ink::Done))
            .fold(0., f32::max);
        let idle = marks
            .iter()
            .filter_map(|draw| tint(draw, Ink::Idle))
            .fold(0., f32::max);
        assert!(done > 0., "{seconds}: the finished node went out");
        assert!(
            done < idle,
            "{seconds}: a finished node at {done} is not dimmer than a dozing one at {idle}"
        );
    }
}

/// The lattice holds one node per slot and never two: a fleet larger than its
/// slots fills every one in the census's priority order, folds the agents left
/// out into the light of the slots their state holds, and leaves a state the
/// lattice filled before it without a node.
#[test]
fn the_lattice_caps_its_nodes_and_folds_the_rest_into_light() {
    let full = lattice(counted(2, 40, 14, 8, 0));
    assert_eq!(full.len(), SLOTS);
    let held = |nodes: &[Node], status: AgentStatus| {
        nodes.iter().filter(|node| node.status == status).count()
    };
    assert_eq!(held(&full, AgentStatus::Blocked), 2);
    assert_eq!(held(&full, AgentStatus::Working), 22);
    assert_eq!(held(&full, AgentStatus::Idle), 0);
    assert!(lattice(FleetCounts::default()).is_empty());
    assert_eq!(lattice(counted(1, 1, 1, 1, 1)).len(), 5);
    // Blocked agents always have a slot, however busy the house is.
    let stuck = lattice(counted(3, 64, 0, 0, 0));
    assert_eq!(held(&stuck, AgentStatus::Blocked), 3);
    // Agents the lattice has no slot for lift the light of the slots their
    // state holds, up to the ceiling, so a heavier fleet reads heavier.
    let fits = lattice(counted(0, SLOTS as u32, 0, 0, 0));
    let heavy = lattice(counted(0, 64, 0, 0, 0));
    assert_eq!(fits.len(), heavy.len());
    assert!(
        heavy[0].light > fits[0].light,
        "the overflow lifted no light: {} vs {}",
        heavy[0].light,
        fits[0].light
    );
    assert!(heavy[0].light <= 1., "the overflow passed the ceiling");
    let late = lattice(counted(0, 0, 40, 2, 0));
    assert_eq!(held(&late, AgentStatus::Done), 0);
}

/// A part-full fleet spreads over the lattice rather than stacking at its top:
/// four agents already reach every row, and no two nodes ever share a slot.
#[test]
fn a_part_full_fleet_spreads_over_the_lattice() {
    for count in 4..=SLOTS as u32 {
        let nodes = lattice(counted(0, count, 0, 0, 0));
        assert_eq!(nodes.len(), count as usize);
        let mut rows = [false; ROWS];
        let mut cells = std::collections::BTreeSet::new();
        for index in 0..nodes.len() {
            let cell = (index * STRIDE) % SLOTS;
            cells.insert(cell);
            rows[cell / COLUMNS] = true;
        }
        assert_eq!(
            cells.len(),
            nodes.len(),
            "two nodes share a slot at {count}"
        );
        assert!(
            rows.iter().all(|&used| used),
            "a fleet of {count} left a row of the lattice empty"
        );
    }
}

/// A locked ambient lane is the gap the weather draws in, whatever the rows
/// leave: the frame is clipped to the lane's own run.
#[test]
fn a_locked_lane_is_the_weather_s_gap() {
    let fleet = counted(1, 1, 1, 1, 0);
    let lane = (320., 400.);
    let drawn = frame_retaining_in(
        W,
        H,
        3.,
        &[(0., 300.), (300., H)],
        fleet,
        None,
        Some(lane),
        Mood::default(),
        None,
    );
    assert_eq!((drawn.stage.top, drawn.stage.bottom), lane);
    assert!(drawn.draws.len() > 1, "the lane drew nothing");
    let clip = drawn.clip();
    for draw in mark(&drawn).filter(|draw| counts_an_agent(draw)) {
        let (left, right, top, bottom) = bounds(draw);
        assert!(top >= clip.y - 0.01, "{draw:?}");
        assert!(bottom <= clip.y + clip.h + 0.01, "{draw:?}");
        assert!(left >= clip.x - 0.01, "{draw:?}");
        assert!(right <= clip.x + clip.w + 0.01, "{draw:?}");
    }
}

/// A panel too short for a figure draws the floor alone, and the gap it
/// reports is the room the rows left rather than the whole panel.
#[test]
fn a_gap_under_the_quiet_room_draws_only_the_floor() {
    let fleet = counted(2, 3, 1, 1, 0);
    for room in [0., 20., 56.] {
        let bands = [(0., H - room - 12.)];
        let drawn = frame(W, H, 4., &bands, fleet);
        assert_eq!(drawn.clip().h, room, "{room}px of gap");
        assert_eq!(drawn.draws.len(), 1, "{room}px of gap drew a node");
        assert!(!drawn.stage.animate, "{room}px of gap ticked");
    }
}

/// The country reads the fleet as pressure: a storm stands in a hollow, and a
/// cyclone on ground it has drawn up.
#[test]
fn a_storm_presses_the_ground_and_a_cyclone_lifts_it() {
    let half = (116., 170.);
    let node = |status| Node { status, light: 0.6 };
    for k in 0..24 {
        let t = k as f32 / 24.;
        let still = Weather::at(t, half, &[], Mood::default());
        for cell in [0, 8, 15, 21] {
            let storm = Weather::at(
                t,
                half,
                &[(cell, node(AgentStatus::Blocked))],
                Mood::default(),
            );
            let cyclone = Weather::at(
                t,
                half,
                &[(cell, node(AgentStatus::Working))],
                Mood::default(),
            );
            let at = storm.stands(0);
            assert!(storm.relief(at) < still.relief(at) - 10., "{cell} at {t}");
            assert!(cyclone.relief(at) > still.relief(at) + 5., "{cell} at {t}");
        }
    }
}

/// The ground never jumps: between two ticks it moves by less than a pixel.
#[test]
fn the_ground_moves_without_a_jump() {
    let nodes = [(
        3,
        Node {
            status: AgentStatus::Blocked,
            light: 0.6,
        },
    )];
    let tick = 1. / (30. * LOOP);
    for k in 0..=360 {
        let at = |n: i32| {
            Weather::at(
                (n as f32 * tick).fract(),
                (116., 170.),
                &nodes,
                Mood::default(),
            )
            .relief((20., -30.))
        };
        assert!((at(k + 1) - at(k)).abs() < 1., "{k}");
    }
}

/// A press inside the gap flares the nodes near it and settles: at the press
/// the frame differs from the un-rippled one, and by the ripple's decay it is
/// the weather as it stands again.
#[test]
fn a_press_inside_the_gap_flares_the_field_and_settles() {
    let fleet = counted(2, 40, 14, 8, 0);
    let since = 2.;
    let plain = frame(W, H, since, BANDS, fleet);
    let clip = plain.clip();
    let pressed = |place: (f32, f32), seconds: f32| {
        frame_retaining_in(
            W,
            H,
            seconds,
            BANDS,
            fleet,
            None,
            None,
            Mood::default(),
            Some(Ripple { place, since }),
        )
    };
    // A press somewhere inside the gap changes what the field draws.
    let mut found = None;
    for x in 0..8 {
        for y in 0..8 {
            let place = (
                clip.x + clip.w * (x as f32 + 0.5) / 8.,
                clip.y + clip.h * (y as f32 + 0.5) / 8.,
            );
            if pressed(place, since) != plain {
                found = Some(place);
                break;
            }
        }
        if found.is_some() {
            break;
        }
    }
    let place = found.expect("a press inside the gap changed nothing");
    // At the press the ripple is whole; by its decay the frame is the weather
    // as it stands.
    let ripple = Ripple { place, since };
    assert_eq!(ripple.left(since), 1., "{place:?}");
    assert!(
        ripple.left(since + RIPPLE_SETTLE / 2.) > 0.,
        "{place:?}: half-way through the decay the ripple was spent"
    );
    // Half-way through the decay the drawn frame still differs from the
    // un-rippled one, not only the scalar share: the flare reaches the frame.
    let mid = since + RIPPLE_SETTLE / 2.;
    assert_ne!(
        pressed(place, mid),
        frame(W, H, mid, BANDS, fleet),
        "the ripple drew nothing half-way through its decay at {place:?}"
    );
    let settled = since + RIPPLE_SETTLE;
    assert_eq!(ripple.left(settled), 0., "{place:?}");
    let after = pressed(place, settled);
    assert_eq!(
        after,
        frame(W, H, settled, BANDS, fleet),
        "a settled ripple still drew at {place:?}"
    );
}

/// A press exactly [`RIPPLE_REACH`] away from a node leaves it as dark as the
/// weather left it; one pixel nearer still lifts it. An empty fleet has no node
/// to flare, and a panel whose rows leave no gap draws nothing past its floor,
/// so a press on either draws the field as it stands.
#[test]
fn a_press_at_the_reach_changes_nothing_and_a_nearer_one_does() {
    let gain = |away: f32| crate::ambient::fleet::weather::ripple_gain(away, 1.);
    assert!(
        (gain(0.) - RIPPLE_FLARE).abs() < 1e-6,
        "the press itself: {:?}",
        gain(0.)
    );
    assert_eq!(gain(RIPPLE_REACH), 0., "exactly one reach away");
    assert_eq!(gain(RIPPLE_REACH + 1.), 0., "past the reach");
    assert!(gain(RIPPLE_REACH - 1.) > 0., "just inside the reach");
    assert_eq!(gain(0.), RIPPLE_FLARE);
    assert_eq!(crate::ambient::fleet::weather::ripple_gain(0., 0.), 0.);

    let since = 2.;
    let ripple = Ripple {
        place: (W / 2., H / 2.),
        since,
    };
    // No agent is counted, so the floor is the whole frame.
    let empty = counted(0, 0, 0, 0, 0);
    assert_eq!(
        frame_retaining_in(
            W,
            H,
            since,
            BANDS,
            empty,
            None,
            None,
            Mood::default(),
            Some(ripple),
        ),
        frame(W, H, since, BANDS, empty),
        "a press over an empty fleet drew"
    );
    // The rows take the whole panel: no gap, so no figure and no flare.
    let full = counted(1, 1, 1, 1, 1);
    let filled = &[(0., H)];
    assert_eq!(
        frame_retaining_in(
            W,
            H,
            since,
            filled,
            full,
            None,
            None,
            Mood::default(),
            Some(ripple),
        ),
        frame(W, H, since, filled, full),
        "a press with no gap drew"
    );
}

/// A press outside the panel is the window's, not the field's: the frame is the
/// weather as it stands wherever the press landed.
#[test]
fn a_press_outside_the_panel_changes_nothing() {
    let fleet = counted(2, 2, 2, 1, 0);
    let since = 2.;
    let plain = frame(W, H, since, BANDS, fleet);
    for place in [
        (-4., H / 2.),
        (W + 4., H / 2.),
        (W / 2., -4.),
        (W / 2., H + 4.),
        (-400., -400.),
    ] {
        let drawn = frame_retaining_in(
            W,
            H,
            since,
            BANDS,
            fleet,
            None,
            None,
            Mood::default(),
            Some(Ripple { place, since }),
        );
        assert_eq!(drawn, plain, "a press outside the panel at {place:?} drew");
    }
}

/// Slow Animations stretches the ripple's decay with the loop it is read
/// against: the decay is in loop seconds, and the loop's own animation is ten
/// times longer while the switch is on.
#[test]
fn slow_motion_stretches_the_ripple_decay() {
    let ripple = Ripple {
        place: (W / 2., H / 2.),
        since: 2.,
    };
    assert_eq!(ripple.left(2.), 1., "a fresh press is whole");
    assert_eq!(
        ripple.left(2. + RIPPLE_SETTLE),
        0.,
        "a press past its decay is spent"
    );
    spaceport_motion::set_slow(false);
    let plain = crate::ambient::animation().duration;
    spaceport_motion::set_slow(true);
    let slow = crate::ambient::animation().duration;
    spaceport_motion::set_slow(false);
    assert_eq!(
        slow,
        plain * 10,
        "Slow Animations did not stretch the loop the ripple decays on"
    );
}

/// A press just before the loop wraps is still young just after it, a spent
/// press is dropped so the wrap cannot draw it a second time, and a second
/// press replaces the first.
#[test]
fn a_wrapped_press_stays_young_and_a_spent_one_is_dropped() {
    let ripple = Ripple {
        place: (W / 2., H / 2.),
        since: LOOP - 0.25,
    };
    let young = ripple.left(0.25);
    assert!(
        (young - (1. - 0.5 / RIPPLE_SETTLE)).abs() < 1e-6,
        "a press across the wrap aged out: {young}"
    );
    let field = RippleField::new();
    field.ripple.set(Some(ripple));
    field.settle(0.25);
    assert_eq!(field.ripple(), Some(ripple), "a young press was dropped");
    field.settle(0.25 + RIPPLE_SETTLE);
    assert_eq!(field.ripple(), None, "a spent press stayed for the wrap");
    let second = Ripple {
        place: (10., 20.),
        since: 5.,
    };
    field.ripple.set(Some(ripple));
    field.ripple.set(Some(second));
    assert_eq!(
        field.ripple(),
        Some(second),
        "a later press did not replace the first"
    );
}

/// A painting gap about a loop long wraps the loop's second back into the young
/// half: the wall the press landed at has long passed its decay and drops it,
/// so the same press is not drawn a second time.
#[test]
fn a_spent_press_is_not_replayed_after_the_loop_wraps() {
    let field = RippleField::new();
    let ripple = Ripple {
        place: (W / 2., H / 2.),
        since: 2.,
    };
    field.ripple.set(Some(ripple));
    // The press landed a loop and a quarter ago; no frame painted since.
    field.at.set(Some(
        std::time::Instant::now() - std::time::Duration::from_secs_f32(LOOP + 0.25),
    ));
    // The loop's second wrapped back to just after the press.
    field.settle(2.05);
    assert_eq!(
        field.ripple(),
        None,
        "a spent press replayed after the loop wrapped"
    );
    // A press that landed a moment ago is kept by the same check.
    field.ripple.set(Some(ripple));
    field.at.set(Some(std::time::Instant::now()));
    field.settle(2.05);
    assert_eq!(field.ripple(), Some(ripple), "a fresh press was dropped");
}
