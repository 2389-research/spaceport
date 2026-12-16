// ABOUTME: Checks a Core updated while it ran is restarted once and reattached.
// ABOUTME: Covers an explicit socket (never restarted) and a lost start (never resent).
//! A core whose executable was replaced while it ran refuses every new
//! terminal until it restarts (`heal`). The first start that finds it stale
//! restarts it once; the others join the core it restarted.

use crate::core_terminals::{Error, heal::retry, hub::restarts_now};
use spaceport_core_client::Method;
// The rest is exercised only by the `#[cfg(unix)]` tests below (real windows
// and a scripted core); Windows compiles the pure `retry`/`restarts_now`
// tests without them.
#[cfg(unix)]
use crate::{
    browser::{CoreGroupKey, Location, Store, TabId},
    core_terminals::{self, CoreTerminalView, Start, hub::Hub, worker::Link},
    sidebar::layout_tests::fixture_core_window,
};
#[cfg(unix)]
use gpui::{AppContext as _, TestAppContext};
#[cfg(unix)]
use spaceport_backend::TerminalId;
#[cfg(unix)]
use spaceport_core_client::wire::Doc;
#[cfg(unix)]
use spaceport_panes::Panes;
#[cfg(unix)]
use uuid::Uuid;

/// The refusal of a core whose executable was replaced under it.
fn stale() -> Error {
    Error::Core(spaceport_core_client::Error::Refused {
        method: Method::TerminalRun,
        kind: Some("unavailable".into()),
        message: "no holder: holder build 1:2:3:4 / login None is not current for core build \
            1:2:5:6 / login None (draining=false)"
            .into(),
        hint: None,
    })
}

/// How a stand-in core answers a start.
#[derive(Clone, Copy, Debug, PartialEq)]
enum Answer {
    Starts,
    Stale,
    Lost,
}

/// A provider standing in for a core: its generation, and how it answers.
#[derive(Debug, PartialEq)]
struct Core(u32, Answer);

fn start(core: &Core) -> Result<u32, Error> {
    match core.1 {
        Answer::Starts => Ok(core.0),
        Answer::Stale => Err(stale()),
        Answer::Lost => Err(Error::Core(spaceport_core_client::Error::Lost)),
    }
}

fn no_repair() -> Result<Core, Error> {
    panic!("repaired a core that needed none")
}

#[test]
fn a_stale_core_restarts_once_and_the_start_runs_on_the_new_one() {
    let mut core = Core(1, Answer::Stale);
    let (started, replaced) = retry(&mut core, start, || Ok(Core(2, Answer::Starts)));
    assert_eq!((started.unwrap(), replaced), (2, true));
    assert_eq!(core, Core(2, Answer::Starts));
}

#[test]
fn a_core_that_starts_is_not_repaired() {
    let mut core = Core(1, Answer::Starts);
    let (started, replaced) = retry(&mut core, start, no_repair);
    assert_eq!((started.unwrap(), replaced), (1, false));
}

/// Two windows refused at once restart the core once: the second, which began
/// before the first restart, finds the count moved and only joins.
#[test]
fn only_the_first_of_two_stale_starts_restarts_the_core() {
    assert!(restarts_now(true, 4, 4));
    assert!(!restarts_now(true, 4, 5));
}

/// Decision D58: an explicit socket is attach-only, since it can forward a
/// core on another machine, so the app never starts or restarts one there.
#[test]
fn an_explicit_socket_never_restarts_the_core() {
    assert!(!restarts_now(false, 4, 4));
}

/// A start whose link was lost may have started its program before the answer
/// was lost, so it is never sent again.
#[test]
fn a_lost_link_is_not_retried() {
    let mut core = Core(1, Answer::Lost);
    let (started, replaced) = retry(&mut core, start, no_repair);
    assert!(matches!(
        started,
        Err(Error::Core(spaceport_core_client::Error::Lost))
    ));
    assert!(!replaced);
}

#[test]
fn a_restart_that_fails_says_why_and_what_to_run() {
    let mut core = Core(1, Answer::Stale);
    let (started, replaced) = retry(&mut core, start, || Err(Error::NotInstalled));
    let error = started.unwrap_err();
    assert!(matches!(error, Error::StaleCoreRestart(_)), "{error:?}");
    let message = error.to_string();
    assert!(message.contains("herdr-core server restart"), "{message}");
    assert!(message.contains("No separately installed"), "{message}");
    assert!(!replaced);
}

