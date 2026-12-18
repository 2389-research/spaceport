# A36 ambiguous and stale target — Windows capture (Herdr 1 leg, partial)

Session `W` of the [tng8 run sheet](../tng8-run-sheet.md), captured from the
`windows-native` CI job. Partial attestation: the row's live half — rename a
host between two windows and act on the old name — needs a person at the
machine, so the leg stays `not_run`.

## What ran

| Field | Value |
| --- | --- |
| Revision | `0103c49283e893f3659b98da0587829f872d6ccb` (merge of PR #1170, `main`) |
| Run | [50109061521](https://github.com/2389-research/spaceport/actions/runs/50109061521), `push` to `main`, 2026-12-17 |
| Jobs | `Windows native GUI (windows-2025)` job `154501265033` (runner label `blacksmith-4vcpu-windows-2025`, x64) and `Windows native GUI (windows-11-arm)` job `154501265077`; `Windows check (windows-2025, default)` job `154501265068` |
| Runtime | Herdr `0.9.5`, asset `herdr-windows-x86_64.zip`, sha256 `d2c6c9c971c43a0bfdde8c692a9a1a7a45c3e4807cd01ae45662b4734fac1cbf` (the `scripts/install-herdr-windows.py` pin at that commit), through `HERDR_TEST_BINARY` |
| Commands | `cargo test --locked -p spaceport-gpui --features integration-test --test live_gui -- --ignored --nocapture --test-threads=1`; `cargo test --locked --workspace --no-fail-fast` |
| Logs | [`logs/W-windows-native-2025.log`](logs/W-windows-native-2025.log), [`logs/W-windows-check-2025-summary.log`](logs/W-windows-check-2025-summary.log) |

## What the log shows

- The row's headless fixture, `H5`
  (`control::targets::tests::control_target_refuses_unrelated_daemon`), passed
  natively on windows-2025 inside the `spaceport` binary's suite (**4064
  passed, 0 failed, 3 ignored**). The test builds a window showing workspace
  `w0` from its daemon and asserts the control target resolves to **no** window
  when the request names a different daemon socket
  (`/elsewhere/herdr-client.sock`) — a request is refused rather than sent to
  the window that happens to be focused.
- `native_local_controls` passed on both runners: three commands dispatched
  against a window whose sidebar shows one sandbox host, with the popup
  cancelled by Escape, and an assertion that the cancel leaked no text, key or
  action and kept focus.
- The live window's UI Automation tree names the selected target it would act
  on: the workspaces list with `h878-2bc41618-0` selected, and `Devices: All
  Devices, connected`, in the tree printed before and after the Ctrl-F6 focus
  walk. (The log wraps those values in bidi isolation marks, removed here.)

## What this record does not prove

A36's pass rule covers a rename or reorder between two windows: a dispatch
whose target changed must be refused rather than redirected, and no request may
fall back to keyboard focus or a display label. No run here renamed a host,
held two windows on two target sets, used duplicate labels, or produced a stale
reference; the fixture exercises one refusal branch of the target lookup with
two simulated sockets, and the two native fixtures above act on a single
displayed target with no ambiguity to resolve. The tree naming the host and the
Devices button shows the label exists, not that a mutation refuses a stale one.
The `herdr1` leg stays `not_run` until session `W`'s manual step records the
rename-then-act refusal in a real window.
