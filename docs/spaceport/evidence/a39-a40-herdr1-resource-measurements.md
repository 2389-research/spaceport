# A39/A40: Herdr 1 inspection and attach-cycle resource measurements

Records OS-level resource measurements for the Herdr 1 legs of
[#587](https://github.com/2389-research/spaceport/issues/587) (A39 bounded
inspection, A40 no resource leak), the half
[#1008](https://github.com/2389-research/spaceport/issues/1008) left unmeasured.
The Core half of #587 is tracked in
[#1110](https://github.com/2389-research/spaceport/pull/1110), whose note is
`evidence/a39-a40-core-resource-measurements.md` on `main`; this note follows
that method and number format so the two can be read side by side.
Every number below came from one run of the harness on this machine, which
prints each scenario's before, peak and after readings itself; the commands and
reading tools are beside each table. Nothing here is estimated, and a cell this
run did not measure says so.

Unlike the Core client, gen1 attaches a surface when a client connects and
detaches it when that client goes: a Herdr 1 attach cycle *is* a connect cycle.
There is no separate subscription call, and no paged metadata request: one
`shell.snapshot.v1` snapshot carries every workspace, tab, pane and agent the
daemon knows. What follows is that cycle driven over a real socket against a
private Herdr 1 daemon, with the daemon process sampled by `ps` and `lsof`.

## Pinned inputs

| Input | Value |
| --- | --- |
| Spaceport commit | `16ba241c18a38a0a3dd0930c9bea11454f899bae` (`origin/main` when the run was made); the harness, the test fixture's extra surface field and this note are the only additions on top of it, so every measured path is that commit's code |
| Date | 2026-12-17 |
| Machine | Apple M4 Max, 128 GiB, arm64 (host `maximum-entropy`, model `Mac16,6`) |
| OS | macOS 15.7.1 (Darwin 24.6.0 / build 24G231) |
| Toolchain | `rustc 1.100.0 (0ef1bc386 2026-11-09)`, `cargo 1.100.0 (3acc79c0c 2026-11-05)`, default `test` profile (unoptimized client) |
| Herdr 1 | `herdr 0.9.5` at `/opt/homebrew/bin/herdr`, sha256 `1eb937793c3414a15ee1952c4bc1c9dd0cb2bf5601ac594a4e0016ccd50f94e6`, passed as `HERDR_TEST_BINARY` |
| Fixture | `Sandbox` in `crates/test-support/sandbox.rs`: a temp home, config/state/data/cache roots, its own `a.sock`, `a-client.sock` and `TMPDIR`, its own `herdr server` child |

No user daemon, socket, config or home is involved. `Sandbox::command` clears
the environment and sets only `HOME`, `XDG_*`, `TMPDIR`, `HERDR_CONFIG_PATH`,
`HERDR_SOCKET_PATH`, `HERDR_CLIENT_SOCKET_PATH`, `SHELL`, `TERM`, `PS1` and a
fixed `PATH`; `HERDR_TEST_TMPDIR=/tmp` keeps the sandbox's socket paths inside
`sun_path`. `Daemon::start` spawns that child and `stop_children` kills and
reaps only it.

## Method

The harness is `crates/spaceport-client/tests/live/resources.rs`. Each scenario
starts a private daemon hosting one `sh` pane and then repeats a round: connect,
wait for the welcome, the snapshot and the first surface (that is the attach),
run one read-only `pane.copy_search` for the fixture prompt through the
daemon's own terminal, sample the daemon while the client is attached, then drop
the client. The search is the bounded inspection: the daemon
answers with a bounded window of matches plus the total it counted, and no
scrollback, history or transcript leaves it. One round runs before the baseline,
so a surface, buffer or thread created lazily on first attach is not counted as
growth.

Four readings are taken of the daemon process per sample, all of them the
daemon's own, not the client's:

| Metric | Reading |
| --- | --- |
| RSS | `ps -o rss= -p PID` (KiB) |
| Open descriptors | `lsof -p PID -F f` — one `f` line per open file, no header (Linux: `ls /proc/PID/fd`) |
| Threads | `ps -M -p PID` lines below the header (Linux: `ls /proc/PID/task`) |
| CPU | `ps -o time= -p PID`, cumulative user+system, differenced across the run; percent is that delta over wall time on one core |

The final reading of every scenario waits until the daemon holds no more
threads than its baseline and no more than the harness's `SLACK` allowance, 8,
descriptors above it (polled every 20 ms, 60 s deadline). A closed pane's
thread is reaped seconds later, so an instant reading would count a reap that
is still coming as retention. The baseline itself is read immediately after the
warm-up round, so it can still include that round's detached client, one thread
and two socket ends; that makes the check looser than exact, never tighter,
which is why the recorded finals (18 descriptors, 21 threads) are at or below
every baseline here.

```sh
export CARGO_TARGET_DIR=…/target
HERDR_TEST_BINARY=/opt/homebrew/bin/herdr HERDR_TEST_TMPDIR=/tmp \
  cargo test --locked -p spaceport-client --test live resources:: \
  -- --ignored --nocapture --test-threads=1
```

The recorded run took 47.5 s of wall time and passed all three scenarios: every
scenario's descriptors came back to baseline or below and its threads to the
baseline count, and each scenario's last check confirmed the fixture session
still had its pane.

## Measured cells

### Attach, inspect and detach, 96 rounds on 96 connections (31.23 s)

| Reading | Baseline | Peak | Final |
| --- | --- | --- | --- |
| RSS | 19,856 KiB | 34,784 KiB | 34,752 KiB |
| Open descriptors | 19 | 21 | 18 |
| Threads | 21 | 24 | 21 |
| CPU (cumulative) | 20 ms | 280 ms | 280 ms |

CPU cost of the whole 96-round run: 260 ms, 0.83% of one core. Each round
connected and disconnected a client, so the peak above is a client's own cost
on top of the daemon just after its warm-up round: two descriptors and three
threads while it is attached, and none of them remain after it goes.

Resident size stops climbing early and then moves only in small steps. Per-round
resident size, KiB:

```
20800 21648 22656 23424 23472 23552 23824 24736 27296 27600 28864 28880
28880 28912 29408 29936 30032 30032 30080 30112 30112 30112 30112 30160
30160 30160 30160 30160 30176 30176 30224 31840 32208 32208 32656 32672
32672 32912 32912 32912 32912 32912 33040 33168 33424 33472 33696 33712
33904 33904 33904 33904 34032 34048 34048 34048 34064 34064 34064 34064
34096 34096 34096 34192 34208 34336 34336 34336 34352 34688 34688 34704
34704 34704 34704 34720 34736 34736 34736 34736 34736 34736 34736 34736
34752 34752 34752 34752 34752 34752 34752 34752 34752 34752 34752 34752
```

After round 45 the series stays inside an 848 KiB band (33,904 to 34,752 KiB),
and rounds 85–96 hold 34,752 KiB with no movement at all, while descriptors and
threads return to baseline. That band is a high-water mark 14.5 MiB above the
baseline, not continued growth: had each round leaked its attachment, the rise
would be per round and unbounded, as the descriptor count would also be.
Descriptors read 19 in every sample but the attached ones (21, the client's two
socket ends) and the final (18); every detached connection returned both.

### 16 panes added to one session, then closed (10.54 s)

| Reading | Baseline | Peak (16 panes) | Final |
| --- | --- | --- | --- |
| RSS | 20,864 KiB | 26,304 KiB | 32,432 KiB |
| Open descriptors | 19 | 69 | 18 |
| Threads | 21 | 55 | 21 |
| CPU (cumulative) | 40 ms | 70 ms | 150 ms |

Each new tab's pane cost the daemon about three descriptors (50 more at peak,
two of which belong to the measuring client still attached then: 69 − 19 = 50,
less the client's 2) and two threads (34 more, less the client's 2). Closing all
16 returned every one of those descriptors and threads to baseline.

The peak sample is not this scenario's high-water mark: the daemon allocated
each new pane's screen after that reading, so the final reading — 16 panes
closed, no client attached — is higher, 11.3 MiB above baseline. That is the
same allocator high-water behaviour as the attach cycles, not growth: the
descriptors and threads it would grow with both returned.

This is where A39's "large fixture session with many hidden transcripts" would
be measured. What this scenario adds to it is pane metadata only: 16 tabs, each
with its own shell, no scrollback driven and no hidden transcripts. The snapshot
the client received after the creations, and checked before the reading, listed
all 17 tabs and all 17 panes in one message — the next section's point.

### 16 clients attached at once, then released (3.91 s)

| Reading | Baseline | With 16 held | Final |
| --- | --- | --- | --- |
| RSS | 20,560 KiB | 34,592 KiB | 34,704 KiB |
| Open descriptors | 19 | 50 | 18 |
| Threads | 21 | 53 | 21 |
| CPU (cumulative) | 30 ms | 270 ms | 280 ms |

16 is a chosen stress count, not a client bound: gen1 has no subscription budget
the way the Core client has `MAX_IN_FLIGHT`. Each held client cost the daemon
about two descriptors (19 → 50, +31) and two threads (21 → 53, +32), and under
1 MiB of resident size (13.7 MiB over 16). All 16 listed the one daemon's boot
ID before release, and the release returned the daemon to its baseline
descriptor count and thread count. The final reading sits 112 KiB above the
"16 held" one, the same late allocation the pane scenario shows. The run used
250 ms of CPU over 3.91 s, 6.40% of one core, nearly all of it in 16 handshakes.

## Bounded limits the run is read against

Source constants of the measured commit, listed so a reader can see how far this
run stayed from each. None of them was pushed: the largest single request this
run made was one 4-byte search query, and the largest surface was the default
80×24.

| Bound | Value | Where |
| --- | --- | --- |
| Commands queued to the connection worker | 64 (`COMMAND_CAPACITY`) | `crates/spaceport-client/src/limits.rs:7` |
| Events queued to the owner | 8 (`EVENT_CAPACITY`) | `limits.rs:8` |
| One response body | 8 MiB (`MAX_RESPONSE_BYTES`) | `limits.rs:25` |
| Copy-search query | 4,096 bytes (`MAX_SEARCH_QUERY_BYTES`), refused before sending | `crates/spaceport-client/src/scrollback.rs:16` |
| Surface columns, rows, cells | 4,096 each and 1,000,000 cells | `crates/spaceport-client/src/options.rs:29` |
| Cell pixel size | 4,096 px | `options.rs:32` |
| Sessions one scan reports | 64 | `crates/spaceport-client/src/sessions.rs:24` |
| Queued direct-attach scrolls, and lines per scroll | 16 and 1,000 | `crates/spaceport-client/src/terminal_attach.rs:46` |
| Pane trail entries, client-local | 100 | `crates/spaceport-client/src/pane_history.rs:10` |
| Call answer wait, and command wait | 10 s and 60 s | `limits.rs:17`, `limits.rs:22` |

The oversized cases are covered where they are refused, not by this run:
`oversized_queries_are_refused_before_sending` in
`crates/spaceport-client/src/scrollback/tests.rs` shows a 4,096-byte query
accepted and a 4,097-byte one refused as `query_too_large` before it reaches the
wire, and `geometry_and_frame_reader_limits` in
`crates/spaceport-client/src/tests/framing.rs` shows 0×24, 4,097×1, 1,001×1,000
and a 4,097 px cell refused. The live run used neither: it kept every request
and surface inside the defaults, so it measures the cost of ordinary
inspection, not the ceiling.

## Run-to-run variation

Three runs of this harness in a row on this machine:

- Attach cycles: baseline RSS 19,200–19,856 KiB, peak 32,768–34,784 KiB, final
  32,736–34,752 KiB; CPU 0.83–1.01% of one core. The last growth step landed at
  round 79 in one run and round 96 in another, so the line is still creeping a
  few KiB when some runs end. Descriptors and threads were identical in every
  run (19 → 21 → 18 and 21 → 24 → 21).
- 16 held clients: peak descriptors 50 and threads 53 in every run; the release
  returned to 18 descriptors and 21 threads every run. Peak RSS was 12.1–13.7
  MiB over baseline, and CPU 5.56–6.40% of one core. Earlier runs of the same
  scenario, when the host was quieter, read 3.1%, so read the CPU figures as
  host-load dependent and the descriptors and threads as the facts.
- 16 panes: peak descriptors 69 and threads 55 in every run; after close and
  detach, descriptors returned to 18 and threads to 20–21. Final RSS was
  29,984–32,432 KiB, and CPU 1.04–1.23% of one core.

The descriptor and thread counts are the reproducible facts; the RSS is this
machine's high-water mark plus allocator noise.

## What this run does not cover

- **Load.** The fixture panes are idle. Nothing here measures the daemon while a
  pane streams heavy output, which is the harshest part of A40's "under load".
  This is also why A40's Herdr 1 leg cannot be called passed from this run.
- **A39's fixture.** No large session with many hidden transcripts and long
  terminal histories was built. Worse for A39 than for the Core leg: gen1 has no
  paged metadata request at all, so "default metadata stays paged/bounded" has
  no gen1 endpoint to be shown against — the snapshot is complete by design.
  The 16-pane scenario measures what that complete snapshot costs, not that it
  is bounded.
- **The native app.** No GUI attached; the cycles use the client crate directly.
  The app's own RSS and descriptor use across pane attach and detach is a
  separate measurement.
- **Linux.** The harness's Linux descriptor and thread readings (`/proc/PID/fd`,
  `/proc/PID/task`) are compiled on that target but were not executed here.
- **Long-run behaviour.** 96 rounds and 16 panes are enough to see a per-round
  leak as growth, not enough to see a slow one. The retained thread count after
  a pane closes is reaped lazily, which the settle wait absorbs and does not
  measure.

## Verdict

Herdr 1 now has measured attach, inspect and detach numbers on a private daemon:
descriptors and threads return to baseline every time, CPU stays at 0.83–1.01%
of one core across 96 rounds, resident size stops climbing early and then holds,
and 16 simultaneous clients or 16 panes cost a bounded, returned set of
descriptors and threads. That does not satisfy A40 on its own —
the scenario asks for cycles under load, and none were driven — so the
acceptance registry keeps A40's Herdr 1 leg `not_run` with this note attached.
A39's stays as it was, because the large fixture was not measured and gen1 has
no paged metadata to bound.
