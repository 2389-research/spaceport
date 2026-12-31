// ABOUTME: Check a caller's connect or detach keeps the person in charge of the device.
// ABOUTME: A detach blocks automatic return in this run, and only a person's own Connect clears it.
use super::*;
use crate::menu::devices::add_device::rex::settle::{refusal, reopens, settle_outcome};
use crate::rex::restore::tests::host;
use crate::sidebar::layout_tests::fixture_window;

/// One window with Rex on and a saved device the app may open by itself.
fn window(cx: &mut TestAppContext) -> (Entity<SpaceportWindow>, &mut VisualTestContext) {
    cx.update(|cx| {
        crate::bind_keys(cx);
        crate::rex_feature::install(true, cx);
        cx.set_global(Devices::with_hosts(vec![host("lab", true)]));
    });
    let (view, cx) = cx.add_window_view(fixture_window);
    view.update_in(cx, |view, _, _| {
        view.endpoints[0].connection.target = spaceport_client::ConnectTarget::Local;
    });
    (view, cx)
}

fn landing(keys: Keys) -> Landing {
    Landing {
        keys,
        moved_to: None,
        resumed: Resume::None,
        restore: None,
        shown: None,
        target: "lab".into(),
    }
}

#[gpui::test]
fn a_caller_connect_uses_the_persons_funnel_without_taking_the_keys(cx: &mut TestAppContext) {
    let (view, cx) = window(cx);
    view.update_in(cx, |view, window, cx| {
        let focus = window.focused(cx);
        assert!(view.link_rex_connect("lab", window, cx));
        assert!(cx.global::<Devices>().pending.is_some());
        // Nothing was opened or selected: the attempt is the only thing that
        // happened, and the keyboard stayed where the person left it.
        assert!(Monitor::find(Some("lab"), cx).is_none());
        assert_eq!(window.focused(cx), focus);
    });
}

#[gpui::test]
fn a_detach_marks_the_veto_keeps_the_record_and_stops_automatic_return(cx: &mut TestAppContext) {
    let (view, cx) = window(cx);
    view.update_in(cx, |view, window, cx| {
        view.link_rex_detach("lab", cx);
        assert!(Devices::detached(cx, "lab"));
        // The saved record, its automatic preference and its enable flag are
        // left exactly as they were.
        let saved = Devices::saved(cx);
        assert_eq!(saved.len(), 1);
        assert!(saved[0].automatic && saved[0].enabled);
        // Automatic return leaves the device closed for the rest of this run.
        assert!(!view.recover_rex("lab", window, cx));
        assert!(cx.global::<Devices>().pending.is_none());
    });
}

#[gpui::test]
fn only_a_persons_connect_clears_the_veto(cx: &mut TestAppContext) {
    let (view, cx) = window(cx);
    view.update_in(cx, |view, window, cx| {
        view.link_rex_detach("lab", cx);
        assert!(Devices::detached(cx, "lab"));
        // An attempt the app made by itself leaves the veto in place.
        view.finish_rex_reconnect(landing(Keys::Nobody), false, false, window, cx);
        assert!(Devices::detached(cx, "lab"));
        // The person's own Connect is the answer that lets automation return.
        view.finish_rex_reconnect(landing(Keys::Person), false, false, window, cx);
        assert!(!Devices::detached(cx, "lab"));
    });
}

#[gpui::test]
fn a_connect_that_ends_fills_the_slot_the_parked_request_reads(cx: &mut TestAppContext) {
    let (view, cx) = window(cx);
    view.update_in(cx, |view, window, cx| {
        let slot = Devices::open_link(cx);
        let ticket = view.begin_rex(false, window, cx);
        let refusal = Refusal::new(Failure::ChangedIdentity, "the server changed".into());
        let settled = settle_outcome(cx, &ticket, Err(refusal), true, false);
        assert!(settled.is_some());
        assert_eq!(
            slot.lock().ok().and_then(|slot| slot.clone()),
            Some(RexLinkAnswer::Failed {
                failure: Failure::ChangedIdentity,
                message: "the server changed".into(),
            })
        );
    });
}

/// A person's own Connect that began after the detach reopens the device,
/// while an attempt that began before it or was the app's own leaves it
/// closed; a record that moved or was forgotten authorizes nothing either way.
#[test]
fn only_a_persons_connect_after_the_detach_reopens_the_device() {
    let saved = host("lab", true);
    let mut devices = Devices::with_hosts(vec![saved.clone()]);
    devices.detached.insert("lab".into());
    // The person's own Connect, asked for after the detach: the answer opens
    // the device and clears the veto in finish_rex_reconnect.
    assert!(refusal(&devices, &saved, true, true).is_none());
    // An attempt the app made by itself leaves the device closed.
    let ended = refusal(&devices, &saved, true, false);
    assert!(
        ended
            .as_ref()
            .is_some_and(|refusal| refusal.message.contains("detached"))
    );
    // A record the catalog no longer holds is refused for a person too.
    let moved = Devices::with_hosts(Vec::new());
    let changed = refusal(&moved, &saved, true, true);
    assert!(changed.is_some_and(|refusal| refusal.failure == Failure::ChangedIdentity));
    // A new device has no saved record to check.
    assert!(refusal(&moved, &saved, false, false).is_none());
    // Only a person's Connect that begins after the detach is that answer: one
    // that began before it, and the app's own attempt, are not.
    assert!(reopens(&devices, Keys::Person, "lab"));
    assert!(!reopens(&devices, Keys::Nobody, "lab"));
    assert!(!reopens(&devices, Keys::Startup, "lab"));
    let attached = Devices::with_hosts(vec![saved]);
    assert!(!reopens(&attached, Keys::Person, "lab"));
}

#[gpui::test]
fn a_caller_connect_refused_while_an_attempt_runs_leaves_the_panel_alone(cx: &mut TestAppContext) {
    let (view, cx) = window(cx);
    view.update_in(cx, |view, window, cx| {
        // A person's own reconnect holds the app's one attempt.
        assert!(view.join_rex(
            "lab".into(),
            "Lab".into(),
            Some(host("lab", true)),
            Keys::Person,
            window,
            cx,
        ));
        assert!(cx.global::<Devices>().pending.is_some());
        assert_eq!(cx.global::<Devices>().error, None);
        // A caller's connect is refused without touching that attempt and
        // without writing its busy words into the panel.
        assert!(!view.link_rex_connect("lab", window, cx));
        assert!(cx.global::<Devices>().pending.is_some());
        assert_eq!(cx.global::<Devices>().error, None);
    });
}

#[gpui::test]
fn a_caller_connect_does_not_open_over_an_open_page(cx: &mut TestAppContext) {
    let (view, cx) = window(cx);
    view.update_in(cx, |view, window, cx| {
        assert!(view.open_menu(window, cx));
        assert_eq!(view.menu.page, Some(crate::menu::Page::Menu));
        assert!(!view.link_rex_connect("lab", window, cx));
        assert!(cx.global::<Devices>().pending.is_none());
        assert_eq!(cx.global::<Devices>().error, None);
    });
}
