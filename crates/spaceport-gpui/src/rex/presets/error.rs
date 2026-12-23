//! Why a preset was refused, and the problems a launch preview reports.

use std::io;

/// One reason a preset cannot be saved or launched. The store keeps only
/// shape problems; a preview adds the ones that depend on the saved devices
/// and on what this client can create today.
#[derive(Clone, Debug, PartialEq, Eq, thiserror::Error)]
pub enum Problem {
    #[error("Use 1 to 64 characters for the preset name, with no controls")]
    Name,
    #[error("Use 1 to 256 characters for the saved device, with no controls")]
    Device,
    #[error(
        "Use an absolute project directory of at most 4096 characters, with no controls, `.` or `..`"
    )]
    Directory,
    #[error("Use an agent name or path of at most 256 characters, with no controls")]
    Agent,
    #[error("Argument {index} has a control character or is longer than 4096 bytes")]
    Argument { index: usize },
    #[error("Use at most 64 arguments")]
    Arguments,
    #[error("Environment reference {index} must be a name such as PATH, never a value")]
    Environment { index: usize },
    #[error("Use at most 64 environment references")]
    EnvironmentCount,
    #[error("A split pane layout needs 2 to 8 panes")]
    Layout,
    #[error("No saved Rex device answers to {device}")]
    StaleDevice { device: String },
    #[error("More than one saved Rex device answers to {device}")]
    AmbiguousDevice { device: String },
    #[error("The project directory {directory} does not exist on this machine")]
    DirectoryMissing { directory: String },
    #[error("The project directory {directory} is not a directory")]
    DirectoryNotDirectory { directory: String },
    #[error("The project directory {directory} could not be inspected on this machine")]
    DirectoryUnreadable { directory: String },
    #[error("No agent {agent} is on PATH or at the path given on this machine")]
    AgentMissing { agent: String },
    #[error("Rex revision 31 cannot open a workspace in a project directory yet")]
    UnsupportedDirectory,
    #[error("Rex revision 31 cannot start an agent with this preset yet")]
    UnsupportedAgent,
    #[error("Rex revision 31 cannot pass agent arguments from a preset yet")]
    UnsupportedArguments,
    #[error("Rex revision 31 cannot set environment references from a preset yet")]
    UnsupportedEnvironment,
    #[error("Rex revision 31 cannot create a split layout from a preset yet")]
    UnsupportedLayout,
}

#[derive(Debug, thiserror::Error)]
pub enum Error {
    #[error("A preset with that name already exists")]
    Conflict,
    #[error(transparent)]
    Invalid(#[from] Problem),
    #[error("The preset list is full")]
    Limit,
    #[error("That preset is gone")]
    Missing,
    #[error("Could not access the preset file")]
    Io(#[from] io::Error),
    #[error("Could not read the preset format")]
    Json(#[from] serde_json::Error),
    #[error(transparent)]
    Hosts(#[from] crate::rex::hosts::Error),
    #[error("This Spaceport reads preset schema {expected}, not {found}")]
    Schema { expected: u32, found: u32 },
    #[error("Could not read or save presets")]
    State(#[from] spaceport_state_file::Error),
    #[error("Presets need a private Spaceport state file")]
    UnsafePath,
}
