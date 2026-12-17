// ABOUTME: Checks the connection terms an endpoint hands the diagnostic log.
// ABOUTME: Runs without a daemon: the epoch and boot are set as a connection leaves them.
use super::*;

fn snapshot(boot: &str) -> Arc<spaceport_client::protocol::ClientShellSnapshot> {
    Arc::new(
        serde_json::from_value(serde_json::json!({
            "boot_id": boot, "revision": 1,
            "update_install_command": "", "latest_release_notes_available": false,
            "integration_updates_available": false, "worktree_directory": "",
            "tab_bar_right": [], "tab_bar_right_separator": "", "agent_order": [],
            "workspaces": [], "tabs": [], "panes": [], "agents": [], "commands": []
        }))
        .unwrap(),
    )
}

#[test]
fn an_endpoint_names_its_attempt_and_the_daemons_boot_once_it_has_one() {
    let mut endpoint = Endpoint::new("local".into(), "Local".into(), ConnectTarget::Local, true);
    assert_eq!(endpoint.correlation(), None, "no attempt yet");
    endpoint.connection.epoch = Some(7);
    let connection = endpoint.correlation().unwrap();
    assert_eq!(connection.endpoint.as_deref(), Some("local"));
    assert_eq!(connection.epoch, 7);
    assert_eq!(connection.boot, None, "no handshake named a daemon yet");
    endpoint.host.live_mut().snapshot = Some(snapshot("boot-a"));
    assert_eq!(
        endpoint.correlation().unwrap().boot.as_deref(),
        Some("boot-a")
    );
}
