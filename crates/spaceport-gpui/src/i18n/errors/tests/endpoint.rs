use super::*;
use crate::{Error, endpoint::Error as EndpointError};

#[test]
fn every_endpoint_variant_shows_its_display() {
    assert_verbatim(
        &[
            EndpointError::NoHost {
                id: "ssh:devbox".into(),
            },
            EndpointError::SurfaceSwitchingUnsupported,
        ]
        .map(Error::Endpoint),
    );
}
