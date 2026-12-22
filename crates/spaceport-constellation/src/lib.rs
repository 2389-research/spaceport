//! The constellation's peer transport: an iroh endpoint behind the presence
//! [`Directory`](spaceport_control_protocol::presence::Directory) trait.
//!
//! One instance publishes its own signed
//! [`PresenceRecord`](spaceport_control_protocol::presence::PresenceRecord)
//! through a [`PeerDirectory`], and polls the peers it was given by an explicit
//! ticket. What crosses the wire is only those records: no control socket,
//! command, session or terminal rides on the endpoint, and nothing a peer
//! sends is believed until
//! [`PresenceRecord::open`](spaceport_control_protocol::presence::PresenceRecord::open)
//! accepts its key.
//!
//! # The bounds (D84)
//!
//! The endpoint is built from `iroh::endpoint::presets::Minimal` with
//! `clear_address_lookup()`, so there is no signed DNS, Mainline DHT or mDNS
//! lookup and no embedded Tailscale login: a peer is dialled only by the
//! [`EndpointAddr`] ticket it was given, and a peer left with only its id
//! cannot be reached. Relays are opt-in in the ticket and [`Options::relay_mode`];
//! [`Options::default`] disables them.
//!
//! # Threads and tests
//!
//! The trait's calls are synchronous: the endpoint runs on a runtime this
//! crate owns and the calls block on it. Call them off the UI thread and off
//! any other async runtime. Dropping a [`PeerDirectory`] closes its endpoint
//! on that runtime while it is still alive, so a peer sees an orderly close
//! instead of iroh's ungraceful-drop error; drop it off the UI thread and off
//! any other async runtime too. The integration tests in `tests/` bind two
//! endpoints on loopback and exchange over UDP on this host: they are an
//! integration target that uses loopback networking.

mod directory;
mod error;
mod ticket;
mod wire;

pub use directory::{Bind, Options, PeerDirectory};
pub use error::{Error, Result};
pub use ticket::{parse_ticket, ticket_text};
// The types a caller needs to build a peer's ticket and choose its relays.
pub use iroh::{EndpointAddr, EndpointId, RelayMode};
