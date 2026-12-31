// ABOUTME: Check what a visible Rex workspace does with each workspace, tab and pane action.
// ABOUTME: Step the local selection for pane focus, and say why every other one is refused.
use super::*;
use crate::controls::Command;

/// One window holding the four panes of a two-by-two split, in the order Rex
/// lists them: top left, top right, bottom left, bottom right.
fn quad() -> Observation {
    let mut json = sample().roster;
    let blocks = json["sessions"][0]["blocks"].as_array_mut().unwrap();
    let mut fourth = blocks[1].clone();
    fourth["block_id"] = json!("d");
    fourth["label"] = json!("d");
    blocks.push(fourth);
    let mut roster: spaceport_rex_client::Roster = serde_json::from_value(json).unwrap();
    roster.sessions.truncate(1);
    for (index, block) in roster.sessions[0].blocks.iter_mut().enumerate() {
        block.window_id = Some("w".into());
        block.layer_id = Some("l".into());
        block.placement = Some(spaceport_rex_client::Placement {
            active_window: true,
            focused: index == 0,
            layer_index: 0,
            rect: [(index % 2) as f32 * 0.5, (index / 2) as f32 * 0.5, 0.5, 0.5],
            window_index: 0,
            window_label: "one".into(),
        });
    }
    Observation::prepare(&roster).unwrap()
}

fn key(id: &str) -> Key {
    ("s".into(), id.into())
}

/// The documented refused actions of a visible Rex workspace. Every command
/// the catalog lists is either one of these or has a route of its own, which
/// the second half of the test proves, so a new command cannot be added
/// without deciding what a Rex workspace does with it. Ending a workspace is
/// the one verified mutation; it is a sidebar row action and `rex end`, not a
/// catalog command, so every catalog row here still refuses.
const REFUSED: &[(Command, Refusal)] = &[
    // Rex's own layout, tabs and panes.
    (Command::RenameWorkspace, Refusal::Unverified),
    (Command::MoveWorkspaceUp, Refusal::Unverified),
    (Command::MoveWorkspaceDown, Refusal::Unverified),
    (Command::Tab, Refusal::Unverified),
    (Command::RenameTab, Refusal::Unverified),
    (Command::MoveTabPrevious, Refusal::Unverified),
    (Command::MoveTabNext, Refusal::Unverified),
    (Command::CloseTab, Refusal::Unverified),
    (Command::ReopenClosedTab, Refusal::Unverified),
    (Command::SplitRight, Refusal::Unverified),
    (Command::SplitDown, Refusal::Unverified),
    (Command::RenamePane, Refusal::Unverified),
    (Command::MovePane, Refusal::Unverified),
    (Command::EqualizeSplits, Refusal::Unverified),
    (Command::Zoom, Refusal::Unverified),
    (Command::ClearPane, Refusal::Unverified),
    (Command::ClosePane, Refusal::Unverified),
    (Command::ResizeMode, Refusal::Unverified),
    (Command::ResizeLeft, Refusal::Unverified),
    (Command::ResizeRight, Refusal::Unverified),
    (Command::ResizeUp, Refusal::Unverified),
    (Command::ResizeDown, Refusal::Unverified),
    (Command::SwapLeft, Refusal::Unverified),
    (Command::SwapRight, Refusal::Unverified),
    (Command::SwapUp, Refusal::Unverified),
    (Command::SwapDown, Refusal::Unverified),
    // A history this window keeps for the two backends it places itself.
    (Command::LastPane, Refusal::History),
    // Another backend's or another view's command.
    (Command::OpenNotificationTarget, Refusal::Elsewhere),
    (Command::NewWindow, Refusal::Elsewhere),
    (Command::Find, Refusal::Elsewhere),
    (Command::FindNext, Refusal::Elsewhere),
    (Command::FindPrevious, Refusal::Elsewhere),
    (Command::CopyMode, Refusal::Elsewhere),
    (Command::EditScrollback, Refusal::Elsewhere),
    (Command::Back, Refusal::Elsewhere),
    (Command::Forward, Refusal::Elsewhere),
    (Command::NewCoreTerminal, Refusal::Elsewhere),
    (Command::MirrorCorePane, Refusal::Elsewhere),
    (Command::ReloadConfig, Refusal::Elsewhere),
    (Command::Detach, Refusal::Elsewhere),
    (Command::Reconnect, Refusal::Elsewhere),
    (Command::InstallBrowserSkill, Refusal::Elsewhere),
    (Command::SplitEditor, Refusal::Elsewhere),
    (Command::CycleWindows, Refusal::Elsewhere),
];

