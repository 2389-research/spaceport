//! The versioned preset record, its shape checks, and the plan it resolves to.
//!
//! A preset is a file record, so it never holds an environment value: it names
//! the variables the device should read by itself. Every optional step is kept
//! here even before Rex can create it, and the preview names the steps this
//! client supports now.

use super::{Local, Located, Problem};
use serde::{Deserialize, Serialize, Serializer};
use spaceport_client::text::unsafe_char;

pub(crate) const SCHEMA: u32 = 1;
pub(crate) const MAX_PRESETS: usize = 128;
const MAX_NAME: usize = 64;
const MAX_DEVICE: usize = 256;
const MAX_DIRECTORY: usize = 4096;
const MAX_AGENT: usize = 256;
const MAX_ARGUMENTS: usize = 64;
const MAX_ARGUMENT: usize = 4096;
const MAX_ENVIRONMENT: usize = 64;
const MAX_ENVIRONMENT_NAME: usize = 128;
const MAX_PANES: u8 = 8;

/// A named project workspace. `device` names a saved Rex label or its saved
/// target; the catalog resolves it, so a rename makes the binding stale rather
/// than silently following another device.
#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct Preset {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub(crate) agent: Option<String>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub(crate) arguments: Vec<String>,
    pub(crate) device: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub(crate) directory: Option<String>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub(crate) environment: Vec<String>,
    #[serde(default)]
    pub(crate) layout: Layout,
    pub(crate) name: String,
}

impl Preset {
    pub(crate) fn validate(&self) -> Result<(), Problem> {
        if !valid_name(&self.name) {
            return Err(Problem::Name);
        }
        if !valid_text(&self.device, MAX_DEVICE) || self.device.trim() != self.device {
            return Err(Problem::Device);
        }
        if let Some(directory) = &self.directory
            && !valid_directory(directory)
        {
            return Err(Problem::Directory);
        }
        if let Some(agent) = &self.agent
            && (!valid_text(agent, MAX_AGENT) || agent.trim() != agent)
        {
            return Err(Problem::Agent);
        }
        if self.arguments.len() > MAX_ARGUMENTS {
            return Err(Problem::Arguments);
        }
        for (index, argument) in self.arguments.iter().enumerate() {
            if argument.len() > MAX_ARGUMENT || argument.chars().any(unsafe_char) {
                return Err(Problem::Argument { index });
            }
        }
        if self.environment.len() > MAX_ENVIRONMENT {
            return Err(Problem::EnvironmentCount);
        }
        for (index, name) in self.environment.iter().enumerate() {
            if !valid_environment_name(name) || self.environment[..index].contains(name) {
                return Err(Problem::Environment { index });
            }
        }
        self.layout.validate()
    }

    /// The destination this preset resolves to, the steps it asks for, and the
    /// reasons today's client cannot run it. Saving keeps every step; preview
    /// refuses rather than dropping the ones Rex revision 31 lacks, and adds
    /// what `local` holds at this machine's end of the directory and agent.
    pub(crate) fn preview(&self, devices: &[DeviceRef<'_>], local: &dyn Local) -> Preview {
        let matches: Vec<&DeviceRef<'_>> = devices
            .iter()
            .filter(|device| device.label == self.device || device.target == self.device)
            .collect();
        let mut problems = Vec::new();
        let (device, target) = match matches.as_slice() {
            [] => {
                problems.push(Problem::StaleDevice {
                    device: self.device.clone(),
                });
                (None, None)
            }
            [one] => (Some(one.label.to_owned()), Some(one.target.to_owned())),
            _ => {
                problems.push(Problem::AmbiguousDevice {
                    device: self.device.clone(),
                });
                (None, None)
            }
        };
        let mut steps = vec![PlanStep {
            name: "workspace",
            supported: true,
        }];
        if let Some(directory) = &self.directory {
            steps.push(PlanStep {
                name: "directory",
                supported: false,
            });
            problems.push(Problem::UnsupportedDirectory);
            match local.directory(directory) {
                Located::Directory => {}
                Located::File => problems.push(Problem::DirectoryNotDirectory {
                    directory: directory.clone(),
                }),
                Located::Missing => problems.push(Problem::DirectoryMissing {
                    directory: directory.clone(),
                }),
                Located::Unreadable => problems.push(Problem::DirectoryUnreadable {
                    directory: directory.clone(),
                }),
            }
        }
        if let Some(agent) = &self.agent {
            steps.push(PlanStep {
                name: "agent",
                supported: false,
            });
            problems.push(Problem::UnsupportedAgent);
            if !local.agent(agent) {
                problems.push(Problem::AgentMissing {
                    agent: agent.clone(),
                });
            }
        }
        if !self.arguments.is_empty() {
            steps.push(PlanStep {
                name: "arguments",
                supported: false,
            });
            problems.push(Problem::UnsupportedArguments);
        }
        if !self.environment.is_empty() {
            steps.push(PlanStep {
                name: "environment",
                supported: false,
            });
            problems.push(Problem::UnsupportedEnvironment);
        }
        if matches!(self.layout, Layout::Split { .. }) {
            steps.push(PlanStep {
                name: "layout",
                supported: false,
            });
            problems.push(Problem::UnsupportedLayout);
        }
        Preview {
            agent: self.agent.clone(),
            arguments: self.arguments.len(),
            device,
            directory: self.directory.clone(),
            environment: self.environment.clone(),
            layout: self.layout,
            name: self.name.clone(),
            problems,
            steps,
            target,
        }
    }
}

/// How the panes of a workspace are arranged. Only one pane exists today, so a
/// split stays a saved request until Rex can create more than one block.
#[derive(Clone, Copy, Debug, Default, Deserialize, Eq, PartialEq, Serialize)]
#[serde(tag = "mode", rename_all = "snake_case")]
pub(crate) enum Layout {
    #[default]
    Single,
    Split {
        direction: Direction,
        panes: u8,
    },
}

impl Layout {
    fn validate(self) -> Result<(), Problem> {
        match self {
            Self::Single => Ok(()),
            Self::Split { panes, .. } if (2..=MAX_PANES).contains(&panes) => Ok(()),
            Self::Split { .. } => Err(Problem::Layout),
        }
    }
}

#[derive(Clone, Copy, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(rename_all = "snake_case")]
pub(crate) enum Direction {
    Columns,
    Rows,
}

/// A saved device as the preview sees it: its label names the row, its target
/// proves which device the binding means.
pub(crate) struct DeviceRef<'a> {
    pub(crate) label: &'a str,
    pub(crate) target: &'a str,
}

