# macOS desktop qualification — automated and native legs, 2026-12-06

The macOS matrix of [#319](https://github.com/2389-research/spaceport/issues/319), recorded
as far as this machine can take it honestly. Everything below names the command that proved
it. Read at `af365b6c02` (main) plus the working-tree state at recording time. Machine:
clint's Mac, macOS desktop session active, installed Herdr daemon 0.9.5 at
`/Users/clint/.local/bin/herdr` used as `HERDR_TEST_BINARY`.

## Passed — live, against a real isolated daemon (attach, terminal, lifecycle)

`HERDR_TEST_TMPDIR=/tmp HERDR_TEST_BINARY=/Users/clint/.local/bin/herdr cargo test
-p spaceport-client --test live -- --ignored` → **5 passed, 0 failed.**

- `stable_endpoint_live` — endpoint discovery, welcome handshake (generation 1, server
  0.9.5, 39 methods, 8 capabilities), resize verified to a 100x30 surface, detach leaves
  the daemon alive, reconnect lands on the same boot with 2 workspaces / 3 tabs.
- `named_session_create_and_delete_cli_contract` — named-session CLI contract.
- `observer::reads_running_roster_without_starting_a_missing_session`.
- `plugins::plugin_actions_live` — plugin action receives the selected text (run in the
  first pass; the daemon's method list still carries `pane.link.activate`, which is the
  daemon's own route — the client no longer calls it, per D72).
- `daemon_completion_status_live` — completion status transitions working → blocked → idle.

Environment note, not a product defect: without `HERDR_TEST_TMPDIR=/tmp` the sandbox's
socket path exceeds `sun_path` and two of these tests fail with `local socket name length
exceeds capacity`; this is the documented `HERDR_TEST_TMPDIR` escape hatch.

## Passed — native GPUI fixtures (real AppKit, real glyphs)

`cargo test --locked -p spaceport-gpui --features integration-test --test live_gui …`
with an active desktop:

- `native_sidebar` family — shaping cascade, bidi (isolation marks take no room; Hebrew
  visual order), preferences, **72/72 Menlo glyph draws**, flat/rounded
  normal/compact/comfortable layouts at 4 sizes, collapse/expand, menu isolation, profile
  popup, right-click dialogs, Unicode fields, host routing, disabled selection, scoped
  repositories, resized host/agent glyphs, independent scroll. The `child label width:
  actual 127px, expected 179px` FAIL line in this run is the **designed negative fixture**
  (`InvalidChildWidth`): live_gui asserts that exact message and exit code 1.
- `native_notifications` — four offline previews at narrow/wide sizes; disabled/delayed
  policy bypass and inert offline command.
- `sidebar_routing::native_host_routing`.
- `native_chat_start_errors` — 36 flashes, focus preserved (twice).
- `native_local_controls` — local actions, popup isolation and focus at two sizes.
- `native_core_opt_in` — persisted edits, restart boundary, disabled fallback.
- `native_about` — attribution glyphs, narrow layouts and focus.
- `native_shared_settings_fallback` — one unreadable value kept its default beside a value
  that still applied.
- `clipboard_guard::native_clipboard_restore_preserves_items_types_and_empty_state`.
- `preview_branding::native_preview_branding`.
- `native_sidebar_probe_failure_exits_without_aborting` and
  `native_sidebar_preferences_failure_exits_without_aborting` — the failure paths hold.
- Full sweep: **10 passed, 2 failed** — the 2 are the defects below, both filed.

## Failed — filed as defects

1. **#422 (urgent)** — `native_window_close` SIGSEGVs the GUI child deterministically
   (3/3), with an empty `gui.log` (crash precedes any smoke output). Same scenario class as
   #393; macOS native GUI is not a CI job, so CI never sees it.
2. **#423 (warn)** — `native_gui_live` passes 7 steps, CJK input/selection and
   second-window boot isolation, then the SSH-shaped remote-clipboard leg's connection
   never becomes ready.

## Headless suite legs (same session)

- `cargo test -p spaceport-gpui links` → 154 passed (D72 read-only links).
- `cargo test -p spaceport-gpui settings_window::controls` → 52 passed.

## Not run — the legs that need a human at the window or new credentials

- IME composition by hand (mark text, candidate window over a popup) — native fixtures
  cover the input plumbing, not a human's IME session.
- Update check against the live Sparkle feed from the installed preview (#325/#327 own the
  production route).
- Uninstall cleanliness (remove the app bundle and audit leftovers).
- Accessibility over VoiceOver (#324's macOS share).
- Visual confirmation by eye of glyph quality, theming in light/dark, narrow-window layout.

## Verdict

The automated and native legs of the macOS matrix pass except the two filed defects. The
matrix cannot be called complete until #422 is fixed and re-run, #423 is triaged, and the
human-necessary legs above are performed by a person at the window.
