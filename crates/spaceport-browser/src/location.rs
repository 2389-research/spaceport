//! The native content a tab shows. Tab kinds retired by earlier builds exist
//! only in the saved-file schema, which drops them before a tab is live.
use serde::{Deserialize, Serialize};
use spaceport_panes::Panes;

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum Location {
    /// Every device this window connects to, drawn by the app, never a page.
    Devices,
    /// herdr-core (Herdr 2) terminals, emulated and drawn by the app, split
    /// into panes. Tabs saved before splits named one `terminal`.
    CoreTerminal {
        #[serde(alias = "terminal")]
        panes: Panes,
        /// A watch-only mirror: it follows the terminal's size and never
        /// types into it.
        #[serde(default, skip_serializing_if = "std::ops::Not::not")]
        observe: bool,
        /// The name the user gave the tab, which reads in its place wherever
        /// the tab's title would. The tab exists only here, so its name does
        /// too; a pane's name is a label on its herdr-core terminal. Absent
        /// until someone names it, as a tab saved before names were kept.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        name: Option<String>,
    },
}

impl Location {
    /// The name the user gave this tab, if any.
    pub fn name(&self) -> Option<&str> {
        match self {
            Self::Devices => None,
            Self::CoreTerminal { name, .. } => name.as_deref(),
        }
    }
    /// A tab's title before its content names itself, as it is saved and the
    /// command line lists it: in English. The window draws its own words for it.
    pub fn default_title(&self) -> String {
        match self {
            Self::Devices => "Devices".to_owned(), // i18n: data
            Self::CoreTerminal { .. } => "Terminal".to_owned(), // i18n: data
        }
    }
}

#[cfg(test)]
mod tests;
