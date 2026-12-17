// ABOUTME: Checks the text and JSON one Briefing status prints.
// ABOUTME: Keeps the four facts apart, and states no age a clock cannot support.
#![allow(clippy::unwrap_used)]
use super::*;
use crate::control::protocol::briefing::BriefingStatus;

fn status(age_ms: Option<u64>, unread: usize, gaps: &[&str]) -> BriefingStatus {
    BriefingStatus {
        label: "waiting".into(),
        unread,
        age_ms,
        gaps: gaps.iter().map(|gap| (*gap).to_owned()).collect(),
    }
}

#[test]
fn the_line_names_the_label_the_age_the_unread_count_and_gaps() {
    assert_eq!(
        describe("w1:p1", &status(Some(120_000), 3, &["lost"])),
        "w1:p1  waiting  read 120s ago  3 unread  gaps: lost"
    );
}

#[test]
fn no_gap_is_named_when_the_interval_is_fully_known() {
    assert_eq!(
        describe("w1:p1", &status(Some(1_000), 0, &[])),
        "w1:p1  waiting  read 1s ago  0 unread"
    );
}

#[test]
fn a_reading_later_than_the_question_states_no_age() {
    assert_eq!(
        describe("w1:p1", &status(None, 0, &[])),
        "w1:p1  waiting  age unstated  0 unread"
    );
}
