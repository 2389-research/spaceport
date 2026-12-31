// ABOUTME: Check a proposed Rex device opens in Add Device prefilled and records what the person does.
// ABOUTME: Prove a repeated proposal keeps one dialog, one window owns it, and a changed identity never enrolls it.
use super::super::propose::{Answer, approved, enrollable, expectation, matches};
use super::*;
use crate::menu::Page;
use crate::rex::restore::Resume;
use crate::sidebar::layout_tests::fixture_window;
use std::prelude::v1::test;

/// The identity every saved or proposed device in these tests holds. Nothing
/// here dials it: an SSH device's pin names its listener, and `Host::new`
/// checks only that form.
fn identity() -> Vec<u8> {
    identity_for("alex", "machine")
}

fn identity_for(account: &str, host_id: &str) -> Vec<u8> {
    serde_json::json!({
        "account": account, "api_revision": 31,
        "endpoint": "unix:///run/user/1000/rex/server.sock",
        "host_id": host_id, "instance_id": "fixture", "rex_version": "1.0.1",
        "principal": {"uid": 1000, "gid": 10, "kind": "peer", "transport": "unix"}
    })
    .to_string()
    .into_bytes()
}

fn proposed_host(target: &str, label: &str) -> Host {
    let Ok(host) = Host::new(target, label, &identity()) else {
        panic!("invalid fixture identity")
    };
    host
}

fn host_as(account: &str, host_id: &str, target: &str, label: &str) -> Host {
    let Ok(host) = Host::new(target, label, &identity_for(account, host_id)) else {
        panic!("invalid fixture identity")
    };
    host
}

fn cancelled(cx: &App, owner: WindowId, target: &str) -> bool {
    matches!(
        Devices::proposal_answer(cx, owner, target, Devices::proposal_round(cx)),
        Some(Answer::Cancelled)
    )
}

fn enrolled(cx: &App, owner: WindowId, target: &str) -> Option<Host> {
    match Devices::proposal_answer(cx, owner, target, Devices::proposal_round(cx)) {
        Some(Answer::Enrolled(host)) => Some(host),
        _ => None,
    }
}

fn landing(target: &str) -> Landing {
    Landing {
        keys: Keys::Person,
        moved_to: None,
        resumed: Resume::None,
        restore: None,
        shown: None,
        target: target.into(),
    }
}

/// A window with Rex on and an empty saved catalog, ready to show Add Device.
fn window(cx: &mut TestAppContext) -> (Entity<SpaceportWindow>, &mut VisualTestContext) {
    cx.update(|cx| {
        crate::bind_keys(cx);
        crate::rex_feature::install(true, cx);
        cx.set_global(Devices::default());
    });
    let (view, cx) = cx.add_window_view(fixture_window);
    cx.simulate_resize(size(px(900.), px(760.)));
    view.update_in(cx, |view, _, _| {
        view.endpoints[0].connection.target = spaceport_client::ConnectTarget::Local;
    });
    (view, cx)
}

#[gpui::test]
fn a_proposal_opens_the_add_device_form_prefilled_with_the_verified_destination(
    cx: &mut TestAppContext,
) {
    let (view, cx) = window(cx);
    let owner = view.read_with(cx, |view, _| view.window_id);
    view.update_in(cx, |view, window, cx| {
        assert!(view.propose_rex_device("lab", "Lab", "alex", "machine", window, cx));
        assert_eq!(view.menu.page, Some(Page::AddDevice));
        let Some(form) = &view.menu.device_setup else {
            panic!("the proposal opened no form")
        };
        assert_eq!(form.runtime, Runtime::Rex);
        assert!(matches!(form.step, Step::Form));
        assert!(form.error.is_none());
        assert_eq!(form.fields[0].read(cx).text(), "lab");
        assert_eq!(form.fields[1].read(cx).text(), "Lab");
        assert!(Devices::proposal_is_open(
            cx, owner, "lab", "Lab", "alex", "machine"
        ));
    });
}

