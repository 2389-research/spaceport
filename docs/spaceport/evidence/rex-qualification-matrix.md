# Rex qualification matrix — #1072

**Every cell of `Transport × Platform × Interaction` carries one status and the command that reruns it.** The machine-readable copy is [`rex-qualification-matrix.json`](rex-qualification-matrix.json); a test in `spaceport-rex-client` (`tests::qualification::the_matrix_covers_every_cell_and_never_infers_a_pass`) fails when a cell is missing, a status is unknown, a command is empty, a `passed` cell cites no anchor, or an `unrun`/`unsupported` cell gives no reason.

Statuses are exactly `passed`, `failed`, `unsupported` and `unrun` — never an inferred pass (D81). A `passed` cell cites the anchor that carries its pass: the R0 section that ran it, or for the transport-independent offline cells the test that covers the same UI on every transport. An ignored test name is not a recorded run. Mobile and rollout are not this matrix's: they stay with [#552](https://github.com/2389-research/spaceport/issues/552) and [#554](https://github.com/2389-research/spaceport/issues/554).

**What has run**: 35 of 96 cells are `passed`. R0 (`evidence/rex-r0.md`) covers the macOS client on a private local socket and over SSH to a Linux host; `keyboard-only` and `ui-cli-agreement` are offline cells of the GPUI suite, the same UI on every transport and platform. The other 61 are `unrun` and name their owner: every `linux` platform cell, IME, local `split-switch` and ssh `paste` (no run recorded), the focus-across-Herdr cells other than local macOS, and every `tailscale` cell (#1068 — only identity checks ran, no session opened).

## `local` on `macos`

| Interaction | Status | Anchor or reason |
| --- | --- | --- |
| `add` | `passed` | evidence/rex-r0.md — Direct and local devices on macOS: the --devices probe on a private Mac socket typed in both panes and reconnected across launches |
| `attach` | `passed` | evidence/rex-r0.md — Terminal stream: explicit attach, one ticket, rex.data.terminal.v1 on /api/data, snapshot then live output |
| `first-paint` | `passed` | evidence/rex-r0.md — Terminal stream: binary welcome and GHOSTSNP v1 snapshot decoded into the emulator, a second marker painted after the pipe released (no native window ran in that mode) |
| `split-switch` | `unrun` | no recorded run yet: R0's split-tab check ran on the live Linux (SSH) sessions, not a local one; the cell is owned by #1053 (#1072 slices 3-4 fill it) |
| `ime` | `unrun` | no recorded run yet; the cell is owned by #1053 (#1072 slices 3-4 fill it) |
| `paste` | `passed` | evidence/rex-r0.md — Interactive Mac window: paste inserted text and waited for Enter |
| `resize` | `passed` | evidence/rex-r0.md — Native Mac terminal and Interactive Mac window: stty size matched 119 × 33 and 74 × 24, and 109 to 129 columns when the sidebar hid |
| `external-changes` | `passed` | evidence/rex-r0.md — Native control, Sampled watch and Status event replay: transferred, detached, split and floating terminals followed without joining |
| `create` | `passed` | evidence/rex-r0.md — Direct and local devices on macOS and Device switching and links: --devices switched to the Mac and created a workspace there, and the device probe created a workspace on the selected local target and observed an external tab |
| `reconnect` | `passed` | evidence/rex-r0.md — Direct and local devices on macOS: the --devices probe reconnected across launches |
| `quit` | `passed` | evidence/rex-r0.md — Interactive Mac window: closing the window ended the app process; Rex reported no members and the same live child |
| `reopen` | `passed` | evidence/rex-r0.md — Interactive Mac window: an explicit relaunch restored the screen with the same PID, tty and unexported variable |
| `detach` | `passed` | evidence/rex-r0.md — Terminal stream: the data socket dropped, the control connection stayed, the session reported working with zero members |
| `keyboard-only` | `passed` | offline: sidebar::layout_tests::rex::device_review_empty_rex_host_adds_a_keyboard_stop and menu::devices:: (the Devices picker's keyboard actions, src/menu/devices/catalog_keys.rs) — the UI is the same on every transport and platform |
| `ui-cli-agreement` | `passed` | offline: control::client::tests::rex_lines::rex_device_list_shows_each_devices_abilities_and_refusals and control::client::tests::rex_lines::rex_device_list_uses_the_wire_name_for_every_action_and_refusal, with the panel derived from the same source as rex doctor (src/rex/abilities.rs) so the UI and CLI cannot disagree |
| `focus-across-herdr` | `passed` | evidence/rex-r0.md — Herdr 1 and Rex together: keystrokes sent while viewing Rex left the hidden Herdr shell variable intact; clicking the Herdr row restored input to the same shell process |

Rerun one cell: `SPACEPORT_REX_TEST_HOST=local:// SPACEPORT_REX_TEST_SESSION=<session> cargo test --locked -p spaceport-gpui --features integration-test --test live_gui rex_device::native_rex_device -- --ignored --exact`

Cells with their own command:

- `ime`: `bash docs/spaceport/tools/probe-rex-macos.sh <rex> --desktop`
- `keyboard-only`: `cargo test --locked -p spaceport-gpui --bin spaceport -- sidebar::layout_tests::rex:: menu::devices::`
- `ui-cli-agreement`: `cargo test --locked -p spaceport-gpui --bin spaceport -- control::client::tests::rex_lines:: rex::abilities::`
- `focus-across-herdr`: `HERDR_TEST_BINARY=<herdr> bash docs/spaceport/tools/probe-rex-macos.sh <rex> --mixed`

## `local` on `linux`

| Interaction | Status | Anchor or reason |
| --- | --- | --- |
| `add` | `unrun` | no recorded run yet; the cell is owned by #1053 (#1072 slices 3-4 fill it) |
| `attach` | `unrun` | no recorded run yet; the cell is owned by #1053 (#1072 slices 3-4 fill it) |
| `first-paint` | `unrun` | no recorded run yet; the cell is owned by #1053 (#1072 slices 3-4 fill it) |
| `split-switch` | `unrun` | no recorded run yet; the cell is owned by #1053 (#1072 slices 3-4 fill it) |
| `ime` | `unrun` | no recorded run yet; the cell is owned by #1053 (#1072 slices 3-4 fill it) |
| `paste` | `unrun` | no recorded run yet; the cell is owned by #1053 (#1072 slices 3-4 fill it) |
| `resize` | `unrun` | no recorded run yet; the cell is owned by #1053 (#1072 slices 3-4 fill it) |
| `external-changes` | `unrun` | no recorded run yet; the cell is owned by #1053 (#1072 slices 3-4 fill it) |
| `create` | `unrun` | no recorded run yet; the cell is owned by #1053 (#1072 slices 3-4 fill it) |
| `reconnect` | `unrun` | no recorded run yet; the cell is owned by #1053 (#1072 slices 3-4 fill it) |
| `quit` | `unrun` | no recorded run yet; the cell is owned by #1053 (#1072 slices 3-4 fill it) |
| `reopen` | `unrun` | no recorded run yet; the cell is owned by #1053 (#1072 slices 3-4 fill it) |
| `detach` | `unrun` | no recorded run yet; the cell is owned by #1053 (#1072 slices 3-4 fill it) |
| `keyboard-only` | `passed` | offline: sidebar::layout_tests::rex::device_review_empty_rex_host_adds_a_keyboard_stop and menu::devices:: (the Devices picker's keyboard actions, src/menu/devices/catalog_keys.rs) — the UI is the same on every transport and platform |
| `ui-cli-agreement` | `passed` | offline: control::client::tests::rex_lines::rex_device_list_shows_each_devices_abilities_and_refusals and control::client::tests::rex_lines::rex_device_list_uses_the_wire_name_for_every_action_and_refusal, with the panel derived from the same source as rex doctor (src/rex/abilities.rs) so the UI and CLI cannot disagree |
| `focus-across-herdr` | `unrun` | no recorded run yet; the cell is owned by #1053 (#1072 slices 3-4 fill it) |

Rerun one cell: `SPACEPORT_REX_TEST_HOST=local:// SPACEPORT_REX_TEST_SESSION=<session> cargo test --locked -p spaceport-gpui --features integration-test --test live_gui rex_device::native_rex_device -- --ignored --exact`

Cells with their own command:

- `keyboard-only`: `cargo test --locked -p spaceport-gpui --bin spaceport -- sidebar::layout_tests::rex:: menu::devices::`
- `ui-cli-agreement`: `cargo test --locked -p spaceport-gpui --bin spaceport -- control::client::tests::rex_lines:: rex::abilities::`

## `ssh` on `macos`

| Interaction | Status | Anchor or reason |
| --- | --- | --- |
| `add` | `passed` | evidence/rex-r0.md — Saved SSH devices on macOS: selected Rex in Add Device, checked the live terminal grid and disconnected |
| `attach` | `passed` | evidence/rex-r0.md — Saved SSH devices on macOS and Interactive SSH window: a live terminal grid after Add Device, and a reopened app with one member |
| `first-paint` | `passed` | evidence/rex-r0.md — Alternate screens and graphics: the native Mac test checked pixels from a real Linux terminal in the active pane and its inactive split |
| `split-switch` | `passed` | evidence/rex-r0.md — Saved device keyboard input and Switching and reconnecting: a click moved input to the second pane and the unfocused shell kept its result |
| `ime` | `unrun` | no recorded run yet; the cell is owned by #1053 (#1072 slices 3-4 fill it) |
| `paste` | `unrun` | no recorded run yet; the cell is owned by #1053 (#1072 slices 3-4 fill it) |
| `resize` | `passed` | evidence/rex-r0.md — Saved device keyboard input and Interactive SSH window: 59 × 36 after the split returned to 1280 px; --check-terminal showed the grid after a resize |
| `external-changes` | `passed` | evidence/rex-r0.md — macOS to Linux over SSH (--exercise): the Mac reader saw a blocked permission request then completion without a leftover permission kind |
| `create` | `passed` | evidence/rex-r0.md — Device switching and links: New Workspace opened a default shell under the second target, one block in the created session |
| `reconnect` | `passed` | evidence/rex-r0.md — Saved SSH devices on macOS: a second app process loaded the saved target and verified another live screen after an explicit reconnect |
| `quit` | `passed` | evidence/rex-r0.md — Interactive SSH window: closing the first app left zero members with the original Bash PID |
| `reopen` | `passed` | evidence/rex-r0.md — Interactive SSH window: reopening the app restored one member |
| `detach` | `passed` | evidence/rex-r0.md — Saved device keyboard input: after disconnect Rex listed both original clients and no Spaceport client; neither block had an owner |
| `keyboard-only` | `passed` | offline: sidebar::layout_tests::rex::device_review_empty_rex_host_adds_a_keyboard_stop and menu::devices:: (the Devices picker's keyboard actions, src/menu/devices/catalog_keys.rs) — the UI is the same on every transport and platform |
| `ui-cli-agreement` | `passed` | offline: control::client::tests::rex_lines::rex_device_list_shows_each_devices_abilities_and_refusals and control::client::tests::rex_lines::rex_device_list_uses_the_wire_name_for_every_action_and_refusal, with the panel derived from the same source as rex doctor (src/rex/abilities.rs) so the UI and CLI cannot disagree |
| `focus-across-herdr` | `unrun` | no recorded run yet; the cell is owned by #1053 (#1072 slices 3-4 fill it) |

Rerun one cell: `bash docs/spaceport/tools/probe-rex-ssh.sh /absolute/path/to/spaceport <user@host> /run/user/<uid>/rex/server.sock --spaces`

Cells with their own command:

- `ime`: `bash docs/spaceport/tools/probe-rex-ssh.sh /absolute/path/to/spaceport <user@host> --check-terminal`
- `keyboard-only`: `cargo test --locked -p spaceport-gpui --bin spaceport -- sidebar::layout_tests::rex:: menu::devices::`
- `ui-cli-agreement`: `cargo test --locked -p spaceport-gpui --bin spaceport -- control::client::tests::rex_lines:: rex::abilities::`
- `focus-across-herdr`: `bash docs/spaceport/tools/probe-rex-ssh.sh /absolute/path/to/spaceport <user@host> --check-terminal`

## `ssh` on `linux`

| Interaction | Status | Anchor or reason |
| --- | --- | --- |
| `add` | `unrun` | no recorded run yet; the cell is owned by #1053 (#1072 slices 3-4 fill it) |
| `attach` | `unrun` | no recorded run yet; the cell is owned by #1053 (#1072 slices 3-4 fill it) |
| `first-paint` | `unrun` | no recorded run yet; the cell is owned by #1053 (#1072 slices 3-4 fill it) |
| `split-switch` | `unrun` | no recorded run yet; the cell is owned by #1053 (#1072 slices 3-4 fill it) |
| `ime` | `unrun` | no recorded run yet; the cell is owned by #1053 (#1072 slices 3-4 fill it) |
| `paste` | `unrun` | no recorded run yet; the cell is owned by #1053 (#1072 slices 3-4 fill it) |
| `resize` | `unrun` | no recorded run yet; the cell is owned by #1053 (#1072 slices 3-4 fill it) |
| `external-changes` | `unrun` | no recorded run yet; the cell is owned by #1053 (#1072 slices 3-4 fill it) |
| `create` | `unrun` | no recorded run yet; the cell is owned by #1053 (#1072 slices 3-4 fill it) |
| `reconnect` | `unrun` | no recorded run yet; the cell is owned by #1053 (#1072 slices 3-4 fill it) |
| `quit` | `unrun` | no recorded run yet; the cell is owned by #1053 (#1072 slices 3-4 fill it) |
| `reopen` | `unrun` | no recorded run yet; the cell is owned by #1053 (#1072 slices 3-4 fill it) |
| `detach` | `unrun` | no recorded run yet; the cell is owned by #1053 (#1072 slices 3-4 fill it) |
| `keyboard-only` | `passed` | offline: sidebar::layout_tests::rex::device_review_empty_rex_host_adds_a_keyboard_stop and menu::devices:: (the Devices picker's keyboard actions, src/menu/devices/catalog_keys.rs) — the UI is the same on every transport and platform |
| `ui-cli-agreement` | `passed` | offline: control::client::tests::rex_lines::rex_device_list_shows_each_devices_abilities_and_refusals and control::client::tests::rex_lines::rex_device_list_uses_the_wire_name_for_every_action_and_refusal, with the panel derived from the same source as rex doctor (src/rex/abilities.rs) so the UI and CLI cannot disagree |
| `focus-across-herdr` | `unrun` | no recorded run yet; the cell is owned by #1053 (#1072 slices 3-4 fill it) |

Rerun one cell: `bash docs/spaceport/tools/probe-rex-ssh.sh /absolute/path/to/spaceport <user@host> /run/user/<uid>/rex/server.sock --spaces`

Cells with their own command:

- `ime`: `bash docs/spaceport/tools/probe-rex-ssh.sh /absolute/path/to/spaceport <user@host> --check-terminal`
- `keyboard-only`: `cargo test --locked -p spaceport-gpui --bin spaceport -- sidebar::layout_tests::rex:: menu::devices::`
- `ui-cli-agreement`: `cargo test --locked -p spaceport-gpui --bin spaceport -- control::client::tests::rex_lines:: rex::abilities::`
- `focus-across-herdr`: `bash docs/spaceport/tools/probe-rex-ssh.sh /absolute/path/to/spaceport <user@host> --check-terminal`

## `tailscale` on `macos`

| Interaction | Status | Anchor or reason |
| --- | --- | --- |
| `add` | `unrun` | no recorded run yet; the cell is owned by #1068 (#1072 slices 3-4 fill it) |
| `attach` | `unrun` | no recorded run yet; the cell is owned by #1068 (#1072 slices 3-4 fill it) |
| `first-paint` | `unrun` | no recorded run yet; the cell is owned by #1068 (#1072 slices 3-4 fill it) |
| `split-switch` | `unrun` | no recorded run yet; the cell is owned by #1068 (#1072 slices 3-4 fill it) |
| `ime` | `unrun` | no recorded run yet; the cell is owned by #1068 (#1072 slices 3-4 fill it) |
| `paste` | `unrun` | no recorded run yet; the cell is owned by #1068 (#1072 slices 3-4 fill it) |
| `resize` | `unrun` | no recorded run yet; the cell is owned by #1068 (#1072 slices 3-4 fill it) |
| `external-changes` | `unrun` | no recorded run yet; the cell is owned by #1068 (#1072 slices 3-4 fill it) |
| `create` | `unrun` | no recorded run yet; the cell is owned by #1068 (#1072 slices 3-4 fill it) |
| `reconnect` | `unrun` | no recorded run yet; the cell is owned by #1068 (#1072 slices 3-4 fill it) |
| `quit` | `unrun` | no recorded run yet; the cell is owned by #1068 (#1072 slices 3-4 fill it) |
| `reopen` | `unrun` | no recorded run yet; the cell is owned by #1068 (#1072 slices 3-4 fill it) |
| `detach` | `unrun` | no recorded run yet; the cell is owned by #1068 (#1072 slices 3-4 fill it) |
| `keyboard-only` | `passed` | offline: sidebar::layout_tests::rex::device_review_empty_rex_host_adds_a_keyboard_stop and menu::devices:: (the Devices picker's keyboard actions, src/menu/devices/catalog_keys.rs) — the UI is the same on every transport and platform |
| `ui-cli-agreement` | `passed` | offline: control::client::tests::rex_lines::rex_device_list_shows_each_devices_abilities_and_refusals and control::client::tests::rex_lines::rex_device_list_uses_the_wire_name_for_every_action_and_refusal, with the panel derived from the same source as rex doctor (src/rex/abilities.rs) so the UI and CLI cannot disagree |
| `focus-across-herdr` | `unrun` | no recorded run yet; the cell is owned by #1068 — the identity-only command named here opens no session, so a session-bearing vehicle is needed before a pass |

Rerun one cell: `SPACEPORT_REX_IDENTITY_TARGET=https://<host>.ts.net cargo test --locked -p spaceport-rex-client --lib device::tests::verify_identity_only -- --ignored --exact`

Cells with their own command:

- `keyboard-only`: `cargo test --locked -p spaceport-gpui --bin spaceport -- sidebar::layout_tests::rex:: menu::devices::`
- `ui-cli-agreement`: `cargo test --locked -p spaceport-gpui --bin spaceport -- control::client::tests::rex_lines:: rex::abilities::`

## `tailscale` on `linux`

| Interaction | Status | Anchor or reason |
| --- | --- | --- |
| `add` | `unrun` | no recorded run yet; the cell is owned by #1068 (#1072 slices 3-4 fill it) |
| `attach` | `unrun` | no recorded run yet; the cell is owned by #1068 (#1072 slices 3-4 fill it) |
| `first-paint` | `unrun` | no recorded run yet; the cell is owned by #1068 (#1072 slices 3-4 fill it) |
| `split-switch` | `unrun` | no recorded run yet; the cell is owned by #1068 (#1072 slices 3-4 fill it) |
| `ime` | `unrun` | no recorded run yet; the cell is owned by #1068 (#1072 slices 3-4 fill it) |
| `paste` | `unrun` | no recorded run yet; the cell is owned by #1068 (#1072 slices 3-4 fill it) |
| `resize` | `unrun` | no recorded run yet; the cell is owned by #1068 (#1072 slices 3-4 fill it) |
| `external-changes` | `unrun` | no recorded run yet; the cell is owned by #1068 (#1072 slices 3-4 fill it) |
| `create` | `unrun` | no recorded run yet; the cell is owned by #1068 (#1072 slices 3-4 fill it) |
| `reconnect` | `unrun` | no recorded run yet; the cell is owned by #1068 (#1072 slices 3-4 fill it) |
| `quit` | `unrun` | no recorded run yet; the cell is owned by #1068 (#1072 slices 3-4 fill it) |
| `reopen` | `unrun` | no recorded run yet; the cell is owned by #1068 (#1072 slices 3-4 fill it) |
| `detach` | `unrun` | no recorded run yet; the cell is owned by #1068 (#1072 slices 3-4 fill it) |
| `keyboard-only` | `passed` | offline: sidebar::layout_tests::rex::device_review_empty_rex_host_adds_a_keyboard_stop and menu::devices:: (the Devices picker's keyboard actions, src/menu/devices/catalog_keys.rs) — the UI is the same on every transport and platform |
| `ui-cli-agreement` | `passed` | offline: control::client::tests::rex_lines::rex_device_list_shows_each_devices_abilities_and_refusals and control::client::tests::rex_lines::rex_device_list_uses_the_wire_name_for_every_action_and_refusal, with the panel derived from the same source as rex doctor (src/rex/abilities.rs) so the UI and CLI cannot disagree |
| `focus-across-herdr` | `unrun` | no recorded run yet; the cell is owned by #1068 — the identity-only command named here opens no session, so a session-bearing vehicle is needed before a pass |

Rerun one cell: `SPACEPORT_REX_IDENTITY_TARGET=https://<host>.ts.net cargo test --locked -p spaceport-rex-client --lib device::tests::verify_identity_only -- --ignored --exact`

Cells with their own command:

- `keyboard-only`: `cargo test --locked -p spaceport-gpui --bin spaceport -- sidebar::layout_tests::rex:: menu::devices::`
- `ui-cli-agreement`: `cargo test --locked -p spaceport-gpui --bin spaceport -- control::client::tests::rex_lines:: rex::abilities::`

## Filling a cell

1. Run the cell's command and record its result against a disposable fixture (never a user's daemon, config or home).
2. Set `status` to `passed`, `failed`, `unsupported` or `unrun`; a `passed` cell gets an `anchor` (a redacted evidence note and the section that ran it, or the test for an offline cell), an `unrun` or `unsupported` cell a `reason`, a `failed` cell a follow-up defect link.
3. Confirm the command actually exercises that interaction — AGENTS.md maps typing to `native_rex_input`, SSH input to `--interactive` or `--check-terminal` — and revise the cell's command when it does not.
4. Run `cargo test --locked -p spaceport-rex-client --all-features --lib -- tests::qualification::` — the checker refuses a missing cell, an unknown status, an empty command and a pass with nothing behind it.
