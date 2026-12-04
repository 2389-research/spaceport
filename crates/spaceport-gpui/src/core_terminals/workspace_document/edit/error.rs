//! Workspace edit failures distinguish concurrent target changes from Core I/O.
//! A timed-out write keeps the attempted CAS version and Core error source.

use uuid::Uuid;

pub type Result<T, E = Error> = std::result::Result<T, E>;

#[derive(Debug, thiserror::Error)]
pub enum Error {
    // keep-sorted start
    #[error("workspace {0} changed while this edit was pending")]
    Changed(Uuid),
    #[error("the workspace document changed again during a safe rebase")]
    Conflict,
    #[error(transparent)]
    Core(#[from] spaceport_core_client::Error),
    #[error(transparent)]
    Document(#[from] super::super::Error),
    #[error("a pane cannot move to the group it is already in")]
    SameWorkspace,
    #[error("Core did not confirm the document write against version {version}: {source}")]
    WriteUnknown {
        version: u64,
        #[source]
        source: spaceport_core_client::Error,
    },
    // keep-sorted end
}
