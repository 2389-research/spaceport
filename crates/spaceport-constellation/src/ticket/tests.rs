//! What one ticket text round-trips to, and the malformed, empty and id-only
//! inputs it refuses.
use super::*;
use iroh::EndpointId;

fn failed(what: &str, error: impl std::fmt::Display) -> ! {
    panic!("{what}: {error}")
}

fn endpoint() -> EndpointAddr {
    let id = EndpointId::from_bytes(&[0; 32])
        .unwrap_or_else(|error| failed("this machine made no endpoint id", error));
    EndpointAddr::new(id).with_ip_addr(([127, 0, 0, 1], 4242).into())
}

#[test]
fn a_ticket_round_trips_to_the_same_endpoint_address() {
    let addr = endpoint();
    let text = ticket_text(&addr);
    let parsed = parse_ticket(&text).unwrap_or_else(|error| failed("a ticket parsed", error));
    assert_eq!(parsed, addr);
    assert_eq!(parsed.ip_addrs().count(), 1);
    assert!(text.starts_with('{'), "compact JSON: {text}");
    assert!(!text.contains('\n'));
}

#[test]
fn malformed_ticket_text_is_refused_with_its_source() {
    for text in ["", "not json", "{}", "[]", "{\"id\":\"nope\"}"] {
        let error = match parse_ticket(text) {
            Ok(_) => failed("malformed text parsed as a ticket", text),
            Err(error) => error,
        };
        assert!(matches!(error, Error::Ticket(_)), "{text:?}: {error}");
        assert!(
            std::error::Error::source(&error).is_some(),
            "{text:?}: the serde failure is kept"
        );
    }
}

#[test]
fn an_id_with_no_address_is_refused() {
    let id = EndpointId::from_bytes(&[0; 32])
        .unwrap_or_else(|error| failed("this machine made no endpoint id", error));
    let text = ticket_text(&EndpointAddr::new(id));
    assert!(matches!(parse_ticket(&text), Err(Error::TicketEmpty)));
}
