#![allow(clippy::unwrap_used, clippy::expect_used)]
use super::*;
use crate::ambient::{
    draw::{Draw, G, Ink},
    fleet::{Creature, Fleet},
    stage,
};
use core::prelude::v1::test;
use spaceport_client::protocol::AgentStatus;

/// One agent per `status`, in the order given: what a scene may read about an
/// agent, and nothing else about it.
fn fleet_of(statuses: &[AgentStatus]) -> Fleet {
    Fleet::new(
        statuses
            .iter()
            .enumerate()
            .map(|(index, status)| Creature {
                endpoint: "local".into(),
                pane: format!("p{}", index).into(),
                status: *status,
            })
            .collect(),
    )
}

/// A fleet of `total` agents, `working` of them working and the rest idle: the
/// two states a load reads.
fn shift(working: usize, total: usize) -> Census {
    let mut statuses = vec![AgentStatus::Working; working];
    statuses.resize(total, AgentStatus::Idle);
    census(&fleet_of(&statuses))
}

#[test]
fn the_census_counts_every_status_in_priority_order() {
    let fleet = fleet_of(&[
        AgentStatus::Idle,
        AgentStatus::Unknown,
        AgentStatus::Working,
        AgentStatus::Blocked,
        AgentStatus::Done,
        AgentStatus::Blocked,
    ]);
    let counted = census(&fleet);
    for (status, count) in [
        (AgentStatus::Blocked, 2),
        (AgentStatus::Working, 1),
        (AgentStatus::Idle, 1),
        (AgentStatus::Done, 1),
        (AgentStatus::Unknown, 1),
    ] {
        assert_eq!(counted.count(status), count, "{status:?}");
    }
    // The marks are laid out blocked first, whatever order the records came
    // in, so a scene reads a category's marks off the front of one list.
    assert_eq!(
        counted.slots(),
        [
            AgentStatus::Blocked,
            AgentStatus::Blocked,
            AgentStatus::Working,
            AgentStatus::Idle,
            AgentStatus::Done,
            AgentStatus::Unknown,
        ]
    );
}

#[test]
fn the_census_is_the_same_whatever_order_the_records_arrive_in() {
    let ordered = census(&fleet_of(&[
        AgentStatus::Blocked,
        AgentStatus::Working,
        AgentStatus::Working,
        AgentStatus::Idle,
        AgentStatus::Done,
        AgentStatus::Unknown,
        AgentStatus::Unknown,
    ]));
    let shuffled = census(&fleet_of(&[
        AgentStatus::Unknown,
        AgentStatus::Done,
        AgentStatus::Working,
        AgentStatus::Idle,
        AgentStatus::Working,
        AgentStatus::Unknown,
        AgentStatus::Blocked,
    ]));
    // The panes differ too, and the census reads none of them: a fleet whose
    // rows were reordered or renamed draws the same frame.
    assert_eq!(ordered, shuffled);
}

#[test]
fn an_empty_fleet_counts_nothing() {
    let empty = census(&Fleet::default());
    assert!(empty.slots().is_empty());
    assert_eq!(empty.activity(), 0.);
    assert_eq!(empty.load(), 0.);
    // Nothing working still leaves the panel's structure its dimmest glow, so a
    // scene draws the floor rather than a bare panel.
    assert!((empty.glow() - 0.54).abs() < 1e-6);
}

#[test]
fn every_status_the_daemon_reports_has_a_place() {
    // A status the priority table missed would be a fleet of agents counted
    // nowhere, which no test of a mixed fleet would notice. The match below is
    // exhaustive over `AgentStatus` on purpose: a variant the daemon adds is a
    // compile error here, naming this test as the place to teach the census
    // about it.
    for status in [
        AgentStatus::Blocked,
        AgentStatus::Working,
        AgentStatus::Idle,
        AgentStatus::Done,
        AgentStatus::Unknown,
    ] {
        match status {
            AgentStatus::Blocked
            | AgentStatus::Working
            | AgentStatus::Idle
            | AgentStatus::Done
            | AgentStatus::Unknown => {}
        }
        let counted = census(&fleet_of(&[status]));
        assert_eq!(counted.count(status), 1, "{status:?}");
        assert_eq!(counted.slots(), [status], "{status:?}");
    }
}

