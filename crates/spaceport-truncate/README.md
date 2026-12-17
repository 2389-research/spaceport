# spaceport-truncate

Cutting text a window shows to a length.

Cuts fall between grapheme clusters, so one never leaves half of what a reader
sees as a single character: a letter without its accent, part of an emoji
sequence, or a Hangul syllable without its final consonant. A budget in
characters bounds untrusted text that one cluster can make arbitrarily long,
and a budget in columns keeps a CJK label about as wide as a Latin one.

```rust
use spaceport_truncate::{ELLIPSIS, cut, cut_width, ellipsize, one_line, tab_title};

assert_eq!(cut("hello", 3), Some("hel"));
assert_eq!(cut("hi", 3), None);
assert_eq!(ellipsize("hello", 3), format!("hel{ELLIPSIS}"));

// One line of untrusted text: breaks and controls become single spaces.
assert_eq!(one_line("a\n\tb", 32), "a b");

// A CJK character takes two columns.
assert_eq!(cut_width("日本語", 2), Some("日"));
assert_eq!(tab_title(&"x".repeat(40)), format!("{}{ELLIPSIS}", "x".repeat(28)));
```

`cut` returns the prefix alone, so a caller that wants a marker of its own can
write one, and `ellipsize` adds `ELLIPSIS` for the caller that does not.
`tab_title` is the browser's rule for a tab: the start of a long title, cut by
columns.

Part of [Spaceport](https://github.com/2389-research/spaceport), a native GPUI
client for the Herdr terminal daemon. Licensed under Apache-2.0; the licence
text is in [LICENSE](LICENSE) and the attribution notices are in
[NOTICE](NOTICE).
