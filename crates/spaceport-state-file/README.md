# spaceport-state-file

Small JSON state files a program owns.

Reads are bounded, writes replace the file atomically, and the latest value is
saved on a worker, so a change made on the thread that draws never waits for the
disk. A value the disk refused is kept and tried again rather than dropped.

```rust
use spaceport_state_file::{read, write};

#[derive(serde::Deserialize, serde::Serialize)]
struct State {
    tabs: Vec<String>,
}

let path = std::path::Path::new("state/tabs.json");
write(path, &State { tabs: vec!["one".to_owned()] })?;

let bytes = read(path, 64 * 1024)?.unwrap_or_default();
let restored: State = serde_json::from_slice(&bytes)?;
assert_eq!(restored.tabs, ["one"]);
```

`read` returns `None` for a file that does not exist yet and `Error::Size` past
its limit. `preserve_rejected` and `preserve_rejected_file` keep the bytes of a
file a caller refused to load in a private file beside it, before the caller
replaces it. `Writer` is the worker: `start` names it for the log, `save`
replaces the pending value without touching the disk, and `finish` writes what
is pending and stops it.

Part of [Spaceport](https://github.com/2389-research/spaceport), a native GPUI
client for the Herdr terminal daemon. Licensed under Apache-2.0; the licence
text is in [LICENSE](LICENSE) and the attribution notices are in
[NOTICE](NOTICE).
