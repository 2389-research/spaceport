use super::*;
use crate::ambient::Creature;
use crate::ambient::{
    FLOOR, MAX_ALPHA,
    draw::{Draw, Ink, Part},
};
use core::prelude::v1::test;
use spaceport_client::protocol::AgentStatus;

/// A fleet of one agent per `status`, in the order given: what a scene reads
/// about the fleet, and no more.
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

/// The alien instruments, in the review app's order, beside the styles that
/// select them.
fn alien() -> [Ambient; 10] {
    [
        Ambient::Lock,
        Ambient::Xenotype,
        Ambient::Fold,
        Ambient::Rosetta,
        Ambient::Intercept,
        Ambient::Flux,
        Ambient::Sideband,
        Ambient::Hypercage,
        Ambient::Mind,
        Ambient::Strata,
    ]
}

/// The Exo Array's sixteen, in the handoff's order, beside the styles that
/// select them.
fn exo() -> [Ambient; 16] {
    [
        Ambient::Wayfinder,
        Ambient::Vigil,
        Ambient::Occultation,
        Ambient::Parallax,
        Ambient::Facsimile,
        Ambient::Splice,
        Ambient::Colony,
        Ambient::Peristalsis,
        Ambient::Switchyard,
        Ambient::Lexicon,
        Ambient::Cymatics,
        Ambient::Hive,
        Ambient::Shipwright,
        Ambient::Bridge,
        Ambient::Knot,
        Ambient::Cleavage,
    ]
}

/// The Duty Cycle's seven decorative studies, in the handoff's order, beside the
/// styles that select them. Its three watch-count instruments are the Night
/// Shift's, so the indices here skip the slots they keep.
fn duty_cycle() -> [(Ambient, usize); 7] {
    [
        (Ambient::Branchia, 0),
        (Ambient::Detent, 1),
        (Ambient::Caduceus, 2),
        (Ambient::Sounding, 4),
        (Ambient::Selvage, 7),
        (Ambient::Umbra, 8),
        (Ambient::Assay, 9),
    ]
}

/// The Night Shift's ten, in the handoff's order, beside the styles that select
/// them. Every one of them draws the fleet's census rather than an instrument of
/// its own, so they stay out of `studies()` below: with no agent in the fleet a
/// Night Shift study draws the floor alone.
fn night_shift() -> [(Ambient, usize); 10] {
    [
        (Ambient::Rainfall, 0),
        (Ambient::Nightline, 1),
        (Ambient::Shoal, 2),
        (Ambient::Dunnage, 3),
        (Ambient::Landfall, 4),
        (Ambient::Muster, 5),
        (Ambient::Brood, 6),
        (Ambient::Dispatch, 7),
        (Ambient::Orchard, 8),
        (Ambient::Galley, 9),
    ]
}

/// Every style that draws a study, with the scene it selects.
/// The Far Reach's twenty, in the handoff's order, beside the styles that
/// select them. Its studies are drawn from the census, so a still fleet leaves
/// the floor alone and they are not among the still studies below.
fn far_reach() -> [(Ambient, usize); 20] {
    [
        (Ambient::Pelagia, 0),
        (Ambient::Tempest, 1),
        (Ambient::Snowpack, 2),
        (Ambient::Roost, 3),
        (Ambient::Fenlight, 4),
        (Ambient::Hotwork, 5),
        (Ambient::Brocade, 6),
        (Ambient::Grist, 7),
        (Ambient::Rinse, 8),
        (Ambient::Resonance, 9),
        (Ambient::Carillon, 10),
        (Ambient::Stacks, 11),
        (Ambient::Bunting, 12),
        (Ambient::Stillwater, 13),
        (Ambient::Concourse, 14),
        (Ambient::Regatta, 15),
        (Ambient::Buoyancy, 16),
        (Ambient::Seine, 17),
        (Ambient::Auger, 18),
        (Ambient::Pennon, 19),
    ]
}

