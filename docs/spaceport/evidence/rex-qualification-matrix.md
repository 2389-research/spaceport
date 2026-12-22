# Rex qualification matrix — #1072

**Every cell of `Transport × Platform × Interaction` carries one status and the command that reruns it.** The machine-readable copy is [`rex-qualification-matrix.json`](rex-qualification-matrix.json); a test in `spaceport-rex-client` (`tests::qualification::the_matrix_covers_every_cell_and_never_infers_a_pass`) fails when a cell is missing, a status is unknown, a command is empty, a `passed` cell cites no anchor, or an `unrun`/`unsupported` cell gives no reason.

Statuses are exactly `passed`, `failed`, `unsupported` and `unrun` — never an inferred pass (D81). A `passed` cell cites the anchor that carries its pass (an evidence note and the section that ran it). Mobile and rollout are not this matrix's: they stay with [#552](https://github.com/2389-research/spaceport/issues/552) and [#554](https://github.com/2389-research/spaceport/issues/554).

What has run so far is R0 on the disposable macOS local socket (`evidence/rex-r0.md`): the four `passed` cells below are the ones its Terminal stream, Sampled watch and Status event replay sections exercised. Every other cell is `unrun` and names its owner (#1053 local, #1068 ssh, #1054 tailscale); slices 3–4 fill them and record each run in the JSON, never here.

## `local` on `macos`

| Interaction | Status | Anchor or reason |
| --- | --- | --- |
| `add` | `unrun` | no recorded run yet; the cell is owned by #1053 (#1072 slices 2-4 fill it) |
| `attach` | `passed` | evidence/rex-r0.md — Terminal stream: explicit attach, one ticket, rex.data.terminal.v1 on /api/data, snapshot then live output |
| `first-paint` | `passed` | evidence/rex-r0.md — Terminal stream: binary welcome, GHOSTSNP v1 snapshot restored and a second marker painted after the pipe released |
| `split-switch` | `unrun` | no recorded run yet; the cell is owned by #1053 (#1072 slices 2-4 fill it) |
| `ime` | `unrun` | no recorded run yet; the cell is owned by #1053 (#1072 slices 2-4 fill it) |
| `paste` | `unrun` | no recorded run yet; the cell is owned by #1053 (#1072 slices 2-4 fill it) |
| `resize` | `unrun` | no recorded run yet; the cell is owned by #1053 (#1072 slices 2-4 fill it) |
| `external-changes` | `passed` | evidence/rex-r0.md — Sampled watch and Status event replay: transferred, detached, split and floating terminals followed without joining |
| `create` | `unrun` | no recorded run yet; the cell is owned by #1053 (#1072 slices 2-4 fill it) |
| `reconnect` | `unrun` | no recorded run yet; the cell is owned by #1053 (#1072 slices 2-4 fill it) |
| `quit` | `unrun` | no recorded run yet; the cell is owned by #1053 (#1072 slices 2-4 fill it) |
| `reopen` | `unrun` | no recorded run yet; the cell is owned by #1053 (#1072 slices 2-4 fill it) |
| `detach` | `passed` | evidence/rex-r0.md — Terminal stream: the data socket dropped, the control connection stayed, the session reported working with zero members |

Rerun one cell: `SPACEPORT_REX_TEST_HOST=local:// SPACEPORT_REX_TEST_SESSION=<session> cargo test --locked -p spaceport-gpui --features integration-test --test live_gui rex_device::native_rex_device -- --ignored --exact`

## `local` on `linux`

| Interaction | Status | Anchor or reason |
| --- | --- | --- |
| `add` | `unrun` | no recorded run yet; the cell is owned by #1053 (#1072 slices 2-4 fill it) |
| `attach` | `unrun` | no recorded run yet; the cell is owned by #1053 (#1072 slices 2-4 fill it) |
| `first-paint` | `unrun` | no recorded run yet; the cell is owned by #1053 (#1072 slices 2-4 fill it) |
| `split-switch` | `unrun` | no recorded run yet; the cell is owned by #1053 (#1072 slices 2-4 fill it) |
| `ime` | `unrun` | no recorded run yet; the cell is owned by #1053 (#1072 slices 2-4 fill it) |
| `paste` | `unrun` | no recorded run yet; the cell is owned by #1053 (#1072 slices 2-4 fill it) |
| `resize` | `unrun` | no recorded run yet; the cell is owned by #1053 (#1072 slices 2-4 fill it) |
| `external-changes` | `unrun` | no recorded run yet; the cell is owned by #1053 (#1072 slices 2-4 fill it) |
| `create` | `unrun` | no recorded run yet; the cell is owned by #1053 (#1072 slices 2-4 fill it) |
| `reconnect` | `unrun` | no recorded run yet; the cell is owned by #1053 (#1072 slices 2-4 fill it) |
| `quit` | `unrun` | no recorded run yet; the cell is owned by #1053 (#1072 slices 2-4 fill it) |
| `reopen` | `unrun` | no recorded run yet; the cell is owned by #1053 (#1072 slices 2-4 fill it) |
| `detach` | `unrun` | no recorded run yet; the cell is owned by #1053 (#1072 slices 2-4 fill it) |

Rerun one cell: `SPACEPORT_REX_TEST_HOST=local:// SPACEPORT_REX_TEST_SESSION=<session> cargo test --locked -p spaceport-gpui --features integration-test --test live_gui rex_device::native_rex_device -- --ignored --exact`

## `ssh` on `macos`

| Interaction | Status | Anchor or reason |
| --- | --- | --- |
| `add` | `unrun` | no recorded run yet; the cell is owned by #1068 (#1072 slices 2-4 fill it) |
| `attach` | `unrun` | no recorded run yet; the cell is owned by #1068 (#1072 slices 2-4 fill it) |
| `first-paint` | `unrun` | no recorded run yet; the cell is owned by #1068 (#1072 slices 2-4 fill it) |
| `split-switch` | `unrun` | no recorded run yet; the cell is owned by #1068 (#1072 slices 2-4 fill it) |
| `ime` | `unrun` | no recorded run yet; the cell is owned by #1068 (#1072 slices 2-4 fill it) |
| `paste` | `unrun` | no recorded run yet; the cell is owned by #1068 (#1072 slices 2-4 fill it) |
| `resize` | `unrun` | no recorded run yet; the cell is owned by #1068 (#1072 slices 2-4 fill it) |
| `external-changes` | `unrun` | no recorded run yet; the cell is owned by #1068 (#1072 slices 2-4 fill it) |
| `create` | `unrun` | no recorded run yet; the cell is owned by #1068 (#1072 slices 2-4 fill it) |
| `reconnect` | `unrun` | no recorded run yet; the cell is owned by #1068 (#1072 slices 2-4 fill it) |
| `quit` | `unrun` | no recorded run yet; the cell is owned by #1068 (#1072 slices 2-4 fill it) |
| `reopen` | `unrun` | no recorded run yet; the cell is owned by #1068 (#1072 slices 2-4 fill it) |
| `detach` | `unrun` | no recorded run yet; the cell is owned by #1068 (#1072 slices 2-4 fill it) |

Rerun one cell: `bash docs/spaceport/tools/probe-rex-ssh.sh /absolute/path/to/spaceport <user@host> /run/user/<uid>/rex/server.sock --spaces`

## `ssh` on `linux`

| Interaction | Status | Anchor or reason |
| --- | --- | --- |
| `add` | `unrun` | no recorded run yet; the cell is owned by #1068 (#1072 slices 2-4 fill it) |
| `attach` | `unrun` | no recorded run yet; the cell is owned by #1068 (#1072 slices 2-4 fill it) |
| `first-paint` | `unrun` | no recorded run yet; the cell is owned by #1068 (#1072 slices 2-4 fill it) |
| `split-switch` | `unrun` | no recorded run yet; the cell is owned by #1068 (#1072 slices 2-4 fill it) |
| `ime` | `unrun` | no recorded run yet; the cell is owned by #1068 (#1072 slices 2-4 fill it) |
| `paste` | `unrun` | no recorded run yet; the cell is owned by #1068 (#1072 slices 2-4 fill it) |
| `resize` | `unrun` | no recorded run yet; the cell is owned by #1068 (#1072 slices 2-4 fill it) |
| `external-changes` | `unrun` | no recorded run yet; the cell is owned by #1068 (#1072 slices 2-4 fill it) |
| `create` | `unrun` | no recorded run yet; the cell is owned by #1068 (#1072 slices 2-4 fill it) |
| `reconnect` | `unrun` | no recorded run yet; the cell is owned by #1068 (#1072 slices 2-4 fill it) |
| `quit` | `unrun` | no recorded run yet; the cell is owned by #1068 (#1072 slices 2-4 fill it) |
| `reopen` | `unrun` | no recorded run yet; the cell is owned by #1068 (#1072 slices 2-4 fill it) |
| `detach` | `unrun` | no recorded run yet; the cell is owned by #1068 (#1072 slices 2-4 fill it) |

Rerun one cell: `bash docs/spaceport/tools/probe-rex-ssh.sh /absolute/path/to/spaceport <user@host> /run/user/<uid>/rex/server.sock --spaces`

## `tailscale` on `macos`

| Interaction | Status | Anchor or reason |
| --- | --- | --- |
| `add` | `unrun` | no recorded run yet; the cell is owned by #1054 (#1072 slices 2-4 fill it) |
| `attach` | `unrun` | no recorded run yet; the cell is owned by #1054 (#1072 slices 2-4 fill it) |
| `first-paint` | `unrun` | no recorded run yet; the cell is owned by #1054 (#1072 slices 2-4 fill it) |
| `split-switch` | `unrun` | no recorded run yet; the cell is owned by #1054 (#1072 slices 2-4 fill it) |
| `ime` | `unrun` | no recorded run yet; the cell is owned by #1054 (#1072 slices 2-4 fill it) |
| `paste` | `unrun` | no recorded run yet; the cell is owned by #1054 (#1072 slices 2-4 fill it) |
| `resize` | `unrun` | no recorded run yet; the cell is owned by #1054 (#1072 slices 2-4 fill it) |
| `external-changes` | `unrun` | no recorded run yet; the cell is owned by #1054 (#1072 slices 2-4 fill it) |
| `create` | `unrun` | no recorded run yet; the cell is owned by #1054 (#1072 slices 2-4 fill it) |
| `reconnect` | `unrun` | no recorded run yet; the cell is owned by #1054 (#1072 slices 2-4 fill it) |
| `quit` | `unrun` | no recorded run yet; the cell is owned by #1054 (#1072 slices 2-4 fill it) |
| `reopen` | `unrun` | no recorded run yet; the cell is owned by #1054 (#1072 slices 2-4 fill it) |
| `detach` | `unrun` | no recorded run yet; the cell is owned by #1054 (#1072 slices 2-4 fill it) |

Rerun one cell: `SPACEPORT_REX_IDENTITY_TARGET=https://<host>.ts.net cargo test --locked -p spaceport-rex-client --lib device::tests::verify_identity_only -- --ignored --exact`

## `tailscale` on `linux`

| Interaction | Status | Anchor or reason |
| --- | --- | --- |
| `add` | `unrun` | no recorded run yet; the cell is owned by #1054 (#1072 slices 2-4 fill it) |
| `attach` | `unrun` | no recorded run yet; the cell is owned by #1054 (#1072 slices 2-4 fill it) |
| `first-paint` | `unrun` | no recorded run yet; the cell is owned by #1054 (#1072 slices 2-4 fill it) |
| `split-switch` | `unrun` | no recorded run yet; the cell is owned by #1054 (#1072 slices 2-4 fill it) |
| `ime` | `unrun` | no recorded run yet; the cell is owned by #1054 (#1072 slices 2-4 fill it) |
| `paste` | `unrun` | no recorded run yet; the cell is owned by #1054 (#1072 slices 2-4 fill it) |
| `resize` | `unrun` | no recorded run yet; the cell is owned by #1054 (#1072 slices 2-4 fill it) |
| `external-changes` | `unrun` | no recorded run yet; the cell is owned by #1054 (#1072 slices 2-4 fill it) |
| `create` | `unrun` | no recorded run yet; the cell is owned by #1054 (#1072 slices 2-4 fill it) |
| `reconnect` | `unrun` | no recorded run yet; the cell is owned by #1054 (#1072 slices 2-4 fill it) |
| `quit` | `unrun` | no recorded run yet; the cell is owned by #1054 (#1072 slices 2-4 fill it) |
| `reopen` | `unrun` | no recorded run yet; the cell is owned by #1054 (#1072 slices 2-4 fill it) |
| `detach` | `unrun` | no recorded run yet; the cell is owned by #1054 (#1072 slices 2-4 fill it) |

Rerun one cell: `SPACEPORT_REX_IDENTITY_TARGET=https://<host>.ts.net cargo test --locked -p spaceport-rex-client --lib device::tests::verify_identity_only -- --ignored --exact`

## Filling a cell

1. Run the cell's command and record its result against a disposable fixture (never a user's daemon, config or home).
2. Set `status` to `passed`, `failed`, `unsupported` or `unrun`; a `passed` cell gets an `anchor` (a redacted evidence note or a named ignored test), an `unrun` or `unsupported` cell a `reason`, a `failed` cell a follow-up defect link.
3. Confirm the command actually exercises that interaction — AGENTS.md maps typing to `native_rex_input`, SSH input to `--interactive` or `--check-terminal` — and revise the cell's command when it does not.
4. Run `cargo test --locked -p spaceport-rex-client --all-features --lib -- tests::qualification::` — the checker refuses a missing cell, an unknown status, an empty command and a pass with nothing behind it.
