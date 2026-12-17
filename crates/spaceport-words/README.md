# spaceport-words

Word boundaries for single-line text fields, which Option-Left, Option-Right,
Option-Backspace, and Option-Delete move and delete by, as in every macOS field
(Ctrl elsewhere).

Words are Unicode word segments (UAX #29) holding a letter or digit. So
`foo_bar` and `1.5` stay whole, and the spaces and punctuation around a word are
skipped along with the word they precede.

```rust
use spaceport_words::{next_end, previous_start};

let text = "alpha beta_gamma";

// The field's text is `&text[..caret]` to one end and `&text[caret..]` to the
// other; a byte offset that is not on a boundary moves to the nearest one.
assert_eq!(previous_start(text, text.len()), 6);
assert_eq!(next_end(text, 0), 5);
```

The crate reports byte offsets only. It never changes the text, so the field
decides what a word selection does.

Part of [Spaceport](https://github.com/2389-research/spaceport), a native GPUI
client for the Herdr terminal daemon. Licensed under Apache-2.0; the licence
text is in [LICENSE](LICENSE) and the attribution notices are in
[NOTICE](NOTICE).
