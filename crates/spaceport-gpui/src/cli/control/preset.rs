//! `spaceport rex preset`: the named project workspaces this client can save,
//! preview and validate from the preset file. No app is needed.

use super::{Args, CliError};

#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) enum PresetCommand {
    List,
    Show {
        name: String,
    },
    Add(PresetDraft),
    Edit(PresetDraft),
    Remove {
        name: String,
    },
    Validate {
        name: String,
    },
    /// Launch the saved preset's one workspace in the running app. The command
    /// naming NAME is what confirms it: nothing is launched from a preview.
    Launch {
        name: String,
    },
}

/// One complete preset as the command line spells it. `add` and `edit` both
/// take the whole record, so an omitted option clears that field.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct PresetDraft {
    pub(crate) agent: Option<String>,
    pub(crate) arguments: Vec<String>,
    pub(crate) device: String,
    pub(crate) directory: Option<String>,
    pub(crate) environment: Vec<String>,
    pub(crate) layout: PresetLayout,
    pub(crate) name: String,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum PresetLayout {
    Single,
    Split {
        direction: PresetDirection,
        panes: u8,
    },
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum PresetDirection {
    Columns,
    Rows,
}

pub(super) fn preset(args: &mut Args) -> Result<PresetCommand, CliError> {
    let Some(verb) = args.verb() else {
        return Ok(PresetCommand::List);
    };
    Ok(match verb.to_str() {
        Some("list") => PresetCommand::List,
        Some("show") => PresetCommand::Show {
            name: args.required_text("NAME")?,
        },
        Some("add") => PresetCommand::Add(draft(args)?),
        Some("edit") => PresetCommand::Edit(draft(args)?),
        Some("remove") => PresetCommand::Remove {
            name: args.required_text("NAME")?,
        },
        Some("validate") => PresetCommand::Validate {
            name: args.required_text("NAME")?,
        },
        Some("launch") => PresetCommand::Launch {
            name: args.required_text("NAME")?,
        },
        _ => return Err(super::unknown("rex preset", verb)),
    })
}

fn draft(args: &mut Args) -> Result<PresetDraft, CliError> {
    let name = args.required_text("NAME")?;
    let device = args
        .text_option("--device")?
        .ok_or(CliError::MissingValue("--device"))?;
    let directory = args.text_option("--directory")?;
    let agent = args.text_option("--agent")?;
    let arguments = args
        .values("--arg")?
        .into_iter()
        .map(super::super::args::utf8)
        .collect::<Result<Vec<_>, _>>()?;
    let environment = args
        .values("--env")?
        .into_iter()
        .map(super::super::args::utf8)
        .collect::<Result<Vec<_>, _>>()?;
    let layout = layout(args)?;
    Ok(PresetDraft {
        agent,
        arguments,
        device,
        directory,
        environment,
        layout,
        name,
    })
}

fn layout(args: &mut Args) -> Result<PresetLayout, CliError> {
    let mode = args.text_option("--layout")?;
    let panes = args.number("--panes", 2..=8u8)?;
    match mode.as_deref() {
        None if panes.is_none() => Ok(PresetLayout::Single),
        None => Err(CliError::MissingValue("--layout")),
        Some("single") if panes.is_none() => Ok(PresetLayout::Single),
        Some("single") => Err(CliError::InvalidValue("--panes")),
        Some(mode @ ("columns" | "rows")) => {
            let direction = if mode == "columns" {
                PresetDirection::Columns
            } else {
                PresetDirection::Rows
            };
            Ok(PresetLayout::Split {
                direction,
                panes: panes.ok_or(CliError::MissingValue("--panes"))?,
            })
        }
        Some(_) => Err(CliError::InvalidValue("--layout")),
    }
}
