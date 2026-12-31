// ABOUTME: Check a proposed Rex device verifies, asks the person in Add Device and reports the answer.
// ABOUTME: Never dials an SSH alias or settles a saved catalog off this test's own fixtures.
use super::*;
use crate::control::protocol::rex::{ProposeOutcome, ProposeReport};
use crate::control::protocol::{Call, RexOp};
use crate::control::server::rex::{
    catalog_answer, check_outcome, check_with, waiting_standing, waiting_verifying,
};
use crate::menu::Page;
use crate::menu::devices::{RexDevices, RexKeys, RexLanding, RexProposalAnswer, RexProposalCheck};
use crate::rex::hosts::{self, Host};
use crate::rex::restore::Resume;
use crate::sidebar::layout_tests::fixture_window;
use gpui::{Entity, VisualTestContext, px, size};
use serde_json::json;
use std::sync::{Arc, Mutex};
use std::thread::JoinHandle;

/// The identity every saved or proposed device in these tests holds. Nothing
/// here dials it: an SSH device's pin names its listener, and `Host::new`
/// checks only that form.
fn identity() -> Vec<u8> {
    json!({
        "account":"alex","api_revision":31,"endpoint":"unix:///run/user/1000/rex/server.sock",
        "host_id":"machine","instance_id":"fixture","rex_version":"1.0.1",
        "principal":{"uid":1000,"gid":10,"kind":"peer","transport":"unix"}
    })
    .to_string()
    .into_bytes()
}

fn saved(target: &str, label: &str) -> Host {
    saved_as(target, label)
}

/// One saved device under any label, with the identity every fixture holds.
fn saved_as(target: &str, label: &str) -> Host {
    let Ok(host) = Host::new(target, label, &identity()) else {
        panic!("invalid fixture identity")
    };
    host
}

fn proposal_op(alias: &str, label: &str, host_id: &str, account: &str) -> RexOp {
    RexOp::ProposeDevice {
        alias: alias.into(),
        label: label.into(),
        expected_host_id: host_id.into(),
        expected_account: account.into(),
    }
}

type Answer = JoinHandle<Result<Response, crate::control::Error>>;

/// The app from the socket's side: one address to call, one server to answer.
struct App {
    /// Held for the address's own life: it is a private directory.
    address: socket::test_support::Address,
    server: socket::Server,
    state: State,
}

impl App {
    fn new() -> Self {
        let address = socket::test_address();
        Self {
            server: socket::Server::bind(&address.path).unwrap(),
            address,
            state: State::default(),
        }
    }

    /// Starts one request for a window, or the frontmost one, and serves it
    /// without waiting for its answer, so the test can answer the background
    /// check and drive the parked watch.
    fn start_in(
        &mut self,
        op: RexOp,
        window: Option<u64>,
        cx: &mut gpui::TestAppContext,
    ) -> Answer {
        let path = self.address.path.clone();
        let request = Request::Rex(Call {
            caller: Caller {
                window,
                ..Caller::default()
            },
            op,
        });
        let caller = std::thread::spawn(move || socket::call(&path, &request));
        let incoming = self.server.next().unwrap();
        let state = &mut self.state;
        cx.update(|cx| serve(incoming, state, cx));
        caller
    }

    fn start(&mut self, op: RexOp, cx: &mut gpui::TestAppContext) -> Answer {
        self.start_in(op, None, cx)
    }

    /// Checks the parked requests, as the serving loop's tick does.
    fn tick(&mut self, cx: &mut gpui::TestAppContext) {
        let state = &mut self.state;
        cx.update(|cx| state.watches.serve(cx));
    }
}

/// The saved records this test's app holds.
fn saved_in(cx: &mut gpui::TestAppContext) -> Vec<Host> {
    cx.update(|cx| RexDevices::saved(cx).to_vec())
}

fn report(caller: Answer) -> ProposeReport {
    let response = caller
        .join()
        .unwrap_or_else(|_| panic!("the caller panicked"))
        .unwrap_or_else(|error| panic!("{error}"));
    match response {
        Response::Rex { reply } => {
            serde_json::from_value(reply).unwrap_or_else(|error| panic!("{error}"))
        }
        other => panic!("unexpected answer {other:?}"),
    }
}

fn refused(caller: Answer) -> (ErrorCode, String) {
    let response = caller
        .join()
        .unwrap_or_else(|_| panic!("the caller panicked"))
        .unwrap_or_else(|error| panic!("{error}"));
    match response {
        Response::Error { code, message } => (code, message),
        other => panic!("unexpected answer {other:?}"),
    }
}

