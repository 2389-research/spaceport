// ABOUTME: Creates a workspace and a tab through the mobile controller on an isolated Herdr.
// ABOUTME: Waits for acknowledged input ownership before checking the new destination.
#![allow(clippy::unwrap_used, clippy::expect_used)]
use super::*;

fn wait_for_view(session: &MobileSession, ready: impl Fn(&MobileView) -> bool) -> MobileView {
    let state = lock(&session.projection);
    let (state, _) = session
        .frames
        .wait_timeout_while(state, Duration::from_secs(10), |state| {
            !state.disconnected && state.error.is_none() && !ready(&state.view())
        })
        .unwrap();
    let view = state.view();
    assert!(
        ready(&view),
        "unexpected destination: {:?}, {:?}, {:?}",
        view.focused_workspace,
        view.focused_tab,
        view.error
    );
    view
}

#[test]
#[ignore = "requires an explicitly configured disposable SSH and Herdr fixture"]
fn directory_actions_create_in_the_selected_session_and_browsed_workspace() {
    let setting = |key| std::env::var(key).unwrap();
    let host = SshHost {
        hostname: setting("SPACEPORT_TEST_SSH_HOST"),
        port: setting("SPACEPORT_TEST_SSH_PORT").parse().unwrap(),
        username: setting("SPACEPORT_TEST_SSH_USER"),
        fingerprint: Some(setting("SPACEPORT_TEST_SSH_FINGERPRINT")),
    };
    let session = MobileSession::open(
        host,
        SshAuth::Password {
            password: setting("SPACEPORT_TEST_SSH_PASSWORD"),
        },
        setting("SPACEPORT_TEST_HERDR_SESSION"),
        80,
        24,
        8,
        16,
    )
    .unwrap();
    let before = wait_for_view(&session, |v| v.input_target.is_some());
    assert!(before.can_create_workspace && before.can_create_tab);
    let boot = before.boot_id;
    let original_workspace = before.focused_workspace.unwrap();
    let original_tab = before.focused_tab.unwrap();
    assert!(matches!(
        session.create_workspace(boot.clone(), " ".into()),
        Err(MobileError::WorkspaceName)
    ));
    assert!(matches!(
        session.create_tab_in_workspace(boot.clone(), "no-such-workspace".into()),
        Err(MobileError::StaleView)
    ));
    session
        .create_workspace(boot.clone(), "New project".into())
        .unwrap();
    let created = wait_for_view(&session, |v| {
        v.input_target.is_some()
            && v.workspaces
                .iter()
                .any(|w| w.label == "New project" && Some(&w.id) == v.focused_workspace.as_ref())
    });
    assert_ne!(
        created.focused_workspace.as_ref(),
        Some(&original_workspace)
    );
    assert!(
        !before
            .workspaces
            .iter()
            .any(|w| Some(&w.id) == created.focused_workspace.as_ref())
    );
    session
        .create_tab_in_workspace(boot, original_workspace.clone())
        .unwrap();
    let terminal = wait_for_view(&session, |v| {
        v.input_target.is_some()
            && v.focused_workspace.as_ref() == Some(&original_workspace)
            && v.focused_tab.as_ref() != Some(&original_tab)
    });
    assert!(
        !before
            .tabs
            .iter()
            .any(|tab| Some(&tab.id) == terminal.focused_tab.as_ref())
    );
    session.disconnect();
}
