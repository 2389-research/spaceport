// ABOUTME: Keep the ambient capture fixture's options fail-closed and bounded.
// ABOUTME: Check every style name parses, counts and widths stay in band, and churn moves several.
#![allow(clippy::unwrap_used, clippy::expect_used)]

use super::*;
use crate::sidebar::layout_tests::snapshot;

#[::std::prelude::v1::test]
fn every_drawing_style_is_named_by_its_variant() {
    for style in Ambient::ALL
        .iter()
        .copied()
        .filter(|style| *style != Ambient::Off)
    {
        let name = format!("{style:?}");
        let options = Options::parse(Some(&name), None, None, None, false)
            .unwrap_or_else(|error| panic!("{name}: {error:#}"));
        assert_eq!(options.style, style, "{name}");
    }
}

#[::std::prelude::v1::test]
fn an_unknown_or_off_style_is_refused() {
    for name in ["fenlight", "Fenlight ", "Nope", "Off"] {
        assert!(
            Options::parse(Some(name), None, None, None, false).is_err(),
            "{name} parsed"
        );
    }
    assert!(Options::parse(None, None, None, None, false).is_err());
}

#[::std::prelude::v1::test]
fn the_agent_count_defaults_and_stays_bounded() {
    let named = |agents| Options::parse(Some("Fenlight"), Some(agents), None, None, false);
    assert_eq!(
        Options::parse(Some("Fenlight"), None, None, None, false)
            .unwrap()
            .agents,
        DEFAULT_AGENTS
    );
    for value in ["0", "401", "-1", "many", ""] {
        assert!(named(value).is_err(), "{value} parsed");
    }
    assert_eq!(named("40").unwrap().agents, 40);
}

#[::std::prelude::v1::test]
fn the_width_defaults_to_the_sidebar_width_and_stays_bounded() {
    let sized = |width| Options::parse(Some("Fenlight"), None, Some(width), None, false);
    assert_eq!(
        sized_absent().unwrap().width,
        SIDEBAR_WIDTH
    );
    for accepted in ["160", "232", "260", "480"] {
        assert_eq!(
            sized(accepted).unwrap().width,
            accepted.parse::<f32>().unwrap(),
            "{accepted}"
        );
    }
    for refused in ["159", "481", "NaN", "wide", ""] {
        assert!(sized(refused).is_err(), "{refused} parsed");
    }
}

fn sized_absent() -> Result<Options> {
    Options::parse(Some("Fenlight"), None, None, None, false)
}

#[::std::prelude::v1::test]
fn the_hold_defaults_and_is_bounded() {
    let held = |hold| Options::parse(Some("Garden"), None, None, Some(hold), false);
    assert_eq!(
        held_absent().unwrap().hold,
        Duration::from_millis(DEFAULT_HOLD_MS)
    );
    assert_eq!(
        held("60001").unwrap().hold,
        Duration::from_millis(MAX_HOLD_MS)
    );
    for refused in ["-1", "soon", ""] {
        assert!(held(refused).is_err(), "{refused} parsed");
    }
}

fn held_absent() -> Result<Options> {
    Options::parse(Some("Garden"), None, None, None, false)
}

#[::std::prelude::v1::test]
fn churn_moves_every_fourth_agent_and_leaves_the_rest() {
    let mut listing = snapshot(4);
    let base = listing.agents.first().cloned().unwrap();
    listing.agents = (0..8)
        .map(|index| {
            let mut agent = base.clone();
            agent.pane_id = format!("ambient-p{index}");
            agent.agent_status = STATUSES[index % STATUSES.len()];
            agent.state_change_seq = 0;
            agent
        })
        .collect();
    let before = listing
        .agents
        .iter()
        .map(|agent| (agent.agent_status, agent.state_change_seq))
        .collect::<Vec<_>>();
    churn(&mut listing);
    for (index, (agent, (status, sequence))) in listing.agents.iter().zip(before).enumerate() {
        if index % 4 == 0 {
            assert_eq!(agent.agent_status, next_status(status), "agent {index}");
            assert_eq!(agent.state_change_seq, sequence + 1, "agent {index}");
        } else {
            assert_eq!(
                (agent.agent_status, agent.state_change_seq),
                (status, sequence),
                "agent {index}"
            );
        }
    }
    assert_eq!(
        listing
            .agents
            .iter()
            .filter(|agent| agent.state_change_seq > 0)
            .count(),
        2,
        "eight agents change two together"
    );
}

#[::std::prelude::v1::test]
fn roomiest_gap_measures_the_run_the_stage_draws_in() {
    assert_eq!(roomiest_gap(&[], 1000.), 1000.);
    let bands = [(0., 100.), (300., 500.)];
    assert!((roomiest_gap(&bands, 1000.) - 488.).abs() < 0.01);
    assert_eq!(roomiest_gap(&[(0., 1000.)], 1000.), 0.);
}
