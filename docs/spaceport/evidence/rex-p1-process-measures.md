# Rex P1 · process measures against a live fixture · 2026-12-31

**One run of a new ignored live test on the disposable `lab-rex` guest recorded
the OS-level numbers the in-process [performance baselines](rex-p1-perf-baselines.md)
left `not_run`: CPU, RSS, open descriptors, threads and unread socket queue
bytes for a Rex client process and its live `rex` server across idle, busy,
slow-consumer, quiet-peer-during-flood and reconnect states.** The harness is
`crates/spaceport-rex-client/tests/process_measures.rs` (Linux, reads `/proc`
and `FIONREAD`); the machine-readable copy of the numbers is
[`rex-p1-process-measures.json`](rex-p1-process-measures.json). Nothing here is
estimated; a cell this run did not measure says so.

Contract: [Rex contract](../docs/09-rex-contract.md) · slice g1641 / #1641 of
[#1071](https://github.com/2389-research/spaceport/issues/1071) bullets 1 and 2.

## Pinned inputs

| Input | Value |
| --- | --- |
| Measured at | harness commit `dbcb1cc6eb65dfdb5da50532675ab4cd0084a31a` (branch `test/rex-process-measures`, based on `main` `87b642b13a545ea941b1c281d05c478e028e12aa`); the harness, the `libc` dependency for `FIONREAD` and this note are the additions (this note and reviewer follow-ups landed in later commits of the same PR) |
| Date | 2026-12-31 |
| Machine | disposable Ubuntu 24.04.5 guest `lab-rex` (VM 210 on pmx-04): 12th Gen Intel Core i5-12500T, 4 vCPU, 16 GiB (`MemTotal 16 376 968 kB`), load average `0.03 0.01 0.00` at the run |
| Kernel | `Linux 6.8.0-155-generic x86_64` |
| Toolchain | `rustc 1.100.0 (0ef1bc386 2026-11-09)`, `cargo 1.100.0 (3acc79c0c 2026-11-05)`, default `test` profile (unoptimized client) |
| Rex server | `rex 1.0.1`, commit `fd6318a2a8b1aeb29f554dc25d55aaaa8febbdb0`, api revision 31 (supports 0 to 31), at `/bin/rex`; started by `RexFixture` as `rex server run --listen <root>/server.sock --state-dir <root>/state --restore=false --no-fs --config <root>/init.lua` (the fixture's scenario line prints `server=no --version line` because `rex --version` exits 2 without printing on 1.0.1) |
| Fixture root | `rx<pid>-<nanos>-<counter>` under `/tmp`, mode `0700`, private socket; the fixture stops only the child it started |
| Client process | the integration test process itself (in-process `spaceport-rex-client` client, test profile), plus one observer thread per state |
| Sampling | 100 ms tick: `/proc/<pid>/status` (`VmRSS`, `Threads`), `/proc/<pid>/fd` count, `/proc/<pid>/stat` utime+stime at 100 Hz ticks (10 ms granularity), `FIONREAD` on a dup of the observer socket for queued bytes |

## Command

```sh
SPACEPORT_REX_TEST_BINARY=/bin/rex SPACEPORT_REX_TEST_TMPDIR=/tmp \
  cargo test --locked -p spaceport-rex-client --test process_measures -- \
  --ignored --nocapture
```

on the guest at the commit above: **1 passed in 2.72 s**. One run; the numbers
below are that run's readings.

## What one run does

One fresh fixture, then five states in order, each on its own connection(s):

| State | Workload |
| --- | --- |
| Idle | one observer attached, no activity for a 2 s window |
| Busy | 20 sessions created in a tight loop (unique idempotency keys) while one observer drains events; the observer must settle at 20 sessions; then all 20 are ended and it must settle at 0 |
| Slow consumer | one observer whose publisher blocks on its first settled frame (it stops reading); 20 sessions are created meanwhile; the blocked socket's unread bytes are read; the gate is released, the harness reads the drained bytes and asserts the observer settles at 20 sessions; then all are ended |
| Quiet peer during flood | a flood thread loops create+end cycles without pause (cap 300 cycles); a fresh peer connection does one roster read while it runs; the peer's settle time, its settled roster and the cycle the flood had reached are recorded; the flood is told to stop, the peer is closed, and a cleaner observer settles at 0 sessions |
| Reconnect | 10 rounds of connect → settle one roster → close; client and server descriptors and threads are compared before and after |

`/proc` failures to read a sample only drop that sample; the roster assertions
fail loudly (bounded by 20 s) so a stuck run cannot pass.

## Measured states

Fresh-fixture baseline: client `rss_kb=7 436`, `fds=4`, `threads=4`,
`cpu_ms=0`; server `rss_kb=49 252`, `fds=7`, `threads=10`, `cpu_ms=20`
(cumulative since start).

### Idle — 2 005 ms window, 1 settled frame, queue peak 0 bytes

| Process | RSS base → peak → final (KiB) | Descriptors | Threads | CPU over window |
| --- | --- | --- | --- | --- |
| Client | 7 736 → 7 740 → 7 740 | 6 → 6 → 6 | 4 → 4 → 4 | 0 ms |
| Server | 49 332 → 49 332 → 49 332 | 8 → 8 → 8 | 10 → 10 → 10 | 0 ms |

Idle CPU is below the 10 ms tick granularity on both processes over two seconds
(under 0.5 % of one core each), RSS moved by 4 KiB on the client and 0 on the
server, and the observer's socket stayed at 0 queued bytes.

### Busy — 20 creates in 163 ms, 6 settled frames, queue peak 670 bytes

| Process | RSS base → peak → final (KiB) | Descriptors base → peak → final | Threads base → peak → final | CPU over window |
| --- | --- | --- | --- | --- |
| Client | 7 744 → 8 188 → 8 188 | 6 → 6 → 6 | 4 → 4 → 4 | 60 ms |
| Server | 49 436 → 59 456 → 59 456 | 8 → 113 → 112 | 10 → 30 → 30 | 180 ms |

About 122 creates/s; 6 settled frames in the 163 ms create window (≈ 37/s).
The CPU columns cover the creates plus the settle wait, so CPU is 60 ms client
/ 180 ms server for 20 creates — about 3 ms client and 9 ms server per created
session. Client RSS rose 444 KiB
and stayed; server RSS rose 9.8 MiB while the 20 sessions (and their shell
children) were alive. The `final` server row is sampled with the 20 sessions
still present, before cleanup; the cleanup ended all 20 and the slow-consumer
state's base shows the server back at 11 descriptors / 11 threads (see
*Residual after churn*).

### Slow consumer — 20 creates in 126 ms, publisher blocked

| Process | RSS base → peak → final (KiB) | Descriptors base → peak → final | Threads base → peak → final | CPU over window |
| --- | --- | --- | --- | --- |
| Client | 8 200 → 8 332 → 8 332 | 6 → 6 → 6 | 4 → 4 → 4 | 20 ms |
| Server | 59 868 → 60 792 → 60 792 | 11 → 112 → 112 | 11 → 30 → 30 | 80 ms |

**Queue depth: 23 718 unread bytes on the blocked observer's socket** while 20
session changes were created; after the gate was released the same observer
drained that queue to **0 bytes** and settled at the 20-session roster
(2 settled frames: initial and final). The backlog sat in the kernel socket
buffer: the blocked client's CPU was 20 ms (the creates it issued), its RSS
moved 132 KiB, and the server neither blocked nor errored with the slow
observer stopped.

### Quiet peer during flood — flood ran 9 create/end cycles, peer settled at cycle 8 in 3 ms

| Process | RSS base → peak → final (KiB) | Descriptors base → peak → final | Threads base → peak → final | CPU over window |
| --- | --- | --- | --- | --- |
| Client | 8 316 → 8 504 → 8 504 | 4 → 6 → 6 | 3 → 4 → 4 | 10 ms |
| Server | 60 884 → 60 884 → 60 436 | 11 → 11 → 11 | 11 → 11 → 11 | 50 ms |

The quiet peer, a fresh connection, settled its roster **in 3 ms while the
flood was still cycling** (cycle 8 of the 9 it ran; the peer's settled roster
showed 1 session, a mid-cycle one). After the peer settled, the flood was
stopped and the cleaner settled at 0 sessions. The whole window took 112 ms.

### Reconnect — 10 rounds, settle per round 3, 2, 2, 2, 2, 2, 2, 2, 2, 2 ms

| Process | RSS base → peak → final (KiB) | Descriptors | Threads | CPU over loop |
| --- | --- | --- | --- | --- |
| Client | 8 488 → 8 488 → 8 488 | 4 → 4 → 4 | 3 → 3 → 3 | 0 ms |
| Server | 60 444 → 60 444 → 59 456 | 11 → 11 → 11 | 11 → 11 → 11 | 10 ms |

The harness asserts the client returns to its exact pre-loop descriptor and
thread counts and the server stays within +2 descriptors; both returned to
their exact pre-loop counts. Each round settled one roster in 2–3 ms.

## Residual after churn

After the busy and slow-consumer states created and ended 40 sessions, the
server stood at 11 descriptors / 11 threads against 7 / 10 on the fresh
fixture, with a peak of 113 descriptors / 30 threads while 20 sessions were
alive. That +4 descriptors / +1 thread residue did not move through the flood
and the 10 reconnect rounds (exactly 11 / 11 before and after), so it reads as
a one-time high-water mark after session churn, not per-round growth. What
held the four descriptors and one thread was not investigated here — named as
a limit below.

## What these numbers say

- **Idle costs nothing observable**: 0 ms CPU on both processes over 2 s, no
  queue bytes, 1 settled frame, 4 KiB RSS drift on the client.
- **The server does most of the busy work**: about 9 ms server CPU against
  3 ms client CPU per created session, and +9.8 MiB server RSS for 20 live
  sessions against +0.4 MiB on the client.
- **A slow consumer backlogs in the socket, then drains**: 23.7 KB queued for
  20 changes at flat client memory, drained to 0 bytes without error when the
  consumer resumed.
- **A quiet peer is not held up by a flood**: a fresh connection's roster read
  settled in 3 ms during continuous create/end cycles.
- **Reconnect leaves no residue**: 10 rounds at 2–3 ms each, descriptor and
  thread counts unchanged on both processes.
- **The client stays small**: 3–4 threads (test harness plus at most one
  observer thread) and 7.3–8.3 MiB RSS through every state; the server stays
  at 10–11 threads except while session shells are alive (30).

## Verification

- On `lab-rex`: `SPACEPORT_REX_TEST_BINARY=/bin/rex SPACEPORT_REX_TEST_TMPDIR=/tmp
  cargo test --locked -p spaceport-rex-client --test process_measures --
  --ignored --nocapture` passed: 1 passed in 2.72 s (the run recorded in the
  JSON above).
- On `lab-rex`: `cargo clippy --locked -p spaceport-rex-client --tests --
  -D warnings` passed, covering the Linux build of this harness.
- `cargo fmt --check -p spaceport-rex-client`, `just check-spec` and
  `scripts/check-conventions.py` passed; the test compiles to an empty target
  on macOS (Linux-only `/proc` harness).

## Limits and not measured

- **Peak readings in the reconnect and quiet-peer states are endpoint maxima**:
  those states take samples only before and after their work, so a transient
  inside the window is not sampled (`peak_*` equals the larger of the two
  endpoints there). Idle, busy and slow-consumer sample across every create.
- **One run, one machine, test profile.** These are single-run readings on
  `lab-rex` with an unoptimized test build; no tolerances, percentiles or
  budgets are calibrated here (unlike the three-run decoder cells in
  [performance baselines](rex-p1-perf-baselines.md)).
- **Queue depth is one observer's unread bytes** (`FIONREAD` on a dup of its
  socket), not the kernel send buffer or a per-connection inbox depth; the
  flood was small enough not to fill the buffer, so server-side blocking under
  a truly stalled consumer was not observed.
- **CPU is 10 ms granularity** (`/proc/<pid>/stat` at 100 Hz); anything under
  10 ms in a window reads as 0.
- **RSS is sampled `VmRSS`**, not peak RSS or PSS; delayed reclaim and page
  cache are not controlled.
- **The residual +4 descriptors / +1 thread** on the server after 40 session
  creates/ends is recorded but not explained.
- **macOS is not measured**: this harness reads `/proc` and the disposable
  `rex` binary lives on `lab-rex`; key-to-pixel and first-paint frame time
  still need the native window (not this slice).
- **#1054 fleet/soak scenarios** (100 agents / 10 servers, 72-hour, week
  return) are not built; #1071 says no fleet size or duration gates delivery.
- No personal daemon, config, home or session was involved; only the fixture's
  private root and the `rex` binary named by `SPACEPORT_REX_TEST_BINARY`.
