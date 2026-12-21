use super::*;
use crate::{Error, port_forward::Error as PortForwardError};

#[test]
fn every_port_forward_variant_shows_its_display() {
    assert_verbatim(
        &[
            PortForwardError::Duplicate(65535),
            PortForwardError::Limit(10000),
            PortForwardError::Port,
        ]
        .map(Error::PortForward),
    );
}