#[gpui::test]
fn a_repeated_proposal_keeps_the_one_dialog_and_another_destination_cannot_replace_it(
    cx: &mut TestAppContext,
) {
    let (view, cx) = window(cx);
    view.update_in(cx, |view, window, cx| {
        assert!(view.propose_rex_device("lab", "Lab", "alex", "machine", window, cx));
        assert!(view.propose_rex_device("lab", "Lab", "alex", "machine", window, cx));
        assert_eq!(view.menu.page, Some(Page::AddDevice));
        // Another target, label or expected identity is a different question
        // and cannot replace the open one.
        assert!(!view.propose_rex_device("office", "Office", "alex", "machine", window, cx));
        assert!(!view.propose_rex_device("lab", "Other", "alex", "machine", window, cx));
        assert!(!view.propose_rex_device("lab", "Lab", "pat", "machine", window, cx));
        assert!(!view.propose_rex_device("lab", "Lab", "alex", "other", window, cx));
        let Some(form) = &view.menu.device_setup else {
            panic!("the proposal lost its form")
        };
        assert_eq!(form.fields[0].read(cx).text(), "lab");
        assert_eq!(form.fields[1].read(cx).text(), "Lab");
    });
}

#[gpui::test]
fn closing_the_form_cancels_the_proposal_and_keeps_the_catalog(cx: &mut TestAppContext) {
    let (view, cx) = window(cx);
    let owner = view.read_with(cx, |view, _| view.window_id);
    view.update_in(cx, |view, window, cx| {
        assert!(view.propose_rex_device("lab", "Lab", "alex", "machine", window, cx));
        view.dismiss_menu(window, cx);
        assert_eq!(view.menu.page, None);
        assert!(cancelled(cx, owner, "lab"));
        assert!(Devices::saved(cx).is_empty());
    });
}

#[gpui::test]
fn opening_another_menu_page_cancels_the_proposal(cx: &mut TestAppContext) {
    let (view, cx) = window(cx);
    let owner = view.read_with(cx, |view, _| view.window_id);
    view.update_in(cx, |view, window, cx| {
        assert!(view.propose_rex_device("lab", "Lab", "alex", "machine", window, cx));
        assert!(view.open_menu(window, cx));
        assert_eq!(view.menu.page, Some(Page::Menu));
        assert!(cancelled(cx, owner, "lab"));
        assert_eq!(expectation(cx, owner, "lab"), None);
    });
}

#[gpui::test]
fn a_refused_submit_leaves_the_form_open_and_the_proposal_unanswered(cx: &mut TestAppContext) {
    let (view, cx) = window(cx);
    let owner = view.read_with(cx, |view, _| view.window_id);
    view.update_in(cx, |view, window, cx| {
        assert!(view.propose_rex_device("lab", "Lab", "alex", "machine", window, cx));
        let Some(form) = &view.menu.device_setup else {
            panic!("the proposal opened no form")
        };
        form.fields[0].update(cx, |input, cx| input.set_text_at("-V", 2, cx));
        view.submit_rex_device(window, cx);
        let Some(form) = &view.menu.device_setup else {
            panic!("a refused submit closed the form")
        };
        assert!(matches!(form.step, Step::Form));
        assert!(form.error.is_some());
        assert!(Devices::proposal_answer(cx, owner, "lab", Devices::proposal_round(cx)).is_none());
        assert_eq!(view.menu.page, Some(Page::AddDevice));
        assert!(Devices::saved(cx).is_empty());
    });
}

