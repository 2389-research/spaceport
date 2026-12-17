# spaceport-ago

How long ago something happened, in the largest whole unit that fits: `Now`,
`Minutes(n)`, `Hours(n)`, or `Days(n)`, from seconds elapsed.

The crate names the unit and its count. It writes no words, because the app
holds the messages and shows them in the reader's language. A clock that moved
back reads as now rather than in the future, so callers saturate.

```rust
use spaceport_ago::{Elapsed, elapsed};

assert_eq!(elapsed(30), Elapsed::Now);
assert_eq!(elapsed(5 * 60), Elapsed::Minutes(5));
assert_eq!(elapsed(2 * 3_600), Elapsed::Hours(2));
assert_eq!(elapsed(3 * 86_400), Elapsed::Days(3));
```

Part of [Spaceport](https://github.com/2389-research/spaceport), a native GPUI
client for the Herdr terminal daemon. Licensed under Apache-2.0; the licence
text is in [LICENSE](LICENSE) and the attribution notices are in
[NOTICE](NOTICE).
