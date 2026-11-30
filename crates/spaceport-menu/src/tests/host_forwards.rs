//! The remote port a saved device's forward page names — the field's text,
//! trimmed, and refused unless it is a whole number from 1 to 65535 — and the
//! address SSH answers it on.

use crate::host::forwards::{address, local, port};

#[test]
fn ports_are_whole_numbers_from_1_to_65535() {
    assert_eq!(port(" 3000 ").map(|port| port.get()), Some(3000));
    assert_eq!(port("1").map(|port| port.get()), Some(1));
    assert_eq!(port("65535").map(|port| port.get()), Some(65535));
    for text in [
        "",
        "  ",
        "0",
        "65536",
        "-1",
        "+80",
        "3000:4000",
        "localhost:3000",
        "8 0",
    ] {
        assert_eq!(port(text), None, "{text:?}");
    }
}

#[test]
fn a_forward_answers_on_ipv4_loopback_and_opens_the_page_root() {
    assert_eq!(local(10080), "127.0.0.1:10080");
    assert_eq!(address(10080), "http://127.0.0.1:10080/");
    // The listening port is the one SSH reported, and the address names the
    // host and port `local` gives it, so a row's text and its link agree.
    assert_eq!(local(1), "127.0.0.1:1");
    assert_eq!(address(1), format!("http://{}/", local(1)));
}
