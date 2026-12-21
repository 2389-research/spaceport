use super::*;
use crate::{Error, listening_ports::Error as ListeningPortsError};

#[test]
fn every_listening_ports_variant_shows_its_display() {
    assert_verbatim(
        &[
            ListeningPortsError::Scan(Box::new(Error::NotConnected)),
            ListeningPortsError::Tool,
            ListeningPortsError::Unsupported,
        ]
        .map(Error::ListeningPorts),
    );
}
