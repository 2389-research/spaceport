use super::*;
use crate::device_tags::{MAX_TAG_CHARS, MAX_TAGS};
use control::{
    AppOp, BriefingOp, ConfigCommand, ControlCommand, Cursor, FontSize, HostOp, Invocation,
    RexDevicesCommand, RexOp, Size, Switch, TabOp, UiOp, WaitFor, WindowOp, WorkOp, WorkspaceOp,
};

fn parse(args: &[&str]) -> Result<Invocation, CliError> {
    LaunchOptions::parse(args.iter().copied()).map(|options| match options.mode {
        LaunchMode::Control(invocation) => invocation,
        mode => panic!("{args:?} parsed as {mode:?}"),
    })
}

fn command(args: &[&str]) -> ControlCommand {
    parse(args).unwrap().command
}

#[test]
fn global_options_apply_anywhere_after_the_command() {
    let invocation = parse(&["window", "--json", "list", "--window", "7"]).unwrap();
    assert_eq!(
        invocation,
        Invocation {
            command: ControlCommand::Window(WindowOp::List),
            json: true,
            window: Some(7),
        }
    );
    // A bare family runs its listing.
    assert_eq!(command(&["tab"]), ControlCommand::Tab(TabOp::List {}));
    assert_eq!(
        parse(&["window", "--window"]).unwrap_err(),
        CliError::MissingValue("--window")
    );
}

#[test]
fn help_wins_over_every_other_argument() {
    for (args, family) in [
        (&["ui", "--help"][..], "ui"),
        (&["notes", "set", "x", "-h"], "notes"),
    ] {
        assert_eq!(command(args), ControlCommand::Help(family), "{args:?}");
    }
}

#[test]
fn app_window_and_ui_commands() {
    assert_eq!(command(&["app", "quit"]), ControlCommand::App(AppOp::Quit));
    assert_eq!(
        command(&["window", "fullscreen", "off"]),
        ControlCommand::Window(WindowOp::Fullscreen {
            switch: Switch::Off
        })
    );
    assert_eq!(
        command(&["window", "size", "1200x800"]),
        ControlCommand::Window(WindowOp::Size {
            size: Some(Size {
                width: 1200,
                height: 800
            })
        })
    );
    assert_eq!(
        parse(&["window", "size", "12x8"]).unwrap_err(),
        CliError::InvalidValue("WIDTHxHEIGHT")
    );
    assert_eq!(
        command(&["ui", "sidebar"]),
        ControlCommand::Ui(UiOp::Sidebar {
            switch: Switch::Toggle
        })
    );
    assert_eq!(
        command(&["ui", "font-size", "-"]),
        ControlCommand::Ui(UiOp::FontSize {
            size: FontSize::Smaller
        })
    );
    assert_eq!(
        command(&["ui", "font-size", "14"]),
        ControlCommand::Ui(UiOp::FontSize {
            size: FontSize::Points { points: 14 }
        })
    );
    assert_eq!(
        parse(&["ui", "font-size", "99"]).unwrap_err(),
        CliError::InvalidValue("POINTS (8-48)")
    );
    assert_eq!(
        parse(&["app", "explode"]).unwrap_err(),
        CliError::UnknownCommand {
            family: "app",
            command: "explode".into()
        }
    );
}

#[test]
fn work_commands() {
    assert_eq!(
        command(&["notes", "set", "waiting", "on", "review"]),
        ControlCommand::Notes(WorkOp::SetNote {
            text: "waiting on review".into()
        })
    );
    for args in [
        &["scripts"][..],
        &["scripts", "list"],
        &["scripts", "setup"],
        &["scripts", "run"],
    ] {
        assert_eq!(
            parse(args).unwrap_err(),
            CliError::UnknownOption("scripts".into())
        );
    }
    assert_eq!(
        command(&["wait", "tab-closed", "4", "--timeout", "5"]),
        ControlCommand::Wait {
            what: WaitFor::TabClosed(4),
            timeout: 5
        }
    );
}

