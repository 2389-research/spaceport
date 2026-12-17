# A11 keyboard and mouse — Windows capture (Herdr 1 leg, partial)

Session `W` of the [tng8 run sheet](../tng8-run-sheet.md), run on the
`windows-native` CI job instead of a desk. Partial attestation: A11's pass rule
also needs an IME transcript from a person typing, so the leg stays `not_run`.

## What ran

| Field | Value |
| --- | --- |
| Revision | `0103c49283e893f3659b98da0587829f872d6ccb` (merge of PR #1170, `main`) |
| Run | [50109061521](https://github.com/2389-research/spaceport/actions/runs/50109061521), `push` to `main`, 2026-12-17 |
| Job | `Windows native GUI (windows-2025)`, job `154501265033`, runner label `blacksmith-4vcpu-windows-2025` (Blacksmith VM, machine name `BLACKSMITH-WIN`), x64 |
| Runtime | Herdr `0.9.5`, asset `herdr-windows-x86_64.zip`, sha256 `d2c6c9c971c43a0bfdde8c692a9a1a7a45c3e4807cd01ae45662b4734fac1cbf` — the pin in `scripts/install-herdr-windows.py` at that commit, which verifies the digest before extracting and exports `HERDR_TEST_BINARY` |
| Command | `cargo test --locked -p spaceport-gpui --features integration-test --test live_gui -- --ignored --nocapture --test-threads=1` |
| Log | [`logs/W-windows-native-2025.log`](logs/W-windows-native-2025.log) (job log, ANSI codes removed) |

The same job on `windows-11-arm` ran the same fixtures with `native_gui_live`
skipped (**7 passed, 0 failed, 9 filtered out**) — the input evidence below is
x64, the only runner that runs the live-daemon fixture —
[`logs/W-windows-native-11-arm.log`](logs/W-windows-native-11-arm.log).

The headless half of the same row ran in the sibling job of the same run,
`Windows check (windows-2025, default)`, job `154501265068`:
`cargo test --locked --workspace --no-fail-fast`, logged in
[`logs/W-windows-check-2025-summary.log`](logs/W-windows-check-2025-summary.log)
(an excerpt: every test binary with its result, plus the full terminal suite).

## What the log shows

`live_gui` reported **8 passed, 0 failed, 0 ignored, 8 filtered out** in 28.44 s
(`chat_start::native_chat_start_errors`, `native_gui_live`,
`native_local_controls`, `native_notifications`,
`native_shared_settings_fallback`, `native_sidebar`,
`native_sidebar_probe_failure_exits_without_aborting`,
`preview_branding::native_preview_branding`).

`native_gui_live` drove a real Herdr daemon in the sandbox (`isolated daemon
pid=7916`) through the window and printed, in order:

- `GUI space switch verified: blank_frames=0 retained_paints=1`
- `GUI shell output verified (not command echo): HERDR_GUI_6468_OK` — text typed
  at the prompt, Enter dispatched, the shell's own output read back from the
  surface.
- `GUI native resize verified: ClientSurfaceSize { cols: 112, rows: 34 } -> ... { cols: 88, rows: 28 }`
- `GUI input pipeline verified: frames=15 focus=true active=true probe=InputProbe { actions: 7, keys: 62, text: 60, compositions_discarded: 0 }`
  — the probe counted 7 command actions, 62 key events and 60 typed characters,
  all delivered to their intended handler, none lost or doubled. The command
  actions go through this platform's default shortcuts, which are Ctrl-based on
  Windows.
- `GUI fresh input after reconnect verified: HERDR_GUI_6468_OK_RECONNECTED`

The headless suite the row's `H3` fixture names passes natively on Windows:
`spaceport-terminal` **80 passed, 0 failed**, of which 23 are `input::tests::*`
— `keys` 9, `kitty` 3, `mouse` 7, `paste` 2, and the two emulator-mode tests
(`the_emulator_encodes_with_its_own_modes`,
`text_commits_pass_through`). The suite also carries the Windows parser cases
`tests::fragmentation::win32_input_mode_reads_parameter_lists_and_resets` and
`win32_input_mode_survives_a_split_sequence`. In the
`spaceport` binary's suite the input-hold path the row's "no lost or doubled
submission" clause rests on also passed on Windows: `window::pending_input::tests`
20 passed (including `a_full_hold_queue_refuses_a_key`,
`a_key_held_after_a_paste_that_cannot_be_sent_is_not_sent`) and
`window::input::tests::ctrl_v_paste` 4 passed.

## What this record does not prove

A11's pass rule needs a real IME: one composed character reaching the program
once. The runner has no IME installed, no physical keyboard and no pointer; the
fixture synthesises keystrokes through GPUI's own dispatch, so nothing here
exercises the OS keyboard layout, an IME candidate window, `WM_CHAR` delivery or
`Win32` virtual-key translation. No mouse event was generated either: mouse
reporting is only covered at the byte-encoding level by `spaceport-terminal`,
never by a real pointer over a live pane. Bracketed paste is likewise byte-level
only; the clipboard-paste tests dispatch the app's `Ctrl+V` chord, not an OS
paste. `compositions_discarded: 0` records that the app never asked the
platform's input method to drop a composition in this run, which is what a
runner with no IME produces and is not evidence either way about composition.
The `herdr1` leg stays `not_run` until the manual step in `M·M8`/`W` records
the IME transcript on a machine a person is sitting at.
