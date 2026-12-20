// ABOUTME: Check a readdressed record asks before its next Connect, and how that answer lands.
// ABOUTME: Nothing is dialled unless the question is answered, from the picker or from a pane.
use super::super::manage::Step;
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

/// The saved catalog as the question's own write leaves it: the device's next
/// Connect answered.
fn answered(cx: &App) -> Vec<Host> {
    let mut hosts = cx.global::<Devices>().hosts.clone();
    for host in &mut hosts {
        host.unconfirmed = false;
    }
    hosts
}

/// A window showing its pane, with `hosts` saved and no menu open: where a
/// pane's own Reconnect starts.
fn window(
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
    view.update_in(cx, |view, _, cx| {
        view.endpoints[0].connection.target = spaceport_client::ConnectTarget::Local;
        let _ = cx;
    });
    // Drawn once, so the anchor a menu opened later is given is the one the
    // window paints with.
    cx.update(|window, cx| crate::sidebar::layout_tests::full_draw(window, cx).clear(cx));
    (view, cx)
}

/// A window on the Devices picker holding `hosts`.
fn picker(
    hosts: Vec<Host>,
    cx: &mut TestAppContext,
) -> (Entity<SpaceportWindow>, &mut VisualTestContext) {
    let (view, cx) = window(hosts, cx);
    view.update_in(cx, |view, window, cx| {
        view.command(crate::Command::Sessions, window, cx);
        assert_eq!(view.menu.page, Some(Page::Devices));
    });
    draw(cx);
    (view, cx)
}

fn draw(cx: &mut VisualTestContext) {
    cx.update(|window, cx| crate::sidebar::layout_tests::full_draw(window, cx).clear(cx));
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
    draw(cx);
}

/// Answers the catalog write the panel started, as the catalog would: no test
/// writes this machine's saved devices, so it supplies the list itself.
fn answer_write(view: &Entity<SpaceportWindow>, cx: &mut VisualTestContext, saved: Vec<Host>) {
    let answered = cx.update(|_, cx| cx.global_mut::<Devices>().answer_catalog_write(Ok(saved)));
    assert!(answered, "the panel asked for no catalog write");
    cx.run_until_parked();
    let _ = view;
}