/// The Nearfield's ten, in the handoff's order, beside the styles that select
/// them. Each is a machine a ship works the fleet's census into, so a fleet with
/// no agent in it leaves the floor alone and they are not among the still
/// studies below.
fn nearfield() -> [(Ambient, usize); 10] {
    [
        (Ambient::Keel, 0),
        (Ambient::Sounder, 1),
        (Ambient::Cantor, 2),
        (Ambient::Flashover, 3),
        (Ambient::Transfer, 4),
        (Ambient::Chit, 5),
        (Ambient::Pinion, 6),
        (Ambient::Caldera, 7),
        (Ambient::Cascade, 8),
        (Ambient::Ward, 9),
    ]
}

/// Every style that draws a study from the loop alone, with the scene it
/// selects: the Alien, Exo and Duty Cycle families.
fn studies() -> impl Iterator<Item = (Ambient, Scene)> {
    alien()
        .into_iter()
        .enumerate()
        .map(|(i, style)| (style, Scene::Study(Study::Alien(i))))
        .chain(
            exo()
                .into_iter()
                .enumerate()
                .map(|(i, style)| (style, Scene::Study(Study::Exo(i)))),
        )
        .chain(
            duty_cycle()
                .into_iter()
                .map(|(style, i)| (style, Scene::Study(Study::DutyCycle(i)))),
        )
}

/// The rows the panel is cut into for the geometry below: a heading and two
/// lists, with the space below the second list left for the study. They are
/// merged as `Occupancy` hands them over, so the heading and the list above it
/// are one run.
const OCCUPIED: [(f32, f32); 2] = [(0., 300.), (320., 460.)];

#[test]
fn off_draws_nothing_and_every_other_style_draws_its_study() {
    assert_eq!(scene(Ambient::Off), None);
    for style in Ambient::ALL.iter().filter(|style| **style != Ambient::Off) {
        assert!(scene(*style).is_some(), "{style:?}");
    }
}

#[test]
fn every_style_selects_its_study_in_the_handoffs_order() {
    for (style, shown) in studies() {
        assert_eq!(scene(style), Some(shown), "{style:?}");
    }
    assert_eq!(scene(Ambient::Lock), Some(Scene::Study(Study::Alien(0))));
    assert_eq!(scene(Ambient::Strata), Some(Scene::Study(Study::Alien(9))));
    assert_eq!(scene(Ambient::Wayfinder), Some(Scene::Study(Study::Exo(0))));
    assert_eq!(scene(Ambient::Cleavage), Some(Scene::Study(Study::Exo(15))));
    assert_eq!(
        scene(Ambient::Branchia),
        Some(Scene::Study(Study::DutyCycle(0)))
    );
    assert_eq!(
        scene(Ambient::Assay),
        Some(Scene::Study(Study::DutyCycle(9)))
    );
    assert_eq!(
        scene(Ambient::Pelagia),
        Some(Scene::Study(Study::FarReach(0)))
    );
    assert_eq!(
        scene(Ambient::Pennon),
        Some(Scene::Study(Study::FarReach(19)))
    );
    assert_eq!(scene(Ambient::Beacon), Some(Scene::Beacon));
    assert_eq!(scene(Ambient::Weather), Some(Scene::Weather));
}

/// Every Far Reach style selects the study its index names, and every one of
/// them reads the census: the family is the fleet's own rooms.
#[test]
fn every_far_reach_style_selects_its_study_in_the_handoffs_order() {
    for (style, index) in far_reach() {
        let shown = Scene::Study(Study::FarReach(index));
        assert_eq!(scene(style), Some(shown), "{style:?}");
        assert!(shown.reads_fleet(), "{style:?} reads no fleet");
    }
}