/// A window with Rex on and the saved catalog this test names.
fn harness(
    cx: &mut gpui::TestAppContext,
    hosts: Vec<Host>,
) -> (App, Entity<SpaceportWindow>, &mut VisualTestContext) {
    cx.update(|cx| {
        crate::bind_keys(cx);
        crate::rex_feature::install(true, cx);
        cx.set_global(RexDevices::with_hosts(hosts));
    });
    let (view, cx) = cx.add_window_view(fixture_window);
    cx.simulate_resize(size(px(900.), px(760.)));
    view.update_in(cx, |view, _, _| {
        view.endpoints[0].connection.target = spaceport_client::ConnectTarget::Local;
    });
    (App::new(), view, cx)
}

fn answer_proposal(cx: &mut gpui::TestAppContext, checked: RexProposalCheck) {
    let sent = cx.update(|cx| cx.global_mut::<RexDevices>().answer_propose(checked));
    assert!(sent, "the request started no proposal check");
    cx.run_until_parked();
}

#[gpui::test]
fn rex_off_refuses_a_proposal(cx: &mut gpui::TestAppContext) {
    let mut app = App::new();
    let caller = app.start(proposal_op("alex@lab", "Lab", "machine", "alex"), cx);
    let (code, _) = refused(caller);
    assert_eq!(code, ErrorCode::Unsupported);
    assert!(app.state.watches.0.is_empty());
}

#[test]
fn the_catalog_settles_an_already_verified_device_or_a_conflict_before_dialling() {
    let host = saved("lab", "Lab");
    assert!(matches!(
        catalog_answer(std::slice::from_ref(&host), "lab", "Lab", "machine", "alex"),
        Some(RexProposalCheck::AlreadyVerified(_))
    ));
    // Another label for the same target, another identity under this label
    // and another target under this label all conflict.
    for (target, label, host_id, account) in [
        ("lab", "Bench", "machine", "alex"),
        ("lab", "Lab", "other", "alex"),
        ("lab", "Lab", "machine", "pat"),
    ] {
        assert!(
            matches!(
                catalog_answer(std::slice::from_ref(&host), target, label, host_id, account),
                Some(RexProposalCheck::Conflict(_))
            ),
            "{target}/{label}/{host_id}/{account}"
        );
    }
    // A different target that wants a saved label conflicts too.
    let mut other = saved("office", "Office");
    other.label = "Lab".into();
    assert!(matches!(
        catalog_answer(&[host.clone(), other], "studio", "Lab", "machine", "alex"),
        Some(RexProposalCheck::Conflict(_))
    ));
    // A fresh target with a fresh label is left for verification.
    assert!(catalog_answer(&[host], "studio", "Studio", "machine", "alex").is_none());
}

#[test]
fn a_failed_verification_maps_to_conflict_or_unavailable_in_one_place() {
    for error in [
        hosts::Error::Conflict,
        hosts::Error::Identity,
        hosts::Error::Invalid,
        hosts::Error::Limit,
        hosts::Error::Missing,
    ] {
        assert_eq!(check_outcome(&error), ProposeOutcome::Conflict, "{error:?}");
    }
    for error in [
        hosts::Error::Probe(spaceport_rex_client::Error::Identity),
        hosts::Error::Io(std::io::Error::other("closed")),
        hosts::Error::UnsafePath,
    ] {
        assert_eq!(
            check_outcome(&error),
            ProposeOutcome::Unavailable,
            "{error:?}"
        );
    }
}

#[gpui::test]
fn a_saved_device_with_the_expected_identity_is_already_verified_and_stays_off(
    cx: &mut gpui::TestAppContext,
) {
    let mut disabled = saved("lab", "Lab");
    disabled.enabled = false;
    disabled.automatic = true;
    let (mut app, view, cx) = harness(cx, vec![disabled.clone()]);
    let caller = app.start(proposal_op("lab", "Lab", "machine", "alex"), &mut cx.cx);
    answer_proposal(
        &mut cx.cx,
        RexProposalCheck::AlreadyVerified(disabled.clone()),
    );
    app.tick(&mut cx.cx);
    let answered = report(caller);
    assert_eq!(answered.outcome, ProposeOutcome::AlreadyVerified);
    assert_eq!(answered.label.as_deref(), Some("Lab"));
    assert_eq!(answered.target.as_deref(), Some("lab"));
    assert_eq!(answered.host_id.as_deref(), Some("machine"));
    assert_eq!(answered.account.as_deref(), Some("alex"));
    assert_eq!(answered.message, None);
    // Nothing was opened or changed: the disabled device stays disabled and
    // its automatic preference stays paused off it.
    assert_eq!(saved_in(&mut cx.cx), vec![disabled]);
    let owner = view.read_with(cx, |view, _| view.window_id);
    assert!(
        cx.update(|_, cx| !RexDevices::proposal_is_open(
            cx, owner, "lab", "Lab", "alex", "machine"
        ))
    );
    view.read_with(cx, |view, _| {
        assert_eq!(view.menu.page, None);
    });
    cx.update(|_, cx| assert!(crate::rex::Monitor::find(Some("lab"), cx).is_none()));
}

