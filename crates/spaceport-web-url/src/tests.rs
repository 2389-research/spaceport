#![allow(clippy::unwrap_used)]
use super::*;

#[test]
fn only_bounded_web_addresses_with_a_host_are_accepted() {
    for valid in [
        "http://localhost:3000/",
        "https://example.com/a?b#c",
        "https://[::1]:8080/",
    ] {
        assert!(WebUrl::try_from(valid).is_ok(), "{valid}");
    }
    for invalid in [
        "file:///etc/passwd",
        "javascript:alert(1)",
        "data:text/html,hi",
        "vscode://open",
        "https://",
        "https://a.test/\nb",
        "https://a.test/ b",
        "not a url",
    ] {
        assert!(
            matches!(WebUrl::try_from(invalid), Err(Error::InvalidUrl)),
            "{invalid}"
        );
    }
    let long = format!("https://a.test/{}", "x".repeat(MAX_URL_BYTES));
    assert!(WebUrl::try_from(long.as_str()).is_err());
}

#[test]
fn saved_addresses_are_validated_when_read() {
    assert!(serde_json::from_str::<WebUrl>(r#""https://a.test/""#).is_ok());
    assert!(serde_json::from_str::<WebUrl>(r#""file:///etc/passwd""#).is_err());
}

#[test]
fn the_host_is_found_behind_a_user_name() {
    for (address, host) in [
        ("https://github.com@example.net:8443/a", "example.net"),
        ("https://[::1]:3000/", "[::1]"),
        ("http://bücher.de/", "xn--bcher-kva.de"),
    ] {
        let url = WebUrl::try_from(address).unwrap();
        assert_eq!(&url.as_str()[url.host_range()], host);
    }
}