#[gpui::test]
fn accepting_the_form_enrolls_the_proposal_into_one_saved_record(cx: &mut TestAppContext) {
    let (view, cx) = window(cx);
    let host = proposed_host("lab", "Lab");
    let owner = view.read_with(cx, |view, _| view.window_id);
    view.update_in(cx, |view, window, cx| {
        assert!(view.propose_rex_device("lab", "Lab", "alex", "machine", window, cx));
        view.submit_rex_device(window, cx);
        let Some(form) = &view.menu.device_setup else {
            panic!("the form closed before the connect started")
        };
        assert!(matches!(form.step, Step::RexConnecting(_)));
        assert!(cx.global::<Devices>().pending.is_some());
        assert!(Devices::proposal_answer(cx, owner, "lab", Devices::proposal_round(cx)).is_none());
        // The Add Device path saved the verified device before the connect
        // landed, and the landing remembers it and answers the proposal.
        cx.global_mut::<Devices>().remember(host.clone());
        view.finish_rex_reconnect(landing("lab"), true, false, window, cx);
        assert_eq!(view.menu.page, None);
        assert_eq!(
            enrolled(cx, owner, "lab").as_ref(),
            Some(&host),
            "the accepted proposal was not enrolled"
        );
        assert_eq!(Devices::saved(cx), std::slice::from_ref(&host));
    });
}

#[gpui::test]
fn an_accepted_proposal_saves_only_the_identity_it_verified(cx: &mut TestAppContext) {
    let (view, cx) = window(cx);
    let same = proposed_host("lab", "Lab");
    let other_host = host_as("alex", "other", "lab", "Lab");
    let other_account = host_as("pat", "machine", "lab", "Lab");
    let owner = view.read_with(cx, |view, _| view.window_id);
    view.update_in(cx, |view, window, cx| {
        assert!(view.propose_rex_device("lab", "Lab", "alex", "machine", window, cx));
        assert_eq!(
            expectation(cx, owner, "lab"),
            Some(("alex".into(), "machine".into()))
        );
        assert_eq!(expectation(cx, owner, "office"), None);
        assert!(matches(&Some(("alex".into(), "machine".into())), &same));
        assert!(!matches(
            &Some(("alex".into(), "machine".into())),
            &other_host
        ));
        assert!(!matches(
            &Some(("alex".into(), "machine".into())),
            &other_account
        ));
        // A device the person typed themselves carries no proposal identity.
        assert!(matches(&None, &other_host));
        // Closing the form ends the expectation with the proposal.
        view.dismiss_menu(window, cx);
        assert_eq!(expectation(cx, owner, "lab"), None);
        assert!(cancelled(cx, owner, "lab"));
    });
}

#[test]
fn a_changed_identity_is_refused_before_a_verified_add_is_saved() {
    let expected = Some(("alex".into(), "machine".into()));
    let same = proposed_host("lab", "Lab");
    let other_host = host_as("alex", "other", "lab", "Lab");
    let other_account = host_as("pat", "machine", "lab", "Lab");
    assert!(matches(&expected, &same));
    assert!(enrollable(&expected, &same).is_ok());
    for other in [&other_host, &other_account] {
        assert!(!matches(&expected, other));
        let Err(refusal) = enrollable(&expected, other) else {
            panic!("a changed identity was enrollable")
        };
        assert_eq!(refusal.message, fl!("add-device-rex-proposal-changed"));
    }
    // A device the person typed themselves has no proposal to refuse.
    assert!(matches(&None, &other_host));
    assert!(enrollable(&None, &other_host).is_ok());
}

