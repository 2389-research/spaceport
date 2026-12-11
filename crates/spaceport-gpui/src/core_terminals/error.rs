#[derive(Debug, thiserror::Error)]
pub enum Error {
    // keep-sorted start
    #[error(transparent)]
    Core(#[from] spaceport_core_client::Error),
    #[error("No separately installed herdr-core was found on PATH")]
    NotInstalled,
    /// The core's executable was replaced while it ran, so it starts no
    /// terminals; the app restarts it before trying again.
    #[error(
        "Herdr 2 was updated or rebuilt while it ran and cannot start terminals until it restarts. Run `herdr-core server restart` (running programs keep running), then try again"
    )]
    StaleCore(#[source] Box<Error>),
    /// The app's restart of a stale core failed.
    #[error(
        "Herdr 2 was updated or rebuilt while it ran, and restarting it failed: {0}. Run `herdr-core server restart` (running programs keep running), then try again"
    )]
    StaleCoreRestart(#[source] Box<Error>),
    #[error("Cannot bind this view while a Core start is still in progress")]
    StartPending,
    #[error("Core terminal {0} was created but could not be placed in the window")]
    ViewMissing(spaceport_backend::TerminalId),
    #[error("Could not start a worker for the terminal: {0}")]
    Worker(#[source] std::io::Error),
    #[error("Joined Core {actual}, expected {expected}")]
    WrongCore { expected: String, actual: String },
    // keep-sorted end
}

impl Error {
    /// Whether the core starts no terminals because its executable was
    /// replaced while it ran (`spaceport_core_client::Error::stale_core`), so
    /// only a restart clears it.
    pub(super) fn stale_core(&self) -> bool {
        matches!(self, Self::Core(error) if error.stale_core())
    }
}