#[gpui::test]
fn a_conflict_or_unavailable_verification_is_reported_without_opening_the_form(
    cx: &mut gpui::TestAppContext,
) {
    let (mut app, view, cx) = harness(cx, Vec::new());
    for (checked, expected) in [
        (
            RexProposalCheck::Conflict("That target is already saved as a different device".into()),
            ProposeOutcome::Conflict,
        ),
        (
            RexProposalCheck::Unavailable("Could not verify the Rex identity".into()),
            ProposeOutcome::Unavailable,
        ),
    ] {
        let caller = app.start(
            proposal_op("alex@lab", "Lab", "machine", "alex"),
            &mut cx.cx,
        );
        answer_proposal(&mut cx.cx, checked);
        app.tick(&mut cx.cx);
        let answered = report(caller);
        assert_eq!(answered.outcome, expected);
        assert_eq!(answered.label.as_deref(), Some("Lab"));
        assert_eq!(answered.target.as_deref(), Some("alex@lab"));
        assert!(answered.host_id.is_none() && answered.account.is_none());
        assert!(answered.message.is_some());
        view.read_with(cx, |view, _| {
            assert_eq!(view.menu.page, None);
        });
        assert!(saved_in(&mut cx.cx).is_empty());
    }
}

#[gpui::test]
fn a_verified_proposal_opens_the_add_device_form_and_a_repeat_joins_the_same_question(
    cx: &mut gpui::TestAppContext,
) {
    let (mut app, view, cx) = harness(cx, Vec::new());
    let host = saved("alex@lab", "Lab");
    let owner = view.read_with(cx, |view, _| view.window_id);
    let first = app.start(
        proposal_op("alex@lab", "Lab", "machine", "alex"),
        &mut cx.cx,
    );
    answer_proposal(&mut cx.cx, RexProposalCheck::Verified(host.clone()));
    app.tick(&mut cx.cx);
    // The person is being asked in the window's own Add Device form, for the
    // verified destination and identity.
    view.read_with(cx, |view, cx| {
        assert_eq!(view.menu.page, Some(Page::AddDevice));
        assert!(RexDevices::proposal_is_open(
            cx, owner, "alex@lab", "Lab", "alex", "machine"
        ));
    });
    assert_eq!(app.state.watches.0.len(), 1);

    // Repeating the same request focuses the same dialog and parks the same
    // way: no second check and no second dialog.
    let repeat = app.start(
        proposal_op("alex@lab", "Lab", "machine", "alex"),
        &mut cx.cx,
    );
    assert_eq!(app.state.watches.0.len(), 2);
    assert!(!cx.cx.update(|cx| {
        cx.global_mut::<RexDevices>()
            .answer_propose(RexProposalCheck::Verified(host))
    }));
    // Closing the dialog cancels it for both requests and leaves the catalog
    // untouched.
    view.update_in(cx, |view, window, cx| view.dismiss_menu(window, cx));
    app.tick(&mut cx.cx);
    for caller in [first, repeat] {
        let answered = report(caller);
        assert_eq!(answered.outcome, ProposeOutcome::Cancelled);
        assert_eq!(answered.label.as_deref(), Some("Lab"));
        assert_eq!(answered.target.as_deref(), Some("alex@lab"));
        assert_eq!(answered.host_id.as_deref(), Some("machine"));
        assert_eq!(answered.account.as_deref(), Some("alex"));
    }
    assert!(app.state.watches.0.is_empty());
    view.read_with(cx, |view, _| {
        assert_eq!(view.menu.page, None);
    });
    assert!(saved_in(&mut cx.cx).is_empty());
}

