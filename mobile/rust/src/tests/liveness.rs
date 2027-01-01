// ABOUTME: Exercises the foreground link pace and its bounded liveness proof.
// ABOUTME: Paused time keeps every deadline deterministic without a wall-clock wait.
use crate::liveness::{
    AppPresence, BACKGROUND_INTERVAL, FOREGROUND_INTERVAL, Link, PROBE_BUDGET, Proof, SHORT_RESUME,
    prove,
};
use crate::reconnect::ReconnectCause;
use std::future::pending;
use std::time::Duration;
use tokio::time::Instant;

fn paused() -> tokio::runtime::Runtime {
    tokio::runtime::Builder::new_current_thread()
        .enable_time()
        .start_paused(true)
        .build()
        .expect("a paused current-thread runtime")
}

#[test]
fn foreground_proves_the_link_sooner_than_the_quiet_background_pace() {
    assert_eq!(
        AppPresence::Foreground.keepalive_interval(),
        FOREGROUND_INTERVAL
    );
    assert_eq!(
        AppPresence::Background.keepalive_interval(),
        BACKGROUND_INTERVAL
    );
    assert!(FOREGROUND_INTERVAL < BACKGROUND_INTERVAL);
    assert_eq!(BACKGROUND_INTERVAL, Duration::from_secs(30));
}

#[test]
fn a_foreground_link_is_probed_on_its_short_interval() {
    paused().block_on(async {
        let link = Link::default();
        let before = Instant::now();
        link.proof_due().await;
        assert_eq!(Instant::now() - before, FOREGROUND_INTERVAL);
    });
}

#[test]
fn a_background_link_waits_for_the_quiet_interval() {
    paused().block_on(async {
        let link = Link::default();
        assert_eq!(link.set_presence(false), None);
        assert_eq!(link.presence(), AppPresence::Background);
        let before = Instant::now();
        link.proof_due().await;
        assert_eq!(Instant::now() - before, BACKGROUND_INTERVAL);
    });
}

#[test]
fn a_foreground_return_or_a_new_path_proves_at_once() {
    paused().block_on(async {
        let link = Link::default();
        assert_eq!(link.set_presence(false), None);
        assert_eq!(
            link.set_presence(true),
            Some(ReconnectCause::AppResume),
            "an awake return names the resume itself"
        );
        let before = Instant::now();
        link.proof_due().await;
        assert_eq!(Instant::now(), before, "a foreground return never waits");

        assert_eq!(link.set_presence(false), None);
        link.path_changed();
        let before = Instant::now();
        link.proof_due().await;
        assert_eq!(Instant::now(), before, "a network change never waits");
    });
}

#[test]
fn only_a_return_to_the_foreground_names_a_cause() {
    let link = Link::default();
    assert_eq!(
        link.set_presence(true),
        None,
        "the app opens in the foreground"
    );
    assert_eq!(link.set_presence(false), None);
    assert_eq!(
        link.set_presence(true),
        Some(ReconnectCause::AppResume),
        "a background link returned"
    );
}

#[test]
fn an_answer_inside_the_budget_keeps_the_link() {
    paused().block_on(async {
        let before = Instant::now();
        assert_eq!(prove(async { true }, pending()).await, Proof::Answered);
        assert_eq!(Instant::now(), before);
    });
}

#[test]
fn a_refused_probe_does_not_report_the_link_alive() {
    paused().block_on(async {
        assert_eq!(prove(async { false }, pending()).await, Proof::Refused);
    });
}

#[test]
fn a_probe_that_never_answers_times_out_and_asks_for_a_fresh_link() {
    paused().block_on(async {
        let before = Instant::now();
        assert_eq!(prove(pending(), pending()).await, Proof::TimedOut);
        assert_eq!(Instant::now() - before, PROBE_BUDGET);
        assert!(PROBE_BUDGET < BACKGROUND_INTERVAL);
    });
}

#[test]
fn a_cancelled_probe_stops_before_its_deadline() {
    paused().block_on(async {
        let before = Instant::now();
        assert_eq!(prove(pending(), async {}).await, Proof::Cancelled);
        assert_eq!(Instant::now(), before);
    });
}

#[test]
fn parking_in_foreground_uses_quiet_pace_and_keeps_full_resume_budget() {
    paused().block_on(async {
        let link = Link::default();
        assert_eq!(link.keepalive_interval(), FOREGROUND_INTERVAL);
        assert_eq!(link.resume_budget(), spaceport_activation::TIMEOUT);

        // Parking to Home slows keepalives without leaving the foreground.
        link.set_parked(true);
        assert_eq!(link.presence(), AppPresence::Foreground);
        assert_eq!(link.keepalive_interval(), BACKGROUND_INTERVAL);
        assert_eq!(link.resume_budget(), spaceport_activation::TIMEOUT);
        let before = Instant::now();
        link.proof_due().await;
        assert_eq!(Instant::now() - before, BACKGROUND_INTERVAL);

        // Reopening from Home without an OS background does not mark suspect.
        assert_eq!(link.set_presence(true), None);
        assert_eq!(link.resume_budget(), spaceport_activation::TIMEOUT);

        // Leaving parked state restores the foreground keepalive cadence.
        link.set_parked(false);
        assert_eq!(link.keepalive_interval(), FOREGROUND_INTERVAL);
        assert_eq!(link.resume_budget(), spaceport_activation::TIMEOUT);
        let before = Instant::now();
        link.proof_due().await;
        assert_eq!(Instant::now(), before, "unparking exits any long sleep");
        let before = Instant::now();
        link.proof_due().await;
        assert_eq!(Instant::now() - before, FOREGROUND_INTERVAL);

        // Going to OS background while parked still marks suspect on return.
        let _turn = crate::tests::timeline_turn();
        link.set_parked(true);
        assert_eq!(link.set_presence(false), None);
        let cause = link
            .set_presence(true)
            .expect("OS background return names AppResume");
        assert_eq!(cause, ReconnectCause::AppResume);
        link.suspect(cause);
        assert_eq!(link.resume_budget(), SHORT_RESUME);
    });
}
