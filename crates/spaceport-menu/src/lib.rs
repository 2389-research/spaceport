//! The menu model below the app: what a popup is showing, how its layer comes
//! and goes, the workspace, tab and pane a row targets, the typed request each
//! row becomes, the rows the device picker and its sessions offer, where that
//! picker's keys stop and how far one steps, the rows a host's menu offers and
//! the forms it opens — renaming the device, grouping it, forwarding one of its
//! ports and picking its terminal theme, and the page that picking draws — the
//! rows a page paints, the Keyboard Shortcuts sections and the editor they
//! open, the Add Device forms, and the chrome it all draws in, from the panel a
//! page sits in to the in-window menu bar a Linux or Windows window draws for
//! itself.
//!
//! The app keeps the window's aggregate menu state, every word a page says and
//! every folded form among its pages, and words an action by matching its
//! variant (`docs/i18n.md`). Nothing here reads a window, and nothing here says
//! a sentence a person reads: a target is captured from a snapshot, a row that
//! sends anything names it explicitly, a row that paints carries the words the
//! app built, and the chrome around a page takes the page's own element from
//! the app.

pub mod appear;
pub mod bar;
pub mod chrome;
pub mod devices;
mod error;
pub mod form;
pub mod group;
pub mod host;
pub mod keybinds;
mod localize;
pub mod page;
pub mod page_title;
pub mod pane;
pub mod picker;
pub mod rows;
pub mod sessions;
pub mod tab;
pub mod workspace;
mod worktree;

pub use error::{Error, Result};

#[cfg(test)]
mod tests;
