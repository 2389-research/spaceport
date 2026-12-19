// ABOUTME: Check a readdressed record asks before its next Connect, and once it is answered.
// ABOUTME: Nothing is dialled while the question is up, and nothing after a cancel.
use super::super::manage::{Change, Step};
use super::*;
use crate::menu::Page;
use crate::sidebar::layout_tests::fixture_window;
use std::prelude::v1::test;

/// The identity every saved device in these tests holds. Nothing here dials
/// it: an SSH device's pin names its listener, and `Host::new` checks only
/// that form.
fn identity() -> Vec<u8> {
    serde_json::json!({
        "account":"alex","api_revision":31,"endpoint":"unix:///run/user/1000/rex/server.sock",
        "host_id":"machine","instance_id":"fixture","rex_version":"1.0.1",
        "principal":{"uid":1000,"gid":10,"kind":"peer","transport":"unix"}
    })
    .to_string()
    .into_bytes()
}

/// A saved device as an ordinary add leaves it: verified, and nothing to ask.
fn confirmed(target: &str, label: &str) -> Host {
    let Ok(host) = Host::new(target, label, &identity()) else {
        panic!("invalid fixture identity")
    };
    host
}

/// The record a readdress leaves: the address that answered, the automatic
/// connection off, and one question the person has not answered yet.
fn pending(target: &str, label: &str) -> Host {
    let mut host = confirmed(target, label);
    host.unconfirmed = true;
    host
}

/// A window on the Devices picker holding `hosts`.
fn picker(
    hosts: Vec<Host>,
    cx: &mut TestAppContext,
) -> (Entity<SpaceportWindow>, &mut VisualTestContext) {
    cx.update(|cx| {
        crate::bind_keys(cx);
        crate::rex_feature::install(true, cx);
        // A window's saved Rex catalog and its monitors are this one global.
        cx.set_global(Devices::default());
        for host in hosts {
            cx.global_mut::<Devices>().remember(host);
        }
    });
    let (view, cx) = cx.add_window_view(fixture_window);
    cx.simulate_resize(size(px(900.), px(760.)));
    view.update_in(cx, |view, window, cx| {
        view.endpoints[0].connection.target = spaceport_client::ConnectTarget::Local;
        view.command(crate::Command::Sessions, window, cx);
        assert_eq!(view.menu.page, Some(Page::Devices));
    });
    cx.update(|window, cx| crate::sidebar::layout_tests::full_draw(window, cx).clear(cx));
    (view, cx)
}

/// Presses the first saved device's own row, which offers Connect.
fn connect(view: &Entity<SpaceportWindow>, cx: &mut VisualTestContext) {
    let Some(row) = cx.debug_bounds("rex-device-0") else {
        panic!("no saved device row")
    };
    cx.simulate_click(row.center(), Modifiers::default());
    cx.run_until_parked();
    view.read_with(cx, |view, _| {
        assert_eq!(
            view.menu.rex_device.as_ref().map(|manage| manage.step),
            Some(Step::Confirm),
            "the row's Connect did not ask"
        );
    });
}

#[gpui::test]
fn a_moved_address_asks_before_its_first_connect(cx: &mut TestAppContext) {
    let (view, cx) = picker(vec![pending("bench", "Lab")], cx);
    connect(&view, cx);
    view.read_with(cx, |view, cx| {
        let Some(manage) = view.menu.rex_device.as_ref() else {
            panic!("the row's Connect asked nothing")
        };
        // The question is about the device the move left, at the address it
        // answers at now.
        assert_eq!(manage.target, "bench");
        assert_eq!(manage.label, "Lab");
        assert!(!manage.writing);
        // Nothing was dialled: the app holds no request and opened no device.
        assert!(cx.global::<Devices>().pending.is_none());
        assert!(Monitor::find(Some("bench"), cx).is_none());
        assert!(cx.global::<Devices>().error.is_none());
    });
    cx.update(|window, cx| crate::sidebar::layout_tests::full_draw(window, cx).clear(cx));
    for selector in [
        "rex-device-confirm-note",
        "rex-device-cancel",
        "rex-device-submit",
    ] {
        assert!(cx.debug_bounds(selector).is_some(), "{selector}");
    }
}

