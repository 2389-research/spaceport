# Rex P0 · device budgets · 2026-12-18

**One Rex device can no longer take the room another device needs: the streams
several devices share now have a per-device and a together budget, the busiest
device gives one up first, and a device whose intake falls behind says so in
`rex list`.**
The live half of [#1063](https://github.com/2389-research/spaceport/issues/1063)
— flood one host while measuring a quiet peer's key-to-paint, roster lag and
queue depth — is `not_run` below with its reason, so no number here describes a
running client against a live server.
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
| Flood one server while measuring key-to-paint, roster lag and queue depth on a quiet peer ([#1053](https://github.com/2389-research/spaceport/issues/1053)) | `not_run` | Needs two live clients against one disposable Rex server, and a native window for key-to-paint. No server was started: [#546](https://github.com/2389-research/spaceport/issues/546) limits a run to an explicit fixture, and this machine has none. |
| Compare that run with a quiet baseline against the documented budgets | `not_run` | Same fixture. The budgets here are declared and pinned by tests; none is a measured usage number. |
| Disconnect and reconnect the noisy peer repeatedly, then assert resources return to bounds and the quiet peer stays usable | bounded half `passed`; live half `not_run` | The bounds are pinned by four deterministic tests: `spaceport-rex-runtime`'s `session::tests::repeated_reconnects_return_every_bounded_resource` (64 end-and-open cycles each return the generation, the handoff, the pending operation and the retry wait) and `session::tests::a_noisy_device_reconnecting_leaves_a_quiet_one_usable` (the quiet device's delivery lands in every round with no depth on its handoff), `spaceport-rex-client`'s `control::tests::flood::a_reconnected_connection_gets_its_whole_budget_back` (a replaced `Control` holds no event of the flood before it and answers its own correlated reply, indexed as `reconnect-loop-bounds`), and `rex::recovery::tests::repeated_failures_do_not_grow_the_window` (one waiting task and a bounded recovery history). All four passed in PR #1601's CI at `a80151c5` (the Format, lint, and test jobs on macOS 15, Ubuntu 24.04, Ubuntu 24.04 arm and Windows 2025), and the flood and index commands passed locally at that head (`cargo test --locked -p spaceport-rex-client --all-features --lib -- control::tests::flood:: tests::scenarios`; `just test-rex-failures`: 139 passed, 3 ignored). The live half is `not_run`: repeated restarts of a real server, with the process memory and descriptors that only a running client shows, need the fixture of the row above. |
| Key-to-paint, CPU, RSS, descriptors, worker threads, queue depth | `not_run` | Process measures of a running client against a live server. [#1071](https://github.com/2389-research/spaceport/issues/1071) records the same boundaries for its own baselines. |
| 100 agents / 10 servers, soak and week return ([#1054](https://github.com/2389-research/spaceport/issues/1054)) | `not_run` | Optional opt-in automation; #1063 keeps it optional, and none was built. |
| A visible overload state in the sidebar | `not_run` | This slice exposes overload in the `rex list` text and `--json` reads. A visible badge is a UI change that needs a mockup, and it is left to the follow-up that owns the sidebar state. |

No private data was read, so nothing is redacted here.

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
