//! Each restored additional window opens on the host or Core group it showed
//! when the last launch ended, falling back to the launch target when that
//! target is a Core group the document no longer shows.

use crate::app::{WindowLaunch, restored_launch};
use crate::window_state::{WindowState, WindowTarget};
use gpui::{Bounds, Pixels, TestAppContext, point, px, size};
use spaceport_client::ConnectTarget;
use uuid::Uuid;

fn group(uuid: u128) -> crate::browser::CoreGroupKey {
    crate::browser::CoreGroupKey::new(
        "hub-a",
        Some("machine-a"),
        "spaceport",
        Uuid::from_u128(uuid),
    )
    .unwrap_or_else(|| panic!("the group ids are valid"))
}

/// A saved geometry at `x`, as the last launch left it.
fn saved(x: f32) -> Bounds<Pixels> {
    Bounds::new(point(px(x), px(50.)), size(px(900.), px(700.)))
}

/// A window restored on the target it showed opens a window on that one, not
/// on the launch target.
#[test]
fn a_restored_window_opens_on_the_target_it_showed() {
    let launch = WindowLaunch::Legacy(ConnectTarget::Local);
    let socket = std::path::PathBuf::from("/run/herdr/work.sock");
    let outcome = restored_launch(
        Some(WindowTarget::Socket {
            path: socket.clone(),
        }),
        &launch,
        |_| true,
    );
    assert_eq!(outcome, WindowLaunch::Legacy(ConnectTarget::Socket(socket)));
    // A session, an SSH host, and a WSL distribution all come back as saved.
    for saved in [
        WindowTarget::Session {
            name: "work".into(),
            development: false,
        },
        WindowTarget::Ssh {
            host: "devbox".into(),
            session: "default".into(),
        },
        WindowTarget::Wsl {
            distro: "Ubuntu".into(),
            session: "default".into(),
        },
    ] {
        assert_eq!(
            restored_launch(Some(saved.clone()), &launch, |_| true),
            saved.launch().unwrap_or_else(|| panic!("{saved:?} opens")),
            "{saved:?}"
        );
    }
    // Nothing saved leaves the launch target alone.
    assert_eq!(restored_launch(None, &launch, |_| true), launch);
}

/// A Core group the document still shows is opened, and one it no longer
/// shows falls back to the launch target.
#[test]
fn a_core_group_that_is_gone_falls_back_to_the_launch_target() {
    let launch = WindowLaunch::Legacy(ConnectTarget::Local);
    let saved = WindowTarget::Core {
        hub: "hub-a".into(),
        machine: Some("machine-a".into()),
        document: "spaceport".into(),
        group: Uuid::from_u128(5),
    };
    assert_eq!(
        restored_launch(Some(saved.clone()), &launch, |_| true),
        WindowLaunch::Core(group(5))
    );
    assert_eq!(
        restored_launch(Some(saved), &launch, |_| false),
        launch,
        "a group the document dropped opened a window anyway"
    );
}

/// The next window's target and its placement describe one saved window, so
/// each restored window pairs its own bounds with its own target.
#[gpui::test]
fn the_window_queue_pairs_each_placement_with_its_target(cx: &mut TestAppContext) {
    let socket = WindowTarget::Socket {
        path: "/run/herdr/one.sock".into(),
    };
    cx.update(|cx| {
        cx.set_global(WindowState::saved(vec![
            (saved(0.), Some(socket.clone())),
            (saved(40.), Some(WindowTarget::Local)),
            (saved(300.), None),
        ]));
        let default = Bounds::centered(None, size(px(1200.), px(780.)), cx);
        assert_eq!(WindowState::next_target(cx), Some(socket));
        let (first, _) = WindowState::placement(default, cx);
        assert_eq!(WindowState::next_target(cx), Some(WindowTarget::Local));
        let (second, _) = WindowState::placement(default, cx);
        assert_eq!(first.origin.x, px(0.));
        assert_eq!(second.origin.x, px(40.));
        assert_eq!(WindowState::next_target(cx), None);
        // A window past the saved set cascades and has no saved target.
        WindowState::placement(default, cx);
        assert_eq!(WindowState::next_target(cx), None, "the queue is used up");
    });
}