#[test]
fn host_and_settings_commands() {
    assert_eq!(
        command(&["ports", "forward", "3000"]),
        ControlCommand::Ports(HostOp::Forward { port: 3000 })
    );
    assert_eq!(
        parse(&["ports", "open", "0"]).unwrap_err(),
        CliError::InvalidValue("PORT")
    );
    assert_eq!(
        command(&["config", "set", "terminal.size", "14"]),
        ControlCommand::Config(ConfigCommand::Set {
            key: "terminal.size".into(),
            value: "14".into()
        })
    );
    assert_eq!(
        parse(&["config", "get", "a..b"]).unwrap_err(),
        CliError::InvalidValue("KEY")
    );
    assert_eq!(
        command(&["caffeine", "on", "--for", "30m"]),
        ControlCommand::Caffeine(control::CaffeineCommand::Set {
            switch: Switch::On,
            seconds: Some(1800)
        })
    );
    assert_eq!(
        command(&["caffeine"]),
        ControlCommand::Caffeine(control::CaffeineCommand::Status)
    );
    assert_eq!(
        parse(&["caffeine", "off", "--for", "1h"]).unwrap_err(),
        CliError::InvalidValue("--for with on or toggle")
    );
    assert_eq!(
        command(&[
            "events",
            "--kind",
            "tab-opened",
            "--kind",
            "note",
            "--wait",
            "5"
        ]),
        ControlCommand::Events {
            after: None,
            follow: false,
            wait: 5,
            kinds: vec![control::EventKind::TabOpened, control::EventKind::Note],
        }
    );
    assert_eq!(
        parse(&["events", "--kind", "nope"]).unwrap_err(),
        CliError::InvalidValue("--kind")
    );
    assert_eq!(
        parse(&["logs", "extra"]).unwrap_err(),
        CliError::Unexpected {
            command: "logs",
            argument: "extra".into()
        }
    );
}

#[test]
fn an_events_cursor_names_its_app_run() {
    assert_eq!(
        command(&["events", "--after", "77:12"]),
        ControlCommand::Events {
            after: Some(Cursor {
                instance: Some(77),
                seq: 12
            }),
            follow: false,
            wait: 0,
            kinds: Vec::new(),
        }
    );
    let ControlCommand::Events { after, .. } = command(&["events", "--after", "12"]) else {
        panic!("not events");
    };
    assert_eq!(
        after.map(|cursor| cursor.to_string()).as_deref(),
        Some("12")
    );
    assert_eq!(
        parse(&["events", "--after", "x:1"]).unwrap_err(),
        CliError::InvalidValue("--after")
    );
}

#[test]
fn mute_commands() {
    assert_eq!(
        command(&["host", "mute", "studio"]),
        ControlCommand::Host(HostOp::Mute {
            host: Some("studio".into()),
            muted: true
        })
    );
    assert_eq!(
        command(&["host", "unmute"]),
        ControlCommand::Host(HostOp::Mute {
            host: None,
            muted: false
        })
    );
    for (words, expected) in [
        (&["worktree"][..], WorkOp::MuteStatus),
        (&["worktree", "status"], WorkOp::MuteStatus),
        (&["worktree", "mute"], WorkOp::Mute { muted: true }),
        (&["worktree", "unmute"], WorkOp::Mute { muted: false }),
    ] {
        assert_eq!(command(words), ControlCommand::Worktree(expected));
    }
    assert!(parse(&["worktree", "silence"]).is_err());
}