#[gpui::test]
fn accepting_the_form_reports_enrolled_once_the_add_finishes(cx: &mut gpui::TestAppContext) {
    let host = saved("alex@lab", "Lab");
    let (mut app, view, cx) = harness(cx, vec![host.clone()]);
    let owner = view.read_with(cx, |view, _| view.window_id);
    let caller = app.start(
        proposal_op("alex@lab", "Lab", "machine", "alex"),
        &mut cx.cx,
    );
    answer_proposal(&mut cx.cx, RexProposalCheck::Verified(host.clone()));
    app.tick(&mut cx.cx);
    // The person accepts: submitting the form starts the same verified add,
    // which the test leaves in flight.
    view.read_with(cx, |view, _| {
        assert_eq!(view.menu.page, Some(Page::AddDevice));
    });
    cx.update(|window, cx| crate::sidebar::layout_tests::full_draw(window, cx).clear(cx));
    cx.simulate_keystrokes("enter");
    assert!(cx.update(|_, cx| RexDevices::reserves_window(cx)));
    assert!(cx.update(|_, cx| {
        RexDevices::proposal_is_open(cx, owner, "alex@lab", "Lab", "alex", "machine")
    }));
    assert_eq!(app.state.watches.0.len(), 1);
    // The add saved the verified record and its landing finishes the dialog.
    view.update_in(cx, |view, window, cx| {
        view.finish_rex_reconnect(
            RexLanding {
                keys: RexKeys::Person,
                moved_to: None,
                resumed: Resume::None,
                restore: None,
                shown: None,
                target: "alex@lab".into(),
            },
            true,
            false,
            window,
            cx,
        );
        assert_eq!(view.menu.page, None);
    });
    app.tick(&mut cx.cx);
    let answered = report(caller);
    assert_eq!(answered.outcome, ProposeOutcome::Enrolled);
    assert_eq!(answered.label.as_deref(), Some("Lab"));
    assert_eq!(answered.target.as_deref(), Some("alex@lab"));
    assert!(app.state.watches.0.is_empty());
}

#[gpui::test]
fn another_dialog_in_the_window_refuses_a_proposal_as_busy(cx: &mut gpui::TestAppContext) {
    let (mut app, view, cx) = harness(cx, Vec::new());
    view.update_in(cx, |view, window, cx| {
        assert!(view.open_menu(window, cx));
        assert_eq!(view.menu.page, Some(Page::Menu));
    });
    let caller = app.start(
        proposal_op("alex@lab", "Lab", "machine", "alex"),
        &mut cx.cx,
    );
    let (code, _) = refused(caller);
    assert_eq!(code, ErrorCode::WindowBusy);
    assert!(app.state.watches.0.is_empty());
}

#[gpui::test]
fn a_parked_proposal_answers_pending_or_unavailable_when_its_wait_runs_out(
    cx: &mut gpui::TestAppContext,
) {
    cx.update(|cx| {
        crate::rex_feature::install(true, cx);
        cx.set_global(RexDevices::default());
    });
    let handle = cx.add_window(fixture_window);
    let past = Instant::now() - Duration::from_secs(1);
    let mut standing = waiting_standing(
        handle,
        "lab".into(),
        "Lab".into(),
        "alex".into(),
        "machine".into(),
        past,
    );
    match cx.update(|cx| standing(cx)) {
        Some(response) => match response {
            Response::Rex { reply } => {
                let answered: ProposeReport = serde_json::from_value(reply).unwrap();
                assert_eq!(answered.outcome, ProposeOutcome::PendingConfirmation);
                assert_eq!(answered.label.as_deref(), Some("Lab"));
                assert_eq!(answered.target.as_deref(), Some("lab"));
                assert!(answered.message.is_some());
            }
            other => panic!("unexpected answer {other:?}"),
        },
        None => panic!("an expired proposal kept waiting"),
    }
    let done = Arc::new(Mutex::new(None));
    let mut verifying = waiting_verifying(
        handle,
        "lab".into(),
        "Lab".into(),
        "alex".into(),
        "machine".into(),
        done,
        past,
    );
    match cx.update(|cx| verifying(cx)) {
        Some(Response::Rex { reply }) => {
            let answered: ProposeReport = serde_json::from_value(reply).unwrap();
            assert_eq!(answered.outcome, ProposeOutcome::Unavailable);
            assert!(answered.message.is_some());
        }
        other => panic!("unexpected answer {other:?}"),
    }
}

