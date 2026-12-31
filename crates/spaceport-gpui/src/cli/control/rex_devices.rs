//! `spaceport rex devices`: the saved Rex devices this machine keeps, and the
//! one change a command line makes to one of them. Every verb but `propose`
//! works from the file alone; `propose` asks the running app.

use super::{Args, CliError};

/// What to read or change in the saved Rex device catalog.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) enum RexDevicesCommand {
    /// Whether Spaceport connects the device by itself after a restart.
    Automatic {
        device: String,
        on: bool,
    },
    /// Ask the running app to open one saved SSH device and report what it
    /// requested and observed.
    Connect {
        device: String,
        expected_account: String,
        expected_host_id: String,
    },
    /// Ask the running app to end one saved device's local connection, leaving
    /// its remote terminal and its saved record alone.
    Detach {
        device: String,
        expected_account: String,
        expected_host_id: String,
    },
    /// Keep a saved device without opening it, or let it be opened again.
    Disable {
        device: String,
    },
    Enable {
        device: String,
    },
    Forget {
        device: String,
    },
    List,
    /// One place up or down the order Spaceport opens the saved devices in.
    Move {
        device: String,
        up: bool,
    },
    /// Ask the running app to show its Add Device confirmation for a verified
    /// SSH alias, and report what the person did with it.
    Propose {
        alias: String,
        expected_account: String,
        expected_host_id: String,
        label: String,
    },
    /// A new address for a saved device, verified as the same server first.
    Readdress {
        address: String,
        device: String,
    },
    Rename {
        device: String,
        label: String,
    },
    Show {
        device: String,
    },
}

pub(super) fn devices(args: &mut Args) -> Result<RexDevicesCommand, CliError> {
    let Some(verb) = args.verb() else {
        return Ok(RexDevicesCommand::List);
    };
    Ok(match verb.to_str() {
        Some("list") => RexDevicesCommand::List,
        Some("show") => RexDevicesCommand::Show {
            device: args.required_text("DEVICE")?,
        },
        Some("rename") => RexDevicesCommand::Rename {
            device: args.required_text("DEVICE")?,
            label: args.required_text("NAME")?,
        },
        Some("forget") => RexDevicesCommand::Forget {
            device: args.required_text("DEVICE")?,
        },
        Some("disable") => RexDevicesCommand::Disable {
            device: args.required_text("DEVICE")?,
        },
        Some("enable") => RexDevicesCommand::Enable {
            device: args.required_text("DEVICE")?,
        },
        Some("automatic") => {
            let device = args.required_text("DEVICE")?;
            RexDevicesCommand::Automatic {
                device,
                on: switch(args.required_text("on|off")?)?,
            }
        }
        Some("move") => {
            let device = args.required_text("DEVICE")?;
            RexDevicesCommand::Move {
                device,
                up: direction(args.required_text("up|down")?)?,
            }
        }
        Some("connect") => {
            // The flags are read first: none of their values is the device.
            let expected_host_id = required(args, "--expected-host-id")?;
            let expected_account = required(args, "--expected-account")?;
            RexDevicesCommand::Connect {
                device: args.required_text("DEVICE")?,
                expected_account,
                expected_host_id,
            }
        }
        Some("detach") => {
            let expected_host_id = required(args, "--expected-host-id")?;
            let expected_account = required(args, "--expected-account")?;
            RexDevicesCommand::Detach {
                device: args.required_text("DEVICE")?,
                expected_account,
                expected_host_id,
            }
        }
        Some("propose") => {
            // The flags are read first: none of their values is the alias.
            let label = required(args, "--label")?;
            let expected_host_id = required(args, "--expected-host-id")?;
            let expected_account = required(args, "--expected-account")?;
            RexDevicesCommand::Propose {
                alias: args.required_text("ALIAS")?,
                expected_account,
                expected_host_id,
                label,
            }
        }
        Some("readdress") => RexDevicesCommand::Readdress {
            device: args.required_text("DEVICE")?,
            address: args.required_text("ADDRESS")?,
        },
        _ => return Err(super::unknown("rex devices", verb)),
    })
}

/// `on` or `off`, which are the only two words a stored preference takes.
fn switch(word: String) -> Result<bool, CliError> {
    match word.as_str() {
        "on" => Ok(true),
        "off" => Ok(false),
        _ => Err(CliError::InvalidValue("on|off")),
    }
}

fn direction(word: String) -> Result<bool, CliError> {
    match word.as_str() {
        "up" => Ok(true),
        "down" => Ok(false),
        _ => Err(CliError::InvalidValue("up|down")),
    }
}

/// One option a propose names its destination by; all four are required.
fn required(args: &mut Args, flag: &'static str) -> Result<String, CliError> {
    args.text_option(flag)?.ok_or(CliError::MissingValue(flag))
}