#[test]
fn briefing_names_the_pane_it_reports_on_and_the_boundary_it_marks_through() {
    assert_eq!(
        command(&["briefing", "status", "w1:p1"]),
        ControlCommand::Briefing(BriefingOp::Status {
            pane_id: "w1:p1".into(),
        })
    );
    assert_eq!(
        command(&["briefing", "status", "w1:p1", "--json"]),
        ControlCommand::Briefing(BriefingOp::Status {
            pane_id: "w1:p1".into(),
        })
    );
    assert_eq!(
        command(&["briefing", "mark", "w1:p1", "--through", "7:3"]),
        ControlCommand::Briefing(BriefingOp::Mark {
            pane_id: "w1:p1".into(),
            through: "7:3".into(),
        })
    );
    assert_eq!(
        command(&["briefing", "mark", "w1:p1", "--through", "0:0", "--json"]),
        ControlCommand::Briefing(BriefingOp::Mark {
            pane_id: "w1:p1".into(),
            through: "0:0".into(),
        })
    );
    // A target and the boundary it reviewed are both required: nothing stands
    // in for the focused pane, and the newest fact the window holds is not what
    // a caller read.
    for words in [
        &["briefing"][..],
        &["briefing", ""],
        &["briefing", "status"],
        &["briefing", "status", ""],
        &["briefing", "mark"],
        &["briefing", "mark", "w1:p1"],
        &["briefing", "mark", "", "--through", "7:3"],
        &["briefing", "mark", "w1:p1", "--through"],
        &["briefing", "mark", "w1:p1", "--through", "7"],
        &["briefing", "mark", "w1:p1", "--through", "a:b"],
        &["briefing", "mark", "w1:p1", "--through", "0:1"],
        &["briefing", "mark", "w1:p1", "--through", "7:3", "extra"],
    ] {
        assert!(parse(words).is_err(), "{words:?}");
    }
    assert_eq!(
        parse(&["briefing", "mark", "w1:p1", "--through", "7"]).unwrap_err(),
        CliError::InvalidValue("--through")
    );
    assert_eq!(
        parse(&["briefing", "mark", "w1:p1"]).unwrap_err(),
        CliError::MissingArgument {
            command: "briefing",
            what: "BOUNDARY (--through)"
        }
    );
}

#[test]
fn briefing_opens_the_pane_it_names() {
    assert_eq!(
        command(&["briefing", "open", "w1:p1"]),
        ControlCommand::Briefing(BriefingOp::Open {
            pane_id: "w1:p1".into(),
        })
    );
    assert_eq!(
        command(&["briefing", "open", "w1:p1", "--json", "--window", "4"]),
        ControlCommand::Briefing(BriefingOp::Open {
            pane_id: "w1:p1".into(),
        })
    );
    // A target is required, and nothing stands in for the focused pane.
    for words in [
        &["briefing", "open"][..],
        &["briefing", "open", ""],
        &["briefing", "open", "w1:p1", "extra"],
        &["briefing", "focus", "w1:p1"],
    ] {
        assert!(parse(words).is_err(), "{words:?}");
    }
}

#[test]
fn host_tag_takes_a_host_and_any_number_of_tags() {
    assert_eq!(
        command(&["host", "tag", "devbox", "work", "client acme"]),
        ControlCommand::Host(HostOp::Tag {
            id: "devbox".into(),
            tags: vec!["work".into(), "client acme".into()],
        })
    );
    assert_eq!(
        command(&["host", "tag", "devbox"]),
        ControlCommand::Host(HostOp::Tag {
            id: "devbox".into(),
            tags: Vec::new(),
        })
    );
    assert!(parse(&["host", "tag"]).is_err());
}

#[test]
fn host_tag_refuses_what_the_sidebar_would_cut_instead_of_cutting_it() {
    let mut too_many: Vec<String> = ["host", "tag", "devbox"].map(str::to_owned).to_vec();
    too_many.extend((0..=MAX_TAGS).map(|tag| format!("tag {tag}")));
    let too_many: Vec<&str> = too_many.iter().map(String::as_str).collect();
    let refused = parse(&too_many).unwrap_err();
    assert_eq!(refused, CliError::TagLimit);
    assert_eq!(
        refused.to_string(),
        format!("At most {MAX_TAGS} tags of {MAX_TAG_CHARS} characters each")
    );

    let longest = "x".repeat(MAX_TAG_CHARS);
    assert_eq!(
        command(&["host", "tag", "devbox", &longest]),
        ControlCommand::Host(HostOp::Tag {
            id: "devbox".into(),
            tags: vec![longest.clone()],
        })
    );
    let past = format!("{longest}x");
    assert_eq!(
        parse(&["host", "tag", "devbox", &past]).unwrap_err(),
        CliError::TagLimit
    );
    // Whitespace collapses before the length counts, as the sidebar reads it.
    assert!(parse(&["host", "tag", "devbox", "client     acme"]).is_ok());
}

#[test]
fn window_focus_acts_in_the_window_it_names() {
    // The operation carries no ID: the argument is the target window, and
    // wins over `--window`.
    for args in [
        &["window", "focus", "7"][..],
        &["window", "focus", "7", "--window", "3"],
        &["window", "--window", "3", "focus", "7"],
    ] {
        assert_eq!(
            parse(args).unwrap(),
            Invocation {
                command: ControlCommand::Window(WindowOp::Focus),
                json: false,
                window: Some(7),
            },
            "{args:?}"
        );
    }
    assert_eq!(
        parse(&["window", "focus", "x", "--window", "3"]).unwrap_err(),
        CliError::InvalidValue("ID")
    );
}

