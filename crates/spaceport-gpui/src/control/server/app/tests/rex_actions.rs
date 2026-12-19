// ABOUTME: Check the command socket's answer for a workspace, tab or pane action Rex cannot run.
// ABOUTME: Refuse with the reason and its exit code, and say what would make it work.
use super::*;
use crate::{
    menu::devices::RexDevices,
    rex::{Health, tests::spaces::rex_device},
    sidebar::layout_tests::fixture_window,
};

/// A window showing a live Rex workspace, as one that refuses its own layout
/// mutations has it, without ever opening a connection.
fn rex_window(
    cx: &mut gpui::TestAppContext,
) -> (gpui::Entity<SpaceportWindow>, &mut gpui::VisualTestContext) {
    cx.add_window_view(|window, cx| {
        rex_device().register(cx);
        cx.set_global(RexDevices::default());
        fixture_window(window, cx)
    })
}

#[gpui::test]
fn a_tab_or_pane_action_names_the_need_rex_has_not_met(cx: &mut gpui::TestAppContext) {
    let (_view, cx) = rex_window(cx);
    cx.cx.update(|cx| {
        for name in ["new_tab", "split_right", "close_tab", "close_pane"] {
            let refused = run(name, cx);
            assert_eq!(code(&refused), Some(ErrorCode::Unsupported), "{name}");
            let reason = message(&refused);
            assert!(
                reason.contains("is not available in a Rex workspace."),
                "{reason}"
            );
            assert!(reason.contains("verified no Rex request"), "{reason}");
        }
    });
}

#[gpui::test]
fn a_pane_history_step_says_this_window_keeps_none(cx: &mut gpui::TestAppContext) {
    let (_view, cx) = rex_window(cx);
    cx.cx.update(|cx| {
        let refused = run("last_pane", cx);
        assert_eq!(code(&refused), Some(ErrorCode::Unsupported));
        let reason = message(&refused);
        assert!(reason.contains("keeps no pane history"), "{reason}");
    });
}

#[gpui::test]
fn a_command_for_another_backend_says_so_instead_of_reaching_it(cx: &mut gpui::TestAppContext) {
    let (_view, cx) = rex_window(cx);
    // A herdr-core command is answered here too, once Core is on: with Core
    // off the socket's app-wide Core check answers first.
    cx.cx.update(|cx| crate::core_feature::install(true, cx));
    cx.cx.update(|cx| {
        // Detach would leave the Herdr host behind the Rex workspace, which
        // this window never falls back to.
        for name in ["detach", "reconnect", "new_core_terminal"] {
            let refused = run(name, cx);
            assert_eq!(code(&refused), Some(ErrorCode::Unsupported), "{name}");
            let reason = message(&refused);
            assert!(reason.contains("another backend"), "{reason}");
        }
    });
}

#[gpui::test]
fn a_core_command_answers_the_core_refusal_while_core_is_off(cx: &mut gpui::TestAppContext) {
    let (_view, cx) = rex_window(cx);
    cx.cx.update(|cx| {
        // The socket checks Core before it picks the window, so a Rex workspace
        // meets that need first; the window's own flash names the backend.
        let refused = run("new_core_terminal", cx);
        assert_eq!(code(&refused), Some(ErrorCode::Unsupported));
        assert_eq!(message(&refused), crate::core_feature::disabled_message());
    });
}

#[gpui::test]
fn a_pane_step_is_answered_here_and_asked_of_no_one(cx: &mut gpui::TestAppContext) {
    let (view, cx) = rex_window(cx);
    cx.cx.update(|cx| {
        // The step itself is the window's, so the socket reports that it ran.
        let stepped = run("next_pane", cx);
        assert_eq!(code(&stepped), None, "{stepped:?}");
        assert!(message(&stepped).starts_with("Ran "), "{stepped:?}");
        // A fixture with no workspace has nowhere to step, and nothing was
        // asked of a device that has no connection.
        assert_eq!(
            crate::rex::Monitor::current(cx).session.health(),
            Health::Live
        );
        assert!(view.read(cx).rex_pane_key(cx).is_none());
    });
}
