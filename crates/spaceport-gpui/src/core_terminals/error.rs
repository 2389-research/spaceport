#[derive(Debug, thiserror::Error)]
pub enum Error {
    // keep-sorted start
    #[error(transparent)]
    Core(#[from] spaceport_core_client::Error),
    #[error("No separately installed herdr-core was found on PATH")]
    NotInstalled,
    /// The core's executable was replaced while it ran, so it starts no
    /// terminals until someone restarts it; the app never restarts a runtime.
    #[error(
        "Herdr 2 was updated or rebuilt while it ran and cannot start terminals until it restarts. Run `herdr-core server restart` (running programs keep running), then try again"
    )]
    StaleCore(#[source] Box<Error>),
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

    /// `error` as [`Self::StaleCore`], which tells the person to run
    /// `herdr-core server restart`, when the core refused because its
    /// executable was replaced while it ran; any other error passes through
    /// unchanged.
    pub(super) fn stale(error: Self) -> Self {
        match error.stale_core() {
            true => Self::StaleCore(Box::new(error)),
            false => error,
        }
    }
}
