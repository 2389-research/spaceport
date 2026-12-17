# A18 unknown versus idle — private Core (partial, Core leg)

Session `P2` (private Core). This is a partial attestation: the named live test
covers two of the three programs A18's pass rule asks for, and no unreachable
program is exercised. The Core leg stays `not_run`.

## What ran

| Field | Value |
| --- | --- |
| Revision | `d81d019884` (`origin/main` tip; tree clean apart from the records this session adds) |
| Runtime | `/Users/clint/.local/bin/herdr-core` → `~/.local/share/herdr-core/active/Herdr Core.app/Contents/MacOS/herdr-core`, `hc 0.1.19`, 6,239,216 bytes, sha256 `98b0653b40f22028eea6020b6bf3e39ff77e6012286437ca9f8efd24b7ecd758`, selected explicitly through `HERDR_CORE_TEST_BINARY` |
| Command | `HERDR_CORE_TEST_BINARY=/Users/clint/.local/bin/herdr-core cargo test --locked -p spaceport-core-client live -- --ignored --nocapture` (`P2-a`) |
| Machine | macOS 15.7.1 (Darwin 24.6.0), arm64, host `maximum-entropy` |
| Isolation | fixture `Sandbox`: private `tempfile` under `/tmp` (`hc*`), its own `HOME`, `XDG_*`, `TMPDIR`, `HC_SOCKET` and `HC_LAUNCHD_DIRECT`; the fixture owns and reaps its `serve` child |
| Log | [`logs/P2a-core-client-live.log`](logs/P2a-core-client-live.log) |

## Result

`P2-a` passed **18 passed, 0 failed**. The fixture A18 names:

```
test tests::live::observation::reported_status_and_unreported_process_are_distinct ... ok
```

What it asserts:

- A program that never reports (`sh -c "sleep 30"`) has **no** status in
  `terminal.get` (`status == None`), and later appears in `terminal.list` with
  `status.is_none()` — never as idle.
- A program that reports by OSC 7501
  (`state=blocked:kind=permission:app=fixture`) delivers a status event with
  `reported: true`, `state = Blocked`, `kind = "permission"`, and the same state
  in `terminal.list`.

So the two observable programs stay in different reported states: unknown
(nothing reported) versus reported (`blocked`).

## What this record does not prove

- **The third program.** A18 asks for a program that "reports done but stays
  alive". Neither program here reports `idle` while running, so "no
  reported-done-but-alive program renders as finished" is unattested.
- **Reachability.** The scenario's "becomes unreachable" program — a Core it
  cannot reach, distinct from a process state — is not exercised by this
  fixture. Reachability is asserted in `P2-a`'s machine tests for a *machine*
  (`a_real_core_aggregates_a_fixture_machine`), not for a terminal's program in
  this row's shape.
- **The CLI capture.** A18's artifact asks for `spaceport status --json` per
  program; this session took none, and the Herdr 1 record
  ([A18-herdr1.md](A18-herdr1.md)) already notes the same gap on its side.