#[gpui::test]
fn editing_the_label_keeps_the_proposal_identity_expected(cx: &mut TestAppContext) {
    let (view, cx) = window(cx);
    let renamed = proposed_host("lab", "Bench");
    let owner = view.read_with(cx, |view, _| view.window_id);
    view.update_in(cx, |view, window, cx| {
        assert!(view.propose_rex_device("lab", "Lab", "alex", "machine", window, cx));
        let Some(form) = &view.menu.device_setup else {
            panic!("the proposal opened no form")
        };
        form.fields[1].update(cx, |input, cx| input.set_text_at("Bench", 5, cx));
        // The label is the person's to choose; the destination and identity
        // stay the proposal's.
        assert_eq!(
            expectation(cx, owner, "lab"),
            Some(("alex".into(), "machine".into()))
        );
        assert!(enrollable(&expectation(cx, owner, "lab"), &renamed).is_ok());
        assert!(
            enrollable(
                &expectation(cx, owner, "lab"),
                &host_as("alex", "other", "lab", "Bench")
            )
            .is_err()
        );
        view.submit_rex_device(window, cx);
        cx.global_mut::<Devices>().remember(renamed.clone());
        view.finish_rex_reconnect(landing("lab"), true, false, window, cx);
        // The saved record's own label is what the answer carries.
        assert_eq!(enrolled(cx, owner, "lab").as_ref(), Some(&renamed));
        assert_eq!(Devices::saved(cx), std::slice::from_ref(&renamed));
    });
}

#[gpui::test]
fn a_switched_identity_at_acceptance_is_not_enrolled(cx: &mut TestAppContext) {
    let (view, cx) = window(cx);
    let other = host_as("alex", "other", "lab", "Lab");
    let owner = view.read_with(cx, |view, _| view.window_id);
    view.update_in(cx, |view, window, cx| {
        assert!(view.propose_rex_device("lab", "Lab", "alex", "machine", window, cx));
        view.submit_rex_device(window, cx);
        // The add's own enrollable check refuses a changed server before it
        // saves one; the settlement never records it as enrolled either.
        cx.global_mut::<Devices>().remember(other.clone());
        view.finish_rex_reconnect(landing("lab"), true, false, window, cx);
        assert_eq!(view.menu.page, None);
        assert!(cancelled(cx, owner, "lab"));
        assert_eq!(enrolled(cx, owner, "lab"), None);
    });
}

#[gpui::test]
fn a_proposal_belongs_to_the_window_that_asked_for_it(cx: &mut TestAppContext) {
    cx.update(|cx| {
        crate::bind_keys(cx);
        crate::rex_feature::install(true, cx);
        cx.set_global(Devices::default());
    });
    let (owner, cx) = cx.add_window_view(fixture_window);
    cx.simulate_resize(size(px(900.), px(760.)));
    let owner_window = owner.read_with(cx, |view, _| view.window_id);
    owner.update_in(cx, |view, _, _| {
        view.endpoints[0].connection.target = spaceport_client::ConnectTarget::Local;
    });
    let (asker, cx) = cx.add_window_view(fixture_window);
    cx.simulate_resize(size(px(900.), px(760.)));
    asker.update_in(cx, |view, _, _| {
        view.endpoints[0].connection.target = spaceport_client::ConnectTarget::Local;
    });
    owner.update_in(cx, |view, window, cx| {
        assert!(view.propose_rex_device("lab", "Lab", "alex", "machine", window, cx));
        assert_eq!(view.menu.page, Some(Page::AddDevice));
    });
    // The other window cannot replace the question this one holds.
    asker.update_in(cx, |view, window, cx| {
        assert!(!view.propose_rex_device("lab", "Lab", "alex", "machine", window, cx));
        assert_eq!(view.menu.page, None);
    });
    owner.read_with(cx, |view, cx| {
        assert_eq!(view.menu.page, Some(Page::AddDevice));
        assert!(Devices::proposal_is_open(
            cx,
            owner_window,
            "lab",
            "Lab",
            "alex",
            "machine"
        ));
    });
    // Closing the owner's form cancels its proposal, and the other window can
    // ask; then the first cannot replace the second's.
    owner.update_in(cx, |view, window, cx| view.dismiss_menu(window, cx));
    asker.update_in(cx, |view, window, cx| {
        assert!(cancelled(cx, owner_window, "lab"));
        assert!(view.propose_rex_device("lab", "Lab", "alex", "machine", window, cx));
        assert_eq!(view.menu.page, Some(Page::AddDevice));
    });
    owner.update_in(cx, |view, window, cx| {
        assert!(!view.propose_rex_device("lab", "Lab", "alex", "machine", window, cx));
        assert_eq!(view.menu.page, None);
    });
    asker.read_with(cx, |view, _| {
        assert_eq!(view.menu.page, Some(Page::AddDevice));
    });
}