/// A Far Reach study is drawn from the census and nothing else: a still fleet
/// leaves the floor alone, the same census always draws the same frame, and a
/// fleet in another state draws another.
#[test]
fn a_far_reach_study_draws_its_room_from_the_census() {
    let empty = Fleet::default();
    let idle = fleet_of(&[AgentStatus::Idle; 3]);
    let working = fleet_of(&[
        AgentStatus::Working,
        AgentStatus::Blocked,
        AgentStatus::Done,
    ]);
    for (style, index) in far_reach() {
        let shown = Scene::Study(Study::FarReach(index));
        assert_eq!(
            frame(shown, 232., 640., 3., &OCCUPIED, &empty).draws.len(),
            1,
            "{style:?} drew a room with nobody in it"
        );
        assert_eq!(
            frame(shown, 232., 640., 3., &OCCUPIED, &idle).draws,
            frame(shown, 232., 640., 3., &OCCUPIED, &idle).draws,
            "{style:?} is not the census's alone"
        );
        assert_ne!(
            frame(shown, 232., 640., 3., &OCCUPIED, &idle).draws,
            frame(shown, 232., 640., 3., &OCCUPIED, &working).draws,
            "{style:?} drew the same room for another census"
        );
    }
}

/// A Duty Cycle study is decorative: its figure is the loop's, so the fleet
/// changes nothing it draws and the layer reads no snapshot to show one.
#[test]
fn a_duty_cycle_study_draws_the_same_frame_whatever_the_fleet() {
    let clear = Fleet::default();
    let busy = fleet_of(&[
        AgentStatus::Blocked,
        AgentStatus::Working,
        AgentStatus::Idle,
    ]);
    for (style, index) in duty_cycle() {
        let shown = Scene::Study(Study::DutyCycle(index));
        assert!(!shown.reads_fleet(), "{style:?}");
        assert_eq!(
            frame(shown, 232., 640., 3., &OCCUPIED, &clear).draws,
            frame(shown, 232., 640., 3., &OCCUPIED, &busy).draws,
            "{style:?} drew a fleet"
        );
    }
}

/// The study each Night Shift style selects, in the handoff's picker order: the
/// ten are the first ten indices of the family, one style each, and each scene
/// reads the fleet its figure is drawn from.
#[test]
fn every_night_shift_style_selects_its_study_in_the_handoffs_order() {
    for (style, index) in night_shift() {
        let shown = Scene::Study(Study::NightShift(index));
        assert_eq!(scene(style), Some(shown), "{style:?}");
        assert!(shown.reads_fleet(), "{style:?} reads no fleet");
    }
    let listed: Vec<Ambient> = Ambient::ALL
        .iter()
        .copied()
        .filter(|style| matches!(scene(*style), Some(Scene::Study(Study::NightShift(_)))))
        .collect();
    assert_eq!(
        listed,
        night_shift().map(|(style, _)| style).to_vec(),
        "every Night Shift style is in the list once, in the handoff's order"
    );
}

/// A Night Shift study's figure is the fleet's: an empty fleet draws the floor
/// alone, and any agent in it draws the study's own scene.
#[test]
fn a_night_shift_study_draws_the_floor_until_the_fleet_has_an_agent() {
    let busy = fleet_of(&[AgentStatus::Working, AgentStatus::Blocked]);
    for (style, index) in night_shift() {
        let shown = Scene::Study(Study::NightShift(index));
        let clear = frame(shown, 232., 640., 3., &OCCUPIED, &Fleet::default());
        assert_eq!(clear.draws.len(), 1, "{style:?} drew a fleet it had not");
        let drawn = frame(shown, 232., 640., 3., &OCCUPIED, &busy);
        assert!(drawn.draws.len() > 1, "{style:?} drew only its floor");
    }
}

