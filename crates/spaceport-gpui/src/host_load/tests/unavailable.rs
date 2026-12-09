//! A host this app cannot read, or whose answer says nothing, is left unknown
//! rather than reported idle.
use super::*;

#[test]
fn a_host_with_no_supported_source_says_so() {
    assert!(matches!(parse("N\n"), Err(Error::Unsupported)));
}

#[test]
fn an_empty_answer_is_not_zero_load() {
    for text in ["", "\n\n", "something else entirely\n"] {
        assert!(matches!(parse(text), Err(Error::Unreadable)), "{text:?}");
    }
}

#[test]
fn a_sample_with_only_a_reading_of_nothing_is_unreadable() {
    // Memory without a total, and no CPU line: the host answered, but nothing
    // in the answer can be shown.
    assert!(matches!(
        parse("MemAvailable: 500 kB\n"),
        Err(Error::Unreadable)
    ));
}

#[test]
fn a_reading_the_host_did_not_report_stays_absent() {
    // A load with nothing in it shows nothing at all, not zeros.
    let empty = Load::default();
    assert_eq!(empty.cpu, None);
    assert_eq!(empty.memory, Memory::Unavailable);
    assert_eq!(Sample::default().load(None).0, empty);
}

#[test]
fn a_host_that_has_reported_nothing_is_not_listed() {
    let mut hosts = HostLoad::default();
    assert_eq!(hosts.get(&Host::Local), None);
    hosts.seed(Host::Local, load(12., Memory::Percent(34.)));
    assert_eq!(
        hosts.get(&Host::Local),
        Some(&load(12., Memory::Percent(34.)))
    );
    assert_eq!(hosts.get(&Host::Ssh("me@devbox".into())), None);
}
