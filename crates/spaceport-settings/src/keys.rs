//! The `[keybindings]` and `[pane_keys]` tables a settings file carries,
//! before the app resolves them into keystrokes.
use serde::Deserialize;
use std::collections::BTreeMap;

/// One entry of the `[keybindings]` table: the command's whole list of
/// keystrokes, or the keys to add to and remove from the ones it inherits.
///
/// A string or a list replaces every shortcut the command would otherwise
/// have, including Herdr's own; an empty string or list leaves the command
/// unbound. A table changes only what it names, so a later Herdr `[keys]`
/// change still reaches the command.
#[derive(Clone, Debug, Deserialize, PartialEq, Eq)]
#[serde(untagged)]
pub enum Binding {
    One(String),
    Many(Vec<String>),
    Delta {
        #[serde(default)]
        add: Vec<String>,
        #[serde(default)]
        remove: Vec<String>,
    },
}

impl Binding {
    /// The whole replacement's keystrokes, trimmed, without the empty ones;
    /// nothing for a delta, which names no whole list.
    pub fn keystrokes(&self) -> impl Iterator<Item = &str> {
        let keystrokes = match self {
            Self::One(keystroke) => std::slice::from_ref(keystroke),
            Self::Many(keystrokes) => keystrokes.as_slice(),
            Self::Delta { .. } => &[],
        };
        named(keystrokes)
    }

    /// The keystrokes a delta adds, trimmed, without the empty ones.
    pub fn added(&self) -> impl Iterator<Item = &str> {
        let add = match self {
            Self::Delta { add, .. } => add.as_slice(),
            Self::One(_) | Self::Many(_) => &[],
        };
        named(add)
    }

    /// The keystrokes a delta removes, trimmed, without the empty ones.
    pub fn removed(&self) -> impl Iterator<Item = &str> {
        let remove = match self {
            Self::Delta { remove, .. } => remove.as_slice(),
            Self::One(_) | Self::Many(_) => &[],
        };
        named(remove)
    }
}

fn named<'a>(keystrokes: &'a [String]) -> impl Iterator<Item = &'a str> {
    keystrokes
        .iter()
        .map(|keystroke| keystroke.trim())
        .filter(|keystroke| !keystroke.is_empty())
}

/// The `[pane_keys]` table: a keystroke, and the keystroke or `text:` the
/// focused pane receives for it instead.
pub type PaneKeys = BTreeMap<String, String>;
