// ABOUTME: Read, save and preview named Rex project presets from their file.
// ABOUTME: Launch the one shell shape Rex creates, and never print a preset's arguments.
use super::super::{Context, Output, unexpected};
use super::receipt_output;
use crate::{
    cli::control::{PresetCommand, PresetDirection, PresetDraft, PresetLayout},
    control::{
        ErrorCode,
        protocol::{Request, Response, RexOp},
    },
    rex::presets::{self, Layout, Preset, Preview},
};

pub(crate) fn run(command: PresetCommand, context: &Context) -> crate::Result<Output> {
    match command {
        PresetCommand::List => list(),
        PresetCommand::Show { name } => show(&name),
        PresetCommand::Add(draft) => save(draft, false),
        PresetCommand::Edit(draft) => save(draft, true),
        PresetCommand::Remove { name } => remove(&name),
        PresetCommand::Validate { name } => validate(&name),
        PresetCommand::Launch { name } => launch(&name, context),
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
    Err(refusal(name, &preview))
}

/// `rex preset launch`: ask the app for the preset's one workspace and print
/// the receipt it recorded. The preset is resolved here, in the caller's own
/// process, so one this client cannot create is refused before the app is
/// asked and before any device is contacted.
fn launch(name: &str, context: &Context) -> crate::Result<Output> {
    let preview = presets::resolve(name)?;
    launch_preview(name, &preview, context)
}

/// The dispatch a resolved preview earns. A preview that names a step this
/// client cannot create never reaches the app, so nothing smaller than what
/// was saved is ever launched in its place.
fn launch_preview(name: &str, preview: &Preview, context: &Context) -> crate::Result<Output> {
    let request = launch_request(name, preview)?;
    match context.call(Request::Rex, request)? {
        Response::Rex { reply } => receipt_output(reply),
        Response::Done { message } => Ok(Output::message(message)),
        response => Err(unexpected(response)),
    }
}

/// The one request a launch sends, or the refusal that stops it: a preset whose
/// preview names a step this client cannot create, or whose binding resolved to
/// no single device, is refused here.
fn launch_request(name: &str, preview: &Preview) -> crate::Result<RexOp> {
    let Some(device) = preview
        .target
        .clone()
        .filter(|_| preview.every_step_supported())
    else {
        return Err(refusal(name, preview));
    };
    Ok(RexOp::LaunchPreset {
        device,
        name: name.to_owned(),
    })
}

/// Why a preset cannot launch now, with every reason listed. The same words
/// answer `validate` and a `launch` that never left, so a caller reads one list
/// either way.
fn refusal(name: &str, preview: &Preview) -> crate::Error {
    let reasons = preview
        .problems
        .iter()
        .map(ToString::to_string)
        .collect::<Vec<_>>()
        .join("\n");
    crate::control::Error::Rejected {
        code: ErrorCode::Failed,
        message: format!("{name} cannot launch yet:\n{reasons}"),
    }
    .into()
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