#[test]
fn clearing_a_note_sets_empty_text() {
    assert_eq!(
        command(&["notes", "clear"]),
        ControlCommand::Notes(WorkOp::SetNote {
            text: String::new()
        })
    );
    assert_eq!(
        parse(&["notes", "clear", "now"]).unwrap_err(),
        CliError::Unexpected {
            command: "notes",
            argument: "now".into()
        }
    );
}

#[test]
fn workspace_move_names_its_direction() {
    assert_eq!(
        command(&["workspace", "move", "up"]),
        ControlCommand::Workspace(WorkspaceOp::MoveUp)
    );
    assert_eq!(
        command(&["workspace", "move", "down", "--json", "--window", "2"]),
        ControlCommand::Workspace(WorkspaceOp::MoveDown)
    );
    assert_eq!(
        parse(&["workspace"]).unwrap_err(),
        CliError::InvalidValue("move")
    );
    for args in [
        &["workspace", "move"][..],
        &["workspace", "move", "sideways"],
    ] {
        assert_eq!(
            parse(args).unwrap_err(),
            CliError::InvalidValue("up|down"),
            "{args:?}"
        );
    }
    assert_eq!(
        parse(&["workspace", "rename"]).unwrap_err(),
        CliError::UnknownCommand {
            family: "workspace",
            command: "rename".into(),
        }
    );
    assert_eq!(
        parse(&["workspace", "move", "up", "extra"]).unwrap_err(),
        CliError::Unexpected {
            command: "workspace",
            argument: "extra".into(),
        }
    );
}

#[test]
fn rex_doctor_names_one_device_or_the_fleet_and_probes_only_when_asked() {
    assert_eq!(
        command(&["rex", "doctor"]),
        ControlCommand::Rex(RexOp::Doctor {
            device: None,
            probe: false,
        })
    );
    assert_eq!(
        command(&["rex", "doctor", "--device", "d2", "--probe", "--json"]),
        ControlCommand::Rex(RexOp::Doctor {
            device: Some("d2".into()),
            probe: true,
        })
    );
    // A saved address may be typed here; only the report keeps it out.
    assert_eq!(
        command(&["rex", "doctor", "--device", "unix:///run/user/501/rex.sock"]),
        ControlCommand::Rex(RexOp::Doctor {
            device: Some("unix:///run/user/501/rex.sock".into()),
            probe: false,
        })
    );
    assert_eq!(
        parse(&["rex", "doctor", "extra"]).unwrap_err(),
        CliError::Unexpected {
            command: "rex",
            argument: "extra".into(),
        }
    );
    assert_eq!(
        parse(&["rex", "doctor", "--device"]).unwrap_err(),
        CliError::MissingValue("--device")
    );
    assert_eq!(
        parse(&["rex"]).unwrap_err(),
        CliError::InvalidValue(
            "list|agents|watch|attention|acknowledge|snooze|focus|receipt|move-tab|end|doctor|preset|devices"
        )
    );
}

#[test]
fn rex_end_asks_for_one_session_and_an_optional_target() {
    assert_eq!(
        command(&["rex", "end", "s1"]),
        ControlCommand::Rex(RexOp::End {
            session_id: "s1".into(),
            target: None,
        })
    );
    assert_eq!(
        command(&[
            "rex", "end", "s1", "--target", "lab", "--json", "--window", "4"
        ]),
        ControlCommand::Rex(RexOp::End {
            session_id: "s1".into(),
            target: Some("lab".into()),
        })
    );
    assert_eq!(
        parse(&["rex", "end"]).unwrap_err(),
        CliError::MissingArgument {
            command: "rex",
            what: "SESSION_ID",
        }
    );
    assert_eq!(
        parse(&["rex", "end", "s1", "--target"]).unwrap_err(),
        CliError::MissingValue("--target")
    );
}

