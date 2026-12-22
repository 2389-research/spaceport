//! Why the constellation peer transport could not bind or poll. A record that
//! fails its signature is not an error:
//! [`Poll::unreadable`](spaceport_control_protocol::presence::Poll::unreadable)
//! counts it, so one bad record from a peer never hides the rest.

use iroh::endpoint::{
    BindError, ClosedStream, ConnectError, ConnectionError, InvalidSocketAddr, ReadError,
    WriteError,
};

/// The result of binding or polling the constellation endpoint.
pub type Result<T> = core::result::Result<T, Error>;

/// Why the constellation endpoint could not be bound, dialled or read.
#[derive(Debug, thiserror::Error)]
pub enum Error {
    /// The endpoint could not use the local bind address it was given.
    #[error("Invalid constellation bind address: {0}")]
    Address(#[from] InvalidSocketAddr),
    /// The endpoint could not bind its local sockets.
    #[error("Could not bind the constellation endpoint: {0}")]
    Bind(#[from] BindError),
    /// A peer could not be reached with its ticket over QUIC/TLS.
    #[error("Could not connect to peer {peer}: {source}")]
    Connect {
        peer: String,
        #[source]
        source: ConnectError,
    },
    /// The record request stream could not be finished.
    #[error("Could not finish the record request to peer {peer}: {source}")]
    Finish {
        peer: String,
        #[source]
        source: ClosedStream,
    },
    /// A peer's stream could not be opened.
    #[error("Could not open a presence stream with peer {peer}: {source}")]
    Open {
        peer: String,
        #[source]
        source: ConnectionError,
    },
    /// A peer's answer could not be read.
    #[error("Could not read peer {peer}'s records: {source}")]
    Read {
        peer: String,
        #[source]
        source: ReadError,
    },
    /// The runtime that drives the endpoint could not start.
    #[error("Could not start the constellation runtime: {0}")]
    Runtime(#[source] std::io::Error),
    /// A peer ticket was not the JSON address this build dials.
    #[error("Invalid peer ticket: {0}")]
    Ticket(#[from] serde_json::Error),
    /// A peer ticket names an endpoint id but no address to dial: with no
    /// address lookup installed, that peer cannot be reached (D84).
    #[error("The peer ticket names an endpoint id with no address to dial")]
    TicketEmpty,
    /// A peer did not answer inside the poll's deadline.
    #[error("Peer {peer} did not answer within {seconds} seconds")]
    Timeout { peer: String, seconds: u64 },
    /// A peer answered with a stream longer than one bounded answer holds.
    #[error("Peer {peer} answered with more than {limit} bytes")]
    TooLong { peer: String, limit: usize },
    /// The record request could not be sent to a peer.
    #[error("Could not send the record request to peer {peer}: {source}")]
    Write {
        peer: String,
        #[source]
        source: WriteError,
    },
}
