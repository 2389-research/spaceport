//! A sidebar host header's own menu: the rows a saved SSH device and this
//! computer offer, in the order the keys walk them, and the forms those rows
//! open — renaming a device, grouping it, forwarding one of its ports, and
//! picking its terminal theme.

pub mod actions;
pub mod forwards;
pub mod rename;
pub mod tags;
pub mod theme;

pub use actions::{Action, LOCAL_ACTIONS, Mode, SSH_ACTIONS};