#[test]
fn a_core_still_stale_after_its_restart_says_what_to_run() {
    let mut core = Core(1, Answer::Stale);
    let (started, replaced) = retry(&mut core, start, || Ok(Core(2, Answer::Stale)));
    assert!(matches!(started, Err(Error::StaleCore(_))));
    assert!(replaced);
}

#[test]
fn other_refusals_pass_through_unchanged() {
    let mut core = Core(1, Answer::Starts);
    let (started, replaced) = retry(
        &mut core,
        |_| -> Result<u32, Error> { Err(Error::Core(spaceport_core_client::Error::Busy)) },
        no_repair,
    );
    assert!(matches!(
        started,
        Err(Error::Core(spaceport_core_client::Error::Busy))
    ));
    assert!(!replaced);
}

#[cfg(unix)]
fn id(name: &str) -> TerminalId {
    TerminalId::new(name).unwrap()
}

#[cfg(unix)]
fn no_core(_: Start) -> Result<spaceport_core_client::CoreBackend, Error> {
    Err(Error::NotInstalled)
}

/// The tabs a start replaced the link under attach again on the core it
/// restarted: the old link may have ended before a poll saw it, so its views
/// are dropped rather than left on a core nobody can reach.
#[cfg(unix)]
#[gpui::test]
fn adopting_a_restarted_cores_link_reattaches_its_tabs(cx: &mut TestAppContext) {
    let group = Uuid::from_u128(82);
    let key = CoreGroupKey::new("hub-a", None, "spaceport", group).unwrap();
    let tab: TabId = cx.update(|cx| {
        core_terminals::set_document_for_test_as(
            cx,
            "hub-a",
            Doc {
                value: serde_json::json!({"schema_version":1,"workspaces":[
                    {"id":group,"label":"Core group"}
                ]}),
                version: 3,
            },
        );
        Store::update(cx, |store| {
            store.open_core(
                &key,
                Some(Location::CoreTerminal {
                    panes: Panes::single(id("t1")),
                    observe: false,
                    name: None,
                }),
            )
        })
        .unwrap()
    });
    let window = cx.add_window(fixture_core_window);
    window
        .update(cx, |view, window, cx| {
            view.core_terminals.hub = Hub::new(true);
            view.core_terminals.hub.set_join_for_test(no_core);
            assert!(view.show_core_group(&key, cx));
            view.core_terminals
                .adopt_for_test(tab, &Panes::single(id("t1")), Vec::new());
            let stale_view = cx.new(|cx| {
                CoreTerminalView::new(
                    id("t1"),
                    Link::for_test(),
                    view.core_look(),
                    view.painter.clone(),
                    false,
                    cx,
                )
            });
            view.core_terminals
                .views
                .insert((tab, id("t1")), stale_view.clone());
            window.focus(&stale_view.read(cx).focus_handle().clone(), cx);
            // The start restarted the core and hands back the link to the new
            // one, whose idle handshake this scripted core answers.
            let (restarted, _peer) = core_terminals::tests::scripted_core::connect("hub-a");
            view.adopt_local_core(restarted, window, cx);
            assert!(
                !view.core_terminals.views.contains_key(&(tab, id("t1"))),
                "the view on the old link is dropped"
            );
            assert_eq!(view.core_terminals.focus_wanted, Some(tab));
            assert!(view.core_terminals.hub.backend().is_some());
            // The next pass attaches every shown pane again, by its terminal.
            view.sync_core_views(cx);
            assert!(
                view.core_terminals.views.contains_key(&(tab, id("t1"))),
                "the pane attaches again on the new core"
            );
        })
        .unwrap();
}

#[cfg(unix)]
#[test]
fn a_scoped_repair_rejects_a_different_core_before_retrying_the_start() {
    use super::scripted_core::connect;
    let (mut original, _old) = connect("hub-a");
    let (other, _new) = connect("hub-b");
    let calls = std::cell::Cell::new(0);
    let (started, replaced) = retry(
        &mut original,
        |_| -> Result<(), Error> {
            calls.set(calls.get() + 1);
            Err(stale())
        },
        || core_terminals::heal::replacement(Some("hub-a"), other),
    );
    assert!(
        matches!(started, Err(Error::StaleCoreRestart(error)) if matches!(*error, Error::WrongCore { .. }))
    );
    assert_eq!(calls.get(), 1);
    assert!(!replaced);
    assert_eq!(original.core().hello().core.id, "hub-a");
    let (same, _same) = connect("hub-a");
    assert!(core_terminals::heal::replacement(Some("hub-a"), same).is_ok());
    let (legacy, _legacy) = connect("hub-b");
    assert!(core_terminals::heal::replacement(None, legacy).is_ok());
}