/// A stale connection for `target`, which is what offers a pane's Reconnect.
fn lost(cx: &mut App, target: &str) {
    let mut monitor = Monitor::alongside_herdr();
    monitor.device = Some(target.into());
    monitor.publish(crate::rex::tests::sample());
    monitor.session.set_health(crate::rex::Health::Stale);
    monitor.register(cx);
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
    // The person presses Connect in the question: the catalog write starts and
    // the panel holds until it answers.
    cx.simulate_keystrokes("enter");
    view.read_with(cx, |view, cx| {
        let Some(manage) = view.menu.rex_device.as_ref() else {
            panic!("the question closed before its answer")
        };
        assert!(manage.writing);
        assert!(cx.global::<Devices>().hosts[0].unconfirmed);
        assert!(cx.global::<Devices>().pending.is_none());
    });
    let saved = cx.read(answered);
    answer_write(&view, cx, saved);
    view.read_with(cx, |view, cx| {
        assert!(
            view.menu.rex_device.is_none(),
            "the question stayed open on its answer"
        );
        assert!(!cx.global::<Devices>().hosts[0].unconfirmed);
        // The Connect the person pressed is the app's request now, against the
        // record the catalog holds rather than the one that asked.
        assert!(cx.global::<Devices>().pending.is_some());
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
fn a_question_being_saved_cannot_be_cancelled(cx: &mut TestAppContext) {
    let (view, cx) = picker(vec![pending("bench", "Lab")], cx);
    connect(&view, cx);
    cx.simulate_keystrokes("enter");
    view.read_with(cx, |view, _| {
        assert!(
            view.menu
                .rex_device
                .as_ref()
                .is_some_and(|manage| manage.writing),
            "the answer is not being written"
        );
    });
    // While the answer is being written the commit owns the panel: Escape is
    // taken by the write, and the way out reads as unavailable.
    cx.simulate_keystrokes("escape");
    cx.run_until_parked();
    draw(cx);
    let Some(cancel) = cx.debug_bounds("rex-device-cancel") else {
        panic!("no way out to press")
    };
    cx.simulate_click(cancel.center(), Modifiers::default());
    cx.run_until_parked();
    view.read_with(cx, |view, cx| {
        let Some(manage) = view.menu.rex_device.as_ref() else {
            panic!("the question left half-answered")
        };
        assert_eq!(manage.step, Step::Confirm);
        assert!(manage.writing);
        // Nothing has been saved yet, and nothing dialled.
        assert!(cx.global::<Devices>().hosts[0].unconfirmed);
        assert!(cx.global::<Devices>().pending.is_none());
    });
    // The answer lands, so the record is answered and the Connect goes ahead.
    let saved = cx.read(answered);
    answer_write(&view, cx, saved);
    view.read_with(cx, |view, cx| {
        assert!(view.menu.rex_device.is_none());
        assert!(!cx.global::<Devices>().hosts[0].unconfirmed);
        assert!(cx.global::<Devices>().pending.is_some());
    });
}

#[gpui::test]
fn a_refused_answer_leaves_the_question_pending_and_dials_nothing(cx: &mut TestAppContext) {
    let (view, cx) = picker(vec![pending("bench", "Lab")], cx);
    connect(&view, cx);
    cx.simulate_keystrokes("enter");
    let refused = cx.update(|_, cx| {
        cx.global_mut::<Devices>()
            .answer_catalog_write(Err(hosts::Error::Io(std::io::Error::other("closed"))))
    });
    assert!(refused, "the panel asked for no catalog write");
    cx.run_until_parked();
    view.read_with(cx, |view, cx| {
        // The catalog kept the question, so the panel still asks it and the
        // person can answer it again.
        let Some(manage) = view.menu.rex_device.as_ref() else {
            panic!("a refused answer closed the question")
        };
        assert_eq!(manage.step, Step::Confirm);
        assert!(!manage.writing);
        assert_eq!(
            manage.error.as_deref(),
            Some(fl!("add-device-rex-store").as_str())
        );
        assert!(cx.global::<Devices>().hosts[0].unconfirmed);
        assert!(cx.global::<Devices>().pending.is_none());
    });
}

#[gpui::test]
fn a_held_enter_does_not_answer_the_question(cx: &mut TestAppContext) {
    let (view, cx) = picker(vec![pending("bench", "Lab")], cx);
    connect(&view, cx);
    // The press that reached the question, still held down, repeats into it.
    let held = KeyDownEvent {
        keystroke: spaceport_keymap::parse_keystroke("enter")
            .unwrap_or_else(|_| panic!("enter parses")),
        is_held: true,
        prefer_character_input: false,
    };
    cx.simulate_event(held);
    view.read_with(cx, |view, cx| {
        let Some(manage) = view.menu.rex_device.as_ref() else {
            panic!("a held Enter left the question")
        };
        assert_eq!(manage.step, Step::Confirm);
        assert!(!manage.writing, "a held Enter answered the question");
        assert!(cx.global::<Devices>().hosts[0].unconfirmed);
        assert!(cx.global::<Devices>().pending.is_none());
    });
    // A fresh press answers it, and so does the button.
    cx.simulate_keystrokes("enter");
    view.read_with(cx, |view, _| {
        assert!(
            view.menu
                .rex_device
                .as_ref()
                .is_some_and(|manage| manage.writing),
            "a fresh Enter did not answer the question"
        );
    });
}

#[gpui::test]
fn a_pane_reconnect_shows_the_question_outside_the_picker(cx: &mut TestAppContext) {
    let (view, cx) = window(vec![pending("bench", "Lab")], cx);
    cx.update(|_, cx| lost(cx, "bench"));
    view.update_in(cx, |view, window, cx| {
        view.reconnect_rex(window, cx);
        // The question opens the page it is drawn on and takes the keys, so
        // the Connect is gated on something the person can see and answer.
        assert_eq!(view.menu.page, Some(Page::Devices));
        assert_eq!(
            view.menu.rex_device.as_ref().map(|manage| manage.step),
            Some(Step::Confirm)
        );
        assert!(cx.global::<Devices>().pending.is_none());
    });
    draw(cx);
    assert!(
        cx.debug_bounds("rex-device-confirm-note").is_some(),
        "the question was not drawn"
    );
    // Cancelling gives the keyboard back and dials nothing.
    cx.simulate_keystrokes("escape");
    cx.run_until_parked();
    view.read_with(cx, |view, cx| {
        assert!(view.menu.page.is_none(), "the page stayed open on a cancel");
        assert!(view.menu.rex_device.is_none());
        assert!(cx.global::<Devices>().hosts[0].unconfirmed);
        assert!(cx.global::<Devices>().pending.is_none());
    });
    // Asked again from the same stale pane, the question answers: the record
    // is cleared and the Connect starts.
    view.update_in(cx, |view, window, cx| view.reconnect_rex(window, cx));
    cx.simulate_keystrokes("enter");
    let saved = cx.read(answered);
    answer_write(&view, cx, saved);
    view.read_with(cx, |view, cx| {
        assert!(view.menu.rex_device.is_none());
        assert!(!cx.global::<Devices>().hosts[0].unconfirmed);
        assert!(cx.global::<Devices>().pending.is_some());
    });
}

/// A move that lands while the question stands makes its answer stale: the
/// catalog refuses it, the record keeps its question, and the ask renews on
/// the record as the catalog holds it now — the person answers the move they
/// can see, at the address it names now (#1469).
#[gpui::test]
fn an_answer_to_a_replaced_move_is_refused_and_the_ask_renews(cx: &mut TestAppContext) {
    let mut moved = pending("bench", "Lab");
    moved.decision = Some("first".into());
    let (view, cx) = picker(vec![moved], cx);
    connect(&view, cx);
    // The person answers what they were shown.
    cx.simulate_keystrokes("enter");
    view.read_with(cx, |view, _| {
        assert!(
            view.menu
                .rex_device
                .as_ref()
                .is_some_and(|manage| manage.writing),
            "the answer was not being written"
        );
    });
    // A supported CLI readdress needs no app: the record on disk holds a
    // newer move at another address. The catalog refuses the older answer.
    assert!(
        cx.update(|_, cx| cx
            .global_mut::<Devices>()
            .answer_catalog_write(Err(hosts::Error::Decision))),
        "the panel asked for no answer to refuse"
    );
    cx.run_until_parked();
    view.read_with(cx, |view, cx| {
        let Some(manage) = view.menu.rex_device.as_ref() else {
            panic!("the refusal closed the ask")
        };
        assert_eq!(manage.step, Step::Confirm);
        assert!(!manage.writing);
        assert_eq!(
            manage.error.as_deref(),
            Some(fl!("add-device-rex-confirm-stale").as_str())
        );
        // Nothing was cleared and nothing was dialled: the record the window
        // still holds keeps its question.
        assert!(cx.global::<Devices>().hosts[0].unconfirmed);
        assert!(cx.global::<Devices>().pending.is_none());
        assert!(Monitor::find(Some("bench"), cx).is_none());
    });
    // The ask reads the catalog again: the window learns the newest move, and
    // the question is redrawn on the record as it stands now.
    let mut renewed = pending("attic", "Lab");
    renewed.decision = Some("second".into());
    assert!(
        cx.update(|_, cx| cx
            .global_mut::<Devices>()
            .answer_catalog_write(Ok(vec![renewed]))),
        "the refused answer started no reread"
    );
    cx.run_until_parked();
    view.read_with(cx, |view, cx| {
        let Some(manage) = view.menu.rex_device.as_ref() else {
            panic!("the renewed ask closed the panel")
        };
        // The ask now names the record as the catalog holds it, and carries
        // the newest move's decision, so the next answer names the move the
        // person is looking at.
        assert_eq!(manage.target, "attic");
        assert_eq!(manage.label, "Lab");
        assert_eq!(manage.decision.as_deref(), Some("second"));
        assert!(cx.global::<Devices>().hosts[0].unconfirmed);
    });
    // Answering the renewed ask saves it and starts the Connect.
    cx.simulate_keystrokes("enter");
    view.read_with(cx, |view, _| {
        assert!(
            view.menu
                .rex_device
                .as_ref()
                .is_some_and(|manage| manage.writing),
            "the renewed answer was not being written"
        );
    });
    let saved = cx.update(|_, cx| {
        let mut hosts = cx.global::<Devices>().hosts.clone();
        hosts[0].unconfirmed = false;
        hosts
    });
    answer_write(&view, cx, saved);
    view.read_with(cx, |view, cx| {
        assert!(
            view.menu.rex_device.is_none(),
            "the ask outlived its answer"
        );
        assert!(!cx.global::<Devices>().hosts[0].unconfirmed);
        assert!(cx.global::<Devices>().pending.is_some());
    });
}

/// A write that starts while the reread runs makes the reread stale: its own
/// answer governs the panel and the list, and the read that lands later has
/// nothing to redraw (#1469).
#[gpui::test]
fn a_write_started_during_the_reread_answers_instead_of_it(cx: &mut TestAppContext) {
    let mut moved = pending("bench", "Lab");
    moved.decision = Some("first".into());
    let (view, cx) = picker(vec![moved], cx);
    connect(&view, cx);
    cx.simulate_keystrokes("enter");
    // The refusal starts the reread.
    assert!(
        cx.update(|_, cx| cx
            .global_mut::<Devices>()
            .answer_catalog_write(Err(hosts::Error::Decision))),
        "the panel asked for no answer to refuse"
    );
    cx.run_until_parked();
    // The person answers again while the reread is still out: the second
    // write is the newest ask the catalog has.
    cx.simulate_keystrokes("enter");
    view.read_with(cx, |view, _| {
        assert!(
            view.menu
                .rex_device
                .as_ref()
                .is_some_and(|manage| manage.writing),
            "the second answer was not being written"
        );
    });
    // The catalog accepts the second write: the record it answers with is
    // confirmed, the panel closes, and the Connect the person pressed runs.
    let mut saved = cx.update(|_, cx| {
        let mut hosts = cx.global::<Devices>().hosts.clone();
        hosts[0].unconfirmed = false;
        hosts
    });
    saved[0].decision = Some("second".into());
    assert!(cx.update(|_, cx| cx.global_mut::<Devices>().answer_catalog_write(Ok(saved))));
    cx.run_until_parked();
    view.read_with(cx, |view, cx| {
        assert!(
            view.menu.rex_device.is_none(),
            "the ask outlived its answer"
        );
        assert!(!cx.global::<Devices>().hosts[0].unconfirmed);
        assert!(cx.global::<Devices>().pending.is_some());
    });
    // The reread the refusal started lands last and finds a write newer than
    // itself: it has nothing to say, so the answer the write gave stands.
    let mut disk = cx.update(|_, cx| cx.global::<Devices>().hosts.clone());
    disk[0].target = "attic".into();
    disk[0].unconfirmed = true;
    assert!(cx.update(|_, cx| cx.global_mut::<Devices>().answer_catalog_write(Ok(disk))));
    cx.run_until_parked();
    view.read_with(cx, |view, cx| {
        assert!(view.menu.rex_device.is_none());
        assert!(!cx.global::<Devices>().hosts[0].unconfirmed);
        assert_eq!(cx.global::<Devices>().hosts[0].target, "bench");
        assert!(cx.global::<Devices>().pending.is_some());
    });
}

/// A reread that fails leaves the ask exactly as it was: the refusal that
/// started it is still on the panel, the record keeps its question, and the
/// next answer reads once more (#1469).
#[gpui::test]
fn a_failed_reread_leaves_the_ask_as_it_was(cx: &mut TestAppContext) {
    let mut moved = pending("bench", "Lab");
    moved.decision = Some("first".into());
    let (view, cx) = picker(vec![moved], cx);
    connect(&view, cx);
    cx.simulate_keystrokes("enter");
    assert!(cx.update(|_, cx| {
        cx.global_mut::<Devices>()
            .answer_catalog_write(Err(hosts::Error::Decision))
    }));
    cx.run_until_parked();
    // The reread cannot read the catalog: the ask keeps the identity it was
    // drawn with and the refusal's words stay on it.
    assert!(
        cx.update(|_, cx| cx.global_mut::<Devices>().answer_catalog_write(Err(
            hosts::Error::State(spaceport_state_file::Error::Io(std::io::Error::other(
                "catalog unreadable"
            )))
        ))),
        "the refusal started no reread"
    );
    cx.run_until_parked();
    view.read_with(cx, |view, cx| {
        let Some(manage) = view.menu.rex_device.as_ref() else {
            panic!("a failed reread closed the ask")
        };
        assert_eq!(manage.step, Step::Confirm);
        assert_eq!(manage.target, "bench");
        assert_eq!(manage.decision.as_deref(), Some("first"));
        assert_eq!(
            manage.error.as_deref(),
            Some(fl!("add-device-rex-confirm-stale").as_str())
        );
        assert!(cx.global::<Devices>().hosts[0].unconfirmed);
    });
    // The person answers the newest move after a reread that read it: the ask
    // renews, and the answer it then carries saves and connects.
    cx.simulate_keystrokes("enter");
    assert!(cx.update(|_, cx| {
        cx.global_mut::<Devices>()
            .answer_catalog_write(Err(hosts::Error::Decision))
    }));
    cx.run_until_parked();
    let mut renewed = pending("attic", "Lab");
    renewed.decision = Some("second".into());
    assert!(cx.update(|_, cx| {
        cx.global_mut::<Devices>()
            .answer_catalog_write(Ok(vec![renewed]))
    }));
    cx.run_until_parked();
    view.read_with(cx, |view, _cx| {
        let Some(manage) = view.menu.rex_device.as_ref() else {
            panic!("the renewed ask closed the panel")
        };
        assert_eq!(manage.target, "attic");
        assert_eq!(manage.decision.as_deref(), Some("second"));
        assert!(manage.error.is_none(), "the renewed ask kept the refusal");
    });
    cx.simulate_keystrokes("enter");
    let saved = cx.update(|_, cx| {
        let mut hosts = cx.global::<Devices>().hosts.clone();
        hosts[0].unconfirmed = false;
        hosts
    });
    answer_write(&view, cx, saved);
    view.read_with(cx, |view, cx| {
        assert!(view.menu.rex_device.is_none());
        assert!(!cx.global::<Devices>().hosts[0].unconfirmed);
        assert!(cx.global::<Devices>().pending.is_some());
    });
}

/// The device moved to another address while the question stood, so the
/// catalog refuses the answer as missing its target: the reread finds the
/// device at its new address by the identity the ask captured, and the ask
/// follows it there (#1469).
#[gpui::test]
fn a_missing_confirmation_target_renews_at_the_moved_address(cx: &mut TestAppContext) {
    let mut moved = pending("bench", "Lab");
    moved.decision = Some("first".into());
    let (view, cx) = picker(vec![moved], cx);
    connect(&view, cx);
    cx.simulate_keystrokes("enter");
    assert!(
        cx.update(|_, cx| cx
            .global_mut::<Devices>()
            .answer_catalog_write(Err(hosts::Error::Missing))),
        "the panel asked for no answer to refuse"
    );
    cx.run_until_parked();
    let mut renewed = pending("attic", "Lab Annex");
    renewed.decision = Some("second".into());
    assert!(
        cx.update(|_, cx| cx
            .global_mut::<Devices>()
            .answer_catalog_write(Ok(vec![renewed]))),
        "the refused answer started no reread"
    );
    cx.run_until_parked();
    view.read_with(cx, |view, cx| {
        let Some(manage) = view.menu.rex_device.as_ref() else {
            panic!("the moved device closed the ask")
        };
        assert_eq!(manage.step, Step::Confirm);
        assert_eq!(manage.target, "attic");
        assert_eq!(manage.label, "Lab Annex");
        assert_eq!(manage.decision.as_deref(), Some("second"));
        assert!(manage.error.is_none(), "the renewed ask kept the refusal");
        assert!(cx.global::<Devices>().hosts[0].unconfirmed);
        assert!(cx.global::<Devices>().pending.is_none());
    });
}

/// The catalog no longer holds the device at all: the ask stays where it was
/// and says the device is gone rather than redrawing it nowhere (#1469).
#[gpui::test]
fn a_removed_confirmation_target_says_the_device_is_gone(cx: &mut TestAppContext) {
    let mut moved = pending("bench", "Lab");
    moved.decision = Some("first".into());
    let (view, cx) = picker(vec![moved], cx);
    connect(&view, cx);
    cx.simulate_keystrokes("enter");
    assert!(cx.update(|_, cx| {
        cx.global_mut::<Devices>()
            .answer_catalog_write(Err(hosts::Error::Missing))
    }));
    cx.run_until_parked();
    assert!(
        cx.update(|_, cx| cx.global_mut::<Devices>().answer_catalog_write(Ok(vec![]))),
        "the refused answer started no reread"
    );
    cx.run_until_parked();
    view.read_with(cx, |view, cx| {
        let Some(manage) = view.menu.rex_device.as_ref() else {
            panic!("a removed device closed the ask")
        };
        assert_eq!(manage.step, Step::Confirm);
        assert_eq!(manage.target, "bench");
        assert_eq!(manage.decision.as_deref(), Some("first"));
        assert_eq!(
            manage.error.as_deref(),
            Some(fl!("add-device-rex-missing").as_str())
        );
        assert!(
            cx.global::<Devices>().hosts.is_empty(),
            "the list did not follow the catalog"
        );
        assert!(cx.global::<Devices>().pending.is_none());
    });
}

/// Two saved records can reach the same server and account: the catalog
/// cannot say which one the question meant, so the ask refuses to pick the
/// first of them and says so instead (#1469).
#[gpui::test]
fn two_saved_records_with_one_identity_do_not_redirect_the_ask(cx: &mut TestAppContext) {
    let mut moved = pending("bench", "Lab");
    moved.decision = Some("first".into());
    let (view, cx) = picker(vec![moved], cx);
    connect(&view, cx);
    cx.simulate_keystrokes("enter");
    assert!(cx.update(|_, cx| {
        cx.global_mut::<Devices>()
            .answer_catalog_write(Err(hosts::Error::Decision))
    }));
    cx.run_until_parked();
    let mut one = pending("attic", "Lab");
    one.decision = Some("second".into());
    let mut two = pending("garage", "Lab Annex");
    two.decision = Some("second".into());
    assert!(
        cx.update(|_, cx| cx
            .global_mut::<Devices>()
            .answer_catalog_write(Ok(vec![one, two]))),
        "the refused answer started no reread"
    );
    cx.run_until_parked();
    view.read_with(cx, |view, cx| {
        let Some(manage) = view.menu.rex_device.as_ref() else {
            panic!("the ambiguous reread closed the ask")
        };
        assert_eq!(manage.step, Step::Confirm);
        assert_eq!(manage.target, "bench");
        assert_eq!(manage.decision.as_deref(), Some("first"));
        assert_eq!(
            manage.error.as_deref(),
            Some(fl!("add-device-rex-confirm-ambiguous").as_str())
        );
        let targets: Vec<_> = cx
            .global::<Devices>()
            .hosts
            .iter()
            .map(|host| host.target.as_str())
            .collect();
        assert_eq!(targets, ["attic", "garage"]);
        assert!(cx.global::<Devices>().pending.is_none());
    });
}