#[test]
fn check_composes_the_catalog_before_the_address_verification_in_order() {
    use std::cell::RefCell;
    let host = saved("lab", "Lab");
    let called = RefCell::new(None);
    let checked = check_with(
        &[],
        "lab",
        "Lab",
        "machine",
        "alex",
        |target, label, host_id, account| {
            *called.borrow_mut() = Some((
                target.to_owned(),
                label.to_owned(),
                host_id.to_owned(),
                account.to_owned(),
            ));
            Ok(host.clone())
        },
    );
    assert!(matches!(checked, RexProposalCheck::Verified(_)));
    assert_eq!(
        called.into_inner(),
        Some(("lab".into(), "Lab".into(), "machine".into(), "alex".into()))
    );
    // The catalog settles a saved record without verifying the address.
    let called = RefCell::new(false);
    let checked = check_with(
        &[saved("lab", "Lab")],
        "lab",
        "Lab",
        "machine",
        "alex",
        |_, _, _, _| {
            *called.borrow_mut() = true;
            Ok(host.clone())
        },
    );
    assert!(matches!(checked, RexProposalCheck::AlreadyVerified(_)));
    assert!(!called.into_inner());
    // A verification failure maps through the one shared outcome table.
    let checked = check_with(&[], "lab", "Lab", "machine", "alex", |_, _, _, _| {
        Err(hosts::Error::Identity)
    });
    assert!(matches!(checked, RexProposalCheck::Conflict(_)));
}

#[gpui::test]
fn a_window_that_closes_before_its_answer_is_recorded_as_cancelled(cx: &mut gpui::TestAppContext) {
    let (mut app, view, cx) = harness(cx, Vec::new());
    let host = saved("alex@lab", "Lab");
    let owner = view.read_with(cx, |view, _| view.window_id);
    let caller = app.start(
        proposal_op("alex@lab", "Lab", "machine", "alex"),
        &mut cx.cx,
    );
    answer_proposal(&mut cx.cx, RexProposalCheck::Verified(host));
    app.tick(&mut cx.cx);
    view.read_with(cx, |view, _| {
        assert_eq!(view.menu.page, Some(Page::AddDevice));
    });
    view.update_in(cx, |_, window, _| {
        window.remove_window();
    });
    app.tick(&mut cx.cx);
    let answered = report(caller);
    assert_eq!(answered.outcome, ProposeOutcome::Cancelled);
    assert!(answered.message.is_some());
    assert!(cx.cx.update(|cx| matches!(
        RexDevices::proposal_answer(cx, owner, "alex@lab", RexDevices::proposal_round(cx)),
        Some(RexProposalAnswer::Cancelled)
    )));
    assert!(
        !cx.cx
            .update(|cx| RexDevices::open_proposal_owner(cx).is_some())
    );
}

#[gpui::test]
fn a_slower_identical_check_answers_from_the_cancelled_proposal_instead_of_reopening(
    cx: &mut gpui::TestAppContext,
) {
    let (mut app, view, cx) = harness(cx, Vec::new());
    let host = saved("alex@lab", "Lab");
    let owner = view.read_with(cx, |view, _| view.window_id);
    let first = app.start(
        proposal_op("alex@lab", "Lab", "machine", "alex"),
        &mut cx.cx,
    );
    let second = app.start(
        proposal_op("alex@lab", "Lab", "machine", "alex"),
        &mut cx.cx,
    );
    assert_eq!(app.state.watches.0.len(), 2);
    // One check answers first and opens the form; the person cancels it.
    answer_proposal(&mut cx.cx, RexProposalCheck::Verified(host.clone()));
    app.tick(&mut cx.cx);
    view.read_with(cx, |view, _| {
        assert_eq!(view.menu.page, Some(Page::AddDevice));
    });
    view.update_in(cx, |view, window, cx| view.dismiss_menu(window, cx));
    app.tick(&mut cx.cx);
    assert_eq!(report(second).outcome, ProposeOutcome::Cancelled);
    // The slower identical check finishes after the answer: it answers from
    // the answered proposal and never reopens the form.
    answer_proposal(&mut cx.cx, RexProposalCheck::Verified(host.clone()));
    app.tick(&mut cx.cx);
    let slower = report(first);
    assert_eq!(slower.outcome, ProposeOutcome::Cancelled);
    assert_eq!(slower.label.as_deref(), Some("Lab"));
    view.read_with(cx, |view, _| {
        assert_eq!(view.menu.page, None);
    });
    assert!(cx.cx.update(|cx| matches!(
        RexDevices::proposal_answer(cx, owner, "alex@lab", RexDevices::proposal_round(cx)),
        Some(RexProposalAnswer::Cancelled)
    )));
    assert!(app.state.watches.0.is_empty());
}

