//! Each restored additional window opens on the host or Core group it showed
//! when the last launch ended, falling back to the launch target when that
//! target is a Core group a fresh observation shows is gone.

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
        |_| false,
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
            restored_launch(Some(saved.clone()), &launch, |_| false),
            saved.launch().unwrap_or_else(|| panic!("{saved:?} opens")),
            "{saved:?}"
        );
    }
    // Nothing saved leaves the launch target alone.
    assert_eq!(restored_launch(None, &launch, |_| false), launch);
}

/// A Core group no observation has covered yet is not gone: a cold start
/// restores its window on the group it showed, with the launch target as the
/// fallback a document that drops the group opens. Only a group a fresh
/// observation resolves to nothing falls back to the launch target at once.
#[test]
fn a_saved_core_group_that_is_gone_falls_back_to_the_launch_target() {
    let launch = WindowLaunch::Legacy(ConnectTarget::Local);
    let saved = WindowTarget::Core {
        hub: "hub-a".into(),
        machine: Some("machine-a".into()),
        document: "spaceport".into(),
        group: Uuid::from_u128(5),
    };
    assert_eq!(
        restored_launch(Some(saved.clone()), &launch, |_| false),
        WindowLaunch::RestoredCore {
            key: group(5),
            fallback: ConnectTarget::Local,
        },
        "a saved Core window opened without the launch target to fall back to"
    );
    assert_eq!(
        restored_launch(Some(saved), &launch, |_| true),
        launch,
        "a group an observation dropped opened a window anyway"
    );
}

/// Every restored additional window places itself in a deferred update, so the
/// app reads the pending targets before any of them pops the queue: each
/// window pairs its own saved bounds with the target it showed, even when two
/// windows follow the first.
#[gpui::test]
fn the_restored_targets_are_read_before_any_placement_pops(cx: &mut TestAppContext) {
    let socket = WindowTarget::Socket {
        path: "/run/herdr/one.sock".into(),
    };
    cx.update(|cx| {
        cx.set_global(WindowState::saved(vec![
            (saved(0.), Some(socket)),
            (saved(40.), Some(WindowTarget::Local)),
            (saved(300.), None),
        ]));
        let default = Bounds::centered(None, size(px(1200.), px(780.)), cx);
        // The first window opens at once and takes its own saved window.
        let (first, _) = WindowState::placement(default, cx);
        assert_eq!(first.origin.x, px(0.));
        // Read in one pass, as the app does before opening the rest.
        let pending = WindowState::pending_targets(cx);
        assert_eq!(pending, [Some(WindowTarget::Local), None]);
        let placed: Vec<_> = pending
            .iter()
            .map(|_| WindowState::placement(default, cx).0.origin.x)
            .collect();
        assert_eq!(placed, [px(40.), px(300.)]);
        assert!(
            WindowState::pending_targets(cx).is_empty(),
            "the queue is used up"
        );
    });
}