/// Only the beacon needs an agent blocked before it paints: with a clear fleet
/// it is the empty panel an off layer leaves, from the first frame on. The
/// garden and the weather paint for any fleet, because their floor is their own
/// and they are the scenes that are on whether or not anything lives in them.
#[test]
fn only_the_beacon_needs_an_agent_blocked_to_paint() {
    let clear = Fleet::default();
    let blocked = fleet_of(&[AgentStatus::Blocked; 3]);
    assert!(!Scene::Beacon.paints(&clear));
    assert!(Scene::Beacon.paints(&blocked));
    assert!(Scene::Garden.paints(&clear), "a garden with no agents");
    assert!(Scene::Weather.paints(&clear), "a weather with no agents");
    for (_, shown) in studies() {
        assert!(shown.paints(&clear), "{shown:?}");
    }
}

/// A study draws its floor first at every instant, and the floor is the same
/// shape whatever the loop has reached: the panel is lit before anything moves
/// over it.
#[test]
fn every_study_lays_its_floor_first_and_never_moves_it() {
    let floor = Draw::Quad {
        x: 0.,
        y: 0.,
        w: 232.,
        h: 640.,
        ink: Ink::Primary,
        alpha: FLOOR,
        part: Part::Floor,
    };
    for (_, shown) in studies() {
        for step in 0..12 {
            let drawn = frame(shown, 232., 640., step as f32, &[], &Fleet::default());
            assert_eq!(drawn.draws.first(), Some(&floor), "{shown:?} at {step}");
        }
    }
}

/// Every draw after the floor meets the gap the frame is cut to: a quad is
/// inside it outright, and a path reaches into it, so the painter's clip is the
/// only thing that ever removes a shape.
#[test]
fn no_draw_after_the_floor_is_drawn_only_under_a_row() {
    for (_, shown) in studies() {
        for step in 0..12 {
            let drawn = frame(shown, 232., 640., step as f32, &OCCUPIED, &Fleet::default());
            let clip = drawn.clip();
            for draw in drawn.draws.iter().skip(1) {
                let (top, bottom, left, right) = bounds_of(draw);
                let at = format!("{shown:?} at {step}: {draw:?}");
                match draw {
                    // A quad is laid inside the gap, so it never needs the clip.
                    Draw::Quad { .. } => {
                        assert!(
                            left >= clip.x - 1e-3 && right <= clip.x + clip.w + 1e-3,
                            "{at}"
                        );
                        assert!(
                            top >= clip.y - 1e-3 && bottom <= clip.y + clip.h + 1e-3,
                            "{at}"
                        );
                    }
                    // A stroke or fill may pass out of the gap, and out of the
                    // panel's width where its study is composed wider than the
                    // base: it must still reach into the clip, or nothing of it
                    // is drawn at all.
                    Draw::Path { .. } => {
                        assert!(
                            right > clip.x && left < clip.x + clip.w,
                            "a draw outside the panel: {at}"
                        );
                        assert!(
                            bottom > clip.y && top < clip.y + clip.h,
                            "a draw outside the gap: {at}"
                        );
                    }
                }
            }
        }
    }
}

/// A quiet panel keeps the floor alone, and the gap it reports is the room the
/// rows left rather than the whole panel.
#[test]
fn a_panel_with_no_room_for_a_figure_keeps_only_the_floor() {
    for (_, shown) in studies() {
        let crowded = frame(shown, 232., 640., 3., &[(0., 640.)], &Fleet::default());
        assert_eq!(crowded.draws.len(), 1, "{shown:?}");
        assert!(!crowded.stage.animate, "{shown:?}");
        let short = frame(shown, 232., 40., 3., &[], &Fleet::default());
        assert_eq!(short.draws.len(), 1, "{shown:?}");
    }
}

/// The gap is the space under the rows, and the clip follows it: a study fills
/// the empty part of the panel without reaching the rows above it.
#[test]
fn the_gap_is_the_open_space_under_the_rows() {
    for (style, shown) in studies() {
        let drawn = frame(shown, 232., 640., 3., &OCCUPIED, &Fleet::default());
        assert_eq!(drawn.stage.top, 472., "{style:?}");
        assert_eq!(drawn.stage.bottom, 640., "{style:?}");
        assert_eq!(drawn.clip().y, 472., "{style:?}");
        assert_eq!(drawn.clip().h, 168., "{style:?}");
        assert!(drawn.draws.len() > 1, "{style:?}");
    }
}