#[test]
fn the_marks_saturate_at_forty_in_priority_order() {
    // Fifty agents, half of them blocked: the marks run out of room inside the
    // working ones, and the rest of the fleet goes undrawn.
    let mut statuses = vec![AgentStatus::Working; 25];
    statuses.extend([AgentStatus::Blocked; 25]);
    let counted = census(&fleet_of(&statuses));
    assert_eq!(counted.slots().len(), SLOTS);
    assert_eq!(
        counted
            .slots()
            .iter()
            .filter(|s| **s == AgentStatus::Blocked)
            .count(),
        25
    );
    assert_eq!(counted.slots()[25..], [AgentStatus::Working; SLOTS - 25]);
    // The activity fraction still reads all fifty, so a room this full is not
    // mistaken for one that is busier than it is.
    assert_eq!(counted.activity(), 0.5);
    assert_eq!(counted.count(AgentStatus::Working), 25);
}

#[test]
fn a_load_is_the_share_of_the_fleet_working_and_its_count_against_twelve() {
    // Twelve busy agents in a fleet of twelve are the handoff's peak.
    assert!((shift(12, 12).load() - 1.).abs() < 1e-6);
    // Half the fleet working is half the load, exactly.
    assert!((shift(6, 12).load() - 0.5).abs() < 1e-6);
    // Nothing working is no load at all.
    assert_eq!(shift(0, 12).load(), 0.);
    // Four of sixteen: a quarter of the fleet, and a third of a shift's count.
    let quarter = 0.74 * 0.25 + 0.26 * (4. / 12.);
    assert!((shift(4, 16).load() - quarter).abs() < 1e-6);
    // A dozen busy agents in a large fleet still saturate the count's share.
    let wide = 0.74 * (12. / 240.) + 0.26;
    assert!((shift(12, 240).load() - wide).abs() < 1e-6);
}

#[test]
fn the_glow_rises_with_the_square_root_of_the_load() {
    assert!((shift(0, 12).glow() - 0.54).abs() < 1e-6);
    assert!((shift(6, 12).glow() - (0.54 + 0.46 * 0.5f32.sqrt())).abs() < 1e-6);
    assert!((shift(12, 12).glow() - 1.).abs() < 1e-6);
}

#[test]
fn a_sway_crossfades_from_the_slow_harmonic_to_the_fast_one() {
    let (q, bias, turns) = (1.2, 0.4, 3u32);
    // At no load the slow harmonic is all there is, a fifth of the way out.
    let still = shift(0, 12).sway(q, bias, turns);
    assert!((still - 0.22 * (q + bias).sin()).abs() < 1e-6);
    // At full load the fast one has taken over.
    let busy = shift(12, 12).sway(q, bias, turns);
    assert!((busy - (turns as f32 * q + bias).sin()).abs() < 1e-6);
    // Half a load is half of each.
    let half = shift(6, 12).sway(q, bias, turns);
    let mixed = 0.22 * 0.5 * (q + bias).sin() + 0.5 * (turns as f32 * q + bias).sin();
    assert!((half - mixed).abs() < 1e-6);
}

#[test]
fn a_status_mark_is_exempt_from_the_glow_and_a_faint_structure_is_not() {
    let still = shift(0, 12);
    // A faint primary mark takes the glow's whole dimming...
    assert!((still.opacity(0.4, Ink::Primary) - 0.4 * 0.54).abs() < 1e-6);
    // ...a bright one keeps the weight it was drawn with...
    assert!((still.opacity(0.6, Ink::Primary) - 0.6).abs() < 1e-6);
    // ...and the ramp between the two is halfway at 0.48.
    let halfway = 0.54 + 0.46 * 0.5;
    assert!((still.opacity(0.48, Ink::Muted) - 0.48 * halfway).abs() < 1e-6);
    // A status ink says what a row's dot says, so the load leaves it alone.
    assert_eq!(still.opacity(0.4, Ink::Blocked), 0.4);
    assert_eq!(still.opacity(0.4, Ink::Working), 0.4);
    // A busy fleet has come up to the opacity its marks were drawn with.
    assert!((shift(12, 12).opacity(0.2, Ink::Primary) - 0.2).abs() < 1e-6);
}

