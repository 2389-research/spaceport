//! When closing a pane or a tab asks first.
use serde::{Deserialize, Deserializer, Serialize};

#[derive(Clone, Copy, Debug, Deserialize, PartialEq, Eq, Serialize)]
#[serde(rename_all = "kebab-case")]
pub enum ClosePrompt {
    /// Only while closing would interrupt an agent.
    WhenBusy,
    Always,
    Never,
}

/// What a file may hold: a choice, or the on/off value these settings had
/// before there was one.
#[derive(Clone, Copy, Debug)]
pub(crate) enum SavedPrompt {
    Choice(ClosePrompt),
    Switch(bool),
}

impl SavedPrompt {
    /// The choice this value makes, where `on` is what `true` has always meant
    /// for the setting.
    pub(crate) fn resolve(self, on: ClosePrompt) -> ClosePrompt {
        match self {
            Self::Choice(prompt) => prompt,
            Self::Switch(true) => on,
            Self::Switch(false) => ClosePrompt::Never,
        }
    }
}

impl<'de> Deserialize<'de> for SavedPrompt {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        match toml::Value::deserialize(deserializer)? {
            toml::Value::Boolean(on) => Ok(Self::Switch(on)),
            value => ClosePrompt::deserialize(value)
                .map(Self::Choice)
                .map_err(serde::de::Error::custom),
        }
    }
}