/// A short gap holds the figure to the room it has down the panel and stretches
/// it across the panel it was given: the owner's wide sidebar drew the study at
/// its composed width in the middle of twice the space, so the width is now the
/// figure's to use.
#[test]
fn a_wider_panel_stretches_the_figure_across_it() {
    // Vector Hive, the study the wide sidebar was reported against.
    let study = Scene::Study(Study::Exo(11));
    let narrow = frame(study, 232., 640., 3., &OCCUPIED, &Fleet::default());
    let wide = frame(study, 400., 640., 3., &OCCUPIED, &Fleet::default());
    // The rows leave the same gap in both panels, shorter than the study's own
    // span, so the vertical scale is the room's and the width does not move it.
    assert_eq!(narrow.stage.room, wide.stage.room);
    assert_eq!(narrow.stage.scale_y, wide.stage.scale_y);
    let (narrow_top, narrow_bottom, narrow_left, narrow_right) = drawn_bounds(&narrow);
    let (wide_top, wide_bottom, wide_left, wide_right) = drawn_bounds(&wide);
    let (narrow_w, wide_w) = (232., 400.);
    let share = wide_w / narrow_w;
    let across = (wide_right - wide_left) / (narrow_right - narrow_left);
    assert!(
        (across - share).abs() < 1e-3,
        "the figure was drawn {across} times as wide, not {share}"
    );
    let down = (wide_bottom - wide_top) - (narrow_bottom - narrow_top);
    assert!(down.abs() < 1e-3, "the figure changed height by {down}");
    // The composition's own margin is all the whitespace left: its outer mark
    // sits the same small share in from each edge of the panel at both widths.
    let insets = |w: f32, left: f32, right: f32| (left / w, (w - right) / w);
    for (narrow_inset, wide_inset) in [
        insets(narrow_w, narrow_left, narrow_right),
        insets(wide_w, wide_left, wide_right),
    ] {
        assert!(
            (narrow_inset - wide_inset).abs() < 1e-3,
            "{narrow_inset} against {wide_inset}"
        );
        assert!(
            narrow_inset < 0.05,
            "{narrow_inset} of the panel is left bare"
        );
    }
}

/// A study keeps the gap the ambient layer last drew it in while a roomier run
/// is no more than a tie away, takes the roomiest run once the rows free a
/// clearly taller one, and takes the rows' own gap once they reach the one it
/// held.
#[test]
fn a_study_keeps_the_gap_it_drew_in_only_while_it_is_still_in_contention() {
    for (style, shown) in studies() {
        // The row under the held 392..572 moved up four pixels to 580,
        // leaving the held run 180 tall against a roomiest one of 176: the
        // held gap is still the roomier one, so the study stays where it is.
        let held = frame_retaining(
            shown,
            232.,
            640.,
            3.,
            &[(0., 380.), (580., 640.)],
            &Fleet::default(),
            Some((392., 572.)),
        );
        assert_eq!(
            (held.stage.top, held.stage.bottom),
            (392., 572.),
            "{style:?}"
        );
        // The rows collapsed, leaving 212..640 at 428 tall: more than twice the
        // held 472..640, so the study takes the run the rows freed.
        let freed = frame_retaining(
            shown,
            232.,
            640.,
            3.,
            &[(0., 200.)],
            &Fleet::default(),
            Some((472., 640.)),
        );
        assert_eq!(
            (freed.stage.top, freed.stage.bottom),
            (212., 640.),
            "{style:?}"
        );
        // A row now ends inside the held gap, so the study moves to 512..640.
        let reached = frame_retaining(
            shown,
            232.,
            640.,
            3.,
            &[(0., 500.)],
            &Fleet::default(),
            Some((472., 640.)),
        );
        assert_eq!(
            (reached.stage.top, reached.stage.bottom),
            (512., 640.),
            "{style:?}"
        );
    }
}

