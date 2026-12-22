//! A peer's explicit ticket as text: one compact JSON document of its
//! [`EndpointAddr`], which names the endpoint id and the addresses a peer
//! dials under D84.
//!
//! A ticket with no address is refused: with no lookup service installed, a
//! peer left with only its id cannot be dialled.

use crate::error::{Error, Result};
use iroh::EndpointAddr;

/// One endpoint's ticket text: its id and addresses as compact JSON.
pub fn ticket_text(addr: &EndpointAddr) -> String {
    match serde_json::to_string(addr) {
        Ok(text) => text,
        Err(error) => {
            // Every field of `EndpointAddr` serializes as a string, an array
            // or a struct, so this is unreachable for a ticket this build made.
            tracing::error!(%error, "Could not encode a constellation ticket");
            String::new()
        }
    }
}

/// The explicit address a ticket text names. Malformed text, and a ticket
/// carrying only an endpoint id, are refused: neither can be dialled.
pub fn parse_ticket(text: &str) -> Result<EndpointAddr> {
    let addr: EndpointAddr = serde_json::from_str(text).map_err(Error::Ticket)?;
    if addr.is_empty() {
        return Err(Error::TicketEmpty);
    }
    Ok(addr)
}

#[cfg(test)]
mod tests;