#[test]
fn rex_move_tab_takes_the_workspace_the_tab_and_its_destination() {
    assert_eq!(
        command(&["rex", "move-tab", "s1", "w1", "s2"]),
        ControlCommand::Rex(RexOp::MoveTab {
            session_id: "s1".into(),
            window_id: "w1".into(),
            to_session_id: "s2".into(),
            target: None,
        })
    );
    // The target is a flag, so it is read before the three IDs and never
    // mistaken for one of them.
    assert_eq!(
        command(&["rex", "move-tab", "s1", "w1", "s2", "--target", "lab"]),
        ControlCommand::Rex(RexOp::MoveTab {
            session_id: "s1".into(),
            window_id: "w1".into(),
            to_session_id: "s2".into(),
            target: Some("lab".into()),
        })
    );
    for (argv, what) in [
        (vec!["rex", "move-tab"], "SESSION_ID"),
        (vec!["rex", "move-tab", "s1"], "WINDOW_ID"),
        (vec!["rex", "move-tab", "s1", "w1"], "TO_SESSION_ID"),
    ] {
        assert_eq!(
            parse(&argv).unwrap_err(),
            CliError::MissingArgument {
                command: "rex",
                what,
            }
        );
    }
}

#[test]
fn rex_agents_reads_state_and_target_filters_before_the_query() {
    use crate::rex::fleet::StateFilter;
    assert_eq!(
        command(&["rex", "agents"]),
        ControlCommand::RexAgents {
            query: None,
            state: None,
            target: None,
        }
    );
    assert_eq!(
        command(&[
            "rex",
            "agents",
            "--state",
            "no-report",
            "--target",
            "lab",
            "approval",
            "--json"
        ]),
        ControlCommand::RexAgents {
            query: Some("approval".into()),
            state: Some(StateFilter::NoReport),
            target: Some("lab".into()),
        }
    );
    assert_eq!(
        parse(&["rex", "agents", "--state", "bogus"]).unwrap_err(),
        CliError::InvalidValue("--state")
    );
    assert_eq!(
        parse(&["rex", "agents", "--state"]).unwrap_err(),
        CliError::MissingValue("--state")
    );
}

#[test]
fn rex_receipt_asks_for_the_last_workspace_outcome_and_nothing_else() {
    assert_eq!(
        command(&["rex", "receipt"]),
        ControlCommand::Rex(RexOp::Receipt {})
    );
    assert_eq!(
        command(&["rex", "receipt", "--json", "--window", "7"]),
        ControlCommand::Rex(RexOp::Receipt {})
    );
    // A receipt names no session: only the app's own record answers it.
    assert_eq!(
        parse(&["rex", "receipt", "s1"]).unwrap_err(),
        CliError::Unexpected {
            command: "rex",
            argument: "s1".into(),
        }
    );
}

#[test]
fn rex_has_no_inspect_sanitize_or_replay_verbs() {
    for verb in ["inspect", "sanitize", "replay"] {
        assert_eq!(
            parse(&["rex", verb, "capture.json"]).unwrap_err(),
            CliError::UnknownCommand {
                family: "rex",
                command: verb.into(),
            },
            "{verb}"
        );
    }
}

#[test]
fn rex_watch_resumes_from_a_cursor_and_refuses_one_it_cannot_read() {
    assert_eq!(
        command(&["rex", "watch"]),
        ControlCommand::RexWatch {
            after: None,
            wait: control::REX_WATCH_WAIT,
            jsonl: false,
        }
    );
    assert_eq!(
        command(&["rex", "watch", "--after", "1699:7", "--wait", "30"]),
        ControlCommand::RexWatch {
            after: Some(Cursor {
                instance: Some(1699),
                seq: 7,
            }),
            wait: 30,
            jsonl: false,
        }
    );
    // A cursor written without its app run resumes where this one says.
    assert_eq!(
        command(&["rex", "watch", "--jsonl"]),
        ControlCommand::RexWatch {
            after: None,
            wait: control::REX_WATCH_WAIT,
            jsonl: true,
        }
    );
    assert_eq!(
        command(&["rex", "watch", "--after", "7"]),
        ControlCommand::RexWatch {
            after: Some(Cursor {
                instance: None,
                seq: 7,
            }),
            wait: control::REX_WATCH_WAIT,
            jsonl: false,
        }
    );
    for (args, error) in [
        (
            &["rex", "watch", "--after", "x"][..],
            CliError::InvalidValue("--after"),
        ),
        (
            &["rex", "watch", "--after", "1:x"],
            CliError::InvalidValue("--after"),
        ),
        // A watch that could not wait would ask again at once.
        (
            &["rex", "watch", "--wait", "0"],
            CliError::InvalidValue("--wait"),
        ),
        (
            &["rex", "watch", "--wait"],
            CliError::MissingValue("--wait"),
        ),
        (
            &["rex", "watch", "extra"],
            CliError::Unexpected {
                command: "rex",
                argument: "extra".into(),
            },
        ),
    ] {
        assert_eq!(parse(args).unwrap_err(), error, "{args:?}");
    }
}