#[gpui::test]
fn a_slower_identical_check_reports_the_enrolled_record_and_never_reopens(
    cx: &mut gpui::TestAppContext,
) {
    let host = saved("alex@lab", "Lab");
    let (mut app, view, cx) = harness(cx, vec![host.clone()]);
    let first = app.start(
        proposal_op("alex@lab", "Lab", "machine", "alex"),
        &mut cx.cx,
    );
    let second = app.start(
        proposal_op("alex@lab", "Lab", "machine", "alex"),
        &mut cx.cx,
    );
    assert_eq!(app.state.watches.0.len(), 2);
    answer_proposal(&mut cx.cx, RexProposalCheck::Verified(host.clone()));
    app.tick(&mut cx.cx);
    view.read_with(cx, |view, _| {
        assert_eq!(view.menu.page, Some(Page::AddDevice));
    });
    cx.update(|window, cx| crate::sidebar::layout_tests::full_draw(window, cx).clear(cx));
    cx.simulate_keystrokes("enter");
    view.update_in(cx, |view, window, cx| {
        view.finish_rex_reconnect(
            RexLanding {
                keys: RexKeys::Person,
                moved_to: None,
                resumed: Resume::None,
                restore: None,
                shown: None,
                target: "alex@lab".into(),
            },
            true,
            false,
            window,
            cx,
        );
    });
    app.tick(&mut cx.cx);
    let accepted = report(second);
    assert_eq!(accepted.outcome, ProposeOutcome::Enrolled);
    assert_eq!(accepted.label.as_deref(), Some("Lab"));
    // The slower check answers with the same saved record and leaves the
    // form closed.
    answer_proposal(&mut cx.cx, RexProposalCheck::Verified(host.clone()));
    app.tick(&mut cx.cx);
    let slower = report(first);
    assert_eq!(slower.outcome, ProposeOutcome::Enrolled);
    assert_eq!(slower.label.as_deref(), Some("Lab"));
    assert_eq!(slower.target.as_deref(), Some("alex@lab"));
    assert_eq!(slower.host_id.as_deref(), Some("machine"));
    assert_eq!(slower.account.as_deref(), Some("alex"));
    view.read_with(cx, |view, _| {
        assert_eq!(view.menu.page, None);
    });
    assert!(app.state.watches.0.is_empty());
    assert_eq!(saved_in(&mut cx.cx), vec![host]);
}

#[gpui::test]
fn malformed_proposal_input_conflicts_with_the_parsed_target(cx: &mut gpui::TestAppContext) {
    let (mut app, view, cx) = harness(cx, Vec::new());
    // A bad alias parses no destination, so neither field is reported.
    let caller = app.start(proposal_op("-V", "Lab", "machine", "alex"), &mut cx.cx);
    let answered = report(caller);
    assert_eq!(answered.outcome, ProposeOutcome::Conflict);
    assert_eq!(answered.target, None);
    assert_eq!(answered.label, None);
    assert!(answered.message.is_some());
    // A bad label parses the alias, so the target is reported.
    let caller = app.start(
        proposal_op("lab", "Lab\u{202e}", "machine", "alex"),
        &mut cx.cx,
    );
    let answered = report(caller);
    assert_eq!(answered.outcome, ProposeOutcome::Conflict);
    assert_eq!(answered.target.as_deref(), Some("lab"));
    assert_eq!(answered.label, None);
    assert!(answered.message.is_some());
    view.read_with(cx, |view, _| assert_eq!(view.menu.page, None));
    assert!(app.state.watches.0.is_empty());
}

#[gpui::test]
fn a_proposal_open_in_one_window_refuses_another_window_as_busy(cx: &mut gpui::TestAppContext) {
    cx.update(|cx| {
        crate::bind_keys(cx);
        crate::rex_feature::install(true, cx);
        cx.set_global(RexDevices::default());
    });
    let first = cx.add_window(fixture_window);
    let second = cx.add_window(fixture_window);
    for handle in [first, second] {
        handle
            .update(cx, |view, _, _| {
                view.endpoints[0].connection.target = spaceport_client::ConnectTarget::Local;
            })
            .unwrap();
    }
    let mut app = App::new();
    let host = saved("alex@lab", "Lab");
    let caller = app.start_in(
        proposal_op("alex@lab", "Lab", "machine", "alex"),
        Some(first.window_id().as_u64()),
        cx,
    );
    answer_proposal(cx, RexProposalCheck::Verified(host));
    app.tick(cx);
    assert_eq!(app.state.watches.0.len(), 1);
    // Another window cannot replace the question the first window holds.
    let busy = app.start_in(
        proposal_op("alex@lab", "Lab", "machine", "alex"),
        Some(second.window_id().as_u64()),
        cx,
    );
    let (code, _) = refused(busy);
    assert_eq!(code, ErrorCode::WindowBusy);
    assert_eq!(app.state.watches.0.len(), 1);
    // Cancelling in the owning window answers the parked request.
    first
        .update(cx, |view, window, cx| view.dismiss_menu(window, cx))
        .unwrap();
    app.tick(cx);
    let answered = report(caller);
    assert_eq!(answered.outcome, ProposeOutcome::Cancelled);
    assert!(app.state.watches.0.is_empty());
}

