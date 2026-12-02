//! The page that picks a saved device's terminal theme: the rows it lists, the
//! filter its field applies, the row the keys are on, the value a chosen row
//! saves, and — in [`render`] — how the page draws them. The app keeps the
//! field, the read that previews a theme file, the scroll, and every word the
//! page says.

use crate::picker::stepped;
use spaceport_settings::ThemeName;

pub mod render;

#[cfg(test)]
mod tests;

/// One row of a device's theme page.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Row {
    /// Follow the app's theme: no `[devices.<id>] theme` for the device.
    App,
    /// A theme by name, built in or read from a file.
    Named(String),
}

/// The row a device's saved `value` shows while the app draws `light`: a pair
/// names the side the app shows, and a single name names both sides.
pub fn current(value: Option<&str>, light: bool) -> Row {
    match value {
        Some(value) => Row::Named(ThemeName::side(value, light).to_owned()),
        None => Row::App,
    }
}

/// The value `[devices.<id>] theme` is saved as when `row` is chosen over a
/// device that saved `existing`. A pair keeps its other side: the choice
/// replaces the side the app shows, as the app's own picker does, so a device
/// that follows the light on one side keeps following it on the other.
pub fn saved(row: &Row, existing: Option<&str>, light: bool) -> Option<String> {
    match row {
        Row::App => None,
        Row::Named(name) => Some(match existing {
            Some(existing) => ThemeName::with_side(existing, light, name),
            None => name.clone(),
        }),
    }
}

/// The theme page's rows and the keys' place among them.
pub struct Picker {
    /// Every name it lists, sorted as it lists them.
    names: Vec<String>,
    /// The rows the field's query leaves.
    rows: Vec<Row>,
    selected: usize,
}

impl Picker {
    /// The page opened on a device whose saved value shows `current`, over the
    /// `names` the app found. `shown` and `english` word the row that follows
    /// the app's theme, in the language shown and in English: a picker opens
    /// with an empty query, so that row is always listed.
    pub fn new(names: Vec<String>, current: &Row, shown: &str, english: &str) -> Self {
        let mut picker = Self {
            names: with_current(names, current),
            rows: Vec::new(),
            selected: 0,
        };
        picker.filter("", shown, english);
        picker.selected = picker
            .rows
            .iter()
            .position(|row| row == current)
            .unwrap_or(0);
        picker
    }

    /// Takes the names a listing found after the page opened, keeping the keys
    /// on the row they were on when it is still listed: a list that arrives
    /// while someone is choosing must not move their place.
    pub fn refilled(
        &mut self,
        names: Vec<String>,
        current: &Row,
        query: &str,
        shown: &str,
        english: &str,
    ) {
        let choosing = self.row().cloned();
        self.names = with_current(names, current);
        self.filter(query, shown, english);
        if let Some(index) =
            choosing.and_then(|row| self.rows.iter().position(|listed| *listed == row))
        {
            self.selected = index;
        }
    }

    /// Keeps the rows that match `query`, ignoring case: the row that follows
    /// the app's theme matches when `shown` or `english` does, and a theme
    /// matches by its own name. The keys start at the top of what is left.
    pub fn filter(&mut self, query: &str, shown: &str, english: &str) {
        let query = query.trim().to_lowercase();
        let follows_app = [shown, english]
            .iter()
            .any(|name| name.to_lowercase().contains(&query));
        self.rows = follows_app
            .then_some(Row::App)
            .into_iter()
            .chain(
                self.names
                    .iter()
                    .filter(|name| name.to_lowercase().contains(&query))
                    .map(|name| Row::Named(name.clone())),
            )
            .collect();
        self.selected = 0;
    }

    /// The rows the field's query leaves, in the order they are listed.
    pub fn rows(&self) -> &[Row] {
        &self.rows
    }

    /// The row the keys are on.
    pub fn row(&self) -> Option<&Row> {
        self.rows.get(self.selected)
    }

    /// The index of the row the keys are on, for a list to bring into view.
    pub fn selected(&self) -> usize {
        self.selected
    }

    /// Puts the keys on the row at `index`, as hovering one does.
    pub fn select(&mut self, index: usize) {
        self.selected = index;
    }

    /// Where a key that moves the selection by one row leaves it, wrapping at
    /// either end.
    pub fn stepped(&mut self, up: bool) {
        if let Some(next) = stepped(Some(self.selected), self.rows.len(), up) {
            self.selected = next;
        }
    }
}

/// The names the page lists: those the app found, with the saved row's own name
/// among them, sorted as the page shows them. A device can name a theme file
/// that is not built in, and its row still belongs in the list.
fn with_current(mut names: Vec<String>, current: &Row) -> Vec<String> {
    if let Row::Named(name) = current
        && !names.contains(name)
    {
        names.push(name.clone());
    }
    names.sort_by_cached_key(|name| (name.to_lowercase(), name.clone()));
    names
}
