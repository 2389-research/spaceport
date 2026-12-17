# spaceport-motion

How long things that come and go in a window take to arrive and leave, and the
clock they are measured by.

Each motion is a function of when it started and the time now, so a frame never
depends on the one before it. `Toggle` is the common case, a panel that opens
and closes: it reports how much of itself shows, and reversing mid-way starts
from where it is instead of jumping.

```rust
use spaceport_motion::Toggle;
use std::time::Instant;

let now = Instant::now();
let mut panel = Toggle::default();

// The first report places it without moving.
panel.set(true, now, true);
assert!(panel.is_open());
assert_eq!(panel.shown(now), 1.);

// Closing starts the leave motion.
panel.set(false, now, false);
assert!(panel.moving(now));
```

## Slow motion

Animations read the time from `now()` rather than `Instant::now()`, and take
the length of a motion a host times itself at through `duration()`. While slow
motion is on, `now()` advances a tenth as fast from the moment it was turned on.
Turning it off returns to the real time, so whatever is mid-way finishes at
once. The switch is process-wide: `set_slow(true)` turns it on and `is_slow()`
reads it. Spaceport's QA menu drives it, so an animation can be watched at a
tenth of its speed.

The crate also names the frame rates a repeating mark and an ambient scene ask
for, and how long each half of a blinking cursor shows.

Part of [Spaceport](https://github.com/2389-research/spaceport), a native GPUI
client for the Herdr terminal daemon. Licensed under Apache-2.0; the licence
text is in [LICENSE](LICENSE) and the attribution notices are in
[NOTICE](NOTICE).
