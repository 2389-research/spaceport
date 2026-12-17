//! Why a pane's process list could not be read or acted on.

use super::Daemon;

#[derive(Debug, thiserror::Error)]
pub enum Error {
    #[error("Herdr's answer about the pane's process was not understood.")]
    Answer(#[source] serde_json::Error),
    #[error("Still ending the last processes. Try again in a moment.")]
    Busy,
    #[error("The herdr executable's path is not valid UTF-8.")]
    Executable,
    #[error("Herdr did not name a process for this pane.")]
    NoRoot,
    /// The pane id names no daemon, so the caller learns which one was asked
    /// and how to name the pane's own.
    #[error(
        "Could not ask {daemon} about pane {pane}: {source}. Ask from inside that pane, or set HERDR_SESSION to the session that owns it."
    )]
    Query {
        daemon: Daemon,
        pane: String,
        #[source]
        source: spaceport_client::Error,
    },
    #[error("The pane's process has exited.")]
    RootExited,
    #[error("The process list stopped updating. Reopen it to try again.")]
    Stopped,
    #[error("Could not start watching the pane's processes.")]
    Worker(#[source] std::io::Error),
}