/// A proposed add is saved only while the identity that answered is the one
/// the proposal verified and the request that asked for it is still live.
#[test]
fn a_proposed_add_is_saved_only_while_the_identity_and_the_request_hold() {
    let host = host_as("alex", "machine", "alex@lab", "Lab");
    let expected = Some(("alex".to_string(), "machine".to_string()));
    let live = Arc::new(());
    let approved_now = approved(&Arc::downgrade(&live), &expected, &host);
    assert!(approved_now.is_ok());
    // The handle it returns is what keeps the request live while the save runs.
    assert_eq!(Arc::strong_count(&live), 2);
    drop(approved_now);
    assert_eq!(Arc::strong_count(&live), 1);
    // Another server answering than the proposal verified is refused first,
    // even when the request itself has already ended.
    let other = host_as("sam", "machine", "alex@lab", "Lab");
    let changed = approved(&Arc::downgrade(&live), &expected, &other);
    assert!(changed.is_err_and(|refusal| refusal.failure == Failure::ChangedIdentity));
    let ended = Arc::new(());
    let ticket = Arc::downgrade(&ended);
    drop(ended);
    let late_other = approved(&ticket, &expected, &other);
    assert!(late_other.is_err_and(|refusal| refusal.failure == Failure::ChangedIdentity));
    // A matching server for a request the person already cancelled saves nothing.
    let cancelled = approved(&ticket, &expected, &host);
    assert!(cancelled.is_err_and(|refusal| refusal.failure == Failure::Unreachable));
}

#[gpui::test]
fn a_proposal_does_not_replace_a_form_waiting_for_a_core_add(cx: &mut TestAppContext) {
    let (view, cx) = window(cx);
    view.update_in(cx, |view, window, cx| {
        let gate = {
            crate::menu::devices::add_device::core::Gate::install(cx);
            cx.global::<crate::menu::devices::add_device::core::Gate>()
                .clone()
        };
        let request = crate::menu::devices::add_device::core::Request::new("core@host", "", "")
            .unwrap_or_else(|| panic!("fixture request"));
        assert!(gate.begin(request).is_ok());
        assert!(!view.propose_rex_device("lab", "Lab", "alex", "machine", window, cx));
        assert_eq!(view.menu.page, None);
    });
}

#[gpui::test]
fn a_request_bound_to_an_earlier_round_reads_no_answer_from_a_newer_proposal(
    cx: &mut TestAppContext,
) {
    let (view, cx) = window(cx);
    let owner = view.read_with(cx, |view, _| view.window_id);
    view.update_in(cx, |view, window, cx| {
        assert!(view.propose_rex_device("lab", "Lab", "alex", "machine", window, cx));
        let first = Devices::proposal_round(cx);
        // The person closes it unanswered, and another request for the same
        // target under another label takes the next round.
        view.dismiss_menu(window, cx);
        assert!(matches!(
            Devices::proposal_answer(cx, owner, "lab", first),
            Some(Answer::Cancelled)
        ));
        assert!(view.propose_rex_device("lab", "Work", "alex", "machine", window, cx));
        let second = Devices::proposal_round(cx);
        assert!(second > first);
        // A request bound to the earlier round reads nothing from the newer
        // question: it was not its answer.
        assert!(Devices::proposal_answer(cx, owner, "lab", first).is_none());
        assert!(Devices::proposal_answer(cx, owner, "lab", second).is_none());
        assert!(!Devices::proposal_held(cx, owner, "lab", first));
        assert!(Devices::proposal_held(cx, owner, "lab", second));
    });
}
