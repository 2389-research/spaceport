//! Rex preset refusals: the field or step a preset asks for that cannot work,
//! from `error-rex-preset.ftl`. The file, JSON and catalog errors keep their
//! own text, as a parser's and a stored catalog's do.

use super::Localize;
use crate::{
    i18n::fl,
    rex::presets::{Error, Problem},
};

impl Localize for Error {
    fn localize(&self) -> String {
        match self {
            Self::Conflict => fl!("error-rex-preset-conflict"),
            Self::Invalid(problem) => problem.localize(),
            Self::Io(_) | Self::Json(_) | Self::Hosts(_) | Self::State(_) => self.to_string(),
            Self::Limit => fl!("error-rex-preset-limit"),
            Self::Missing => fl!("error-rex-preset-missing"),
            Self::Schema { expected, found } => fl!(
                "error-rex-preset-schema",
                expected = *expected,
                found = *found
            ),
            Self::UnsafePath => fl!("error-rex-preset-unsafe-path"),
        }
    }
}

impl Localize for Problem {
    fn localize(&self) -> String {
        match self {
            Self::Name => fl!("error-rex-preset-name"),
            Self::Device => fl!("error-rex-preset-device"),
            Self::Directory => fl!("error-rex-preset-directory"),
            Self::Agent => fl!("error-rex-preset-agent"),
            Self::Argument { index } => fl!("error-rex-preset-argument", index = *index),
            Self::Arguments => fl!("error-rex-preset-arguments"),
            Self::Environment { index } => fl!("error-rex-preset-environment", index = *index),
            Self::EnvironmentCount => fl!("error-rex-preset-environment-count"),
            Self::Layout => fl!("error-rex-preset-layout"),
            Self::StaleDevice { device } => {
                fl!("error-rex-preset-stale-device", device = device.clone())
            }
            Self::AmbiguousDevice { device } => {
                fl!("error-rex-preset-ambiguous-device", device = device.clone())
            }
            Self::UnsupportedDirectory => fl!("error-rex-preset-unsupported-directory"),
            Self::UnsupportedAgent => fl!("error-rex-preset-unsupported-agent"),
            Self::UnsupportedArguments => fl!("error-rex-preset-unsupported-arguments"),
            Self::UnsupportedEnvironment => fl!("error-rex-preset-unsupported-environment"),
            Self::UnsupportedLayout => fl!("error-rex-preset-unsupported-layout"),
        }
    }
}
