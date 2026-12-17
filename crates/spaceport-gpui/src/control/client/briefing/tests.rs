// ABOUTME: Checks the text and JSON one Briefing status and mark print.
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

#[test]
fn a_mark_names_the_boundary_it_reached_and_what_that_did() {
    assert_eq!(
        describe_marked("w1:p1", "7:3", Outcome::Advanced),
        "w1:p1  reviewed through 7:3  advanced"
    );
    // A mark over an interval the window did not keep whole says so, so a
    // person is never told a gap was read as if it had been observed.
    assert_eq!(
        describe_marked("w1:p1", "7:3", Outcome::AfterGap),
        "w1:p1  reviewed through 7:3  after a gap"
    );
    assert_eq!(
        describe_marked("w1:p1", "7:3", Outcome::Unchanged),
        "w1:p1  reviewed through 7:3  unchanged"
    );
}

#[test]
fn an_outcome_is_one_word_on_the_wire() {
    assert_eq!(word(Outcome::Advanced), "advanced");
    assert_eq!(word(Outcome::AfterGap), "after_gap");
    assert_eq!(word(Outcome::Unchanged), "unchanged");
}
