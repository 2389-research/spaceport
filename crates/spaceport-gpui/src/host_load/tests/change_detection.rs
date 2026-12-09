//! What the window is told when a sample arrives: nothing, when it repeats the
//! last one.
use super::*;

#[test]
fn a_repeated_sample_changes_nothing() {
    let mut reading = Reading::default();
    assert!(reading.apply(Ok(load(12., Memory::Percent(34.)))));
    assert!(!reading.apply(Ok(load(12., Memory::Percent(34.)))));
    assert!(reading.apply(Ok(load(13., Memory::Percent(34.)))));
    assert!(reading.apply(Ok(load(13., Memory::Pressure(MemoryPressure::Warn)))));
}

#[test]
fn a_failed_sample_keeps_the_last_good_load() {
    let mut reading = Reading::default();
    reading.apply(Ok(load(12., Memory::Percent(34.))));
    assert!(!reading.apply(Err(Error::Unreadable)));
    assert_eq!(reading.found, load(12., Memory::Percent(34.)));
    assert!(reading.error.is_some());
    // A recovered sample clears the reason it was logged.
    assert!(reading.apply(Ok(load(12., Memory::Percent(35.)))));
    assert_eq!(reading.error, None);
}

#[test]
fn a_repeated_failure_is_logged_once() {
    let mut reading = Reading::default();
    reading.apply(Err(Error::Unsupported));
    let first = reading.error.clone();
    reading.apply(Err(Error::Unsupported));
    assert_eq!(reading.error, first);
    reading.apply(Err(Error::Unreadable));
    assert_ne!(reading.error, first);
}
