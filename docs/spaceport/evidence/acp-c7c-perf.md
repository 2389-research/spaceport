# ACP C7c: chat performance and resource measurement

Records what the native chat costs on the deterministic harness for
[#573](https://github.com/2389-research/spaceport/issues/573), slice C7c of
[#564](https://github.com/2389-research/spaceport/issues/564), against the
contract in [`10-acp-chat-contract.md`](../docs/10-acp-chat-contract.md).
Every number below was measured on this machine with the command beside it. A
metric that needs a native window is recorded `not_run` with its reason; none is
estimated.

## Pinned inputs

| Input | Value |
| --- | --- |
| Spaceport commit | `835db8f523061091842a679c71fab471d8550a21` (the suite and this note are the only additions on top of it, so every measured path is that commit's code) |
| Date | 2026-12-14 |
| Machine | Apple M4 Max, 16 cores, 128 GiB, arm64 |
| OS | macOS 15.7.1 (Darwin 24.6.0, build 24G231) |
| Toolchain | `rustc 1.100.0 (0ef1bc386 2026-11-09)`, `cargo 1.100.0 (3acc79c0c 2026-11-05)` |
| Profiles | `--release` (optimized) and the default `test` profile (unoptimized); both are reported because the debug cost is not the shipped cost |
| ACP wire types | `agent-client-protocol-schema` declared `1.12`, locked `1.24.0` |
| Attach wire | `spaceport-chat-protocol` `VERSION = 1`, `REVISION = 1` |
| Chat program | `spaceport-acp` `0.1.0`, binary `sheprd-acp` |
| Agent CLI | none started: the fixtures are scripted, so no `claude`/`codex`/`pi` version applies |

The suite is `crates/spaceport-acp/src/session/tests/performance.rs`. It runs on
the harness `crates/spaceport-acp/src/session/tests.rs` describes: a bounded
`crossbeam_channel` in place of the agent's pipes, and the real
`spaceport_chat_core::session::Session` as the client half. No socket, process,
daemon, personal session or clock wait is involved, so the tests hold on any
machine and are safe in CI; the numbers are this machine's, not a portable
constant.

Fixture sizes: one turn of 2000 streamed updates, 512 changes while the client is
away, a flood of 400 changes past a client given room for 4, and 32 composed
prompts.

## Commands

```sh
cargo test --locked --release -p spaceport-acp --bins performance -- \
  --nocapture --test-threads=1
cargo test --locked -p spaceport-acp --bins performance -- \
  --nocapture --test-threads=1
```

## Measured cells

Per-path microseconds as the suite prints them. `p95` is the 95th percentile of
one operation; a catch-up cell is one whole catch-up.

| Metric | Release | Debug (`test` profile) |
| --- | --- | --- |
| Streamed update, program projection (n=2000) | p50 1.1, p95 1.4, max 8.6 | p50 8.3, p95 8.6, max 21.2 |
| Streamed update, client apply (n=2003) | p50 0.0, p95 0.1, max 2.0 | p50 0.2, p95 0.3, max 3.2 |
| Whole measured turn, program side (2000 updates) | 2.31 ms | 16.72 ms |
| Whole measured turn, client side (2003 applies) | 0.09 ms | 0.55 ms |
| Reconnect catch-up, cursor replay of 512 changes | 69.2 µs | 283.1 µs |
| Reconnect catch-up, snapshot fallback | 7.4 µs | 50.2 µs |
| Flood of 400: projection per change past a client room of 4 | p95 1.5 | p95 8.9 |
| Flood of 400: messages the dropped client held | 4 | 4 |
| Flood of 400: the dropped client's recovery (cursor replay) | 57.3 µs | 212.0 µs |
| Command round trip, submit to its own acknowledgement | p50 2.3, p95 4.4, max 56.6 | p50 15.0, p95 37.0, max 231.0 |
| Encoded snapshot of the whole conversation (2512 updates) | 24,145 bytes | 24,146 bytes |
| Reconnect log retained for cursor replay | 24,139 bytes | 24,139 bytes |

The release figures here are the second release run; the first run of the same
command printed p95 1.7 µs (projection), 81.6 µs (replay) and 20.0 µs
(snapshot), so the run-to-run spread on this machine is tens of percent on the
sub-100 µs cells. A single run is not a threshold; that is why no threshold is
recorded from it.

Cross-checked against the bounds `10-acp-chat-contract.md` §6 states, so the
measured conversation is inside them rather than near them:

| Bound | Limit | Measured |
| --- | --- | --- |
| Transcript entries | 2000 | 3 (prompt, streamed reply, turn summary) |
| Transcript text | 2 MiB | inside: the whole conversation's encoded snapshot is 24,145 bytes |
| Reconnect log | 8192 changes, 32 MiB | 2512 changes with their bookkeeping, 24,139 bytes |
| Attach frame | 16 MiB (`MAX_FRAME_SIZE`) | 24,145 bytes |

The flood cell is the behavior `contract.rs::a_client_too_far_behind_is_dropped_and_catches_up`
already pins, measured: the session drops the client that cannot take a change
rather than buffering for it, and the dropped client's own cursor replays what
it missed.

## Budgets: none recorded here, so no budget cell passes in this note

[#557](https://github.com/2389-research/spaceport/issues/557) requires budgets
and [#584](https://github.com/2389-research/spaceport/issues/584) (C0c) owns
recording the baseline and the numbers. `docs/spaceport/plan/` carries no ACP
scenario and this note records no first-render, input-latency, reconnect or
memory budget for the chat. Inventing one here would be the silent budget change
#573 forbids, so in this note:

- every budget comparison is `not_run`, reason "no recorded budget (#584 open)";
- no measured cell is claimed to pass or fail a budget;
- no miss exists to name a follow-up issue for, because there is no budget to
  miss.

**Recorded later.** [C0c](acp-c0c-baseline.md) captured the repeated runs and
recorded the budgets on 2026-12-17: 10 µs per streamed update, 1 ms for a
reconnect catch-up, 200 µs for the headless command round trip and 64 KiB per
encoded conversation, each with the debug profile's looser value. That note's
§4 is the source of truth, and `just test-chat-perf` asserts those numbers. The
run-to-run spread recorded below is what those budgets allow for.

The suite asserts a budget when given one, in the same shape the native
benchmark reads `HERDR_PERF_P95_MS`:

```sh
SPACEPORT_ACP_PERF_UPDATE_US=2     # per-update p95, microseconds
```

Both directions were checked on this machine, against the release build:

- `SPACEPORT_ACP_PERF_UPDATE_US=2` passed: `PERF chat turn project n=2000 us
  p50=1.2 p95=1.5 max=22.3 total=2535.0`, `PERF chat turn apply n=2003 us
  p50=0.0 p95=0.1 max=1.7 total=93.8`, `PERF PASS budget_us=2.0`.
- `SPACEPORT_ACP_PERF_UPDATE_US=0.5` failed: `projecting an update costs 1.4 us
  at p95, over the 0.5 us budget`.

C0c gave the suite the other budget knobs and one report shape, so a comparison
today prints `PERF <cell> measured=<value> budget=<value>`; the quotes above are
from the run that recorded the first budget.

When #584 records a number, re-run the release command with that value; a fail
is the budget miss that names a follow-up issue.

## Not measured

| Cell #557 asks for | Status | Reason |
| --- | --- | --- |
| First render of the chat pane | `not_run` | Needs the native window: the GPUI chat is only drawn by `spaceport-gpui`, and the existing native benchmark (`crates/spaceport-gpui/src/performance.rs`, `just test-perf`) measures the terminal surface, not a chat pane. No chat fixture exists for it, and this change adds none. |
| Input latency, keystroke to pixel | `not_run` | Same native window. The headless half is measured above as the command round trip (submit → program queue → acknowledgement → apply); that excludes composer rendering, key delivery and the frame it lands in. |
| Resident memory after a long conversation | `not_run` | RSS is a process measure and the harness runs in the test process. The headless proxies recorded instead are the encoded snapshot (24,145 bytes) and the reconnect log (24,139 bytes) for a 2512-update conversation; the transcript's own bounds are enforced by `session.rs` and cross-checked above. |
| GUI link under flood (`MAX_EVENTS`) | `not_run` | The harness measures the program's drop of a slow subscriber. The client link's own bound is `spaceport_chat_core::MAX_EVENTS` and its behavior is pinned by chat-core tests, not measured here. |
| A live agent under a long turn | `not_run` | Every cell is scripted. No agent CLI was started; the wire pins above are the schema and the attach version, not a provider version. |

## Limits of these numbers

- One machine, one run per profile. The sub-100 µs cells moved tens of percent
  between runs; treat them as an order of magnitude, not a threshold.
- The harness compiles the changes in-process. A real client pays frame encode,
  socket write and read, and the GUI's own per-tick `POLL_BUDGET` (512 messages)
  on top; those costs are not in any number above.
- Debug figures are for the CI profile. Shipped builds are release.
- Text-only streaming: pictures, attachments and tool cards were not measured.

## Verification

- `CARGO_TARGET_DIR=/Users/clint/code/spaceport/target cargo test --locked
  --release -p spaceport-acp --bins performance -- --nocapture --test-threads=1`
  passed 4 tests and printed the release cells above.
- The same command without `--release` passed 4 tests and printed the debug
  cells above.
- `CARGO_TARGET_DIR=/Users/clint/code/spaceport/target cargo test --locked
  -p spaceport-acp` passed 585 unit tests and the 7 `headless_exit` integration
  tests.
- `cargo fmt --all -- --check` passed.
- `CARGO_TARGET_DIR=/Users/clint/code/spaceport/target cargo clippy --locked
  -p spaceport-acp -p spaceport-chat-core --all-targets -- -D warnings` passed.
- `just check-sorted`, `just check-conventions` and `just check-file-size`
  passed.
- `just check-spec` passed (87 acceptance scenarios, 449 local file links
  checked) with `docs/spaceport/plan/` untouched.

## Acceptance against #573

| Acceptance | State |
| --- | --- |
| Every budget from #557 has a measured number against the baseline with the command used | **Not satisfied, and not by this note's choice**: no budget number is recorded in this tree. Every measurable path above has its own measured number and command; every budget comparison is `not_run` with the reason. |
| Measurements run on the running native client with disposable fixtures, or the cell is recorded `not_run`/`blocked` with the reason | Satisfied for the headless cells (scripted harness, no daemon or personal state). Native cells are `not_run` in the table above with their reasons. |
| Each miss names a follow-up issue; no budget was changed to fit a result | Nothing was relaxed: no budget existed in this note. The named follow-up is [#584](https://github.com/2389-research/spaceport/issues/584), which recorded the baseline and the budgets in [C0c](acp-c0c-baseline.md). |
| Evidence note is linked from `docs/spaceport/plan/acceptance.json` | Not done. That graph holds the `SP-001`–`SP-027` scenarios (`A01`–`A59`) and the Rex scenarios (`RX01`–`RX28`); it has no ACP chat scenario for `SP-009`–`SP-013` to hang this note on, and adding one means a new scenario and requirement id, which is a plan decision outside this slice. Left to the plan owner. |

## Re-running it

The test is the recipe; no CI job was added beyond the ordinary `cargo test`
that now runs it, because it needs no daemon, socket or agent and completes in
under a second. To compare against a recorded budget, pass
`SPACEPORT_ACP_PERF_UPDATE_US=<microseconds>` as above.
