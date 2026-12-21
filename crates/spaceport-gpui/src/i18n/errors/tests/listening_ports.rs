use super::*;
use crate::listening_ports::Error;

#[test]
fn every_listening_ports_variant_has_a_message() {
    assert_localized(&[
        Error::Scan(Box::new(crate::Error::NotConnected)),
        Error::Tool,
        Error::Unsupported,
    ]);
}