#[::std::prelude::v1::test]
fn a_rex_workspace_refuses_exactly_the_actions_it_documents() {
    for (command, reason) in REFUSED {
        assert_eq!(route(*command), Route::Refused(*reason), "{command:?}");
        // Only the workspace, tab and pane actions are said aloud: another
        // backend's command keeps the silence it has always had.
        assert_eq!(
            reason.explains(),
            !matches!(reason, Refusal::Elsewhere),
            "{command:?}"
        );
        // The rule the dispatcher and the menu row's description both read:
        // a refusal nobody is told about is the silent one.
        assert_eq!(
            refuses_silently(*command),
            !reason.explains(),
            "{command:?}"
        );
    }
    for info in crate::controls::COMMANDS {
        if REFUSED.iter().any(|(command, _)| *command == info.command) {
            continue;
        }
        assert!(
            !matches!(route(info.command), Route::Refused(_)),
            "{} is refused without a documented reason",
            info.name
        );
        assert!(!refuses_silently(info.command), "{}", info.name);
    }
}

#[gpui::test]
fn a_rex_workspace_routes_creation_and_pane_focus_to_its_own_surface(
    cx: &mut gpui::TestAppContext,
) {
    cx.update(|cx| {
        let mut monitor = Monitor::default();
        monitor.publish(quad());
        monitor.register(cx);
        // Rex creates the workspace, and its receipt is the confirmation.
        assert_eq!(route(Command::Workspace), Route::Create);
        // Pane focus moves the selection this window keeps, not the server's.
        for command in [
            Command::FocusLeft,
            Command::FocusRight,
            Command::FocusUp,
            Command::FocusDown,
            Command::NextPane,
            Command::PreviousPane,
        ] {
            assert_eq!(route(command), Route::Select, "{command:?}");
        }
        // The chrome and the sidebar answer here, as they do for any runtime.
        for command in [
            Command::ToggleSidebar,
            Command::NextTab,
            Command::WorkspacePicker,
            Command::Palette,
            Command::Quit,
        ] {
            assert_eq!(route(command), Route::Local, "{command:?}");
        }
    });
}

#[gpui::test]
fn a_pane_step_moves_the_selection_inside_the_tab(cx: &mut gpui::TestAppContext) {
    let (host, cx) = cx.add_window_view(|window, cx| {
        let mut monitor = Monitor::default();
        monitor.publish(quad());
        monitor.register(cx);
        crate::sidebar::layout_tests::fixture_window(window, cx)
    });
    cx.update(|window, cx| {
        host.update(cx, |view, cx| {
            assert_eq!(view.rex_pane_key(cx), Some(key("a")));
            // Right and down reach the panes touching that edge, and left and
            // up come back.
            for (command, lands) in [
                (Command::FocusRight, "b"),
                (Command::FocusDown, "d"),
                (Command::FocusLeft, "c"),
                (Command::FocusUp, "a"),
                // Next and previous go around the tab and wrap at either end.
                (Command::PreviousPane, "d"),
                (Command::NextPane, "a"),
            ] {
                view.command(command, window, cx);
                assert_eq!(view.rex_pane_key(cx), Some(key(lands)), "{command:?}");
            }
        })
    });
}

#[gpui::test]
fn a_refused_action_says_why_and_leaves_the_selection_alone(cx: &mut gpui::TestAppContext) {
    let (host, cx) = cx.add_window_view(|window, cx| {
        let mut monitor = Monitor::default();
        monitor.publish(quad());
        monitor.register(cx);
        crate::sidebar::layout_tests::fixture_window(window, cx)
    });
    cx.update(|window, cx| {
        host.update(cx, |view, cx| {
            view.command(Command::SplitRight, window, cx);
            assert_eq!(view.rex_pane_key(cx), Some(key("a")));
            // The command is named as the palette names it, around the marks
            // Fluent isolates a variable with.
            let Some((flash, _)) = view.flash.as_ref() else {
                panic!("the refusal is said aloud")
            };
            let message = flash.text.to_string();
            assert!(message.contains("Split Right"), "{message:?}");
            assert!(
                message.contains("is not available in a Rex workspace."),
                "{message:?}"
            );
            assert!(message.contains("verified no Rex request"), "{message:?}");
        });
    });
}
