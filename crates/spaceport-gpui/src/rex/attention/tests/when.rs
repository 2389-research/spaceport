// ABOUTME: Check how a gap's two ends read: the clock, and the weekday off the reading's day.
// ABOUTME: Pass a fixed offset, so the words never depend on the machine's timezone.
use super::*;
use crate::rex::attention::when;
use chrono::{FixedOffset, Weekday};

/// A timestamp in a fixed +02:00 offset, so the words are the same everywhere.
fn local(seconds: u64) -> chrono::DateTime<FixedOffset> {
    chrono::DateTime::from_timestamp(seconds as i64, 0)
        .expect("a timestamp chrono can name")
        .with_timezone(&FixedOffset::east_opt(2 * 3600).expect("a fixed offset two hours east"))
}

#[test]
fn an_end_on_the_readings_day_shows_its_clock_alone() {
    let end = when::at(NOW, &local(NOW + 3_600));
    assert_eq!(end.day, None);
    assert_eq!(end.clock, "00:13");
}

#[test]
fn an_end_on_another_day_names_its_weekday_and_clock() {
    let end = when::at(NOW, &local(NOW + 86_400));
    assert_eq!(end.day, Some(Weekday::Wed));
    assert_eq!(end.clock, "00:13");
    assert_eq!(when::key(Weekday::Wed), "wed");
}

#[test]
fn a_timestamp_no_date_can_name_shows_its_seconds() {
    let end = when::at(u64::MAX, &local(NOW));
    assert_eq!(end.day, None);
    assert_eq!(end.clock, u64::MAX.to_string());
}
