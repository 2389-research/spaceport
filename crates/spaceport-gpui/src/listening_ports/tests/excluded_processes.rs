//! ABOUTME: Checks a coding agent's own sockets are never workspace port rows,
//! ABOUTME: while the servers it starts and their workspaces still are.
use super::*;

#[test]
fn agent_listeners_do_not_create_a_workspace_port_row() {
    let ports = parse(
        "L 10 127.0.0.1:63644 codex\n\
         L 10 [::1]:63644 codex\n\
         L 11 127.0.0.1:61031 2.1.322\n\
         L 12 127.0.0.1:62257 node\n\
         L 13 127.0.0.1:62258 opencode\n\
         E 10 w1\nA 10 /opt/homebrew/bin/codex\n\
         E 11 w1\nA 11 claude --resume\n\
         E 12 w1\nA 12 node /usr/lib/node_modules/@anthropic-ai/claude-code/cli.js\n\
         E 13 w1\nA 13 opencode\n",
    )
    .unwrap();
    assert!(ports.workspaces.is_empty());
}

#[test]
fn an_agent_is_known_by_its_name_without_a_command_line() {
    let ports =
        parse("L 10 127.0.0.1:63644 codex\nL 11 127.0.0.1:62257 claude\nE 10 w1\nE 11 w1\n")
            .unwrap();
    assert!(ports.workspaces.is_empty());
}

#[test]
fn hiding_an_agent_leaves_its_workspaces_own_port_row() {
    let ports = parse(
        "L 10 127.0.0.1:63644 codex\n\
         L 11 127.0.0.1:5173 node\n\
         E 10 w1\nA 10 codex\n\
         E 11 w1\nA 11 node server.js\n",
    )
    .unwrap();
    assert_eq!(of(&ports, "w1"), [port(5173, Bind::Loopback, "node")]);
}

#[test]
fn servers_an_agent_starts_remain_visible() {
    let ports = parse(
        "L 11 *:5173 node\n\
         L 12 127.0.0.1:8000 python3.12\n\
         L 13 127.0.0.1:9000 1.4.2\n\
         E 11 w1\nA 11 node /work/app/node_modules/.bin/vite\n\
         E 12 w1\nA 12 python3.12 -m http.server\n\
         E 13 w1\nA 13 /opt/tool/versions/1.4.2 serve\n",
    )
    .unwrap();
    assert_eq!(
        of(&ports, "w1"),
        [
            port(5173, Bind::Any, "node"),
            port(8000, Bind::Loopback, "python3.12"),
            port(9000, Bind::Loopback, "1.4.2"),
        ]
    );
}

#[test]
fn an_agent_does_not_hide_another_process_on_the_same_port() {
    let ports = parse(
        "L 10 127.0.0.1:5173 codex\n\
         L 11 [::1]:5173 node\n\
         E 10 w1\nA 10 codex\nE 11 w1\nA 11 node server.js\n",
    )
    .unwrap();
    assert_eq!(of(&ports, "w1"), [port(5173, Bind::Loopback, "node")]);
}

#[test]
fn a_command_line_is_read_only_to_its_bound() {
    let line = |pairs: usize| {
        let options = "--require x.js ".repeat(pairs);
        parse(&format!(
            "L 10 127.0.0.1:5173 node\nE 10 w1\nA 10 node {options}/a/codex\n"
        ))
        .unwrap()
    };
    // `node`, seven option pairs and the script fill the bound exactly.
    assert!(line(MAX_ARGS / 2 - 1).workspaces.is_empty());
    // One pair more pushes the script past it, so the agent is never seen.
    assert_eq!(
        of(&line(MAX_ARGS / 2), "w1"),
        [port(5173, Bind::Loopback, "node")]
    );
}

#[test]
fn the_step_carries_a_bounded_command_line_for_each_listener() {
    assert!(
        COMMAND.contains("/proc/$herdr_pid/cmdline"),
        "Linux reads a listener's words from its cmdline"
    );
    assert!(
        COMMAND.contains(r#"ps -ww -o args= -p "$herdr_pid""#),
        "every other host asks ps for them"
    );
    assert!(
        COMMAND.contains("cut -c 1-1024"),
        "a command line is cut to 1024 characters"
    );
    assert!(
        COMMAND.contains(r"printf 'A %s %s\n'"),
        "the words follow the pid they belong to"
    );
}