#[test]
fn rex_preset_commands_keep_each_agent_argument_apart() {
    use control::{PresetCommand, PresetDirection, PresetDraft, PresetLayout};

    assert_eq!(
        command(&["rex", "preset"]),
        ControlCommand::RexPreset(PresetCommand::List)
    );
    assert_eq!(
        command(&["rex", "preset", "show", "spaceport"]),
        ControlCommand::RexPreset(PresetCommand::Show {
            name: "spaceport".into()
        })
    );
    assert_eq!(
        command(&[
            "rex",
            "preset",
            "add",
            "spaceport",
            "--device",
            "Lab",
            "--directory",
            "/Users/alex/My Project",
            "--agent",
            "claude",
            "--arg",
            "--model",
            "--arg",
            "opus 4",
            "--env",
            "RUST_LOG",
            "--env",
            "SPACEPORT_ENV",
            "--layout",
            "columns",
            "--panes",
            "2",
        ]),
        ControlCommand::RexPreset(PresetCommand::Add(PresetDraft {
            agent: Some("claude".into()),
            arguments: vec!["--model".into(), "opus 4".into()],
            device: "Lab".into(),
            directory: Some("/Users/alex/My Project".into()),
            environment: vec!["RUST_LOG".into(), "SPACEPORT_ENV".into()],
            layout: PresetLayout::Split {
                direction: PresetDirection::Columns,
                panes: 2,
            },
            name: "spaceport".into(),
        }))
    );
    // `edit` replaces the whole record, so an omitted layout is the default.
    assert_eq!(
        command(&["rex", "preset", "edit", "docs", "--device", "alex@lab"]),
        ControlCommand::RexPreset(PresetCommand::Edit(PresetDraft {
            agent: None,
            arguments: Vec::new(),
            device: "alex@lab".into(),
            directory: None,
            environment: Vec::new(),
            layout: PresetLayout::Single,
            name: "docs".into(),
        }))
    );
    assert_eq!(
        command(&["rex", "preset", "remove", "docs"]),
        ControlCommand::RexPreset(PresetCommand::Remove {
            name: "docs".into()
        })
    );
    assert_eq!(
        command(&["rex", "preset", "validate", "docs"]),
        ControlCommand::RexPreset(PresetCommand::Validate {
            name: "docs".into()
        })
    );
    // A launch names one preset, and that name is the whole command.
    assert_eq!(
        command(&["rex", "preset", "launch", "docs"]),
        ControlCommand::RexPreset(PresetCommand::Launch {
            name: "docs".into()
        })
    );
    assert_eq!(
        parse(&["rex", "preset", "launch"]).unwrap_err(),
        CliError::MissingArgument {
            command: "rex",
            what: "NAME",
        }
    );
}

#[test]
fn rex_preset_layout_options_refuse_a_mismatch() {
    for (args, error) in [
        (
            &[
                "rex", "preset", "add", "x", "--device", "Lab", "--layout", "single", "--panes",
                "2",
            ][..],
            CliError::InvalidValue("--panes"),
        ),
        (
            &[
                "rex", "preset", "add", "x", "--device", "Lab", "--layout", "columns",
            ],
            CliError::MissingValue("--panes"),
        ),
        (
            &[
                "rex", "preset", "add", "x", "--device", "Lab", "--panes", "2",
            ],
            CliError::MissingValue("--layout"),
        ),
        (
            &[
                "rex", "preset", "add", "x", "--device", "Lab", "--layout", "grid", "--panes", "2",
            ],
            CliError::InvalidValue("--layout"),
        ),
        (
            &["rex", "preset", "add", "x"],
            CliError::MissingValue("--device"),
        ),
    ] {
        assert_eq!(parse(args).unwrap_err(), error, "{args:?}");
    }
}

