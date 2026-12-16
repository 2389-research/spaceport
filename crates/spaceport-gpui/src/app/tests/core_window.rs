// ABOUTME: Checks that a second Core window keeps the exact group identity.
// ABOUTME: The fixture joins through a private connector and creates no legacy endpoint.

use crate::{
    SpaceportWindow,
    browser::CoreGroupKey,
    core_terminals::{self, Error, Start, State},
    sidebar::layout_tests::fixture_core_window,
};
use spaceport_core_client::wire::Doc;
use uuid::Uuid;

fn private_join(start: Start) -> Result<spaceport_core_client::CoreBackend, Error> {
    assert_eq!(start, Start::Join);
    Err(Error::NotInstalled)
}

#[gpui::test]
fn additional_core_window_keeps_exact_group_without_legacy_endpoint(cx: &mut gpui::TestAppContext) {
    let group = Uuid::from_u128(71);
    let key = CoreGroupKey::new("hub-a", None, "spaceport", group).unwrap();
    let (first, cx) = cx.add_window_view(fixture_core_window);
    let before = cx.update(|_, cx| main_windows(cx));
    cx.update(|_, cx| {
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
    });
    first.update(cx, |view, cx| {
        assert!(view.show_core_group(&key, cx));
        view.endpoints.clear();
        view.live.snapshot = None;
        super::super::open_additional_core_window_then(
            super::super::WindowLaunch::Core(key.clone()),
            None,
            |view, _, _| {
                view.core_terminals.hub.set_join_for_test(private_join);
                true
            },
            |_| panic!("Core group was available"),
            cx,
            true,
        );
    });
    cx.run_until_parked();
    let windows = cx.update(|_, cx| main_windows(cx));
    assert_eq!(windows.len(), 2);
    let second = windows
        .into_iter()
        .find(|window| !before.contains(window))
        .unwrap();
    second
        .read_with(cx, |view, _| {
            assert!(view.endpoints.is_empty());
            assert_eq!(view.selected_core_group(), Some(&key));
        })
        .unwrap();
    let deadline = std::time::Instant::now() + std::time::Duration::from_secs(1);
    loop {
        let joined = second
            .update(cx, |view, _, _| {
                view.core_terminals.hub.poll();
                matches!(view.core_terminals.hub.state(), State::Unavailable { error, .. } if matches!(error.as_ref(), Error::NotInstalled))
            })
            .unwrap();
        if joined {
            break;
        }
        assert!(
            std::time::Instant::now() < deadline,
            "Core join did not answer"
        );
        std::thread::yield_now();
    }
}

#[gpui::test]
async fn additional_core_window_refuses_a_different_hub(cx: &mut gpui::TestAppContext) {
    let group = Uuid::from_u128(71);
    let (_, cx) = cx.add_window_view(fixture_core_window);
    let opened = cx.update(|_, cx| {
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
        let key = CoreGroupKey::new("hub-b", None, "spaceport", group).unwrap();
        super::super::open_window_placed(super::super::WindowLaunch::Core(key), None, cx, true)
    });
    assert!(opened.await.is_err());
    assert_eq!(cx.update(|_, cx| main_windows(cx)).len(), 1);
}

#[gpui::test]
fn rejected_core_window_handoff_skips_join(cx: &mut gpui::TestAppContext) {
    let group = Uuid::from_u128(73);
    let key = CoreGroupKey::new("hub-a", None, "spaceport", group).unwrap();
    let (_, cx) = cx.add_window_view(fixture_core_window);
    let before = cx.update(|_, cx| main_windows(cx));
    cx.update(|_, cx| {
        core_terminals::set_document_for_test_as(
            cx,
            "hub-a",
            Doc {
                value: serde_json::json!({"schema_version": 1, "workspaces": [
                    {"id": group, "label": "Core group"}
                ]}),
                version: 3,
            },
        );
        super::super::open_additional_core_window_then(
            super::super::WindowLaunch::Core(key),
            None,
            |view, _, _| {
                view.core_terminals.hub.set_join_for_test(private_join);
                false
            },
            |_| panic!("Core group was available"),
            cx,
            true,
        );
    });
    cx.run_until_parked();
    let second = cx
        .update(|_, cx| main_windows(cx))
        .into_iter()
        .find(|window| !before.contains(window))
        .unwrap();
    second
        .update(cx, |view, window, _| {
            assert!(matches!(view.core_terminals.hub.state(), State::Idle));
            window.remove_window();
        })
        .unwrap();
}

/// A launch restores a saved Core window before the app has observed Core: the
/// group is unknown rather than gone, so the window opens on it instead of
/// being refused, and joins its Core from its own tick.
#[gpui::test]
async fn a_restored_core_window_opens_before_any_observation(cx: &mut gpui::TestAppContext) {
    let group = Uuid::from_u128(75);
    let key = CoreGroupKey::new("hub-a", None, "spaceport", group).unwrap();
    let (_, cx) = cx.add_window_view(fixture_core_window);
    let before = cx.update(|_, cx| main_windows(cx));
    let opened = cx.update(|_, cx| {
        assert!(
            !core_terminals::core_observed(cx),
            "something observed Core before the restore"
        );
        super::super::open_window_placed(
            super::super::WindowLaunch::Core(key.clone()),
            None,
            cx,
            true,
        )
    });
    let opened = opened
        .await
        .unwrap_or_else(|error| panic!("a restored Core window was refused: {error}"));
    assert_eq!(cx.update(|_, cx| main_windows(cx)).len(), before.len() + 1);
    opened
        .update(cx, |view, _, _| {
            view.core_terminals.hub.set_join_for_test(private_join);
            assert_eq!(view.selected_core_group(), Some(&key));
        })
        .unwrap();
}

fn main_windows(cx: &gpui::App) -> Vec<gpui::WindowHandle<SpaceportWindow>> {
    cx.windows()
        .iter()
        .filter_map(gpui::AnyWindowHandle::downcast::<SpaceportWindow>)
        .collect()
}
