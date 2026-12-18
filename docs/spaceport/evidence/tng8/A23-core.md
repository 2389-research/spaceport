# A23 explicit termination — private Core (Core leg)

Session `P2` (private Core). A23's Core fixture is `P2-a` and it passed, so this
leg moves to `passed`. The Herdr 1 leg keeps its existing partial record.

## What ran

| Field | Value |
| --- | --- |
| Revision | `d81d019884` (`origin/main` tip; tree clean apart from the records this session adds) |
| Runtime | `/Users/clint/.local/bin/herdr-core` → `~/.local/share/herdr-core/active/Herdr Core.app/Contents/MacOS/herdr-core`, `hc 0.1.19`, 6,239,216 bytes, sha256 `98b0653b40f22028eea6020b6bf3e39ff77e6012286437ca9f8efd24b7ecd758`, selected explicitly through `HERDR_CORE_TEST_BINARY` |
| Command | `HERDR_CORE_TEST_BINARY=/Users/clint/.local/bin/herdr-core cargo test --locked -p spaceport-core-client live -- --ignored --nocapture` (`P2-a`) |
| Machine | macOS 15.7.1 (Darwin 24.6.0), arm64, host `maximum-entropy` |
| Isolation | fixture `Sandbox`: private `tempfile` under `/tmp` (`hc*`), its own `HOME`, `XDG_*`, `TMPDIR`, `HC_SOCKET` and `HC_LAUNCHD_DIRECT`; the fixture owns its `serve` child and stops it |
| Log | [`logs/P2a-core-client-live.log`](logs/P2a-core-client-live.log) |

## Result

`P2-a` passed **18 passed, 0 failed**. The fixture A23 names:

```
test tests::live::termination::killing_one_address_keeps_same_labeled_terminal_and_other_views ... ok
```

Against the row's Core pass rule — "the selected address reports finished while
the same-labelled sibling keeps its PID and its observer stream":

- Two terminals run with the **same display label** (`fixture.display =
  same-label`) and different addresses and pids: the victim has two views and the
  survivor one.
- `kill(victim.address)` returns that address with state `Finished`.
- The sibling still answers `terminal.get` with state `Live` **and the same
  pid**, and its observer stream is still open: `read(...).end == None`.
- Both victim views and the survivor view are dropped before the survivor is
  killed, so no attachment holds the process up.

## What this record does not prove

The native terminate action in a real window — the Herdr 1 half — is not part of
this leg and has not run; [A23-herdr1.md](A23-herdr1.md) records the live-client
session-state fixture and leaves that leg `not_run` pending the native action
and a `spaceport processes --json` capture for both panes. Nothing here
exercises a remote (`lab/…`) address: both terminals are on the private core.
