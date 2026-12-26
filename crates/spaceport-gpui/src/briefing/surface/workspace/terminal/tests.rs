// ABOUTME: Exercise visible rows and the checks that keep pane excerpts separate.
// ABOUTME: The live test uses disposable tabs on an isolated Herdr daemon.
#![allow(clippy::unwrap_used)]
use super::*;
mod live;

#[test]
fn keeps_recent_progress_and_drops_private_lines_prompts_and_chrome() {
    let sample = "╭──────╮\n• Checked the tabs.\n$ echo dangerous\npassword: nope\nAPI_KEY=test\nhttps://example.org/path\n• All 18 checks passed.\n• All 18 checks passed.\n❯ do not submit this draft\n  still typing this\n  ? for shortcuts";
    assert_eq!(
        clip(sample).as_deref(),
        Some("Checked the tabs. All 18 checks passed.")
    );
    assert_eq!(clip("╰────╯\n› draft\n  90% context left"), None);
    assert_eq!(
        clip("-----BEGIN PRIVATE KEY-----\nprivate body\n-----END PRIVATE KEY-----"),
        None
    );
    assert_eq!(clip("token=123\n\u{1b}]52;c;bad\u{7}"), None);
    assert_eq!(
        clip("The token counter now works.").as_deref(),
        Some("The token counter now works.")
    );
}

#[test]
fn bounds_rows_and_bytes_and_never_picks_an_old_line() {
    let sample = format!(
        "This line is too old.\n{}The final check failed.\n",
        "\n".repeat(24)
    );
    assert_eq!(clip(&sample).as_deref(), Some("The final check failed."));
    let many = (0..20)
        .map(|n| format!("Completed check {n}."))
        .collect::<Vec<_>>()
        .join("\n");
    assert_eq!(
        clip(&many).as_deref(),
        Some("Completed check 17. Completed check 18. Completed check 19.")
    );
    assert!(clip(&"無".repeat(1400)).is_none_or(|s| s.len() <= 480));
}

#[test]
fn dropping_a_read_cancels_its_worker() {
    let cancel = Cancel::default();
    let flag = cancel.0.clone();
    drop(cancel);
    assert!(flag.load(Ordering::Acquire));
}

#[test]
fn excludes_boxed_and_wrapped_prompts_until_an_answer() {
    assert_eq!(clip("│ ❯ unsent text │\nsecond unsent line"), None);
    assert_eq!(
        clip("› typing\nwrapped draft\n• Tests passed.\nsecret = hush\nproject> edit"),
        Some("Tests passed.".into())
    );
}

#[test]
fn scrolled_history_is_not_visible_progress() {
    let response = |offset: usize| {
        serde_json::json!({"result":{"snapshot":{
        "agents":[{"pane_id":"p","tab_id":"t","workspace_id":"w","agent":"codex","state_change_seq":1,"terminal_id":"term1"}],
        "panes":[{"pane_id":"p","terminal_id":"term1","scroll":{"offset_from_bottom":offset}}]
    }}}).to_string()
    };
    for offset in [0, 1] {
        let agents = roster(response(offset).as_bytes()).unwrap();
        assert_eq!(agents.find(&agents.agents[0].pane).is_some(), offset == 0);
    }
}

#[test]
fn a_cli_read_requires_a_trusted_standard_session_or_ssh() {
    use spaceport_client::ConnectTarget;
    let root = spaceport_client::isolate_config_home_for_tests();
    let config = Some(root.as_os_str());
    let local = ConnectTarget::Session {
        name: "briefing".into(),
        development: false,
    };
    assert!(host_with_config(&local, false, config).is_none());
    assert!(host_with_config(&local, true, config).is_some());
    assert!(host_with_config(&local, true, None).is_none());
    assert!(
        host_with_config(
            &ConnectTarget::Socket("/tmp/unrelated.sock".into()),
            true,
            config
        )
        .is_none()
    );
    let ssh = ConnectTarget::Ssh {
        target: "test-host".into(),
        session: "fixture".into(),
    };
    assert!(host(&ssh, false).is_some());
}
