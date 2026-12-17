//! Moving a workspace row in the sidebar, which Herdr's own CLI cannot do.
//! The daemon owns the order, so a move only asks for it; the sidebar follows
//! the snapshot that answers.
use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "op", rename_all = "snake_case", deny_unknown_fields)]
pub enum WorkspaceOp {
    /// Move the selected workspace one row up its sidebar list.
    MoveUp,
    /// Move the selected workspace one row down its sidebar list.
    MoveDown,
}
