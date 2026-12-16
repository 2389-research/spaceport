// ABOUTME: Restores a saved Core window before anything has observed Core.
// ABOUTME: Opens the launch target once a document shows the saved group gone.

use crate::{
    browser::CoreGroupKey,
    core_terminals::{self, Error, Start},
};
use spaceport_client::ConnectTarget;
use spaceport_core_client::wire::Doc;
use uuid::Uuid;

fn private_join(start: Start) -> Result<spaceport_core_client::CoreBackend, Error> {
    assert_eq!(start, Start::Join);
    Err(Error::NotInstalled)
}

/// A saved group, as the last launch left it.
fn group(uuid: u128) -> CoreGroupKey {
    CoreGroupKey::new("hub-a", None, "spaceport", Uuid::from_u128(uuid))
        .unwrap_or_else(|| panic!("the group ids are valid"))
}

/// The Spaceport document, listing `groups`.
fn document(groups: &[CoreGroupKey], version: u64) -> Doc {
    let workspaces: Vec<_> = groups
        .iter()
        .map(|key| serde_json::json!({"id": key.group_id(), "label": "Core group"}))
        .collect();
    Doc {
        value: serde_json::json!({"schema_version": 1, "workspaces": workspaces}),
        version,
    }
}

/// A window restored on a Core group opens before the app has observed Core:
/// the group is unknown rather than gone, so the window shows it and joins its
/// Core instead of opening the launch target.
#[gpui::test]
fn a_restored_core_group_is_shown_before_any_observation(cx: &mut gpui::TestAppContext) {
    let saved = group(81);
    let (view, cx) = cx.add_window_view(crate::sidebar::layout_tests::fixture_core_window);
    view.update(cx, |view, cx| {
        assert!(
            !core_terminals::core_observed(cx),
            "something observed Core before the restore"
        );
        view.core_terminals.hub.set_join_for_test(private_join);
        assert!(
            view.show_core_group(&saved, cx),
            "the restore refused a group nothing has observed yet"
        );
        assert_eq!(view.selected_core_group(), Some(&saved));
    });
}

/// The document that arrives later is what says a group is gone. A restored
/// window whose group it no longer lists ends up where a launch with no saved
/// group would have: a window on the launch target opens, and the restored one
/// closes.
#[gpui::test]
fn a_restored_core_group_a_document_drops_opens_the_launch_target(cx: &mut gpui::TestAppContext) {
    let saved = group(83);
    let launch = ConnectTarget::Socket("/run/herdr/launch.sock".into());
    let (view, cx) = cx.add_window_view(crate::sidebar::layout_tests::fixture_core_window);
    let before = cx.update(|_, cx| super::main_windows(cx));
    let restored = cx
        .update(|window, _| window.window_handle().downcast::<crate::SpaceportWindow>())
        .unwrap_or_else(|| panic!("the restored window is a main window"));
    view.update(cx, |view, cx| {
        view.core_terminals.hub.set_join_for_test(private_join);
        assert!(view.show_core_group(&saved, cx));
        // As a restore of a saved Core window opens it.
        view.core_fallback = Some(launch.clone());
    });
    cx.update(|_, cx| {
        let doc = document(&[], 4);
        core_terminals::set_document_for_test_as(cx, "hub-a", doc);
    });
    cx.update(|window, cx| {
        view.update(cx, |view, cx| {
            view.fall_back_from_gone_core_group(window, cx)
        });
    });
    // The restored window closes once its fallback is there, so the reads that
    // follow go through the app rather than through this window's context.
    cx.run_until_parked();
    let after = gpui::TestAppContext::update(cx, super::main_windows);
    assert!(
        !after.contains(&restored),
        "the restored Core window stayed open beside its fallback"
    );
    let opened = after
        .into_iter()
        .find(|window| !before.contains(window) && *window != restored)
        .unwrap_or_else(|| panic!("no window opened on the launch target"));
    opened
        .read_with(&*cx, |view, _| {
            assert_eq!(
                view.endpoints[0].connection.target, launch,
                "the fallback window did not open on the launch target"
            );
        })
        .unwrap();
}

/// A Core window opened for a group now has no launch target to fall back to: a
/// group a document drops is cleared, and the window draws Core's own
/// workspaces in place of a legacy connection it does not have.
#[gpui::test]
fn a_core_window_with_no_fallback_clears_a_group_a_document_drops(cx: &mut gpui::TestAppContext) {
    let opened = group(85);
    let (view, cx) = cx.add_window_view(crate::sidebar::layout_tests::fixture_core_window);
    view.update(cx, |view, cx| {
        view.core_terminals.hub.set_join_for_test(private_join);
        assert!(view.show_core_group(&opened, cx));
        view.endpoints.clear();
        view.live.snapshot = None;
    });
    cx.update(|_, cx| {
        let doc = document(&[], 5);
        core_terminals::set_document_for_test_as(cx, "hub-a", doc);
    });
    cx.update(|window, cx| {
        view.update(cx, |view, cx| {
            view.tick(window, cx);
            assert_eq!(
                view.selected_core_group(),
                None,
                "a group the document dropped stayed selected"
            );
        });
        crate::sidebar::layout_tests::full_draw(window, cx).clear(cx);
    });
}
