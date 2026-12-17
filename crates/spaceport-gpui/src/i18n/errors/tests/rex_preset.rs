// ABOUTME: Check preset refusals word themselves like their Display and survive en-XA.
// ABOUTME: Cover every field and unsupported step the preview can report.
use super::*;
use crate::rex::presets::{Error, Problem};

#[test]
fn preset_problems_and_refusals_are_localized() {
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
    assert_localized(&problems);
    assert_no_wire_words(&problems);

    let errors = [
        Error::Conflict,
        Error::Invalid(Problem::Directory),
        Error::Limit,
        Error::Missing,
        Error::Schema {
            expected: 1,
            found: 2,
        },
        Error::UnsafePath,
    ];
    assert_localized(&errors);
    let verbatim = [
        Error::Io(std::io::Error::other("refused")),
        Error::Json(serde_json::from_str::<serde_json::Value>("").unwrap_err()),
        Error::Hosts(crate::rex::hosts::Error::Invalid),
        Error::State(spaceport_state_file::Error::MissingRoot(
            std::path::PathBuf::from("/private/state"),
        )),
    ];
    assert_verbatim(&verbatim);
}
