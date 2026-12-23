//! Show a gap's two ends in the reader's own time: the clock, and the weekday
//! when an end falls on another day than the reading.

use chrono::{DateTime, Datelike, TimeZone, Weekday};

/// One end of a gap as a reader sees it: the clock in `now`'s timezone, and
/// the weekday when it is not on `now`'s day.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct End {
    pub(crate) day: Option<Weekday>,
    pub(crate) clock: String,
}

/// `at` in `now`'s timezone: `09:12` on `now`'s day, else `mon` and `09:12`.
/// A timestamp no date can name shows its own Unix seconds instead.
pub(crate) fn at<Tz: TimeZone>(at: u64, now: &DateTime<Tz>) -> End
where
    Tz::Offset: std::fmt::Display,
{
    let seconds = i64::try_from(at).ok();
    let Some(time) = seconds
        .and_then(|seconds| DateTime::from_timestamp(seconds, 0))
        .map(|time| time.with_timezone(&now.timezone()))
    else {
        return End {
            day: None,
            clock: at.to_string(),
        };
    };
    let day = (time.date_naive() != now.date_naive()).then(|| time.weekday());
    End {
        day,
        clock: time.format("%H:%M").to_string(),
    }
}

/// The key a weekday is named by in a message's selector.
pub(crate) fn key(day: Weekday) -> &'static str {
    match day {
        Weekday::Mon => "mon",
        Weekday::Tue => "tue",
        Weekday::Wed => "wed",
        Weekday::Thu => "thu",
        Weekday::Fri => "fri",
        Weekday::Sat => "sat",
        Weekday::Sun => "sun",
    }
}
