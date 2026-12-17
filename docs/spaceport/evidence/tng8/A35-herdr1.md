# A35 unified command semantics — headless half (partial, Herdr 1 leg)

Session `H`, command `H1`. This is a partial attestation: A35's pass rule needs
a four-path table (GUI, palette, shortcut, CLI) that only a desktop session can
produce. The Herdr 1 leg stays `not_run`.

## What ran

| Field | Value |
| --- | --- |
| Revision | `708ca09f3a2d7a61c3b56e7d9bd3537ed9125c52` (`feat/wx3-session-h`, tree clean; only `target/` was built) |
| Commands | `just test` (the workspace suite, which contains `-p sheprd-gpui --bin spaceport cli::tests`); `cargo test --locked -p sheprd-commands`; `HERDR_TEST_TMPDIR=/tmp just test-live /Users/clint/.local/bin/herdr` |
| Machine | macOS 26.7.1, arm64 |
| Runtime | none for the catalog half; `/Users/clint/.local/bin/herdr` (Herdr `0.9.5`, sha256 `fb77c2232a05a8035421382c894392f4174e4e38a18e48af3dd0290157c3a7e2`, selected through `HERDR_TEST_BINARY`) for the live CLI half |
| Logs | [`logs/H1-just-test.log`](logs/H1-just-test.log), [`logs/H3-osc52-commands.log`](logs/H3-osc52-commands.log) (third run in that file), [`logs/P1a-live-client.log`](logs/P1a-live-client.log) |

## Result

`just test` ran both CI legs green: **5471 passed, 0 failed, 31 ignored** with
default features (73 suite summaries) and **5522 passed, 0 failed, 47 ignored**
with `--all-features` (75 suite summaries). 64 of those distinct tests are
`cli::tests::*` in the `spaceport` binary (65 with `--all-features`), covering
argument parsing, the separator form, help and version precedence, and
per-subcommand arity.

`cargo test --locked -p sheprd-commands` passed **40 passed, 0 failed**: the
catalog's names, default shortcuts per platform, and the daemon request each
command becomes against a snapshot.

The live CLI path also ran, against an explicitly selected Herdr 1: `just
test-live` passed **4 passed, 0 failed**, and its
`named_session_create_and_delete_cli_contract` drives the same CLI surface
against a real daemon in a private sandbox.

## What this record does not prove

The pass rule is "the same command reaches the same typed request from all four
paths, and a refusal (bad target, ambiguous name) produces the same exit code
and message from CLI and dialog". This session attests the catalog and the CLI
path, including one live CLI route; the palette, the shortcut and the dialog
were never opened, and no refusal was compared between the CLI and a dialog.
The leg stays `not_run` until the `M·M8`/`W·W1` cross-check records the
four-path table.

## Linux native menu fixture (L·L3 rerun, 2026-12-17)

`native_application_menus` passed on the developer desktop `tinyboi` (niri
26.04 Wayland, Herdr 0.9.5) at 1200 px and 360 px, with the three
`native_input_shutdown_*` fixtures — see
[`logs/L4-niri-wayland-desktop-20261217.log`](logs/L4-niri-wayland-desktop-20261217.log).
The fixture had to draw the frames it measures (`dc760223c`); #430's cover fix
in `render_application_menu` was present. This covers the native menu bar's
click and keyboard reachability on Linux; it does not produce the four-path
table the row asks for, so the leg stays `not_run`.

## Windows capture, 2026-12-17 (session `W`, CI)

Session `W`'s machine, the `windows-native` job, ran the GUI half of the
dispatch path; the sibling `windows` job of the same run carried the catalog
and CLI tests natively. Partial: the four-path table is still unrecorded.

| Field | Value |
| --- | --- |
| Revision | `0103c49283e893f3659b98da0587829f872d6ccb` (merge of PR #1170, `main`) |
| Run | [50109061521](https://github.com/2389-research/spaceport/actions/runs/50109061521), `push` to `main`, 2026-12-17 |
| Jobs | `Windows native GUI (windows-2025)` job `154501265033` and `Windows native GUI (windows-11-arm)` job `154501265077`; `Windows check (windows-2025, default)` job `154501265068` (`cargo test --locked --workspace --no-fail-fast`) |
| Runtime | Herdr `0.9.5`, `herdr-windows-x86_64.zip`, sha256 `d2c6c9c971c43a0bfdde8c692a9a1a7a45c3e4807cd01ae45662b4734fac1cbf`, through `HERDR_TEST_BINARY`; the catalog and CLI tests need no daemon |
| Commands | `cargo test --locked -p spaceport-gpui --features integration-test --test live_gui -- --ignored --nocapture --test-threads=1`; `cargo test --locked --workspace --no-fail-fast` |
| Logs | [`logs/W-windows-native-2025.log`](logs/W-windows-native-2025.log), [`logs/W-windows-check-2025-summary.log`](logs/W-windows-check-2025-summary.log) |

### What the log shows

On windows-2025, default features:

- `spaceport` binary suite: **4064 passed, 0 failed, 3 ignored**, including 39
  `cli::tests::*` lines (argument parsing, the `--` separator form, help and
  version precedence, per-subcommand arity, usage errors rendered as JSON). The
  `spaceport-acp` binary adds 12 more `cli::tests::*` for its own executable,
  making 51 across the job.
- `tests\cli.rs` (the executable CLI): **16 passed, 0 failed**.
- `spaceport-commands`: **30 passed, 0 failed**.
- `native_local_controls` **passed on both runners**: it dispatches
  `Command::Keybinds`, `Command::Themes` and `Command::About` through the
  window's own command entry point at 800 px and 360 px, checks each opens its
  page, then cancels with Escape and checks the popup closed with no leaked
  text, key or action and with focus kept.
- The UI Automation tree read back from the live window names the chrome the
  commands act on: the menu bar with items `Spaceport`, `File`, `Edit`, `View`,
  `Terminal`, `Window`; `Settings`; `New workspace`; `Devices: All Devices,
  connected`; `New tab`, `Split`, `Tab actions`; and the status bar's `Theme`,
  `Shortcuts`, `Report issue`. (The log wraps the dynamic values in bidi
  isolation marks; the names above are the same strings with those removed.)

### What the Windows capture still does not prove

The pass rule wants one command reached from GUI, palette, shortcut and CLI
with the same typed request, and one refusal (bad target, ambiguous name)
producing the same exit code from the CLI and the same message in a dialog.
Nothing here invoked the palette, compared a shortcut's dispatch against its
CLI twin, or produced a refusal in both places: the GUI half dispatched three
commands programmatically, and the CLI half were separate headless tests. The
tree naming a control is not a check that activating it is equivalent to its
CLI route. The Windows run is default features only, so its 39 app
`cli::tests::*` lines are that feature set's population and are not compared to
the 64 the macOS headless record counted. The leg stays `not_run` until
`M·M8`/`W` record the four-path table.
