# A22 last-window lifecycle — Linux shutdown fixture (Herdr 1 leg, partial)

Session `L` (Linux row of the [tng8 run sheet](../tng8-run-sheet.md)). This is a
partial attestation: it records the native intentional-shutdown-and-reconnect
fixture that the CI `checks` job also qualifies on ubuntu-24.04, run outside CI
on a developer Fedora machine. The leg stays `not_run` until the sheet's
remaining halves have run.

## What ran

| Field | Value |
| --- | --- |
| Revision | `8c94dd66f9` (recorded in `spaceport-source.sha` at run time; tree clean) |
| Runtime | Herdr `0.9.5`, `herdr-linux-x86_64`, selected explicitly through `HERDR_TEST_BINARY`; the fixture verified the pinned sha256 before spawning either server |
| Command | `cargo test --locked -p spaceport-gpui --all-features --test live_gui shutdown::native_local_shutdown_and_reconnect -- --ignored --exact --nocapture --test-threads=1` |
| Machine | Fedora 44 (Forty Four), kernel 7.3.7-200.fc44.x86_64, x86_64, host `tinyboi`; Xvfb-owned display, not the user's desktop session |
| Result | **1 passed, 0 failed** in 39.01 s; `complete.txt` present in the evidence directory |

The fixture owned its own Xvfb display and ran two isolated daemons in one
private sandbox (`/tmp/h2a2c2-*`, pids 172744 and 173146): the app shut its
daemon down on purpose, reconnected to a fresh one, and the window kept working.
Same software-render warnings as A09's run; same non-issue.

## What this record does not prove

- The Wayland side: the fixture ran under Xvfb (X11 protocol). A51 asks for the
  window systems actually supported, so a Wayland run is still owed before the
  leg can move.
- The user's real desktop session, a real compositor, or a GPU-accelerated
  window.
- The other Linux rows (`L` owns A03, A21, A24, A53 too) and the `core` leg.

## 2026-12-17 — the `L·L2` quit step at `b663b6f463`

The same fixture ran again on `tinyboi`: **1 passed, 0 failed** in 47.69 s —
[L1-L2 log](logs/L1-L2-fedora44-xvfb-20261217.log). Its quit step is a real
last-window close through the app's own `app quit` action: the GUI exited with
a success status, and the replacement daemon (`second-welcome.json`) and its
shell were still alive afterwards — the fixture stopped them itself, and its
`complete.txt` reads "Private GUI exited. Replacement survived GUI exit, then
exited on its own TERM."

Two halves of this row's pass rule are still missing: a *freshly attached*
client reaching that terminal after the app is gone (the fixture reconnected
before the quit, not after it), and the macOS `M·M6` step. The leg stays
`not_run`.
