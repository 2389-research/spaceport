# A09 view-only restore — Linux saved-state fixture (Herdr 1 leg, partial)

Session `L` (Linux row of the [tng8 run sheet](../tng8-run-sheet.md)). This is a
partial attestation: it records the native saved-state recovery fixture that the
CI `checks` job also qualifies on ubuntu-24.04, run outside CI on a developer
Fedora machine. The leg stays `not_run` until the sheet's remaining halves have
run.

## What ran

| Field | Value |
| --- | --- |
| Revision | `8c94dd66f9` (recorded in `spaceport-source.sha` at run time; tree clean) |
| Runtime | Herdr `0.9.5`, `herdr-linux-x86_64`, selected explicitly through `HERDR_TEST_BINARY`; the fixture verified the pinned sha256 before starting it (recorded as `herdr.sha256` in the evidence directory) |
| Command | `cargo test --locked -p spaceport-gpui --all-features --test live_gui saved_state::recovery::native_saved_state_recovery -- --ignored --exact --nocapture --test-threads=1` |
| Machine | Fedora 44 (Forty Four), kernel 7.3.7-200.fc44.x86_64, x86_64, host `tinyboi`; Xvfb-owned display, not the user's desktop session |
| Result | **1 passed, 0 failed** in 9.86 s; evidence tree complete (`phase-{a,b,c}-window.json` + `-exit.json`, `seed`/`after-a`/`after-b`/`before-c`/`after-c` sha256 verified, `repair-{640,900}.png`, `rejected-tabs.bin`, `backup.json`, `herdr-events.txt`, `cleanup.txt`, `complete.txt`) |

The fixture owned its own cookie-protected Xvfb display, started the isolated
Herdr daemon in a private sandbox (`/tmp/h2a01f-*`), clicked the painted Start
button through xdotool, and read the window's state back by capturing frames and
OCR-ing them with tesseract. The GUI log shows the expected unaccelerated
software-render warnings (`MESA-EGL: DRI3 error`); CI produces the same on
Xvfb and they do not affect the verdict.

## What this record does not prove

- The Wayland side: the fixture ran under Xvfb (X11 protocol). A51 asks for the
  window systems actually supported, so a Wayland run is still owed before the
  leg can move.
- The user's real desktop session, a real compositor, or a GPU-accelerated
  window.
- The other Linux rows (`L` owns A03, A21, A24, A53 too) and the `core` leg.
