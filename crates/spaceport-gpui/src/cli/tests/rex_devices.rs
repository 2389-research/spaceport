// ABOUTME: Check the saved-device command lines parse into one typed verb each.
// ABOUTME: Refuse a missing device, name, direction or proposal expectation before any action.
use super::*;
use crate::cli::control::{ControlCommand, Invocation, RexDevicesCommand};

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
fn rex_device_propose_names_the_alias_label_and_expected_identity() {
    // The proposed destination names its alias and expects the identity that
    // alias has to answer with; the options may come before or after it.
    let proposed = ControlCommand::RexDevices(RexDevicesCommand::Propose {
        alias: "alex@lab".into(),
        expected_account: "alex".into(),
        expected_host_id: "machine".into(),
        label: "Lab".into(),
    });
    assert_eq!(
        command(&[
            "rex",
            "devices",
            "propose",
            "alex@lab",
            "--label",
            "Lab",
            "--expected-host-id",
            "machine",
            "--expected-account",
            "alex",
        ]),
        proposed
    );
    assert_eq!(
        command(&[
            "rex",
            "devices",
            "propose",
            "--label",
            "Lab",
            "--expected-host-id",
            "machine",
            "--expected-account",
            "alex",
            "alex@lab",
        ]),
        proposed
    );
    let invocation = parse(&[
        "rex",
        "devices",
        "propose",
        "alex@lab",
        "--label",
        "Lab",
        "--expected-host-id",
        "machine",
        "--expected-account",
        "alex",
        "--json",
    ])
    .unwrap();
    assert!(invocation.json);
    assert_eq!(invocation.command, proposed);
}

#[test]
fn rex_device_connect_and_detach_name_the_device_and_expected_identity() {
    // A live connect or detach names one saved device and the identity it has
    // to answer with; the options may come before or after the device.
    let connect = ControlCommand::RexDevices(RexDevicesCommand::Connect {
        device: "Lab".into(),
        expected_account: "alex".into(),
        expected_host_id: "machine".into(),
    });
    let detach = ControlCommand::RexDevices(RexDevicesCommand::Detach {
        device: "Lab".into(),
        expected_account: "alex".into(),
        expected_host_id: "machine".into(),
    });
    for verb in ["connect", "detach"] {
        let target = if verb == "connect" {
            connect.clone()
        } else {
            detach.clone()
        };
        assert_eq!(
            command(&[
                "rex",
                "devices",
                verb,
                "Lab",
                "--expected-host-id",
                "machine",
                "--expected-account",
                "alex",
            ]),
            target
        );
        assert_eq!(
            command(&[
                "rex",
                "devices",
                verb,
                "--expected-host-id",
                "machine",
                "--expected-account",
                "alex",
                "Lab",
            ]),
            target
        );
        let invocation = parse(&[
            "rex",
            "devices",
            verb,
            "Lab",
            "--expected-host-id",
            "machine",
            "--expected-account",
            "alex",
            "--json",
        ])
        .unwrap();
        assert!(invocation.json);
        assert_eq!(invocation.command, target);
    }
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
        // A proposal names all four parts: the alias, the label to save it
        // under and the identity it must answer with.
        (
            &["rex", "devices", "propose", "alex@lab"],
            CliError::MissingValue("--label"),
        ),
        (
            &["rex", "devices", "propose", "alex@lab", "--label", "Lab"],
            CliError::MissingValue("--expected-host-id"),
        ),
        (
            &[
                "rex",
                "devices",
                "propose",
                "alex@lab",
                "--label",
                "Lab",
                "--expected-host-id",
                "machine",
            ],
            CliError::MissingValue("--expected-account"),
        ),
        (
            &[
                "rex",
                "devices",
                "propose",
                "--label",
                "Lab",
                "--expected-host-id",
                "machine",
                "--expected-account",
                "alex",
            ],
            CliError::MissingArgument {
                command: "rex",
                what: "ALIAS",
            },
        ),
    ] {
        assert_eq!(parse(args).unwrap_err(), error, "{args:?}");
    }
}

#[test]
fn rex_device_connect_and_detach_refuse_what_they_cannot_read() {
    let cases: [(&[&str], CliError); 6] = [
        // A connect or detach names all three: the saved device and the
        // identity it has to answer with.
        (
            &["rex", "devices", "connect", "Lab"],
            CliError::MissingValue("--expected-host-id"),
        ),
        (
            &[
                "rex",
                "devices",
                "connect",
                "Lab",
                "--expected-host-id",
                "machine",
            ],
            CliError::MissingValue("--expected-account"),
        ),
        (
            &[
                "rex",
                "devices",
                "connect",
                "--expected-host-id",
                "machine",
                "--expected-account",
                "alex",
            ],
            CliError::MissingArgument {
                command: "rex",
                what: "DEVICE",
            },
        ),
        (
            &["rex", "devices", "detach", "Lab"],
            CliError::MissingValue("--expected-host-id"),
        ),
        (
            &[
                "rex",
                "devices",
                "detach",
                "Lab",
                "--expected-host-id",
                "machine",
            ],
            CliError::MissingValue("--expected-account"),
        ),
        (
            &[
                "rex",
                "devices",
                "detach",
                "--expected-host-id",
                "machine",
                "--expected-account",
                "alex",
            ],
            CliError::MissingArgument {
                command: "rex",
                what: "DEVICE",
            },
        ),
    ];
    for (args, error) in cases {
        assert_eq!(parse(args).unwrap_err(), error, "{args:?}");
    }
}
