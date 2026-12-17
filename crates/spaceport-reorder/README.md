# spaceport-reorder

Reordering by dragging, shared by a sidebar's rows and a tab strip: when a
pressed item lifts, which gap the carried item points at, and how far the other
items slide to preview the drop.

Positions are along one axis, so the same rules serve a column and a row.

```rust
use spaceport_reorder::{preview, slot_for};

// Three rows of 20 px each. The first row is carried, and its card now sits
// below the middle of the last row.
let spans = [Some((0., 20.)), Some((20., 40.)), Some((40., 60.))];
let slot = slot_for(&spans, 0, (65., 85.));
assert_eq!(slot, 3);

// The rows it passes close its place, and it takes the room they left.
assert_eq!(preview(&[20., 20., 20.], 0, 3), vec![40., -20., -20.]);
```

`slot_for` reads every item's resting span, so a hidden item never blocks the
carried one. `Beside::Before` or `Beside::After` names the neighbour a landed
item sits beside, and `Beside::and_then` maps that anchor to whatever the caller
keeps. `Slide` eases an item between two shifts and turns around mid-way when a
gap moves.

`LIFT_DELAY`, `LIFT_DISTANCE`, `SLIDE`, and `SETTLE_TIMEOUT` are the timings the
gestures use. A build that enables the `test-support` feature settles a slide at
once, so a test harness checks where items go without waiting on a frame clock.

Part of [Spaceport](https://github.com/2389-research/spaceport), a native GPUI
client for the Herdr terminal daemon. Licensed under Apache-2.0; the licence
text is in [LICENSE](LICENSE) and the attribution notices are in
[NOTICE](NOTICE).