#[gpui::test]
fn a_cancel_dials_nothing_and_leaves_the_question_for_next_time(cx: &mut TestAppContext) {
    let (view, cx) = picker(vec![pending("bench", "Lab")], cx);
    connect(&view, cx);
    cx.simulate_keystrokes("escape");
    cx.run_until_parked();
    view.read_with(cx, |view, cx| {
        assert!(view.menu.rex_device.is_none(), "the question stayed open");
        // The record is exactly as the move left it, so the next Connect asks
        // again rather than dialling on a question nobody answered.
        assert!(cx.global::<Devices>().hosts[0].unconfirmed);
        assert!(cx.global::<Devices>().pending.is_none());
        assert!(Monitor::find(Some("bench"), cx).is_none());
        assert!(cx.global::<Devices>().error.is_none());
    });
}

#[gpui::test]
fn answering_the_question_saves_it_and_starts_the_connect(cx: &mut TestAppContext) {
    let (view, cx) = picker(vec![pending("bench", "Lab")], cx);
    connect(&view, cx);
    // The catalog's answer to the confirmation, as the write returns it.
    let answered = cx.update(|_, cx| {
        let mut hosts = cx.global::<Devices>().hosts.clone();
        hosts[0].unconfirmed = false;
        hosts
    });
    view.update_in(cx, |view, window, cx| {
        view.rex_device_written("bench", Change::Confirm, Ok(answered), window, cx);
        assert!(
            view.menu.rex_device.is_none(),
            "the panel stayed open on an answered question"
        );
        assert!(!cx.global::<Devices>().hosts[0].unconfirmed);
        // The Connect the person pressed is the app's request now, against the
        // record the catalog holds rather than the one that asked.
        assert!(cx.global::<Devices>().pending.is_some());
        assert!(cx.global::<Devices>().error.is_none());
    });
}

#[gpui::test]
fn a_confirmed_record_asks_nothing_on_its_next_connect(cx: &mut TestAppContext) {
    let (view, cx) = picker(vec![confirmed("bench", "Lab")], cx);
    view.update_in(cx, |view, window, cx| {
        view.rex_device_action("bench", Action::Connect, window, cx);
        assert!(view.menu.rex_device.is_none(), "a confirmed record asked");
        // The connect path ran all the way to the request it starts, so the
        // question was skipped rather than the connect refused: a gate that
        // asked on every saved record would fail right here.
        assert!(cx.global::<Devices>().pending.is_some());
        assert!(cx.global::<Devices>().error.is_none());
    });
}

#[gpui::test]
fn a_cancel_while_the_answer_is_written_dials_nothing(cx: &mut TestAppContext) {
    let (view, cx) = picker(vec![pending("bench", "Lab")], cx);
    connect(&view, cx);
    // The person answered and then cancelled before the catalog answered:
    // the panel is gone, so the answer that lands is saved without a Connect
    // nobody is waiting for.
    cx.simulate_keystrokes("escape");
    cx.run_until_parked();
    let answered = cx.update(|_, cx| {
        let mut hosts = cx.global::<Devices>().hosts.clone();
        hosts[0].unconfirmed = false;
        hosts
    });
    view.update_in(cx, |view, window, cx| {
        view.rex_device_written("bench", Change::Confirm, Ok(answered), window, cx);
        assert!(view.menu.rex_device.is_none());
        assert!(!cx.global::<Devices>().hosts[0].unconfirmed);
        assert!(cx.global::<Devices>().pending.is_none());
        assert!(cx.global::<Devices>().error.is_none());
    });
}

#[gpui::test]
fn a_pane_reconnect_asks_the_same_question(cx: &mut TestAppContext) {
    let (view, cx) = picker(vec![pending("bench", "Lab")], cx);
    // The connection a Reconnect is offered for: the device lost, not
    // disconnected, so the pane still holds its stale roster.
    cx.update(|_, cx| {
        let mut monitor = Monitor::alongside_herdr();
        monitor.device = Some("bench".into());
        monitor.publish(crate::rex::tests::sample());
        monitor.health = crate::rex::Health::Stale;
        monitor.register(cx);
    });
    view.update_in(cx, |view, window, cx| {
        view.reconnect_rex(window, cx);
        let Some(manage) = view.menu.rex_device.as_ref() else {
            panic!("the reconnect dialled a record that was never answered")
        };
        assert_eq!(manage.step, Step::Confirm);
        assert_eq!(manage.target, "bench");
        assert!(cx.global::<Devices>().pending.is_none());
    });
}