/// What a preset would do, and where. `device` is the saved label once the
/// binding resolves; the target it resolved from stays here for a launch to
/// name and is never serialized or printed by `Debug`, so no reader prints an
/// address.
#[derive(Serialize)]
pub(crate) struct Preview {
    pub(crate) agent: Option<String>,
    pub(crate) arguments: usize,
    pub(crate) device: Option<String>,
    pub(crate) directory: Option<String>,
    pub(crate) environment: Vec<String>,
    pub(crate) layout: Layout,
    pub(crate) name: String,
    pub(crate) problems: Vec<Problem>,
    pub(crate) steps: Vec<PlanStep>,
    /// The saved target of the one device the binding resolved to, which is
    /// how the app holds that device. Absent when nothing answered for it, or
    /// more than one device did.
    #[serde(skip)]
    pub(crate) target: Option<String>,
}

impl std::fmt::Debug for Preview {
    /// Every field but the saved target: a debug print never shows an address.
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Preview")
            .field("agent", &self.agent)
            .field("arguments", &self.arguments)
            .field("device", &self.device)
            .field("directory", &self.directory)
            .field("environment", &self.environment)
            .field("layout", &self.layout)
            .field("name", &self.name)
            .field("problems", &self.problems)
            .field("steps", &self.steps)
            .finish()
    }
}

impl Preview {
    /// Whether every requested step is one this client could create now. A
    /// launch refuses every preview that is not, because Rex revision 31
    /// creates one default shell and nothing more.
    pub(crate) fn every_step_supported(&self) -> bool {
        self.problems.is_empty()
    }
}

/// One step of the plan. `name` is a small wire word, not a sentence.
#[derive(Debug, Serialize)]
pub(crate) struct PlanStep {
    pub(crate) name: &'static str,
    pub(crate) supported: bool,
}

impl Serialize for Problem {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        serializer.serialize_str(&self.to_string())
    }
}

fn valid_name(name: &str) -> bool {
    valid_text(name, MAX_NAME) && name.trim() == name && !name.is_empty()
}

fn valid_text(text: &str, limit: usize) -> bool {
    !text.is_empty() && text.len() <= limit && !text.chars().any(unsafe_char)
}

/// A directory Rex could open. Saving checks only its shape: whether this
/// machine holds it belongs to the preview, which asks `Local`.
fn valid_directory(directory: &str) -> bool {
    if directory.len() > MAX_DIRECTORY || directory.chars().any(unsafe_char) {
        return false;
    }
    if directory == "/" {
        return true;
    }
    directory.starts_with('/')
        && directory
            .split('/')
            .skip(1)
            .all(|part| !part.is_empty() && part != "." && part != "..")
}

fn valid_environment_name(name: &str) -> bool {
    let mut characters = name.chars();
    let starts = characters
        .next()
        .is_some_and(|first| first == '_' || first.is_ascii_alphabetic());
    starts
        && name.len() <= MAX_ENVIRONMENT_NAME
        && characters.all(|character| character == '_' || character.is_ascii_alphanumeric())
}
