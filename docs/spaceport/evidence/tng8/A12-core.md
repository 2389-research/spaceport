# A12 attach flow control — private Core (partial, Core leg)

Two sessions have written this file. The first section is session `H`'s headless
record (`H2`); the section at the end is session `P2`'s live Core run (`P2-a`),
which ran the half the first could not. Both of A12's fixtures have now run on
this leg, but the leg still stays `not_run` because the row's fixture column
names a `PastCredit` refusal that no test exercises — the closing section of the
`P2` record says exactly why.

## Session H (headless), 2026-11-22

### What ran

| Field | Value |
| --- | --- |
| Revision | `708ca09f3a2d7a61c3b56e7d9bd3537ed9125c52` (`feat/wx3-session-h`, tree clean; only `target/` was built) |
| Command | `just test-protocol` (`cargo test --locked -p sheprd-protocol -p sheprd-chat-protocol -p sheprd-client -p sheprd-core-client -p sheprd-control-protocol`) |
| Machine | macOS 26.7.1, arm64 |
| Runtime | none: no Herdr 1 or herdr-core binary is selected by this fixture |
| Log | [`logs/H2-test-protocol.log`](logs/H2-test-protocol.log) |

### Result

Every suite passed: **640 passed, 0 failed, 20 ignored** across 16 suite
summaries. The ignored tests are the opt-in live fixtures that need
`HERDR_TEST_BINARY` or `HERDR_CORE_TEST_BINARY`.

The two tests A12 names both ran and passed:

```
test tests::connection::stream_bytes_that_follow_the_answer_are_kept_and_credited ... ok
test tests::resize::confirmed_observer_keeps_resize_before_later_data_and_credits_only_bytes ... ok
```

### A12's pass rule, clause by clause (as it stood before `P2-a`)

- "Bounds and credit arithmetic hold in both suites" — the first suite holds;
  the second (`P2·P2-a`) did not run in this session.
- "The live Core case closes the late stream without ending the terminal" — not
  run: no herdr-core binary is available in this lane, so
  `real_core_late_streams_close_without_ending_the_terminal` was not executed.
- "No test reports an unbounded queue" — no failing or unbounded-queue report
  appears in the log; 69 of the log's test names contain credit, queue, bound or
  limit, across the protocol, client and core-client suites.

### What that section does not prove

`Violation::PastCredit` has no dedicated test: the refusal is a code path at
`crates/sheprd-core-client/src/stream.rs:112` (that path is pre-#169 naming; the file is `crates/spaceport-core-client/src/stream.rs` after the rename) and no test in this repository
names it, so this session cannot attest it beyond the suite passing. Nothing
here proved the live credit flow against a real herdr-core at the time it was
written, so the leg stayed `not_run` until `P2·P2-a` ran — which it has, in the
section below. The Herdr 1 leg stays `not_run` for the
reason the run sheet gives: Herdr 1 has no credit flow control and no Herdr 1
flood fixture exists.

## 2026-12-17 — the live Core half (`P2·P2-a`)

Session `P2` ran the half the headless record above could not, so A12 now has
both of the fixtures its row names on this leg. The leg still stays `not_run`,
because one item the row's fixture column lists has no test.

| Field | Value |
| --- | --- |
| Revision | `d81d019884` (`origin/main` tip; tree clean apart from the records session `P2` adds) |
| Runtime | `/Users/clint/.local/bin/herdr-core` → `~/.local/share/herdr-core/active/Herdr Core.app/Contents/MacOS/herdr-core`, `hc 0.1.19`, 6,239,216 bytes, sha256 `98b0653b40f22028eea6020b6bf3e39ff77e6012286437ca9f8efd24b7ecd758`, selected explicitly through `HERDR_CORE_TEST_BINARY` |
| Command | `HERDR_CORE_TEST_BINARY=/Users/clint/.local/bin/herdr-core cargo test --locked -p spaceport-core-client live -- --ignored --nocapture` (the `just test-core` command) |
| Machine | macOS 15.7.1 (Darwin 24.6.0), arm64, host `maximum-entropy` |
| Isolation | the fixture's own `tempfile` sandbox under `HERDR_TEST_TMPDIR=/tmp` (`hc*`) with its own `HOME`, `XDG_*`, `TMPDIR`, `HC_SOCKET` and `HC_LAUNCHD_DIRECT`; the fixture owns, stops and reaps its `serve` child |
| Log | [`logs/P2a-core-client-live.log`](logs/P2a-core-client-live.log) |

`P2-a` passed **18 passed, 0 failed**. The fixture A12 names:

```
test connection::tests::live::real_core_late_streams_close_without_ending_the_terminal ... ok
```

What it asserts: for both `terminal.attach` and `events.subscribe`, the client
submits the call over a held socket and times out at 100 ms
(`Error::Timeout(method)`), the late answer is released, the abandoned channel
is **closed** (a `CLOSE` frame arrives on the released connection) rather than
left open, `client.is_lost()` stays false, the pending and route tables are
empty afterwards, and the terminal the call was about is still `Live` in the
same core. In other words the late stream is closed without ending the terminal,
which is the clause the headless record could not settle.

Against A12's pass rule after both halves:

- "Bounds and credit arithmetic hold in both suites" — the headless suite
  passed in session `H`; this run adds no counter-example.
- "The live Core case closes the late stream without ending the terminal" —
  asserted by the test above.
- "No test reports an unbounded queue" — none does; 69 of the session `H` log's
  test names contain credit, queue, bound or limit, and `P2-a`'s two
  resource tests report bounded descriptor and RSS figures
  (`64 subscriptions open at once`, `96 attach/inspect/release rounds`).

**Why the leg stays `not_run`:** the row's fixture column names the
`PastCredit` refusal as part of `H2`, and no test in this repository exercises
it. `Violation::PastCredit` exists only as a code path at
`crates/spaceport-core-client/src/stream.rs:113` with its variant at
`error.rs:147`; a grep for `PastCredit` outside those two files finds nothing.
Crediting past the window is therefore unproven, so the leg cannot be called
`passed`. The Herdr 1 leg stays `not_run` for the run sheet's reason: Herdr 1
has no credit flow control and no Herdr 1 flood fixture exists.