#[gpui::test]
fn a_request_after_a_cancelled_proposal_asks_the_person_again(cx: &mut gpui::TestAppContext) {
    let (mut app, view, cx) = harness(cx, Vec::new());
    let host = saved("alex@lab", "Lab");
    let first = app.start(
        proposal_op("alex@lab", "Lab", "machine", "alex"),
        &mut cx.cx,
    );
    answer_proposal(&mut cx.cx, RexProposalCheck::Verified(host.clone()));
    app.tick(&mut cx.cx);
    view.read_with(cx, |view, _| {
        assert_eq!(view.menu.page, Some(Page::AddDevice));
    });
    view.update_in(cx, |view, window, cx| view.dismiss_menu(window, cx));
    app.tick(&mut cx.cx);
    assert_eq!(report(first).outcome, ProposeOutcome::Cancelled);
    // The person cancelled, so a later request for the same device asks them
    // again instead of answering from the question that already settled.
    let second = app.start(
        proposal_op("alex@lab", "Lab", "machine", "alex"),
        &mut cx.cx,
    );
    answer_proposal(&mut cx.cx, RexProposalCheck::Verified(host));
    app.tick(&mut cx.cx);
    view.read_with(cx, |view, _| {
        assert_eq!(view.menu.page, Some(Page::AddDevice));
    });
    assert_eq!(app.state.watches.0.len(), 1);
    view.update_in(cx, |view, window, cx| view.dismiss_menu(window, cx));
    app.tick(&mut cx.cx);
    assert_eq!(report(second).outcome, ProposeOutcome::Cancelled);
    assert!(app.state.watches.0.is_empty());
}

#[gpui::test]
fn a_proposal_left_by_a_closed_window_does_not_keep_another_window_busy(
    cx: &mut gpui::TestAppContext,
) {
    cx.update(|cx| {
        crate::bind_keys(cx);
        crate::rex_feature::install(true, cx);
        cx.set_global(RexDevices::default());
    });
    let first = cx.add_window(fixture_window);
    let second = cx.add_window(fixture_window);
    for handle in [first, second] {
        handle
            .update(cx, |view, _, _| {
                view.endpoints[0].connection.target = spaceport_client::ConnectTarget::Local;
            })
            .unwrap();
    }
    // A verified proposal holds the first window's Add Device form after the
    // request that proposed it answered pending confirmation, so nothing is
    // parked to notice the window closing.
    first
        .update(cx, |view, window, cx| {
            assert!(view.propose_rex_device("alex@lab", "Lab", "alex", "machine", window, cx));
        })
        .unwrap();
    first
        .update(cx, |_, window, _| window.remove_window())
        .unwrap();
    cx.run_until_parked();
    assert_eq!(cx.read(|cx| cx.windows().len()), 1);
    let mut app = App::new();
    let host = saved("alex@lab", "Lab");
    let caller = app.start_in(
        proposal_op("alex@lab", "Lab", "machine", "alex"),
        Some(second.window_id().as_u64()),
        cx,
    );
    answer_proposal(cx, RexProposalCheck::Verified(host));
    app.tick(cx);
    assert_eq!(app.state.watches.0.len(), 1);
    second
        .update(cx, |view, window, cx| view.dismiss_menu(window, cx))
        .unwrap();
    app.tick(cx);
    assert_eq!(report(caller).outcome, ProposeOutcome::Cancelled);
}

