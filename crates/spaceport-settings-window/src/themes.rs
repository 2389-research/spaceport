//! The theme browser: the two libraries a Theme page lists, the grid of cards
//! that draws them, the keys that move its selection, and the naming that
//! keeps a theme following the system appearance.
//!
//! The window keeps what only it can do — the search field it owns, the theme
//! it previews in its other windows, the file it saves a choice to and the
//! palettes it reads off a worker — and hands this crate the values and the
//! answers. The words are the crate's, as everywhere else in the kit.
// i18n: migrated

pub mod appearance;
pub mod grid;
pub mod system;

use spaceport_settings::herdr_settings;
use spaceport_settings::theme::{Scope, filter_names};

/// The height of one row of cards.
pub const ROW_HEIGHT: f32 = 80.;

/// One row of the browser: a theme name from one of the two libraries. The
/// same name in both is two rows, each drawn with its own library's palette.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Choice {
    pub scope: Scope,
    pub name: String,
}

/// Which libraries the browser lists. One is always listed, so the grid never
/// ends up with nothing to show.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Sources {
    pub ghostty: bool,
    pub herdr: bool,
}

impl Default for Sources {
    fn default() -> Self {
        Self::ALL
    }
}

impl Sources {
    /// Both libraries, as the browser starts.
    pub const ALL: Self = Self {
        ghostty: true,
        herdr: true,
    };

    /// Lists the libraries asked for, keeping the ones already listed when
    /// neither is asked for. Whether the sources are now the ones asked for.
    pub fn set(&mut self, ghostty: bool, herdr: bool) -> bool {
        if !ghostty && !herdr {
            return false;
        }
        *self = Self { ghostty, herdr };
        true
    }

    /// Whether this library's names are listed.
    pub fn lists(self, scope: Scope) -> bool {
        match scope {
            Scope::App => self.ghostty,
            Scope::Herdr => self.herdr,
        }
    }
}

/// The rows `names` and Herdr's own library resolve to under `query`: the
/// app's themes first, then Herdr's, each in case-insensitive name order.
pub fn listing(names: &[String], query: &str, sources: Sources) -> Vec<Choice> {
    let mut listing = Vec::new();
    for scope in [Scope::App, Scope::Herdr] {
        if !sources.lists(scope) {
            continue;
        }
        let matched = match scope {
            Scope::App => filter_names(names.iter().map(String::as_str), query),
            Scope::Herdr => filter_names(herdr_settings::THEME_NAMES.iter().copied(), query),
        };
        listing.extend(matched.into_iter().map(|name| Choice { scope, name }));
    }
    listing.sort_by_cached_key(|Choice { scope, name }| {
        (name.to_lowercase(), *scope == Scope::Herdr, name.clone())
    });
    listing
}

/// Where in `listing` the row `preserve` names stands, else the first row;
/// none when nothing is listed. A search keeps the choice it had when that
/// theme still matches, so the grid does not jump to another one.
pub fn chosen(listing: &[Choice], preserve: Option<&Choice>) -> Option<usize> {
    preserve
        .and_then(|choice| listing.iter().position(|row| row == choice))
        .or_else(|| (!listing.is_empty()).then_some(0))
}

/// A key the grid answers to. Any other key belongs to the field the window
/// draws in front of it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Key {
    Up,
    Down,
    Enter,
    Escape,
}

/// What a grid key asks the window to do. It says nothing about the field's
/// text, the libraries listed or the theme a row previews: the window owns
/// those and answers here.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Intent {
    /// Show the row at this place in the listing.
    Select(usize),
    /// Dismiss the query the rows were listed by.
    Dismiss,
}

impl Key {
    /// The grid's key for `key`, else none, so a keystroke it does not answer
    /// stays with the field it was typed into.
    pub fn parse(key: &str) -> Option<Self> {
        Some(match key {
            "up" => Self::Up,
            "down" => Self::Down,
            "enter" => Self::Enter,
            "escape" => Self::Escape,
            _ => return None,
        })
    }

    /// What this key asks of a grid of `count` rows, `columns` across, with
    /// `selected` where the last key or click left it: a row kept inside the
    /// listing, the row already shown, or the query to dismiss. None when the
    /// key lands nowhere, so an empty listing and a selection a narrower
    /// query outlived both leave the browser as it is.
    pub fn intent(self, selected: Option<usize>, count: usize, columns: usize) -> Option<Intent> {
        match self {
            Self::Escape => Some(Intent::Dismiss),
            Self::Enter => selected.filter(|index| *index < count).map(Intent::Select),
            Self::Up | Self::Down => {
                let index = grid::navigate(selected.unwrap_or(0), count, columns, self == Self::Up);
                (index < count).then_some(Intent::Select(index))
            }
        }
    }
}

/// `names` with `extra` added, each once, in case-insensitive name order.
pub fn merged(names: &mut Vec<String>, extra: impl IntoIterator<Item = String>) {
    for name in extra {
        if !names.contains(&name) {
            names.push(name);
        }
    }
    names.sort_by_cached_key(|name| (name.to_lowercase(), name.clone()));
}

#[cfg(test)]
mod tests;
