# A13 observer isolation — private Core (Core leg)

Session `P2` (private Core). Both live tests A13's Core leg names ran and passed
in one `P2-a` run, so this leg moves to `passed`.

## What ran

| Field | Value |
| --- | --- |
| Revision | `d81d019884` (`origin/main` tip; tree clean apart from the records this session adds) |
| Runtime | `/Users/clint/.local/bin/herdr-core` → `~/.local/share/herdr-core/active/Herdr Core.app/Contents/MacOS/herdr-core`, `hc 0.1.19`, 6,239,216 bytes, sha256 `98b0653b40f22028eea6020b6bf3e39ff77e6012286437ca9f8efd24b7ecd758`, selected explicitly through `HERDR_CORE_TEST_BINARY` |
| Command | `HERDR_CORE_TEST_BINARY=/Users/clint/.local/bin/herdr-core cargo test --locked -p spaceport-core-client live -- --ignored --nocapture` (`P2-a`, the `just test-core` command) |
| Machine | macOS 15.7.1 (Darwin 24.6.0), arm64, host `maximum-entropy` |
| Isolation | fixture `Sandbox`: `tempfile` under `HERDR_TEST_TMPDIR=/tmp` (`hc*`), its own `HOME`, `XDG_*`, `TMPDIR`, `HC_SOCKET`, `HC_SESSION=live` and `HC_LAUNCHD_DIRECT`; the fixture owns its `serve` child, stops it, and reaps it |
| Log | [`logs/P2a-core-client-live.log`](logs/P2a-core-client-live.log) |

## Result

`P2-a` passed **18 passed, 0 failed, 106 filtered out** (the whole opted-in live
suite against this one private core). The two fixtures A13 names:

```
test tests::live::observer::observer_input_and_resize_leave_the_program_for_its_active_view ... ok
test tests::live::resize::a_private_core_orders_observer_resize_before_replacement_paint ... ok
```

- **An observer cannot type into the program.** The observer attachment sends
  `TextCommit("wrong")`, an Enter key press, a resize to 10×4, and a focus
  request. Core's reported dimensions for the terminal are unchanged
  (`(after.cols, after.rows) == (before.cols, before.rows)`), the fixture shell
  never prints `accepted:wrong`, and a separate active attachment's line is what
  arrives: the rendered cells read `accepted:right`.
- **A confirmed RESIZE precedes later paint.** The fixture first checks that the
  core advertises `resize_notifications`, then attaches an observer with the
  feature. After the active view resizes to 90×25, the observer sees the
  90×25 resize announcement before the replacement paint, and the byte at the
  announcement's offset is `0x18` (CAN) — the paint starts only after the
  announced size.

## Partial claims this record retested

The leg already cites [`t05-core-observer.md`](../t05-core-observer.md) and
[`t05-core-lifecycle.md`](../t05-core-lifecycle.md). This run re-tested, against
Core `0.1.19` rather than the pinned `0.1.18` those records name, both claims
they carry: that an observer's input and resize leave the program to its active
view, and that a confirmed RESIZE is ordered before the following data/paint.
It did not re-run their other claims (older-Core fallback, remote observers).

## What this record does not prove

One platform (macOS arm64), one core version (`0.1.19`), one private socket. It
says nothing about Herdr 1, whose leg stays `not_run` because Herdr 1 has no
confirmed-resize route — `A13`'s row gives `core` as its only runtime.
