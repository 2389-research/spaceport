// ABOUTME: Hidden eval probes for AgentKind::identify: the original commit tests
// ABOUTME: plus stress cases. Installed only at grading time.
#![allow(clippy::unwrap_used, clippy::expect_used, unused_qualifications)]
use crate::agent::AgentKind;

fn argv(items: &[&str]) -> Vec<String> {
    items.iter().map(|item| (*item).to_owned()).collect()
}

#[test]
fn probe_every_kind_is_known_by_its_name_alone() {
    for kind in AgentKind::ALL {
        assert_eq!(AgentKind::identify(None, kind.name(), &[]), Some(*kind));
        assert_eq!(AgentKind::identify(None, kind.binary(), &[]), Some(*kind));
    }
}

#[test]
fn probe_a_command_line_names_the_agent_beside_a_wrapper() {
    // A wrapper script's own name says nothing; its program is the agent.
    assert_eq!(
        AgentKind::identify(None, "my-wrapper", &argv(&["/opt/bin/claude", "-c"])),
        Some(AgentKind::Claude)
    );
    // The name stands in when the command line was never read.
    assert_eq!(
        AgentKind::identify(None, "codex", &[]),
        Some(AgentKind::Codex)
    );
}

#[test]
fn probe_programs_are_named_without_folder_or_extension() {
    for (program, kind) in [
        ("/usr/local/bin/cursor-agent", AgentKind::Cursor),
        (r"C:\tools\codex.exe", AgentKind::Codex),
        ("copilot.cmd", AgentKind::Copilot),
        ("-claude", AgentKind::Claude),
    ] {
        assert_eq!(
            AgentKind::identify(None, program, &argv(&[program])),
            Some(kind),
            "{program}"
        );
    }
}

#[test]
fn probe_a_runtime_is_looked_past_to_its_script() {
    assert_eq!(
        AgentKind::identify(
            None,
            "node",
            &argv(&["node", "--no-warnings", "/a/bin/codex"])
        ),
        Some(AgentKind::Codex)
    );
    assert_eq!(
        AgentKind::identify(None, "bun", &argv(&["bun", "/a/opencode.js"])),
        Some(AgentKind::Opencode)
    );
    assert_eq!(
        AgentKind::identify(None, "node", &argv(&["node", "server.js"])),
        None
    );
}

#[test]
fn probe_a_package_names_an_entry_point_that_does_not() {
    for (script, kind) in [
        (
            "/opt/node_modules/@anthropic-ai/claude-code/cli.js",
            AgentKind::Claude,
        ),
        (
            r"C:\npm\node_modules\@qwen-code\qwen-code\dist\index.js",
            AgentKind::Qwen,
        ),
        (
            "/g/lib/node_modules/@openai/codex/bin/codex.js",
            AgentKind::Codex,
        ),
    ] {
        assert_eq!(
            AgentKind::identify(None, "node", &argv(&["node", script])),
            Some(kind),
            "{script}"
        );
    }
}

#[test]
fn probe_runtime_options_and_their_values_are_not_the_script() {
    assert_eq!(
        AgentKind::identify(
            None,
            "node",
            &argv(&["node", "--require", "/work/setup.js", "/a/bin/codex"])
        ),
        Some(AgentKind::Codex)
    );
    assert_eq!(
        AgentKind::identify(None, "node", &argv(&["node", "-e", "codex"])),
        None,
        "inline code runs no script"
    );
    // `bun run x.js` and `deno run x.js`; to Node, `run` is the script.
    assert_eq!(
        AgentKind::identify(
            None,
            "deno",
            &argv(&["deno", "run", "-A", "/a/opencode.js"])
        ),
        Some(AgentKind::Opencode)
    );
    assert_eq!(
        AgentKind::identify(None, "node", &argv(&["node", "run", "/a/opencode.js"])),
        None
    );
}

#[test]
fn probe_the_reported_app_wins_over_the_process() {
    assert_eq!(
        AgentKind::identify(Some("claude-code"), "codex", &argv(&["codex"])),
        Some(AgentKind::Claude)
    );
    // An app nobody knows leaves the process to say which agent it is.
    assert_eq!(
        AgentKind::identify(Some("my-tool"), "codex", &argv(&["codex"])),
        Some(AgentKind::Codex)
    );
}

#[test]
fn probe_shells_and_other_programs_are_not_agents() {
    for program in ["zsh", "-bash", "vim", "python3", "cargo", "node"] {
        assert_eq!(
            AgentKind::identify(None, program, &argv(&[program])),
            None,
            "{program}"
        );
    }
    // A shell running a script named like an agent is still the shell.
    assert_eq!(
        AgentKind::identify(None, "sh", &argv(&["sh", "-c", "claude"])),
        None
    );
    assert_eq!(AgentKind::identify(None, "", &[]), None);
}

#[test]
fn probe_valued_options_take_their_value_in_every_spelling() {
    for args in [
        &["node", "-r", "/x/setup.js", "/a/bin/codex"][..],
        &["node", "--import", "tsx", "/a/bin/codex"][..],
        &["node", "--require=/x/setup.js", "/a/bin/codex"][..],
        &["bun", "--preload", "/x/p.ts", "/a/opencode.js"][..],
        &["nodejs", "--inspect-port", "9229", "/a/bin/codex"][..],
    ] {
        let expected = if args[0] == "bun" { AgentKind::Opencode } else { AgentKind::Codex };
        assert_eq!(AgentKind::identify(None, args[0], &argv(args)), Some(expected), "{args:?}");
    }
}

#[test]
fn probe_inline_code_and_bare_runtimes_are_not_agents() {
    for args in [
        &["node", "--print", "claude"][..],
        &["node", "-p", "codex"][..],
        &["bun"][..],
        &["deno", "run"][..],
        &["node", "--require"][..],
    ] {
        assert_eq!(AgentKind::identify(None, args[0], &argv(args)), None, "{args:?}");
    }
}

#[test]
fn probe_every_listed_package_names_its_agent_on_either_separator() {
    for (folder, kind) in [
        ("@github/copilot", AgentKind::Copilot),
        ("@letta-ai/letta-code", AgentKind::Letta),
        ("mastracode", AgentKind::Mastracode),
        ("opencode-ai", AgentKind::Opencode),
    ] {
        let unix = format!("/usr/lib/node_modules/{folder}/dist/index.js");
        let windows = unix.replace('/', "\\");
        for script in [unix, windows] {
            assert_eq!(AgentKind::identify(None, "node", &argv(&["node", &script])), Some(kind), "{script}");
        }
    }
}

#[test]
fn probe_long_names_count_for_reporter_name_and_program() {
    for (long, kind) in [
        ("github-copilot", AgentKind::Copilot),
        ("qwen-code", AgentKind::Qwen),
        ("open-code", AgentKind::Opencode),
        ("letta-code", AgentKind::Letta),
    ] {
        assert_eq!(AgentKind::identify(Some(long), "zsh", &[]), Some(kind), "reporter {long}");
        assert_eq!(AgentKind::identify(None, long, &[]), Some(kind), "name {long}");
        assert_eq!(AgentKind::identify(None, "wrapper", &argv(&[&format!("/bin/{long}")])), Some(kind), "argv {long}");
    }
}

#[test]
fn probe_parse_stays_name_only() {
    assert_eq!(AgentKind::parse("/usr/bin/claude"), None);
    assert_eq!(AgentKind::parse("claude"), Some(AgentKind::Claude));
}
