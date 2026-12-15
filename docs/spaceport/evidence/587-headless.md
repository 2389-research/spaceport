# 587 headless attach/release cycles (A40 slice)

First headless measurement for A40 "No resource leak". **A40 remains `not_run`** in
[`plan/acceptance.json`](../plan/acceptance.json). This file records one measured slice of the
connection's own bookkeeping, not an acceptance result, and makes no OS-resource claim.

Base `f1ad2cc15`, macOS arm64, rustc 1.100.0.

## What the tests measure

`crates/spaceport-core-client/src/connection/tests/cycles.rs` repeats a stream's whole lifecycle
inside one connection worker that writes to memory: a call is registered and claimed the way
`Core::call` does, its answer installs the route, the claim is dropped, and the worker writes the
CLOSE. Nothing here sleeps, spins on a clock, uses a socket, a GUI, a server, a daemon, the
network or a home directory. Every wait is a function call the test drives itself.

The counts come from the live connection state, not from a test-local ledger:
`shared.routes`, `shared.released`, `shared.pending`, `worker.closing` and the outbound frame
queue. Frames are decoded from the worker's own written bytes, so a second CLOSE on one channel
would fail the comparison rather than be counted separately.

```sh
cargo test --locked -p spaceport-core-client --lib connection::tests::cycles
```

Result: 3 passed, 0 failed.

| Test | Cycles | Proves |
| --- | --- | --- |
| `attach_and_subscription_cycles_close_each_route_once_and_hold_nothing` | 8, alternating `TerminalAttach` and `EventsSubscribe`, distinct channel and call ID each | One CLOSE per channel, after the data its release outlived; every count returns to baseline after each cycle; no route stays retained |
| `a_loaded_queue_defers_two_closes_one_turn_and_writes_each_once` | 2 releases behind a full `WRITE_BATCH` of queued frames | A loaded queue defers both CLOSEs by exactly one write turn, then writes each once |
| `a_cycle_cut_by_loss_holds_nothing_and_closes_nothing` | 1 completed cycle, then a released route plus a waiting call at loss | Loss clears routes/releases/pending and writes no CLOSE; a later call is refused as `Error::Lost` |

Measured counts, as asserted in the tests (baseline is all zeros before the first cycle):

| Scenario | Peak routes | Peak releases | Peak pending | Peak queue | Peak deferred closes | After |
| --- | --- | --- | --- | --- | --- | --- |
| 8 attach/subscription cycles, capacity 1 | 1 | 1 | 1 | 1 | 0 | baseline |
| 2 releases behind a full batch of 64 | 2 | 2 | 1 | 64 | 2 | baseline |
| Loss after one cycle | 1 | 1 | 1 | 0 | 0 | baseline |

With one queued frame, the worker writes CLOSE in the same turn. `closing` is empty at both
sampling points. The second row measures a CLOSE deferred to the next turn.

## Focused checks that ran

| Command | Result |
| --- | --- |
| `cargo test --locked -p spaceport-core-client --lib connection::tests::cycles` | 3 passed |
| `cargo test --locked -p spaceport-core-client --lib connection::` | 38 passed, 1 ignored |
| `cargo test --locked -p spaceport-core-client --lib` | 104 passed, 15 ignored |
| `cargo clippy --locked -p spaceport-core-client --all-targets -- -D warnings` | clean |
| `cargo fmt -p spaceport-core-client --check` | clean |

Temporarily removing the release from `Stream::drop` failed all three tests. For example,
the first test saw `(2, Data, …)` but no CLOSE. Restoring the release made all three pass.
No production source changed.

## Limits

- The worker writes into a `Cursor<Vec<u8>>` and the queue is a bounded in-process channel. This
  measures the connection's records and frames, not RSS, heap totals, file descriptors or thread
  counts. No OS-level leak claim follows from it.
- Only one connection worker is exercised, and it is driven by test calls. No Core, GUI window,
  pane attach/detach through the view tree, reconnect, or live server runs here.
- The workspace view layer is untested. The optional `core_terminals` scripted-backend leg was not
  added: that fixture pairs a real socket with deadline-based reads, which this task excludes.
- Bounds are proven for the capacities used (1 and `WRITE_BATCH`); longer runs with many
  concurrent streams under sustained load are not covered.
- A40's herdr1 leg and the native load/OS-resource qualification remain open.
