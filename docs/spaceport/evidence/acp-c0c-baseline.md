# ACP C0c: chat baseline and budgets

Records the chat baseline and the chat budgets for
[#584](https://github.com/2389-research/spaceport/issues/584), slice C0c of
[#556](https://github.com/2389-research/spaceport/issues/556), against the
contract in [`10-acp-chat-contract.md`](../docs/10-acp-chat-contract.md). The
measured history is in [`acp-c7c-perf.md`](acp-c7c-perf.md); that note measured
one run per profile and recorded no threshold, so its numbers are a baseline to
qualify against and not a budget. This note records the repeated runs and the
budgets those runs justify.

A cell that needs the native window or a started agent is recorded `not_run`
with its reason. No cell is estimated, and no budget is copied from another
machine.

## 1. Pinned inputs

| Input | Value |
| --- | --- |
| Spaceport commit | `16ba241c18a38a0a3dd0930c9bea11454f899bae` (`origin/main` at capture; the suite's budget comparisons and this note are the only additions, so every measured path is that commit's code) |
| Date | 2026-12-17 |
| Machine | Apple M4 Max, 16 cores, 128 GiB, arm64 |
| OS | macOS 15.7.1 (Darwin 24.6.0, build 24G231) |
| Toolchain | `rustc 1.100.0 (0ef1bc386 2026-11-09)`, `cargo 1.100.0 (3acc79c0c 2026-11-05)` |
| Profiles | `--release` (optimized, the shipped cost) and the default `test` profile (unoptimized, the CI cost) |
| ACP wire types | `agent-client-protocol-schema` declared `1.12`, locked `1.24.0` |
| Attach wire | `spaceport-chat-protocol` `VERSION = 1`, `REVISION = 1` |
| Chat program | `spaceport-acp` `0.1.0`, binary `sheprd-acp` |
| Claude Code | `2.1.333`, installed here, not started for any cell |
| Codex | `@openai/codex` `0.76.0` installed, blocked: its vendored binary is absent, so `codex --version` answers `spawn /opt/homebrew/lib/node_modules/@openai/codex/vendor/aarch64-apple-darwin/codex/codex ENOENT` |
| pi | `1.10.0`, installed here, not started for any cell |
| Native ACP fixture | none started: the deterministic harness stands in for the agent's pipes |

Fixture sizes, from `crates/spaceport-acp/src/session/tests/performance.rs`: one
measured turn of 2000 streamed updates; a flood of 400 changes past a client
given room for 4; 512 changes streamed while the client is away, inside the 1024
messages a GUI link holds; 32 composed prompts.

## 2. Commands

Five runs of each profile, after the build each command needs:

```sh
cargo test --locked --release -p spaceport-acp --bins performance -- \
  --nocapture --test-threads=1
cargo test --locked -p spaceport-acp --bins performance -- \
  --nocapture --test-threads=1
```

`just test-chat-perf` runs the release command with the recorded budgets of
§4. A cell that is one whole catch-up is a single sample per run, so its range
is the span of five samples, not a percentile.

## 3. Measured cells

Per-path microseconds, `median (range of five runs)`.

| Metric | Release | Debug (`test` profile) |
| --- | --- | --- |
| Streamed update, program projection, p50 (n=2000) | 1.1 (1.1–1.1) | 8.3 (8.2–8.3) |
| Streamed update, program projection, p95 | 1.2 (1.2–1.2) | 8.7 (8.5–8.8) |
| Streamed update, client apply, p95 (n=2003) | 0.1 (0.1–0.1) | 0.3 (0.3–0.3) |
| Flood of 400, projection p95 | 1.3 (1.2–1.4) | 9.0 (8.5–9.6) |
| Flood of 400, watching client's apply p95 | 0.1 (0.1–0.1) | 0.3 (0.3–0.4) |
| Command round trip, p50 (n=32) | 2.4 (2.3–5.0) | 15.1 (14.5–15.8) |
| Command round trip, p95 | 5.2 (4.7–19.7) | 26.2 (23.3–65.0) |
| Reconnect catch-up, cursor replay of 512 changes | 68.1 (46.3–70.6) | 318.5 (299.0–335.2) |
| Reconnect catch-up, snapshot fallback | 14.5 (3.8–15.9) | 47.6 (36.6–54.9) |
| Flood of 400, the dropped client's recovery | 50.9 (46.4–51.7) | 220.5 (211.2–239.6) |
| Encoded snapshot of the whole conversation (2512 updates) | 24,157 bytes | 24,158 bytes |
| Reconnect log retained for cursor replay | 24,139 bytes | 24,139 bytes |
| Flood of 400: messages the dropped client held, room 4 | 4 | 4 |

Where five runs agreed within 20%, the number is reproducible to that width: the
turn's projection p95 read 1.2 µs in all five release runs, and the flood's read
1.2–1.4 µs. The command round trip did not: its p95 is the 31st of 32 samples,
so one spiky sample moves it, and the five runs spanned 4.7–19.7 µs (release)
and 23.3–65.0 µs (debug). A single run is still not a threshold; the spread is
why the budgets below are a multiple of the worst run and not of the median.

Cross-checked against the bounds `10-acp-chat-contract.md` §6 states, so the
measured conversation sits inside them rather than near them:

| Bound | Limit | Measured here |
| --- | --- | --- |
| Transcript entries | 2000 | 3 (prompt, streamed reply, turn summary) |
| Transcript text | 2 MiB | inside: the whole conversation's encoded snapshot is 24,157 bytes |
| Reconnect log | 8192 changes, 32 MiB | 2512 changes, 24,139 bytes |
| Attach frame | 16 MiB (`MAX_FRAME_SIZE`) | 24,157 bytes |
| Messages the link holds | 1024 (`MAX_EVENTS`) | the flood's client behind held 4 of a room of 4 |
| Messages polled per tick | 512 (`POLL_BUDGET`) | not measured: needs the GUI link's own tick |

## 4. Chat budgets

These are the recorded thresholds. Each is derived from the five runs above by
one rule: a release column budget is the worst value in the five runs
multiplied by five when the runs agreed within 20% and by ten when they did not,
then rounded up to the next 1, 2 or 5 in that decade. A debug column budget is
the same worst value multiplied by ten: it is the unoptimized CI profile on
hardware this note did not measure, and an ordinary `cargo test` run must not
fail on a machine that is merely slower. A size budget is twice the recorded
size, rounded up to the next power of two, because a fixed fixture's encoded
size does not depend on the machine.

| Cell | Release budget | Debug budget | Worst measured (release / debug) | Asserted by |
| --- | --- | --- | --- | --- |
| Streaming: one update's projection, p95 | 10 µs | 100 µs | 1.2 / 8.8 µs | `SPACEPORT_ACP_PERF_UPDATE_US` |
| Streaming: one update's projection under flood, p95 | 10 µs | 100 µs | 1.4 / 9.6 µs | `SPACEPORT_ACP_PERF_UPDATE_US` |
| Streaming: one update's client apply, p95 | 10 µs | 100 µs | 0.1 / 0.4 µs | `SPACEPORT_ACP_PERF_UPDATE_US` |
| Reconnect: cursor replay catch-up | 1 ms | 5 ms | 70.6 µs / 335.2 µs | `SPACEPORT_ACP_PERF_RECONNECT_US` |
| Reconnect: snapshot fallback | 1 ms | 5 ms | 15.9 µs / 54.9 µs | `SPACEPORT_ACP_PERF_RECONNECT_US` |
| Queue pressure: the dropped client's recovery | 1 ms | 5 ms | 51.7 µs / 239.6 µs | `SPACEPORT_ACP_PERF_RECONNECT_US` |
| Input latency, headless half: submit to the own acknowledgement, p95 | 200 µs | 1 ms | 19.7 µs / 65.0 µs | `SPACEPORT_ACP_PERF_COMMAND_US` |
| Memory: encoded snapshot of a 2512-update conversation | 64 KiB | 64 KiB | 24,157 / 24,158 bytes | `SPACEPORT_ACP_PERF_SNAPSHOT_BYTES` |
| Memory: reconnect log for the same conversation | 64 KiB | 64 KiB | 24,139 / 24,139 bytes | `SPACEPORT_ACP_PERF_SNAPSHOT_BYTES` |
| Queue pressure: messages held for a client behind | its room, no clock | its room, no clock | 4 of a room of 4 | the suite always asserts `held <= room` |

Three streaming cells share the update knob, so its value is the loosest of
them: 7× the worst of the three. The three catch-up cells share the reconnect
knob for the same reason: it is 14× the worst catch-up.

The budgets are assertions only when a value is given, so ordinary CI enters no
wall-clock gate. `just test-chat-perf` passes the release column and is the way
to check a change against them:

```sh
just test-chat-perf                       # release, recorded budgets
just test-chat-perf update=5 reconnect=500 command=100 bytes=65536
```

The recipe runs the release profile, so it can only exercise the release
column. To check the debug column, give the debug numbers to the debug command
in §2 yourself:

```sh
SPACEPORT_ACP_PERF_UPDATE_US=100 SPACEPORT_ACP_PERF_RECONNECT_US=5000 \
SPACEPORT_ACP_PERF_COMMAND_US=1000 SPACEPORT_ACP_PERF_SNAPSHOT_BYTES=65536 \
  cargo test --locked -p spaceport-acp --bins performance -- \
  --nocapture --test-threads=1
```

That run passed all 11 comparisons on this machine: projection 8.7 µs of 100 µs,
replay 301.1 µs of 5 ms, command round trip 35.8 µs of 1 ms, snapshot frame
24,158 bytes of 65,536.

A budget miss is reported as the cell's measured value and the budget it broke:

```
chat turn project costs 1.2 us, over the 0.5 us budget in SPACEPORT_ACP_PERF_UPDATE_US
```

Both directions were run on this machine, against the release build. With the
recorded release budgets all 11 comparisons passed (`PERF chat reconnect replay
measured=76.4us budget=1000.0us`, `PERF chat snapshot frame
bytes=24157 budget_bytes=65536`, and so on). With one budget tightened
below its measured value, each knob failed its own cell:
`SPACEPORT_ACP_PERF_UPDATE_US=0.5`, `SPACEPORT_ACP_PERF_RECONNECT_US=0.001`,
`SPACEPORT_ACP_PERF_COMMAND_US=0.001` and `SPACEPORT_ACP_PERF_SNAPSHOT_BYTES=1`
each failed the suite with the message above.

A miss names a follow-up issue; a budget is never widened to fit a result. The
release budgets are a 7× to 14× regression allowance over this machine's worst
run, which catches a material regression and not a noisy one. A tighter,
machine-calibrated budget is legitimate for a dedicated runner: pass it to
`just test-chat-perf` and record it here with the machine.

## 5. Memory and queue pressure

- Bounded sizes, measured: the encoded snapshot of a 2512-update conversation is
  24,157 bytes and the reconnect log for it 24,139 bytes, against an attach
  frame of 16 MiB and a log bound of 32 MiB. The budgets above are 64 KiB each,
  2.7× those sizes.
- Resident memory after a long conversation: `not_run`. RSS is a process
  measure, and this harness runs in the test process, so its RSS is the test
  binary's. Reading the real `sheprd-acp` process needs the program driving an
  agent program that speaks ACP, and this tree has no scripted one: #583 chose
  in-process fixtures for the fault matrix, so nothing here can start. What
  would unblock it is a scripted ACP agent program the real binary can launch,
  with the conversation replayed through it and `/usr/bin/time -l` or `ps -o
  rss=` read before the turn and after it.
- Queue pressure, measured: a client given room for 4 messages that falls further
  behind is dropped rather than buffered for, holds exactly its 4 messages, and
  replays what it missed from its own cursor in 50.9 µs (release) or 220.5 µs
  (debug). The session keeps no unbounded buffer for it. The bound is asserted
  on every run without a clock, since the count cannot be flaky.
- The GUI link's own `MAX_EVENTS` (1024) and per-tick `POLL_BUDGET` (512) are
  bounded in code and pinned by chat tests. They are not measured here: the
  harness is the program plus a client session, with no GUI tick.

## 6. Cells not run

| Cell #584 asks for | Status | Reason |
| --- | --- | --- |
| First render of the chat pane | `not_run` | Needs a native chat and a program behind it. The native benchmarks measure the terminal surface (`crates/spaceport-gpui/src/performance.rs`, `just test-perf`), the chat-start fixture renders failure flashes and no transcript, and no chat fixture exists for a native draw. Adding one is a new harness, not a capture. |
| Input latency, keystroke to pixel | `not_run` | Same native window. The measured command round trip is the headless half: submit, program queue, acknowledgement and client apply, without composer rendering, key delivery or the frame it lands in. |
| Native reconnect of the chat pane | `not_run` | Same native window. The measured catch-up is the program's replay and the client session's apply. |
| Resident memory after a long conversation | `not_run` | See §5: no scripted ACP agent program exists for the real binary to drive. |
| Disposable macOS before screens | `not_run` | A chat pane needs a program and an agent program behind it. Starting a real adapter here would use this machine's own configuration and credentials, which the isolation rules forbid in a capture. The screens belong with the per-adapter journey records: #1164 (Claude), #1165 (Codex) and #1166 (pi), which this note supplies the numbers and budgets for. |
| A complete native journey per adapter | `not_run` | Moved out of this issue on 2026-12-17 to #1164, #1165 and #1166. Codex is blocked on top of that: its installed CLI cannot start (§1). |

The budgets in §4 are therefore a harness baseline. They bound what the program
and the client session do for one conversation. They say nothing about a native
frame, a real adapter's own latency or a process's resident memory, and this
note does not claim they do.

## 7. Limits of these numbers

- One machine, five runs per profile. The stable cells reproduce within 20%;
  the 32-sample p95 does not, and the budgets allow for that.
- The harness compiles every change in-process. A real client also pays frame
  encoding, socket write and read, and the GUI's own 512-message poll budget;
  none of those costs is in any number above.
- Debug figures are the CI profile. Shipped builds are release.
- Text-only streaming: pictures, attachments and tool cards were not measured.

## 8. Acceptance against #584

| Acceptance | State |
| --- | --- |
| Record first render, input latency, reconnect, memory and queue pressure with reproducible commands | Partly satisfied. Reconnect, memory (encoded sizes) and queue pressure are measured here and have recorded budgets with commands. First render and input latency are `not_run` with their reason, and their budget cells stay `not_run`. |
| Record blocked or unrun cells explicitly | Satisfied: §6 lists each one with its reason, and §5 marks resident memory `not_run`. |
| Pin OS, build, runtime, adapter versions and fixture sizes | Satisfied in §1, with Codex `blocked` and the two adapters present but not started. |
| Capture disposable macOS before screens and a complete native journey per available adapter | Not done here. The journey records moved to #1164, #1165 and #1166 on 2026-12-17; the screens need a disposable host and an isolated adapter that a worker session does not have. |
| Evidence linked from `docs/spaceport/plan/acceptance.json` | Not done here: the acceptance registry edit belongs to #564, which the issue's scope note of 2026-12-17 states explicitly. |

## 9. Re-running it

`just test-chat-perf` is the recipe; it needs no daemon, socket, agent or
window, and completes in under a second. To time new code, run the commands in
§2 without budgets. To compare against a recorded budget, pass it to the recipe.
To record a new baseline, run §2 five times per profile on the machine you
record, then apply the rule in §4 and replace this note's numbers and budgets in
the same change.
