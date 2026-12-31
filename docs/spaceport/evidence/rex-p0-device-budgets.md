# Rex P0 · device budgets · 2026-12-18

**One Rex device can no longer take the room another device needs: the streams
several devices share now have a per-device and a together budget, the busiest
device gives one up first, and a device whose intake falls behind says so in
`rex list`.**
**The live half of [#1063](https://github.com/2389-research/spaceport/issues/1063)
— flood one host while measuring a quiet peer's key-to-paint, roster lag and
queue depth — passed on the disposable `lab-rex` guest on 2026-12-31; its
numbers and the budget comparison are in *Flood-vs-quiet live run* below.**
Part of [#1037](https://github.com/2389-research/spaceport/issues/1037) · Stream B,
after [#1046](https://github.com/2389-research/spaceport/issues/1046),
[#1048](https://github.com/2389-research/spaceport/issues/1048) and
[#1071](https://github.com/2389-research/spaceport/issues/1071).

## What one device can hold

Each device owns its observer thread, its screen channel and their queues, so a
host that floods output or stalls costs that device alone. What every device
shares is the pool below, declared once in
`crates/spaceport-gpui/src/rex/budget.rs`:

| Pool | Per device | Together | Reserved |
| --- | --- | --- | --- |
| Complete rosters queued for the window | one, newest replaces the rest | one per device | none |
| Parked streams, kept for the next tab | `PARKED_PER_DEVICE` = 2 | `PARKED_STREAMS` = 4 | the other two streams |
| Attachments alive at once | two (one typing, one detaching) | `INPUT_WORKERS` = 6 | two, finishing a detach |
| Complete rosters skipped between two takes | `SUPERSEDED_ROSTERS` = 8 | per device | none |

A queued roster is already bounded by `MAX_ROSTER_BYTES` where the observer
publishes it, and one stream's command queue (`MAX_COMMANDS`) and emulator
history (`MAX_HISTORY`, `MAX_BYTES`, `MAX_CELLS`) where they are enforced. The
budget module owns only what several devices share, so no bound is declared
twice.

### Scheduling fairly

`budget::evict` answers which device gives up one parked stream:

1. The device the user is opening is spared, so a keystroke never costs the tab
   it is returning to.
2. Among the rest, the largest holder gives first, so a device that idled on many
   tabs never keeps a quiet peer's stream out of the pool.
3. The last of equal holders is charged, which leaves the peer the larger one:
   two devices at the same count take turns as their counts change.
4. A device holding the pool alone gives up its own oldest stream, so opening a
   pane never fails for lack of room.

A device also charges itself: `park_input` keeps only its two newest parked
streams, and drops the oldest, which stops it parking while its tab is left.

### Coalescing, resync and overload

- **Coalescing** is the window taking the newest complete roster: the publisher
  replaces one the window had not taken, and counts the replacement.
- **A gap is not filled.** A sequence gap or a busy event backlog still ends
  that observation epoch (`Error::Sequence`, `Error::Backlog`), so the last
  complete roster stands as `stale`. Coalesced state is never presented as live
  cells.
- **Overload** is reported, not guessed: `rex list --json` carries
  `overloaded`, true while a device published more complete rosters than the
  window took, past `SUPERSEDED_ROSTERS` between two takes. The newest roster
  still stands, and its `state` is still `live`: this names an intake that is
  behind, never a cell that is stale.

## Pinned inputs

| Input | Value |
| --- | --- |
| Base | `origin/main` at `6aaa030d95`, branch `feat/1063-rex-noisy-device` |
| Date | 2026-12-17 (UTC), 2026-12-18 local |
| Machine | Apple M1 Max, 10 cores, 32 GiB, arm64 |
| OS | macOS 26.7.1, Darwin 25.6.0, build 25G313 |
| Toolchain | `rustc 1.100.0 (0ef1bc386 2026-11-09)`, `cargo 1.100.0 (3acc79c0c 2026-11-05)` |
| Profile | default `test` profile; no `--release` run |
| Rex server | none. No server, socket, tunnel or native window was started |
| Transport | none: every check below is in-process |
| Control protocol | 51, unchanged: no request or method was added. The `rex list` reply
carries one more field, `overloaded`, which a reader that does not know it ignores |

## Commands and results

| Command | Result |
| --- | --- |
| `cargo test --locked -p spaceport-gpui --bin spaceport -- rex::budget:: rex::input::tests::parking rex::worker::tests::` | passed: 9 tests |
| `cargo test --locked -p spaceport-gpui --bin spaceport -- control::client::tests::rex_lines` | passed: 9 tests |
| `cargo test --locked -p spaceport-gpui --bin spaceport -- core_terminals::` | passed: 328 tests, 9 ignored |
| `cargo test --locked -p spaceport-gpui --bin spaceport -- rex:: menu::devices:: sidebar::layout_tests::rex:: control::client::tests:: control::server::tests::` | passed: 286 tests |
| `cargo clippy --locked -p spaceport-gpui --bin spaceport --all-targets -- -D warnings` | passed |
| `cargo clippy --locked -p spaceport-gpui --bin spaceport --features integration-test --all-targets -- -D warnings` | passed |
| `cargo fmt --all -- --check` | passed |
| `just check-file-size check-sorted check-conventions check-i18n check-just-operations` | passed |
| `just check-spec` | passed |
| `cargo clippy --locked --workspace --all-targets --all-features -- -D warnings` | `not_run`: the local machine has no Sparkle framework, so `macos-updater` does not build here; the macOS and Windows CI jobs run it |

What the tests pin:

| Test | What it pins |
| --- | --- |
| `rex::budget::tests::the_largest_holder_gives_up_a_stream_first` | the busiest device is charged, not the smallest |
| `rex::budget::tests::the_device_the_user_opens_is_charged_only_when_it_holds_the_pool_alone` | the device receiving the keystroke is spared |
| `rex::budget::tests::equal_holders_take_turns_as_their_counts_change` | two equal holders alternate instead of one starving |
| `rex::budget::tests::a_pool_with_nothing_parked_charges_nobody` | an empty or single-device pool has no victim |
| `rex::budget::tests::a_third_device_still_finds_room_in_the_pool` | two devices at their own budget leave a third room; a detaching worker never eats the pool |
| `rex::budget::tests::a_device_is_overloaded_only_past_the_rosters_it_may_skip` | the budget is coalescing; one past it is overload |
| `rex::input::tests::parking::a_device_parks_only_its_newest_streams` | a device keeps two parked streams and the oldest is dropped and stopped |
| `rex::worker::tests::a_superseded_roster_is_counted_until_the_next_take` | a replaced roster is counted, and a take clears the count |
| `rex::tests::a_device_whose_intake_is_behind_reports_itself_overloaded` | `rex list --json` carries `overloaded` and keeps `state` live |
| `control::client::tests::rex_lines::rex_text_names_an_intake_that_is_behind` | the text read says `overloaded` when the flag is set |

## Not measured

| #1063 asks for | Status | Reason |
| --- | --- | --- |
| Flood one server while measuring key-to-paint, roster lag and queue depth on a quiet peer ([#1053](https://github.com/2389-research/spaceport/issues/1053)) | `passed` (live, 2026-12-31) | `crates/spaceport-rex-client/tests/flood_peer.rs` on `lab-rex`: two connections on one disposable fixture server; one runs `seq 1 1000000` in a flooded session while the quiet peer's key-to-paint, roster lag and queue depth are sampled, then the quiet baseline. Numbers in *Flood-vs-quiet live run* below. |
| Compare that run with a quiet baseline against the documented budgets | `passed` (live, 2026-12-31) | Quiet baseline and flood run measured in the same harness run; comparison against `QUEUED_ROSTERS`, `INPUT_WORKERS`, `SCREEN_STALL_TICKS`, `RETENTION` and `PARKED_STREAMS` is in *Flood-vs-quiet live run* below, with the one budget that does not map to this harness named there. |
| Disconnect and reconnect the noisy peer repeatedly, then assert resources return to bounds and the quiet peer stays usable | bounded half `passed`; live half `not_run` | The bounds are pinned by four deterministic tests: `spaceport-rex-runtime`'s `session::tests::repeated_reconnects_return_every_bounded_resource` (64 end-and-open cycles each return the generation, the handoff, the pending operation and the retry wait) and `session::tests::a_noisy_device_reconnecting_leaves_a_quiet_one_usable` (the quiet device's delivery lands in every round with no depth on its handoff), `spaceport-rex-client`'s `control::tests::flood::a_reconnected_connection_gets_its_whole_budget_back` (a replaced `Control` holds no event of the flood before it and answers its own correlated reply, indexed as `reconnect-loop-bounds`), and `rex::recovery::tests::repeated_failures_do_not_grow_the_window` (one waiting task and a bounded recovery history). All four passed in PR #1601's CI at `a80151c5` (the Format, lint, and test jobs on macOS 15, Ubuntu 24.04, Ubuntu 24.04 arm and Windows 2025), and the flood and index commands passed locally at that head (`cargo test --locked -p spaceport-rex-client --all-features --lib -- control::tests::flood:: tests::scenarios`; `just test-rex-failures`: 139 passed, 3 ignored). The live half is `not_run`: repeated restarts of a real server, with the process memory and descriptors that only a running client shows, need the fixture of the row above. Update 2026-12-31: descriptors and threads across 10 reconnect rounds against a live fixture are recorded in [rex-p1-process-measures.md](rex-p1-process-measures.md); repeated noisy-peer reconnects while a quiet peer stays usable live remain `not_run`. |
| Key-to-paint, CPU, RSS, descriptors, worker threads, queue depth | `recorded` (live, 2026-12-31) | Process measures against a live fixture on `lab-rex` in [rex-p1-process-measures.md](rex-p1-process-measures.md); the quiet peer's key-to-paint, roster lag and queue depth in *Flood-vs-quiet live run* below. |
| 100 agents / 10 servers, soak and week return ([#1054](https://github.com/2389-research/spaceport/issues/1054)) | `not_run` | Optional opt-in automation; #1063 keeps it optional, and none was built. |
| A visible overload state in the sidebar | `not_run` | This slice exposes overload in the `rex list` text and `--json` reads. A visible badge is a UI change that needs a mockup, and it is left to the follow-up that owns the sidebar state. |

No private data was read, so nothing is redacted here.

## Flood-vs-quiet live run (lab-rex, 2026-12-31)

**Measured:** `crates/spaceport-rex-client/tests/flood_peer.rs` (ignored live
test, one disposable fixture). One connection opened a shared terminal on the
quiet session and another observed the roster; a second connection opened a
shared terminal on the flooded session and ran `seq 1 1000000` (about 6.9 MB of
shell output) while the quiet peer's key-to-paint, roster lag and queue depth
were sampled; the same three measures then ran with no flood as the quiet
baseline. The test passed (1 passed in 0.59 s); machine-readable record:
[`rex-p0-flood-peer.json`](rex-p0-flood-peer.json). The JSON is the record — it
carries the harness's report for the measured commit — and the cells below are
transcribed from it.

| Input | Value |
| --- | --- |
| Measured at | harness commit `32af1a47ce70c5547166598e6fbdeba6c1347386` (branch `test/flood-peer`, based on `main` `fd935aabb2`); the harness and this section are the additions |
| Date | 2026-12-31 |
| Machine | disposable Ubuntu 24.04.5 guest `lab-rex` (VM 210 on pmx-04): 12th Gen Intel Core i5-12500T, 4 vCPU, 16 GiB |
| Kernel | `Linux 6.8.0-155-generic x86_64` |
| Toolchain | `rustc 1.100.0 (0ef1bc386 2026-11-09)`, `cargo 1.100.0 (3acc79c0c 2026-11-05)`, default `test` profile |
| Rex server | `rex 1.0.1`, commit `fd6318a2a8b1aeb29f554dc25d55aaaa8febbdb0`, api revision 31 at `/bin/rex`, private fixture root `rx<pid>-<nanos>-<counter>` under `/tmp` (`--restore=false --no-fs`) |
| Transport | local Unix socket inside the fixture root (no SSH, no TLS, no native window) |
| Client | the integration test process (`spaceport-rex-client`, test profile) |
| Workload | quiet baseline: 64 keys after one warm-up key, and 8 roster changes (a temporary session created then ended each, 16 lags); flood run: the same 64 keys and 16 lags while the flooded terminal streamed `seq 1 1000000` (44 painted batches / 1034 rows in the 312 ms measuring window, an update 0 ms before the stop) |

Measured cells (`p50` / `p95` / `max`; key-to-paint in µs, roster lag in ms):

| Measure | Quiet baseline | During flood | Change |
| --- | --- | --- | --- |
| Key-to-paint on the quiet peer (n=64) | 232 / 277 / 324 µs | 559 / 1 822 / 2 809 µs | p50 2.4×, p95 6.6× |
| Roster lag on the quiet peer (n=16) | 9 / 11 / 11 ms | 14 / 35 / 35 ms | p50 1.6×, p95 3.2× |
| Unread queue on the quiet observer socket | 0 B max | 0 B max | none |
| Unread queue on the quiet terminal sockets (control, data) | 0 B max | 0 B max | none |
| Slowest single key input→paint (`max_quiet_gap_ms`) | 0 ms | 2 ms | 2 ms |
| Client process threads (test process) | 4 | 5 | +1 (the flood drain thread) |

`max_quiet_gap_ms` in the JSON is the slowest single key's input-to-paint
elapsed (the maximum over the 64 keys), not an inter-update gap; the harness
does not time gaps between painted updates.

### Budget comparison

Compared with the budgets named for #1063 (declared in
`spaceport-rex-runtime/src/budget.rs` and `subscription.rs` and the client's
`control/inbox.rs`); any miss is named:

| Budget | Budget value | Measured on the quiet peer during the flood | Verdict |
| --- | --- | --- | --- |
| `QUEUED_ROSTERS` | 1 complete roster waiting | 0 unread bytes on the observer socket throughout | pass — never queued |
| `INPUT_WORKERS` | 6 attachments alive at once | 5 threads in the client process (two attachments, the observer, the flood drain and the harness) | pass; note this is a process thread count, not the window's attachment pool |
| `SCREEN_STALL_TICKS` | 30 ticks at 100 ms = 3 s | slowest single key 2 ms; the harness does not time gaps between painted updates | pass — 1 500× under |
| `RETENTION` | 256 events per connection | no overload, no gap, 0 queued bytes; the observer settled on every change (16/16) | pass — not approached |
| `PARKED_STREAMS` | 4 parked streams in the pool | not exercised: this harness holds two live attachments and parks none | `not_run` — a window-side pool |
| In-process key-to-paint gate (1.5× the recorded test-profile p95, 82.3 µs → 123.5 µs) | 123.5 µs | 277 µs quiet, 1 822 µs p95 during flood | **miss, named:** the live path includes the server round trip and the pty echo and is not the in-process cell; the gated cell (`just check-rex-perf`) is unchanged and still measures the in-process path |

What these numbers say: the flood cost the quiet peer about 327 µs at p50 on a
keystroke and about 5 ms at p50 on a roster change, while its queues stayed at
0 unread bytes and its slowest single key took 2 ms.
The quiet peer's slack against the device budgets (`QUEUED_ROSTERS`,
`SCREEN_STALL_TICKS`, `RETENTION`) is untouched by the flood; the only miss is
against the in-process decoder gate, which measures a different path.

Limits: one run on one machine in the test profile; 64 keys and 16 roster
changes per state, so p95 is a coarse figure; the "two clients" are two
connections from one test process (threads and memory are not separable per
client); the flood drains the flooded terminal as fast as it can (a slow
flooded reader is the slow-consumer state in
[rex-p1-process-measures.md](rex-p1-process-measures.md)); `PARKED_STREAMS`
belongs to the window and was not exercised; macOS and the native window were
not used.

## Remaining limits

- The per-device roster queue is one slot per device, so a flood costs one
  roster per device plus the decode that produced it. That decode cost per
  epoch is the number
  [`rex-p1-perf-baselines.md`](rex-p1-perf-baselines.md) records; it is not
  re-measured here.
- The aggregate pool counts devices, not their trees: fifty saved devices still
  mean fifty observer threads. Bounding device count is the catalog's, not this
  pool's.
- `overloaded` is additive in the `rex list` reply, and the control protocol
  stays 51 because no request or method changed. Revision 51 was bumped for a
  report field (the doctor's abilities), so a project that keeps that rule for
  replies should bump once the in-flight 52 and 53 land.
- `overloaded` describes one interval between two takes. A device that floods
  and then stops reports false again on its next take, which is deliberate: the
  flag names current pressure, not history. `recovery` in the doctor's report
  is where history lives.