/// A study in open space reads brighter than the floor, so the effect is
/// something the eye finds rather than a wash over the panel.
#[test]
fn a_study_in_open_space_reads_above_the_floor() {
    for (style, shown) in studies() {
        let drawn = frame(shown, 232., 640., 0., &OCCUPIED, &Fleet::default());
        let bright = drawn
            .draws
            .iter()
            .map(|draw| match draw {
                Draw::Quad { alpha, .. } | Draw::Path { alpha, .. } => *alpha,
            })
            .fold(0., f32::max);
        assert!(bright > FLOOR + 0.05, "{style:?} only reached {bright}");
        assert!(bright <= MAX_ALPHA, "{style:?} reached {bright}");
    }
}

/// The top, bottom, left and right of everything `frame` draws after its floor.
fn drawn_bounds(frame: &Frame) -> (f32, f32, f32, f32) {
    let mut bounds = (f32::MAX, f32::MIN, f32::MAX, f32::MIN);
    for draw in frame.draws.iter().skip(1) {
        let (top, bottom, left, right) = bounds_of(draw);
        bounds = (
            bounds.0.min(top),
            bounds.1.max(bottom),
            bounds.2.min(left),
            bounds.3.max(right),
        );
    }
    bounds
}

/// The left, right, top and bottom of `draw`'s own points.
fn bounds_of(draw: &Draw) -> (f32, f32, f32, f32) {
    match draw {
        Draw::Quad { x, y, w, h, .. } => (*y, y + h, *x, x + w),
        Draw::Path { points, .. } => {
            let mut bounds = (f32::MAX, f32::MIN, f32::MAX, f32::MIN);
            for &(x, y) in points {
                bounds = (
                    bounds.0.min(y),
                    bounds.1.max(y),
                    bounds.2.min(x),
                    bounds.3.max(x),
                );
            }
            bounds
        }
    }
}

/// The study each Nearfield style selects, in the handoff's picker order: the ten
/// are the family's ten indices, one style each, and each scene reads the fleet
/// its machine is worked by.
#[test]
fn every_nearfield_style_selects_its_study_in_the_handoffs_order() {
    for (style, index) in nearfield() {
        let shown = Scene::Study(Study::Nearfield(index));
        assert_eq!(scene(style), Some(shown), "{style:?}");
        assert!(shown.reads_fleet(), "{style:?} reads no fleet");
        assert!(shown.paints(&Fleet::default()), "{style:?} lost its floor");
    }
    let listed: Vec<Ambient> = Ambient::ALL
        .iter()
        .copied()
        .filter(|style| matches!(scene(*style), Some(Scene::Study(Study::Nearfield(_)))))
        .collect();
    assert_eq!(
        listed,
        nearfield().map(|(style, _)| style).to_vec(),
        "every Nearfield style is in the list once, in the handoff's order"
    );
}

/// A Nearfield study is a machine the fleet works: an empty fleet draws the floor
/// alone, and any agent in it draws the study's own figure.
#[test]
fn a_nearfield_study_draws_the_floor_until_the_fleet_has_an_agent() {
    let shift = fleet_of(&[
        AgentStatus::Working,
        AgentStatus::Blocked,
        AgentStatus::Idle,
    ]);
    for (style, index) in nearfield() {
        let shown = Scene::Study(Study::Nearfield(index));
        assert_eq!(
            frame(shown, 232., 640., 3., &OCCUPIED, &Fleet::default())
                .draws
                .len(),
            1,
            "{style:?} drew a machine with nobody at it"
        );
        assert!(
            frame(shown, 232., 640., 3., &OCCUPIED, &shift).draws.len() > 1,
            "{style:?} drew only its floor for a working fleet"
        );
    }
}
