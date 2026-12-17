// ABOUTME: Checks the update command's place in each platform's menu bar.
// ABOUTME: Only macOS has an updater, so only its bar offers the check.
use super::*;

/// macOS's menu bar drives Sparkle; the in-window bars of Linux and Windows
/// have no update route, so offering the item there promises nothing.
#[test]
fn check_for_updates_is_in_the_menu_bar_only_on_macos() {
    let herdr = menus(&Config::default())
        .into_iter()
        .find(|menu| menu.name.as_ref() == "Spaceport")
        .unwrap();
    let offered = herdr.items.iter().any(|item| {
        matches!(item, MenuItem::Action { action, .. }
            if action.partial_eq(&MenuCommand { command: Command::CheckForUpdates }))
    });
    assert_eq!(
        offered,
        cfg!(target_os = "macos"),
        "Check for Updates in the Spaceport menu"
    );
}
