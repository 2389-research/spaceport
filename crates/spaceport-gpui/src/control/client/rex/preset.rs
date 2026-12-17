// ABOUTME: Read, save and preview named Rex project presets from their file.
// ABOUTME: Refuse a preset the current client cannot launch, and never print its arguments.
use super::{Context, Output};
use crate::{
    cli::control::{PresetCommand, PresetDirection, PresetDraft, PresetLayout},
    control::ErrorCode,
    rex::presets::{self, Layout, Preset, Preview},
};

pub(crate) fn run(command: PresetCommand, _context: &Context) -> crate::Result<Output> {
    match command {
        PresetCommand::List => list(),
        PresetCommand::Show { name } => show(&name),
        PresetCommand::Add(draft) => save(draft, false),
        PresetCommand::Edit(draft) => save(draft, true),
        PresetCommand::Remove { name } => remove(&name),
        PresetCommand::Validate { name } => validate(&name),
    }
}

fn list() -> crate::Result<Output> {
    let presets = presets::load()?;
    let rows: Vec<serde_json::Value> = presets
        .iter()
        .map(|preset| {
            serde_json::json!({
                "device": preset.device,
                "layout": layout_word(preset.layout),
                "name": preset.name,
            })
        })
        .collect();
    if presets.is_empty() {
        return Ok(Output::data("No project presets are saved", &rows)?.nothing());
    }
    let text = presets
        .iter()
        .map(|preset| {
            format!(
                "{}  {}  {}",
                preset.name,
                preset.device,
                layout_word(preset.layout)
            )
        })
        .collect::<Vec<_>>()
        .join("\n");
    Output::data(text, &rows)
}

fn show(name: &str) -> crate::Result<Output> {
    let preview = presets::resolve(name)?;
    Output::data(text(&preview), &preview)
}

fn save(draft: PresetDraft, edit: bool) -> crate::Result<Output> {
    let PresetDraft {
        agent,
        arguments,
        device,
        directory,
        environment,
        layout,
        name,
    } = draft;
    let preset = Preset {
        agent,
        arguments,
        device,
        directory,
        environment,
        layout: match layout {
            PresetLayout::Single => Layout::Single,
            PresetLayout::Split { direction, panes } => Layout::Split {
                direction: match direction {
                    PresetDirection::Columns => presets::Direction::Columns,
                    PresetDirection::Rows => presets::Direction::Rows,
                },
                panes,
            },
        },
        name: name.clone(),
    };
    if edit {
        presets::edit(preset)?;
        Ok(Output::message(format!("Replaced preset {name}")))
    } else {
        presets::add(preset)?;
        Ok(Output::message(format!("Saved preset {name}")))
    }
}

fn remove(name: &str) -> crate::Result<Output> {
    presets::remove(name)?;
    Ok(Output::message(format!("Removed preset {name}")))
}

fn validate(name: &str) -> crate::Result<Output> {
    let preview = presets::resolve(name)?;
    if preview.every_step_supported() {
        return Ok(Output::message(format!(
            "{name} asks only for steps this client supports; nothing was launched"
        )));
    }
    let reasons = preview
        .problems
        .iter()
        .map(ToString::to_string)
        .collect::<Vec<_>>()
        .join("\n");
    Err(crate::control::Error::Rejected {
        code: ErrorCode::Failed,
        message: format!("{name} cannot launch yet:\n{reasons}"),
    }
    .into())
}

/// What a person reads before an explicit launch. Arguments stay a count: the
/// preset file is the only place their text belongs.
fn text(preview: &Preview) -> String {
    let mut text = format!(
        "{} -> {}",
        preview.name,
        preview.device.as_deref().unwrap_or("no saved device")
    );
    if let Some(directory) = &preview.directory {
        text.push_str(&format!("\ndirectory  {directory}"));
    }
    if let Some(agent) = &preview.agent {
        text.push_str(&format!("\nagent  {agent}"));
    }
    if preview.arguments > 0 {
        text.push_str(&format!("\narguments  {}", preview.arguments));
    }
    if !preview.environment.is_empty() {
        text.push_str(&format!(
            "\nenvironment  {}",
            preview.environment.join(", ")
        ));
    }
    if let Layout::Split { direction, panes } = preview.layout {
        let direction = match direction {
            presets::Direction::Columns => "columns",
            presets::Direction::Rows => "rows",
        };
        text.push_str(&format!("\nlayout  {direction}, {panes} panes"));
    }
    let steps = preview
        .steps
        .iter()
        .map(|step| {
            format!(
                "{} {}",
                step.name,
                if step.supported {
                    "(supported)"
                } else {
                    "(unsupported)"
                }
            )
        })
        .collect::<Vec<_>>()
        .join(", ");
    text.push_str(&format!("\nsteps  {steps}"));
    if preview.every_step_supported() {
        text.push_str("\nEvery requested step is supported");
    } else {
        for problem in &preview.problems {
            text.push_str(&format!("\nproblem  {problem}"));
        }
    }
    text
}

fn layout_word(layout: Layout) -> String {
    match layout {
        Layout::Single => "single".into(),
        Layout::Split { direction, panes } => {
            let direction = match direction {
                presets::Direction::Columns => "columns",
                presets::Direction::Rows => "rows",
            };
            format!("{direction}, {panes} panes")
        }
    }
}

#[cfg(test)]
mod tests;
