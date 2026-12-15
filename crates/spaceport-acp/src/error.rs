// ABOUTME: Defines typed helper failures and their original causes.
// ABOUTME: Names the client through its shared product identity at display boundaries.
use std::io;

pub type Result<T, E = Error> = std::result::Result<T, E>;

/// What a failed write to the agent says, given how far it got.
fn agent_write(partial: bool) -> &'static str {
    if partial {
        "could not finish writing to the agent, so what it read is unknown"
    } else {
        "could not write to the agent"
    }
}

#[derive(Debug, thiserror::Error)]
pub enum Error {
    #[error("the agent or its chat session ended unexpectedly")]
    AgentEnded,
    #[error("the agent's {0} pipe was not available")]
    AgentPipe(&'static str),
    #[error("could not start the agent `{program}`")]
    AgentSpawn {
        program: String,
        #[source]
        source: io::Error,
    },
    #[error("the agent stopped reading its input")]
    AgentStalled,
    #[error("{}", agent_write(*partial))]
    AgentWrite {
        /// Whether any of the line reached the agent before the write failed,
        /// so neither its input nor the line is in a known state.
        partial: bool,
        #[source]
        source: io::Error,
    },
    #[error("could not listen for {app} at {path}", app = spaceport_client::APP_NAME)]
    Bind {
        path: std::path::PathBuf,
        #[source]
        source: io::Error,
    },
    #[error(transparent)]
    Chat(#[from] spaceport_chat_protocol::Error),
    #[error(transparent)]
    Cli(#[from] crate::cli::Error),
    #[error("could not encode a message for the agent")]
    Encode(#[source] serde_json::Error),
    #[error("Herdr's API answered with an error: {0}")]
    HerdrApi(String),
    #[error("Herdr's answer named no {0}")]
    HerdrAnswer(&'static str),
    #[error(transparent)]
    History(#[from] crate::history::Error),
    #[error("chat I/O failed")]
    Io(#[from] io::Error),
    #[error(transparent)]
    Mirror(#[from] crate::mirror::Error),
    #[error("no directory to listen in: neither XDG_STATE_HOME nor HOME is set")]
    NoEndpointDir,
    #[error(transparent)]
    Observe(#[from] crate::observe::Error),
    #[error("could not write the pi extension that keeps a request's pictures in bytes")]
    PiExtension(#[source] io::Error),
}

#[cfg(test)]
mod tests;
