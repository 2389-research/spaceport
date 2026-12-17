# spaceport-release-notes

Release notes and product announcements from a daemon, as bounded, display-safe
lines.

The text arrives as Markdown-flavored prose and is untrusted, so `parse` bounds
it, strips the control and bidirectional override characters it carries, and
says what each line is and which byte ranges of it are code, strong, emphasized,
or a link. Links only qualify when they are `http` or `https`, since only those
are opened. Commands shown in code spans or blocks are never run.

```rust
use spaceport_release_notes::{Kind, Mark, parse};

let lines = parse("## 1.4\n- Fix the **clipboard** path\n");

assert_eq!(lines[0].kind, Kind::Heading);
assert_eq!(lines[0].text, "1.4");

assert_eq!(lines[1].kind, Kind::Bullet);
assert_eq!(lines[1].text, "Fix the clipboard path");
assert!(lines[1].highlights().any(|(_, mark)| mark == Mark::Bold));
```

The crate describes the lines and never draws them. `Limits` bounds how much of
a body is scanned, `parse_within` reports whether part of it was left out, and
`note` is a quoted line that says something about the text around it.

Part of [Spaceport](https://github.com/2389-research/spaceport), a native GPUI
client for the Herdr terminal daemon. Licensed under Apache-2.0; the licence
text is in [LICENSE](LICENSE) and the attribution notices are in
[NOTICE](NOTICE).
