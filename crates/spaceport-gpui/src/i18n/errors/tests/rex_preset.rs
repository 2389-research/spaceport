// ABOUTME: Check preset refusals show their Display text in every locale.
// ABOUTME: Cover every field and unsupported step the preview can report.
use super::*;
use crate::{
    Error,
    rex::presets::{Error as PresetError, Problem},
};

#[test]
fn preset_problems_and_refusals_show_their_display() {
    let problems = [
        Problem::Name,
        Problem::Device,
        Problem::Directory,
        Problem::Agent,
        Problem::Argument { index: 2 },
        Problem::Arguments,
        Problem::Environment { index: 0 },
        Problem::EnvironmentCount,
        Problem::Layout,
        Problem::StaleDevice {
            device: "Lab".into(),
        },
        Problem::AmbiguousDevice {
            device: "Lab".into(),
        },
        Problem::UnsupportedDirectory,
        Problem::UnsupportedAgent,
        Problem::UnsupportedArguments,
        Problem::UnsupportedEnvironment,
        Problem::UnsupportedLayout,
    ];
    let wrapped: Vec<Error> = problems
        .into_iter()
        .map(PresetError::Invalid)
        .map(Error::RexPreset)
        .collect();
    assert_verbatim(&wrapped);
    assert_no_wire_words(&wrapped);

    let errors = [
        PresetError::Conflict,
        PresetError::Invalid(Problem::Directory),
        PresetError::Limit,
        PresetError::Missing,
        PresetError::Schema {
            expected: 1,
            found: 2,
        },
        PresetError::UnsafePath,
    ];
    let verbatim = [
        PresetError::Io(std::io::Error::other("refused")),
        PresetError::Json(serde_json::from_str::<serde_json::Value>("").unwrap_err()),
        PresetError::Hosts(crate::rex::hosts::Error::Invalid),
        PresetError::State(spaceport_state_file::Error::MissingRoot(
            std::path::PathBuf::from("/private/state"),
        )),
    ]
    .into_iter()
    .chain(errors)
    .map(Error::RexPreset);
    assert_verbatim(&verbatim.collect::<Vec<_>>());
}
