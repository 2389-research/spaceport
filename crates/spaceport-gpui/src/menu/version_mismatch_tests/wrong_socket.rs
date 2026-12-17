//! A refused handshake on a socket path this app cannot speak to is not an
//! old daemon. `herdr status server` prints `herdr.sock`, and dialling it
//! showed "Herdr update needed" while the sibling `herdr-client.sock`
//! attached at once (A52 finding 2, issue #1178), so the notice names the
//! socket this app needs.
use super::*;
use spaceport_client::ConnectTarget;

fn notice(other_socket: bool) -> VersionNotice {
    VersionNotice {
        host: None,
        mismatch: outdated(None),
        other_socket,
    }
}

#[test]
fn only_an_explicit_path_that_is_not_the_client_socket_counts() {
    let socket = |path: &str| ConnectTarget::Socket(path.into());
    assert!(dialled_other_socket(&socket("/tmp/a52/herdr.sock")));
    assert!(dialled_other_socket(&socket("/tmp/a52/control.sock")));
    assert!(!dialled_other_socket(&socket("/tmp/a52/herdr-client.sock")));
    assert!(!dialled_other_socket(&ConnectTarget::Local));
    assert!(!dialled_other_socket(&ConnectTarget::Session {
        name: "a52".into(),
        development: false,
    }));
}

#[test]
fn the_body_names_the_client_socket_only_for_another_socket() {
    let hint = "use the herdr-client.sock beside it";
    assert!(plain(notice(true).body()).contains(hint));
    assert!(!plain(notice(false).body()).contains("herdr-client.sock"));
    // The rest of the advice is the same either way.
    assert!(plain(notice(true).body()).starts_with(&plain(notice(false).body())));
}

#[gpui::test]
fn a_refused_explicit_socket_carries_the_hint(cx: &mut gpui::TestAppContext) {
    let (view, cx) = cx.add_window_view(fixture_window);
    cx.update(|window, cx| {
        view.update(cx, |view, cx| {
            let selected = view.selected_endpoint;
            view.endpoints[selected].connection.target =
                ConnectTarget::Socket("/tmp/a52/herdr.sock".into());
            view.endpoints[selected].set_version_mismatch_for_test(Some(outdated(None)));
            view.show_version_mismatch(window, cx);
            let notice = view.menu.version_notice.as_ref();
            assert_eq!(notice.map(|notice| notice.other_socket), Some(true));
        });
    });
}
