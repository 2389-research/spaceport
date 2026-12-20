// ABOUTME: Bind recovery to the original server instance and selected pane.
// ABOUTME: Keep manual selection and disconnect ahead of any pending retry.
use super::*;
use spaceport_rex_client::control::Pin;

#[test]
fn recovery_requires_the_same_instance_and_placement() {
    let sample = spaces::workspace_sample();
    let mut pin = Pin::decode(sample.roster.to_string().as_bytes()).unwrap();
    let mut monitor = Monitor::alongside_herdr();
    monitor.session.hold_pin(
        Pin::decode(sample.roster.to_string().as_bytes())
            .unwrap()
            .into(),
    );
    monitor.publish(sample);
    let key = ("s".into(), "a".into());
    assert!(monitor.select(&key, surface()));
    let mut fresh = spaces::workspace_sample();
    assert!(monitor.same_pane(&fresh, &pin));
    pin.instance_id.push('2');
    assert!(!monitor.same_pane(&fresh, &pin));
    pin.instance_id.pop();
    fresh.spaces[0].tabs[0].id = Some("moved".into());
    assert!(!monitor.same_pane(&fresh, &pin));
    fresh.spaces[0].tabs[0].id = Some("w0".into());
    fresh.spaces[0].tabs[0].panes[0].supported = false;
    assert!(!monitor.same_pane(&fresh, &pin));
    fresh.spaces.clear();
    assert!(!monitor.same_pane(&fresh, &pin));
}

#[test]
fn a_refused_reconnect_forgets_the_keyboard_and_retry_timer() {
    let mut monitor = Monitor::alongside_herdr();
    monitor.publish(spaces::workspace_sample());
    monitor.resume_input = true;
    monitor.fail(Failure::Unreachable);
    assert!(monitor.session.schedule().waiting());
    assert!(monitor.resume_input);
    monitor.fail(Failure::AuthorizationDenied);
    assert!(!monitor.resume_input);
    assert!(!monitor.session.schedule().waiting());
}

#[test]
fn navigation_cancels_keyboard_recovery() {
    let mut monitor = Monitor::alongside_herdr();
    monitor.publish(spaces::workspace_sample());
    assert!(monitor.select(&("s".into(), "a".into()), surface()));
    monitor.resume_input = true;
    assert!(monitor.resume_input);
    assert!(monitor.select(&("s".into(), "b".into()), surface()));
    assert!(monitor.select(&("s".into(), "a".into()), surface()));
    assert!(!monitor.resume_input);
}

#[test]
fn recovery_backoff_caps_delays_even_after_an_overnight_outage() {
    use crate::rex::recovery::delay;
    use std::time::Duration;
    assert_eq!(delay(0, 125), Duration::from_millis(500));
    assert_eq!(delay(1, 250), Duration::from_secs(1));
    assert_eq!(delay(6, 7500), Duration::from_secs(30));
    assert_eq!(delay(1000, 0), delay(6, 0));
    assert!(delay(1, 1) > delay(1, 0));
    assert!(delay(1000, u64::MAX) <= Duration::from_secs(30));
}

#[gpui::test]
fn a_key_lost_in_the_gap_cannot_submit_a_partial_line(cx: &mut gpui::TestAppContext) {
    let root = cx.add_window(crate::sidebar::layout_tests::fixture_window);
    root.update(cx, |view, window, cx| {
        let mut monitor = Monitor::alongside_herdr();
        monitor.publish(spaces::workspace_sample());
        assert!(monitor.select(&("s".into(), "a".into()), view.window_id));
        monitor.fail(Failure::Unreachable);
        monitor.register(cx);
        // The shell may already contain the beginning of a line. A lost suffix
        // must not let Return submit the prefix on the replacement connection.
        let event = gpui::KeyDownEvent {
            keystroke: gpui::Keystroke::parse("x").unwrap(),
            is_held: false,
            prefer_character_input: false,
        };
        Monitor::current_mut(cx).resume_input = true;
        view.key_down(&event, window, cx);
        assert!(!Monitor::current(cx).resume_input);
        Monitor::current_mut(cx).resume_input = true;
        view.paste(cx);
        assert!(!Monitor::current(cx).resume_input);
        assert_eq!(view.pending_input.len(), 0);
    })
    .unwrap();
}