#[gpui::test]
fn a_fresh_proposal_after_an_earlier_enrollment_is_not_refused_by_it(
    cx: &mut gpui::TestAppContext,
) {
    let host = saved("alex@lab", "Lab");
    let (mut app, view, cx) = harness(cx, vec![host.clone()]);
    // One proposal enrolls the target under "Lab".
    let first = app.start(
        proposal_op("alex@lab", "Lab", "machine", "alex"),
        &mut cx.cx,
    );
    answer_proposal(&mut cx.cx, RexProposalCheck::Verified(host.clone()));
    app.tick(&mut cx.cx);
    cx.update(|window, cx| crate::sidebar::layout_tests::full_draw(window, cx).clear(cx));
    cx.simulate_keystrokes("enter");
    view.update_in(cx, |view, window, cx| {
        view.finish_rex_reconnect(
            RexLanding {
                keys: RexKeys::Person,
                moved_to: None,
                resumed: Resume::None,
                restore: None,
                shown: None,
                target: "alex@lab".into(),
            },
            true,
            false,
            window,
            cx,
        );
    });
    app.tick(&mut cx.cx);
    assert_eq!(report(first).outcome, ProposeOutcome::Enrolled);
    // A later request naming the same target under another label is asked
    // again: an enrollment that settled before it began is not its answer.
    let renamed = saved_as("alex@lab", "Work");
    let second = app.start(
        proposal_op("alex@lab", "Work", "machine", "alex"),
        &mut cx.cx,
    );
    answer_proposal(&mut cx.cx, RexProposalCheck::Verified(renamed));
    app.tick(&mut cx.cx);
    view.read_with(cx, |view, _| {
        assert_eq!(view.menu.page, Some(Page::AddDevice));
    });
    assert_eq!(app.state.watches.0.len(), 1);
    view.update_in(cx, |view, window, cx| view.dismiss_menu(window, cx));
    app.tick(&mut cx.cx);
    assert_eq!(report(second).outcome, ProposeOutcome::Cancelled);
}

#[gpui::test]
fn a_joined_request_whose_proposal_is_gone_answers_cancelled(cx: &mut gpui::TestAppContext) {
    let host = saved("alex@lab", "Lab");
    let (mut app, view, cx) = harness(cx, Vec::new());
    let first = app.start(
        proposal_op("alex@lab", "Lab", "machine", "alex"),
        &mut cx.cx,
    );
    answer_proposal(&mut cx.cx, RexProposalCheck::Verified(host.clone()));
    app.tick(&mut cx.cx);
    let joined = app.start(
        proposal_op("alex@lab", "Lab", "machine", "alex"),
        &mut cx.cx,
    );
    assert_eq!(app.state.watches.0.len(), 2);
    // The person cancels, and before the next tick a fresh request clears the
    // settled record both joiners read their answer from.
    view.update_in(cx, |view, window, cx| view.dismiss_menu(window, cx));
    let fresh = app.start(
        proposal_op("alex@lab", "Lab", "machine", "alex"),
        &mut cx.cx,
    );
    app.tick(&mut cx.cx);
    assert_eq!(report(first).outcome, ProposeOutcome::Cancelled);
    assert_eq!(report(joined).outcome, ProposeOutcome::Cancelled);
    // The fresh request verifies and opens its own dialog, and the person's
    // answer there is its answer alone.
    answer_proposal(&mut cx.cx, RexProposalCheck::Verified(host));
    app.tick(&mut cx.cx);
    view.read_with(cx, |view, _| {
        assert_eq!(view.menu.page, Some(Page::AddDevice));
    });
    view.update_in(cx, |view, window, cx| view.dismiss_menu(window, cx));
    app.tick(&mut cx.cx);
    assert_eq!(report(fresh).outcome, ProposeOutcome::Cancelled);
    assert!(app.state.watches.0.is_empty());
}

#[gpui::test]
fn a_window_that_closes_while_the_device_verifies_answers_cancelled(cx: &mut gpui::TestAppContext) {
    let (mut app, view, cx) = harness(cx, Vec::new());
    let owner = view.read_with(cx, |view, _| view.window_id);
    let caller = app.start_in(
        proposal_op("alex@lab", "Lab", "machine", "alex"),
        Some(owner.as_u64()),
        &mut cx.cx,
    );
    assert_eq!(app.state.watches.0.len(), 1);
    // The window closes before the background check answers: the request ends
    // now instead of holding the caller and the dial until the wait runs out.
    view.update_in(cx, |_, window, _| {
        window.remove_window();
    });
    app.tick(&mut cx.cx);
    assert_eq!(report(caller).outcome, ProposeOutcome::Cancelled);
    assert!(app.state.watches.0.is_empty());
}

#[gpui::test]
fn a_proposal_is_refused_as_busy_while_a_core_add_is_settling(cx: &mut gpui::TestAppContext) {
    let (mut app, _view, cx) = harness(cx, Vec::new());
    cx.cx.update(RexDevices::hold_for_core_add);
    let caller = app.start(
        proposal_op("alex@lab", "Lab", "machine", "alex"),
        &mut cx.cx,
    );
    let (code, message) = refused(caller);
    assert_eq!(code, ErrorCode::WindowBusy);
    assert!(message.contains("Core add"), "{message}");
    // Nothing was dialled or parked for it.
    assert!(app.state.watches.0.is_empty());
}
