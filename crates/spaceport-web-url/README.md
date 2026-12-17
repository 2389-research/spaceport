# spaceport-web-url

A bounded `http` or `https` address with a host.

Browser tabs, terminal links, and chat all carry addresses that come from
somewhere else, and all of them open through one value: at most 8 KiB,
percent-encoded as a page receives it, `http` or `https` only, with a host, and
with no whitespace or control character in it. Nothing in this crate loads a
page; opening one is the caller's, through the system handler.

```rust
use spaceport_web_url::WebUrl;

let url = WebUrl::try_from("https://example.com/docs")?;
assert_eq!(url.as_str(), "https://example.com/docs");
assert_eq!(url.host(), "example.com");

assert!(WebUrl::try_from("file:///etc/passwd").is_err());
```

`WebUrl` serializes as its address, so a value that reaches JSON is re-checked
when it is read back. A failure is `Error::InvalidUrl`, which the app shows as a
message.

Part of [Spaceport](https://github.com/2389-research/spaceport), a native GPUI
client for the Herdr terminal daemon. Licensed under Apache-2.0; the licence
text is in [LICENSE](LICENSE) and the attribution notices are in
[NOTICE](NOTICE).
