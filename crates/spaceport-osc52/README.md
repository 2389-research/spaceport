# spaceport-osc52

Decoding the OSC 52 clipboard writes a terminal daemon forwards to a client
that owns no terminal of its own.

A program inside a pane can ask to set the system clipboard with an OSC 52
escape. When the daemon intercepts that escape and has no terminal to write it
to, it sends the bytes to the foreground client instead. Only text is accepted
here: the payload is bounded, must decode as base64, and must be valid UTF-8.
Anything else is dropped rather than guessed at, so a malformed or hostile
escape cannot replace the clipboard with bytes the client never agreed to write.

```rust
use spaceport_osc52::decode;

// "hi" in standard base64, as a daemon forwards it.
assert_eq!(decode("aGk=").as_deref(), Some("hi"));

assert_eq!(decode("not base64!"), None);
```

`MAX_TEXT_BYTES` bounds the decoded write and `MAX_PENDING` bounds how many
writes may wait for the thread that owns the clipboard. Every write replaces the
whole clipboard, so only the last one still matters.

Part of [Spaceport](https://github.com/2389-research/spaceport), a native GPUI
client for the Herdr terminal daemon. Licensed under Apache-2.0; the licence
text is in [LICENSE](LICENSE) and the attribution notices are in
[NOTICE](NOTICE).
