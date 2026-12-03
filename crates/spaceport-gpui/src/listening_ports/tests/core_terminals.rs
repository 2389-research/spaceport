// ABOUTME: Checks a listener started in a herdr-core terminal is listed under
// ABOUTME: that terminal, while a Herdr pane's still lists under its workspace.
use super::*;
use spaceport_backend::TerminalId;

/// The ports `terminal` was found with.
fn in_terminal<'a>(scan: &'a Scan, terminal: &str) -> &'a [Port] {
    scan.terminals
        .get(&TerminalId::new(terminal).unwrap())
        .map(Vec::as_slice)
        .unwrap_or_default()
}

#[test]
fn a_server_in_a_core_terminal_lists_under_its_terminal() {
    let scan = parse(
        "L 20 *:5173 node\n\
         L 20 [::1]:5173 node\n\
         L 21 127.0.0.1:8000 python3.12\n\
         C 20 t7\n\
         C 21 box/t9\n",
    )
    .unwrap();
    assert_eq!(in_terminal(&scan, "t7"), [port(5173, Bind::Any, "node"),]);
    // A terminal the core added on another machine names it, as the core's
    // own address does.
    assert_eq!(
        in_terminal(&scan, "box/t9"),
        [port(8000, Bind::Loopback, "python3.12")]
    );
    // A core terminal is no Herdr workspace: the sidebar shows no row for it.
    assert!(scan.workspaces.is_empty());
}

#[test]
fn a_herdr_pane_still_lists_under_its_workspace() {
    let scan = parse(
        "L 10 127.0.0.1:3000 Google Chrome He\n\
         L 11 *:7000 ControlCenter\n\
         E 10 w7V\n\
         E 11 wE\n",
    )
    .unwrap();
    assert_eq!(
        of(&scan, "w7V"),
        [port(3000, Bind::Loopback, "Google Chrome He")]
    );
    assert_eq!(of(&scan, "wE"), [port(7000, Bind::Any, "ControlCenter")]);
    assert!(scan.terminals.is_empty());
}

#[test]
fn a_herdr_pane_inside_a_core_terminal_is_its_workspace() {
    // A daemon started in a core terminal tells both: its panes inherit the
    // terminal's address, and each pane names its own workspace.
    let scan = parse("L 10 *:3000 node\nC 10 t7\nE 10 w7V\n").unwrap();
    assert_eq!(of(&scan, "w7V"), [port(3000, Bind::Any, "node")]);
    assert!(scan.terminals.is_empty());
}

#[test]
fn a_core_terminal_address_is_read_only_to_its_bound() {
    let too_long = "t".repeat(spaceport_backend::MAX_TERMINAL_ID + 1);
    let scan = parse(&format!(
        "L 20 127.0.0.1:5173 node\n\
         L 21 127.0.0.1:5174 node\n\
         L 22 127.0.0.1:5175 node\n\
         C 20 {too_long}\n\
         C 21 t7\u{7}\n\
         C 22\n"
    ))
    .unwrap();
    assert!(scan.terminals.is_empty());
}

#[test]
fn an_agent_in_a_core_terminal_is_no_port_row() {
    let scan = parse(
        "L 20 127.0.0.1:63644 codex\n\
         L 21 127.0.0.1:62257 node\n\
         C 20 t7\nA 20 /opt/homebrew/bin/codex\n\
         C 21 t7\nA 21 node server.js\n",
    )
    .unwrap();
    assert_eq!(
        in_terminal(&scan, "t7"),
        [port(62257, Bind::Loopback, "node")]
    );
}

#[test]
fn a_core_terminal_keeps_its_lowest_ports_only() {
    let mut text = String::new();
    for number in 1..=(MAX_PORTS + 8) {
        text.push_str(&format!("L 20 127.0.0.1:{number} node\n"));
    }
    text.push_str("C 20 t7\n");
    let scan = parse(&text).unwrap();
    let listed = in_terminal(&scan, "t7");
    assert_eq!(listed.len(), MAX_PORTS);
    assert_eq!(listed.first().map(|port| port.number), Some(1));
}

#[test]
fn a_tunnel_lives_while_a_core_terminal_listens_on_its_port() {
    let mut ports = ListeningPorts::default();
    let host = Host::Ssh("me@devbox".into());
    ports.seed(host, parse("L 20 127.0.0.1:5173 node\nC 20 t7\n").unwrap());
    let key = Key {
        target: "me@devbox".into(),
        address: None,
        port: 5173,
    };
    assert!(ports.tunnels_to(&key));
    // Another number on that host keeps no tunnel of its own.
    assert!(!ports.tunnels_to(&Key { port: 5174, ..key }));
}

#[test]
fn a_core_terminals_ports_come_from_the_scan_of_this_computer() {
    let mut ports = ListeningPorts::default();
    ports.seed(
        Host::Local,
        parse("L 20 *:3000 node\nL 21 127.0.0.1:5173 vite\nC 20 t7\nC 21 t7\n").unwrap(),
    );
    // Another machine's scan names a terminal of its own, which this window
    // cannot reach: a herdr-core terminal runs on this computer.
    ports.seed(
        Host::Ssh("me@devbox".into()),
        parse("L 30 127.0.0.1:8000 python3\nC 30 remote\n").unwrap(),
    );
    let listed = ports
        .local_terminal(&TerminalId::new("t7").unwrap())
        .unwrap();
    assert_eq!(
        listed.ports,
        [
            port(3000, Bind::Any, "node"),
            port(5173, Bind::Loopback, "vite")
        ]
    );
    assert!(matches!(listed.origin, Origin::Local));
    for (terminal, found) in [
        // A terminal this computer's scan found.
        ("t7", true),
        // A terminal the core added on another machine, whose programs run
        // there, a terminal whose programs listen on nothing, and a terminal
        // another host's scan names.
        ("box/t9", false),
        ("t8", false),
        ("remote", false),
    ] {
        assert_eq!(
            ports
                .local_terminal(&TerminalId::new(terminal).unwrap())
                .is_some(),
            found,
            "{terminal}"
        );
    }
}

#[test]
fn a_core_terminals_ports_follow_the_latest_scan() {
    let mut ports = ListeningPorts::default();
    ports.seed(
        Host::Local,
        parse("L 20 127.0.0.1:3000 node\nC 20 t7\n").unwrap(),
    );
    assert!(
        ports
            .local_terminal(&TerminalId::new("t7").unwrap())
            .is_some()
    );
    ports.seed(
        Host::Local,
        parse("L 20 127.0.0.1:3000 node\nC 20 t8\n").unwrap(),
    );
    assert!(
        ports
            .local_terminal(&TerminalId::new("t7").unwrap())
            .is_none(),
        "a terminal that stopped listening keeps no line"
    );
}

#[test]
fn the_step_names_the_core_terminal_each_listener_runs_in() {
    assert!(
        COMMAND.contains("s/^HC_TERMINAL_ID=//p"),
        "a listener's own environment names its core terminal"
    );
    assert!(
        COMMAND.contains(r"printf 'C %s %s\n'"),
        "the terminal follows the pid it belongs to"
    );
    assert!(
        COMMAND.contains("elif [ -n \"$herdr_terminal\" ]"),
        "a Herdr pane is still its workspace's, not its terminal's"
    );
}
