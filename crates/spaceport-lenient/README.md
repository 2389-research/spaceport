# spaceport-lenient

Reading settings from a `config.toml` this program does not own.

A newer daemon may write values this build cannot read: an enum variant added
since, a key whose type changed. Each such value falls back to its own default
instead of failing the whole file, so one new setting cannot stop the client
following every other one. Malformed TOML still fails.

```rust
use serde::Deserialize;

#[derive(Debug, Deserialize)]
struct Settings {
    #[serde(deserialize_with = "spaceport_lenient::or_default")]
    scrollback: usize,
    #[serde(deserialize_with = "spaceport_lenient::or_true")]
    notifications: bool,
}

// Neither value has the shape this build reads.
let settings: Settings = toml::from_str(
    "scrollback = \"lots\"\nnotifications = \"yes\"\n",
)?;
assert_eq!(settings.scrollback, 0);
assert!(settings.notifications);
```

The functions are serde deserializers: `or_default` and `or_true` supply a
default, `value` says whether a value was readable at all, and `entries` reads a
table entry by entry so one unreadable entry is dropped and the others are
kept. A field with `deserialize_with` still needs `default` on the field, or a
default for the whole struct, when the key may be absent.

Part of [Spaceport](https://github.com/2389-research/spaceport), a native GPUI
client for the Herdr terminal daemon. Licensed under Apache-2.0; the licence
text is in [LICENSE](LICENSE) and the attribution notices are in
[NOTICE](NOTICE).
