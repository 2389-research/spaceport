# A39/A40: Core inspection and attach-cycle resource measurements

Records OS-level resource measurements for the Core legs of
[#587](https://github.com/2389-research/spaceport/issues/587) (A39 bounded
inspection, A40 no resource leak), the numbers PR
[#870](https://github.com/2389-research/spaceport/pull/870) left unwritten, and
follows up in [#1008](https://github.com/2389-research/spaceport/issues/1008).
Every number below came from one run of the harness on this machine; the
commands and reading tools are beside each table. Nothing here is estimated, and
a cell this run did not measure says so.

PR #870 proved the client half headlessly, in
`crates/spaceport-core-client/src/connection/tests/cycles.rs`: one CLOSE per
released route (`attach_and_subscription_cycles_close_each_route_once_and_hold_nothing`),
and a full budget of waiting calls beside 65 open routes, each closed once
(`live_streams_leave_the_full_call_budget_and_close_in_batches`). Both exist at
the pinned commit and at `origin/main` `e74c6f87f`; `git grep -n
'live_streams_leave_the_full_call_budget' origin/main` finds them. Those tests
prove record accounting, not OS cost. What follows is the same cycle shape
driven over a real socket against a private Core, with the Core process sampled
by `ps` and `lsof`.

## Pinned inputs

| Input | Value |
| --- | --- |
| Spaceport commit | `cd77eab0425a32cb31fe82b0fe0bed6341ef3686` (`origin/main` when the run was made); the harness and this note are the only additions on top of it, so every measured path is that commit's code |
| Date | 2026-12-16 |
| Machine | Apple M4 Max, 128 GiB, arm64 (host `maximum-entropy`) |
| OS | macOS 15.7.1 (Darwin 24.6.0) |
| Toolchain | `rustc 1.100.0 (0ef1bc386 2026-11-09)`, `cargo 1.100.0 (3acc79c0c 2026-11-05)`, default `test` profile (unoptimized client) |
| Core | `herdr-core` `hc 0.1.19`, passed as `HERDR_CORE_TEST_BINARY` |
| Fixture | `Sandbox::start` in `crates/spaceport-core-client/src/tests/live.rs`: a temp home, socket, `XDG_*` roots and `TMPDIR`, its own `serve` child |

No user daemon, socket, config or home is involved. The fixture clears the
environment and starts its own Core; `Sandbox::stop` runs `server stop` in that
private environment and reaps the child, which is the path
`just test-core <binary>` already uses.

## Method

The harness is `crates/spaceport-core-client/src/tests/live/resources.rs`. Each
scenario starts a private Core hosting one `sh -c "sleep 60"` terminal and then
repeats a round: `terminal.attach` (80×24), `events.subscribe`,
`terminal.list(false)` and `doc.get`, sampled while all of them are open, then
every handle dropped. One round runs before the baseline, so a record or buffer
created lazily on first use is not counted as growth.

Four readings are taken of the Core process per sample, all of them the Core's
own, not the client's:

| Metric | Reading |
| --- | --- |
| RSS | `ps -o rss= -p PID` (KiB) |
| Open descriptors | `lsof -p PID -F f` — one `f` line per open file, no header (Linux: `ls /proc/PID/fd`) |
| Threads | `ps -M -p PID` lines below the header (Linux: `ls /proc/PID/task`) |
| CPU | `ps -o time= -p PID`, cumulative user+system, differenced across the run; percent is that delta over wall time on one core |

```sh
export CARGO_TARGET_DIR=…/target
HERDR_CORE_TEST_BINARY=/absolute/path/to/herdr-core \
  cargo test --locked -p spaceport-core-client --lib resources::a_private_core \
  -- --ignored --nocapture --test-threads=1
```

The run took 16.3 s of wall time in total and passed: the fixture terminal was
still `live` after every detach and every disconnect, and each scenario asserted
descriptors and threads settled within 8 of baseline.

## Measured cells

### Attach, inspect and release, 96 rounds on one connection (12.97 s)

| Reading | Baseline | Peak | Final |
| --- | --- | --- | --- |
| RSS | 10,080 KiB | 11,728 KiB | 11,728 KiB |
| Open descriptors | 19 | 20 | 19 |
| Threads | 8 | 8 | 6 |
| CPU (cumulative) | 10 ms | 40 ms | 40 ms |

CPU cost of the whole 96-round run: 30 ms, 0.23% of one core.

RSS reaches its plateau and stays there. Per-round resident size, KiB, in runs
of 16 rounds:

```
10352 10368 10592 10592 10736 10752 10752 10752 10768 11152 11152 11152 11232 11360 11552 11632
11632 11632 11632 11632 11632 11648 11648 11648 11648 11648 11648 11648 11648 11648 11648 11648
11648 11648 11648 11648 11648 11632 11632 11712 11712 11712 11712 11728 11728 11728 11728 11728
11728 11728 11728 11728 11728 11728 11728 11728 11728 11728 11728 11728 11728 11728 11728 11728
11728 11728 11728 11728 11728 11728 11728 11728 11728 11728 11728 11728 11728 11728 11728 11728
11728 11728 11728 11728 11728 11728 11728 11728 11728 11728 11728 11728 11728 11728 11728 11728
```

The last change is at round 44; rounds 44–96 hold 11,728 KiB without moving.
Resident size did not fall back to baseline anywhere in these runs, so this is a
high-water mark 1.6 MiB above baseline that then held for 52 rounds, not
continued growth. Descriptors read 19 in every sample but one, which read 20, so
neither a released attachment nor a released subscription cost the Core a
descriptor — channels multiplex on the one socket. Threads read 8 in every
sample but the final, which read 6.

### Connect, attach, inspect, release and reconnect, 12 rounds (1.54 s)

| Reading | Baseline | Peak | Final |
| --- | --- | --- | --- |
| RSS | 10,496 KiB | 11,856 KiB | 11,856 KiB |
| Open descriptors | 18 | 19 | 18 |
| Threads | 8 | 8 | 8 |
| CPU (cumulative) | 10 ms | 10 ms | 10 ms |

Each new client connection cost the Core exactly one descriptor (18 → 19), and
dropping the client returned it (19 → 18), every round. CPU stayed under the
10 ms `ps` granularity for the whole run.

### 64 subscription streams held open at once, then released (124 ms)

64 is the count of the client's call budget, `MAX_IN_FLIGHT`, chosen so the
stream count matches it. It is not the same resource. `MAX_IN_FLIGHT` caps
`pending`, the calls still waiting for an answer
(`crates/spaceport-core-client/src/connection.rs:46`, checked at
`connection.rs:242`); a stream leaves `pending` when its answer arrives and
becomes a route. So this scenario measures 64 routes held open on one
connection, and it does not saturate `MAX_IN_FLIGHT`: the subscribes were issued
one after another, each answered before the next, so at most one call was ever
in flight.

| Reading | Baseline | With 64 held | Final |
| --- | --- | --- | --- |
| RSS | 9,504 KiB | 9,984 KiB | 10,016 KiB |
| Open descriptors | 19 | 19 | 19 |
| Threads | 8 | 8 | 8 |
| CPU (cumulative) | 10 ms | 10 ms | 10 ms |

64 held subscription streams cost 480 KiB in the recorded run (7.5 KiB each)
and no descriptor or thread. A re-run added 48 KiB for the same 64, so read the
per-stream cost as well under 1 MiB for 64 streams rather than a fixed figure.
All 64 listed the one fixture terminal before release, and the release returned
the Core to its baseline descriptor count.

## Bounded limits the run is read against

Source constants of the measured commit, listed so a reader can see how far this
run stayed from each. Only one of them was pushed: the 64 held streams above,
which is the count of `MAX_IN_FLIGHT` but not that budget.

| Bound | Value | Where |
| --- | --- | --- |
| Calls waiting for answers | 64 (`MAX_IN_FLIGHT`) | `crates/spaceport-core-client/src/connection.rs:46` |
| Frames queued to the worker | 1,024 (`MAX_OUTBOUND`) | `connection.rs:48` |
| Frames per write turn | 64 (`WRITE_BATCH`) | `connection.rs:50` |
| Buffered bytes per stream | 8 MiB (`MAX_BUFFERED`) | `crates/spaceport-core-client/src/stream.rs:26` |
| `terminal.put` payload | 8 MiB (`MAX_PUT_BYTES`) | `connection.rs:52` |
| Handshake reply | 64 KiB (`MAX_HELLO`) | `connection.rs:42` |
| Call answer wait | 10 s (`CALL_TIMEOUT`) | `connection.rs:44` |
| Write stall before loss | 5 s (`WRITE_TIMEOUT`) | `connection.rs:38` |

`MAX_IN_FLIGHT` was not saturated by this run, and no scenario filled the
outbound queue, took a full write batch or reached a buffered-bytes limit. PR
#870's `live_streams_leave_the_full_call_budget_and_close_in_batches` covers the
call budget headlessly, from the other side: 65 open routes with a full 64
waiting calls beside them, one CLOSE per route across two write batches, and the
65th call refused with `Error::Busy`. This run holds 64 routes with no waiting
call, so what it measures is the Core's cost per held stream, not the budget's
cost at its ceiling.

## Run-to-run variation

Four runs of the same harness on this machine, one of them after only the
wording changed. Baseline RSS 9,488–10,080 KiB for the 96-round scenario, peak
11,712–12,576 KiB; the plateau was reached somewhere between rounds 44 and 59
and then held. Descriptor counts were identical in every run (19 for a Core
hosting one terminal, 18 for a fresh Core, +1 while a client is connected);
threads read 8 at baseline in every run and 6–9 at final. The percentages of one
core were 0.23–0.32%. Reconnects cost one descriptor only while a client is
connected, in every run; the 64-stream scenario added 48 KiB in one run and
480 KiB in another. Treat the descriptor and thread counts as the reproducible
facts and the RSS as this machine's high-water mark plus allocator noise.

## What this run does not cover

- **Load.** The fixture terminal is idle. Nothing here measures RSS or frame
  accounting while a pane streams heavy output, which is the harshest part of
  A40's "under load".
- **Many terminals.** One terminal. Per-terminal pty and screen cost on the Core
  is unmeasured.
- **The native app.** No GUI attached; the cycles use the client crate directly.
  The app's own RSS and descriptor use across pane attach/detach is a separate
  measurement.
- **The in-flight call ceiling.** No scenario held calls awaiting answers, so
  the OS cost of `MAX_IN_FLIGHT`, of a full outbound queue and of a full write
  batch is unmeasured; only their accounting is covered, headlessly, by PR #870.
- **A39's fixture.** Paged metadata over a large session with many hidden
  transcripts was not measured; the inspections here are `terminal.list`,
  `terminal.get` and `doc.get` against one terminal. A39's core leg needs the
  large-session fixture, so its evidence array is unchanged.
- **Herdr 1 and Linux.** No Herdr 1 leg and no Linux run; the harness's Linux
  descriptor and thread readings (`/proc/PID/fd`, `/proc/PID/task`) are compiled
  on that target but were not executed here.

## Verdict

A40's core leg now has measured attach/detach and reconnect numbers on a private
Core: descriptors and threads return to baseline, CPU stays at 0.23–0.32% of one
core, and resident size plateaus rather than climbing over 96 rounds. That does
not satisfy A40 on its own — the scenario asks for cycles under load — so the
acceptance registry keeps A40's core leg `not_run` with this note attached, and
A39's stays as it was.
