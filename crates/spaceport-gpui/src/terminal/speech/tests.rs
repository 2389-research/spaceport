// ABOUTME: Checks when terminal output is announced and what it says.
// ABOUTME: Drives the policy with explicit instants, so no test waits on a clock.
use super::*;

fn start() -> Instant {
    Instant::now()
}

/// A speech policy whose output at `revision` arrived at `start()`.
fn showing(revision: u64) -> (Speech, Instant) {
    let now = start();
    let mut speech = Speech::default();
    assert!(speech.output(revision, now), "the first output is new");
    (speech, now)
}

#[test]
fn output_says_nothing_until_it_has_been_quiet() {
    let (mut speech, now) = showing(2);
    assert_eq!(speech.current(), None);
    assert!(!speech.due(now + QUIET / 2));
    assert!(speech.due(now + QUIET));
    speech.settled(spoken("done building"));
    assert_eq!(speech.current().unwrap().text, "done building");
}

#[test]
fn output_that_changes_restarts_the_quiet_wait_and_says_the_latest_once() {
    let (mut speech, now) = showing(2);
    let midway = now + QUIET / 2;
    assert!(speech.output(3, midway), "a new revision is new output");
    assert!(
        !speech.due(now + QUIET),
        "the wait restarted with the change"
    );
    assert!(speech.due(midway + QUIET));
    speech.settled(spoken("second line"));
    assert_eq!(speech.current().unwrap().text, "second line");
    assert!(
        !speech.output(3, midway + QUIET),
        "the announced revision is accounted for"
    );
}

#[test]
fn a_bell_is_announced_at_once_and_does_not_wait_for_output() {
    let mut speech = Speech::default();
    let now = start();
    assert!(speech.bell("Terminal bell".into(), now));
    assert_eq!(speech.current().unwrap().text, "Terminal bell");
    assert!(!speech.due(now), "a bell leaves no output waiting");
    speech.settled(Some("shell".into()));
    assert_eq!(
        speech.current().unwrap().text,
        "Terminal bell",
        "settling nothing says nothing"
    );
}

#[test]
fn a_burst_of_bells_is_said_once() {
    let mut speech = Speech::default();
    let now = start();
    assert!(speech.bell("Terminal bell".into(), now));
    let said = speech.current().unwrap().seq;
    assert!(
        !speech.bell("Terminal bell".into(), now + BELL_INTERVAL / 2),
        "a bell inside the interval is dropped"
    );
    assert_eq!(speech.current().unwrap().seq, said);
    assert!(speech.bell("Terminal bell".into(), now + BELL_INTERVAL));
}

#[test]
fn the_same_words_said_again_take_a_new_announcement_of_their_own() {
    let mut speech = Speech::default();
    let now = start();
    speech.bell("Terminal bell".into(), now);
    let first = speech.current().unwrap().seq;
    speech.bell("Terminal bell".into(), now + BELL_INTERVAL);
    let second = speech.current().unwrap();
    assert_eq!(second.text, "Terminal bell");
    assert_ne!(
        second.seq, first,
        "an unchanged live region is not announced again"
    );
}

#[test]
fn the_announcement_is_a_polite_live_region_holding_the_words() {
    let spoken = Spoken {
        seq: 7,
        text: "done building".into(),
    };
    let node = spoken.node();
    assert_eq!(node.role(), Role::Status);
    assert_eq!(node.live(), Some(Live::Polite));
    assert_eq!(node.label(), Some("done building"));
    assert_eq!(
        node.value(),
        Some("done building"),
        "the macOS adapter announces a live node's value"
    );
}

#[test]
fn settled_output_with_no_words_announces_nothing() {
    let (mut speech, now) = showing(4);
    assert!(speech.due(now + QUIET));
    speech.settled(spoken("   "));
    assert_eq!(speech.current(), None);
    assert!(
        !speech.output(4, now + QUIET),
        "blank output is still accounted for"
    );
}

#[test]
fn a_row_of_output_is_trimmed_and_cut_before_it_is_spoken() {
    assert_eq!(spoken("  ok  "), Some("ok".to_owned()));
    assert_eq!(spoken("   "), None);
    assert_eq!(spoken(""), None);
    let long = "x".repeat(MAX_CHARS * 2);
    assert_eq!(spoken(&long).unwrap().chars().count(), MAX_CHARS);
    // A wide character at the cut is kept whole: the count is characters.
    let wide = "界".repeat(MAX_CHARS + 1);
    assert_eq!(spoken(&wide).unwrap(), "界".repeat(MAX_CHARS));
}
