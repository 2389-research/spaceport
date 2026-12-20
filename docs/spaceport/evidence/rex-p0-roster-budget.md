# Rex P0 · roster refresh budget · 2026-12-20

**The observer now applies events for as long as the connection stands and
reads the whole catalog only when a catalog change needs it, when a rescan
burst spends its budget, or when the reconcile cadence elapses: every 30 s on a
device a window shows, four times less often on a hidden one.**
Every other view change re-reads only the session it names (five calls where
the full pass costs `2 + 5n`), and the roster cache lives for one connection
generation.
Part of [#1037](https://github.com/2389-research/spaceport/issues/1037) · Stream B ·
[#1048](https://github.com/2389-research/spaceport/issues/1048) · [#546](https://github.com/2389-research/spaceport/issues/546) ·
depends on [#1045](https://github.com/2389-research/spaceport/issues/1045).

Every number below is measured from the in-process fixture on a Unix socket
pair. No Rex server, SSH forward, HTTPS endpoint or native window ran, so the
live and CPU columns are `not_run` with their reasons in [Not measured](#not-measured).

## Pinned inputs

| Input | Value |
| --- | --- |
| Base | `origin/main` at `e689a82961099752201aa4b0e1a2823ab83961c6`, branch `feat/1048-roster-refresh` |
| Date | 2026-12-20 (UTC) |
| Machine | Apple M4 Max, 16 cores, 128 GiB, arm64 |
| OS | macOS 15.7.1, Darwin 24.6.0, build 24G231 |
| Toolchain | `rustc 1.100.0 (0ef1bc386 2026-11-09)`, `cargo 1.100.0 (3acc79c0c 2026-11-05)` |
| Profile | default `test` profile; no `--release` run |
| Rex server | none. No server, socket, tunnel or native window was started |
| Transport | none: the fixture is a `UnixStream` pair inside the test process |
| Control protocol | 31, unchanged: no request or method was added. Both new helpers (`observe_with`, `Visibility`) are local API |

## What changed

| Concern | Before | After |
| --- | --- | --- |
| Quiet connection | Settle ended on the 3 s window or the idle read timeout, then the outer loop read the whole catalog (one full pass every ~3–4 s) | An idle window only checks the cadence; the catalog is read every 30 s (shown) or 120 s (hidden) |
| Busy connection | Every settle window spent a full pass even when events already named the change | Events apply at once; a view change re-reads its session (5 calls); a full pass runs at the cadence and on `Outcome::Refresh` |
| Cache | Roster resident per epoch, revision guards on events | Named `Cache` in `control/mod.rs`: the catalog sequence its pass came from, each terminal's status mark, each session's published revision, and when the pass ran. A new generation starts with a full pass |
| Background device | No signal; work was the same as foreground | `Monitor::visible() && monitor.surface.is_some()` read on the monitor's 80 ms wake, through `Feed::show` / `Publisher::shown` into `control::observe_with(..., Visibility::Shown \| Hidden, ...)`. Only the silent cadence changes; events still apply at once |
| Concurrency | One in-flight request per connection (`Inbox::pending` + reply id correlation), one observer thread per device | Unchanged per connection; the scan bounds are named above. No fleet-wide bound exists (see [Remaining limits](#remaining-limits)) |

The cadence lives in `crates/spaceport-rex-client/src/control/mod.rs`
(`RECONCILE_AFTER` = 30 s, `HIDDEN_RECONCILE` = 4, `Visibility::reconcile_after`);
the wiring is `crates/spaceport-gpui/src/rex/worker.rs` (`receive_observations`
and `watch`) and `crates/spaceport-rex-runtime/src/subscription.rs`
(`Publisher::shown`, `Feed::show`). `control::observe` stays foreground for the
CLI, doctor and replay callers; `observe_with` is the worker's entry.

## Measurements

Synthetic catalogs of 5, 20, 50 and 100 sessions, one terminal per session,
served by the fixture in
`crates/spaceport-rex-client/src/control/tests/roster_budget.rs`. The peer
counts every request and every reply, so the byte columns are the JSON frames
on the socket.

| Sessions | Full pass calls | Full pass reply bytes | Full pass request bytes | One changed session calls | Changed session reply bytes | Changed session request bytes |
| --- | --- | --- | --- | --- | --- | --- |
| 5 | 27 | 5,880 | 2,631 | 5 | 1,109 | 497 |
| 20 | 102 | 23,178 | 10,089 | 5 | 1,114 | 502 |
| 50 | 252 | 57,918 | 25,149 | 5 | 1,114 | 502 |
| 100 | 502 | 115,818 | 50,249 | 5 | 1,114 | 502 |

The call counts match the card's model exactly: two catalog calls, four calls
per session (`session.view` twice, `session.list_clients`,
`session.list_blocks`) and one status call per terminal (`2 + 5n`).

| Workload (in-process fixture) | 5 | 20 | 50 | 100 |
| --- | --- | --- | --- | --- |
| Quiet, shown: catalog passes in 120 s | 4 (108 calls) | 4 (408) | 4 (1,008) | 4 (2,008) |
| Quiet, hidden: catalog passes in 120 s | 1 (27) | 1 (102) | 1 (252) | 1 (502) |
| Busy, one view change per event | 5 calls + cadence pass | 5 + cadence | 5 + cadence | 5 + cadence |
| Cadence pass reply bytes (9/108/108/113 more than the first pass: echoed request ids gain digits plus the one-byte label) | 5,889 | 23,286 | 58,026 | 115,931 |
| Cadence pass request bytes | 2,615 | 10,172 | 25,232 | 50,337 |

Reply bytes in the cadence pass are 9/108/108/113 bytes above the first pass:
the echoed request ids in the second pass are longer (size 20: replies echo ids
103–204 instead of 1–102, +108 bytes) and the silent label gained one byte.
Request bytes compare 2,615/10,172/25,232/50,337 with the first pass's
2,631/10,089/25,149/50,249: the second pass opens with `session.list {}`
instead of `session.attach_all {"event_scope":"all"}` while the request ids
grow a digit, so the net is −16 bytes at size 5 and +83/+83/+88 at 20/50/100.

Code-derived comparison for 100 sessions over 120 s (not measured on a live
server): before, a full pass every settle window is 30 passes at the quiet read
timeout (4 s) and 40 passes on a busy connection (3 s), so 15,060 or 20,080
calls; after, 2,008 calls when shown and 502 when hidden, plus 5 calls for each
named view change.

Update path: one `session_view_changed` event selects one session re-read of
five calls and publishes the new roster; a notice at or below the held session
revision costs zero calls. A notice that arrives while a full pass is in flight,
after its session was read and before the closing catalog reply, is re-read
inside that same pass instead of waiting for the next cadence. A hidden device
applies the same event with zero cadence delay (pinned in the fixture test).

## What the tests pin

| Test | What it pins |
| --- | --- |
| `control::tests::roster_budget::a_catalog_pass_costs_the_model_calls_for_each_roster_size` | the 5/20/50/100 catalogs cost 27/102/252/502 calls with the model's split, and records bytes |
| `control::tests::roster_budget::one_changed_session_re_reads_only_that_session_at_each_size` | a view change costs exactly five calls and no catalog pass at every size, shown or hidden, and publishes the independent full pass |
| `control::tests::roster_budget::a_notice_at_the_held_revision_costs_no_read` | the session revision cache: a notice at the held revision adds no call |
| `control::tests::roster_budget::a_quiet_device_reconciles_on_the_cadence_and_a_hidden_one_waits_four_times_longer` | no catalog call before the cadence; one full pass at it; the silent label change is caught; 30 s vs 120 s step count and stamps; events still apply when hidden |
| `control::tests::roster_budget::a_new_generation_reads_every_session_instead_of_reusing_the_cache` | a reconnect reads every session again; nothing crosses generations |
| `control::tests::roster_budget::a_hidden_device_waits_four_times_longer_between_catalog_passes` | `Visibility::Shown` 30 s and `Visibility::Hidden` 120 s |
| `control::tests::refresh::an_external_creation_reconciles_through_the_catalog_pass` | an external creation is a full catalog pass and equals the independent snapshot |
| `control::tests::refresh::a_reordered_roster_reconciles_through_the_catalog_pass` | a move/reorder is a full catalog pass and preserves the server order |
| `control::tests::refresh::an_external_tab_re_reads_only_its_session` | a second tab re-reads its session (six calls: five plus one status per terminal) and equals the independent snapshot |
| `control::tests::refresh::a_dropped_event_ends_the_epoch_and_a_new_connection_converges` | an `event_dropped` ends the epoch with `Sequence`, publishes no later frame, and a fresh connection converges on the full snapshot |
| `control::tests::refresh::a_reconnect_reads_every_session_and_converges` | a reconnect over a changed roster reads every session and matches the independent snapshot |
| `control::tests::refresh::a_restored_session_cannot_rewind_past_a_rescanned_revision` | a rescan's higher revision stays in the history, so a session restored under its old ID at a lower revision ends the epoch as `StaleView` |
| `control::tests::refresh::a_view_change_racing_the_catalog_tail_lands_in_the_same_pass` | a view change queued after a session's read and before the closing catalog reply is re-read inside the same pass (12 calls total) and published at revision 2, not after the cadence |
| `rex::worker::tests::a_device_no_window_shows_is_reported_hidden_to_its_observer` | the monitor's visibility reaches the publisher: Herdr/no surface is hidden, a claimed Rex surface is shown |
| `subscription::tests::a_connection_starts_shown_and_the_window_tells_it_when_it_is_hidden` | the handoff flag starts foreground and the window's half sets it |

Existing differential, removal, ordering and status-replay tests in
`tests/refresh.rs` and `tests/control.rs` are unchanged and green.

## Commands and results

| Command | Result |
| --- | --- |
| `cargo test --locked -p spaceport-rex-client --all-features` | passed: 202 passed, 6 ignored (lib); 11 passed, 1 ignored (`rex_fixture`); 0 passed, 1 ignored (`ssh`); 0 doc-tests |
| `cargo test --locked -p spaceport-rex-runtime` | passed: 70 passed, 0 failed |
| `cargo test --locked -p spaceport-gpui --bin spaceport -- rex::` | passed: 326 passed, 0 failed |
| `just check-file-size && just check-conventions && just check-sorted && just format-check` | passed |
| `cargo clippy --locked -p spaceport-rex-client -p spaceport-rex-runtime -p spaceport-gpui --all-targets -- -D warnings` | passed |

The measurement lines are printed by
`cargo test --locked -p spaceport-rex-client --all-features --lib control::tests::roster_budget -- --nocapture`;
the table above transcribes one run on the pinned machine.

## Not measured

| #1048 asks for | Status | Reason |
| --- | --- | --- |
| Calls, bytes, update delay and CPU over local, SSH and HTTPS | `not_run` for the live transports; calls and bytes measured on the in-process fixture | No Rex server or authorized SSH/Tailscale fixture was started ([#546](https://github.com/2389-research/spaceport/issues/546) limits a run to an explicit fixture). Update delay is recorded as the call path (one event, five calls, published), not wall-clock milliseconds |
| CPU, RSS, descriptors per roster size | `not_run` | Process measures of a running client against a live server. The fixture runs in the test process itself |
| Stable/busy/foreground/background contrast over live transports | `not_run` | The fixture covers the four workload shapes; transport differences stay fixture-only claims |
| Larger fleet experiments | `not_run` | Optional [#1054](https://github.com/2389-research/spaceport/issues/1054); not built here |

## Remaining limits

- **No fleet-wide concurrency bound.** Each connection keeps one request in
  flight with per-connection correlation and one observer thread, and the scan
  work is bounded per device (`RESCANS_PER_SETTLE` 8, five calls per rescan,
  `2 + 5n` per full pass). Nothing limits how many devices read the catalog at
  once. A cross-device limit needs a shared admission design across
  connections; it is recorded for a follow-up rather than added here.
- **Silent changes can hide for one cadence.** A label on a detached block, a
  missed status report or a silently moved layout is invisible until the next
  full pass: up to 30 s when shown, up to 120 s when hidden. Creation, removal
  and ordering events still trigger a catalog pass at once.
- **Visibility is sampled.** The window's shown state is read on the monitor's
  80 ms wake and by the observer on its next idle wake (the connection's 4 s
  read timeout), so a device hidden a moment ago can reconcile once more at the
  shown cadence.
- **The fixture is not the wire.** The byte counts are the fixture's synthetic
  replies; a live server's labels, status records and detached blocks change
  them. The call counts depend only on the request shape and are the stable
  numbers.

No private data was read, so nothing is redacted here.