#[test]
fn a_polygon_is_held_under_the_cap_before_the_painter_lifts_it() {
    let still = shift(0, 12);
    // The cap comes before the glow, as it does in the handoff, which holds a
    // polygon under its own ceiling before the gain: a broad wash is dimmed by
    // a still fleet exactly as a stroke of the same opacity is.
    let dim = still.opacity(POLYGON, Ink::Primary);
    assert!((still.fill(1., Ink::Primary) - dim).abs() < 1e-6);
    assert!(dim < POLYGON);
    // A status ink is exempt from the glow, so its fill shows the cap itself.
    assert_eq!(still.fill(1., Ink::Working), POLYGON);
    // The cap is chosen so the gain lands under the quarter a broad wash may
    // show, which is why the painter's own fill ceiling never bites here.
    const { assert!(POLYGON * 1.13 < 0.25) };
    // Drawn through the painter, a fill shows the cap, the glow, the gain and
    // the stage's strength once each.
    let stage = stage::stage(0, 232., 100., &[], false);
    let mut draws = Vec::new();
    let mut g = G::new(0, 232., 0., 0.5, stage, &mut draws);
    let alpha = still.fill(1., Ink::Primary);
    g.path(&[(-1., 0.), (1., 0.)], alpha, 0., Ink::Primary);
    let drawn = draws.first().expect("the fill was drawn");
    let Draw::Path { alpha: shown, .. } = drawn else {
        panic!("a fill, not a quad");
    };
    let expected = dim * 1.13 * stage.strength;
    assert!(
        (shown - expected).abs() < 1e-6,
        "the fill shows {shown}, not {expected}"
    );
    // A stage with no room for a figure fades it away rather than drawing it
    // at full strength.
    assert!(stage.strength < 1. && stage.strength > 0.);
}

#[test]
fn a_roomy_gap_draws_a_figure_at_the_rooms_own_scale() {
    // The gap holds the whole span, so there is no margin to reclaim and both
    // axes are drawn at the scale the room allows.
    let (scale_x, scale_y) = (1., 0.8);
    let unit = Unit::new(scale_x, scale_y, 232., 232.);
    assert!((unit.u - 0.8).abs() < 1e-6);
    // Carried into the unit space and laid out by the stage, a local length is
    // worth `u` panel pixels whichever axis it runs along.
    assert!((unit.x(10.) * scale_x - 10. * unit.u).abs() < 1e-6);
    assert!((unit.y(10.) * scale_y - 10. * unit.u).abs() < 1e-6);
    assert!((unit.width(2.) * scale_y - 2. * unit.u).abs() < 1e-6);
}

#[test]
fn a_shallow_gap_reclaims_the_margin_round_a_tall_figure() {
    // A 252-pixel study drawn in the shallowest gap the handoff measures: its
    // figure is drawn a fifth larger than the room's own scale, so a shallow
    // gap is filled across rather than left to the room's height alone.
    let scale_y = 110. / 252.;
    let unit = Unit::new(1., scale_y, 252., 110.);
    let expected = scale_y * 1.2;
    assert!((unit.u - expected).abs() < 1e-6);
    // Both axes and a stroke width are carried into that one scale.
    assert!((unit.x(10.) - 10. * expected).abs() < 1e-6);
    assert!((unit.y(10.) * scale_y - 10. * expected).abs() < 1e-6);
    assert!((unit.width(2.) * scale_y - 2. * expected).abs() < 1e-6);
    // A panel narrower than the reclaim reaches holds the figure to its width
    // rather than drawing past it.
    let narrow = Unit::new(0.3, scale_y, 252., 110.);
    assert_eq!(narrow.u, 0.3);
}

#[test]
fn a_gap_that_grows_hands_its_margin_back() {
    // A study composed at 210 pixels is drawn at the room's own scale however
    // shallow the gap, and a taller one gives the reclaim back as the gap
    // grows: the figure fills the panel across only while it has to.
    assert!((Unit::new(2., 1., 210., 60.).u - 1.).abs() < 1e-6);
    assert!((Unit::new(2., 1., 252., 110.).u - 1.2).abs() < 1e-6);
    assert!((Unit::new(2., 1., 252., 181.).u - 1.1).abs() < 1e-6);
    assert!((Unit::new(2., 1., 252., 252.).u - 1.).abs() < 1e-6);
}