#[test]
fn rex_device_commands_name_one_saved_device_each() {
    assert_eq!(
        command(&["rex", "devices"]),
        ControlCommand::RexDevices(RexDevicesCommand::List)
    );
    assert_eq!(
        command(&["rex", "devices", "list"]),
        ControlCommand::RexDevices(RexDevicesCommand::List)
    );
    assert_eq!(
        command(&["rex", "devices", "show", "Lab"]),
        ControlCommand::RexDevices(RexDevicesCommand::Show {
            device: "Lab".into()
        })
    );
    // A name is one argument, so a rename takes the words it was quoted into.
    assert_eq!(
        command(&["rex", "devices", "rename", "alex@lab", "Test bench"]),
        ControlCommand::RexDevices(RexDevicesCommand::Rename {
            device: "alex@lab".into(),
            label: "Test bench".into(),
        })
    );
    assert_eq!(
        command(&["rex", "devices", "forget", "Lab"]),
        ControlCommand::RexDevices(RexDevicesCommand::Forget {
            device: "Lab".into()
        })
    );
    assert_eq!(
        command(&["rex", "devices", "automatic", "Lab", "on"]),
        ControlCommand::RexDevices(RexDevicesCommand::Automatic {
            device: "Lab".into(),
            on: true,
        })
    );
    assert_eq!(
        command(&["rex", "devices", "automatic", "Lab", "off"]),
        ControlCommand::RexDevices(RexDevicesCommand::Automatic {
            device: "Lab".into(),
            on: false,
        })
    );
    assert_eq!(
        command(&["rex", "devices", "move", "Lab", "down"]),
        ControlCommand::RexDevices(RexDevicesCommand::Move {
            device: "Lab".into(),
            up: false,
        })
    );
    assert_eq!(
        command(&["rex", "devices", "disable", "Lab"]),
        ControlCommand::RexDevices(RexDevicesCommand::Disable {
            device: "Lab".into()
        })
    );
    assert_eq!(
        command(&["rex", "devices", "enable", "Lab"]),
        ControlCommand::RexDevices(RexDevicesCommand::Enable {
            device: "Lab".into()
        })
    );
    assert_eq!(
        command(&["rex", "devices", "readdress", "Lab", "alex@bench"]),
        ControlCommand::RexDevices(RexDevicesCommand::Readdress {
            address: "alex@bench".into(),
            device: "Lab".into(),
        })
    );
}

#[test]
fn rex_device_commands_refuse_what_they_cannot_read() {
    for (args, error) in [
        (
            &["rex", "devices", "show"][..],
            CliError::MissingArgument {
                command: "rex",
                what: "DEVICE",
            },
        ),
        (
            &["rex", "devices", "rename", "Lab"],
            CliError::MissingArgument {
                command: "rex",
                what: "NAME",
            },
        ),
        // A preference is set, never toggled: a caller that does not say which
        // way it wants leaves the saved device alone.
        (
            &["rex", "devices", "automatic", "Lab", "toggle"],
            CliError::InvalidValue("on|off"),
        ),
        (
            &["rex", "devices", "automatic", "Lab"],
            CliError::MissingArgument {
                command: "rex",
                what: "on|off",
            },
        ),
        (
            &["rex", "devices", "move", "Lab", "sideways"],
            CliError::InvalidValue("up|down"),
        ),
        (
            &["rex", "devices", "remove", "Lab"],
            CliError::UnknownCommand {
                family: "rex devices",
                command: "remove".into(),
            },
        ),
        (
            &["rex", "devices", "disable"],
            CliError::MissingArgument {
                command: "rex",
                what: "DEVICE",
            },
        ),
        (
            &["rex", "devices", "enable"],
            CliError::MissingArgument {
                command: "rex",
                what: "DEVICE",
            },
        ),
        (
            &["rex", "devices", "readdress", "Lab"],
            CliError::MissingArgument {
                command: "rex",
                what: "ADDRESS",
            },
        ),
    ] {
        assert_eq!(parse(args).unwrap_err(), error, "{args:?}");
    }
}
