# tng8 records

One directory for the records the [`tng8` run sheet](../tng8-run-sheet.md) asks
each session to leave behind: `<ID>-herdr1.md` and `<ID>-core.md` per leg, raw
command output under `logs/`, and other captures in the subdirectories the sheet
names.

Every record here is a **partial attestation**. None of them moves a leg to
`passed`: each states the command that ran, the counts it produced, which
partial claims it re-tested, and — explicitly — what it does not prove.
`plan/acceptance.json` cites each file on the leg whose runtime produced it and
leaves that leg `not_run` until the remaining halves in the sheet's Fixture
column have run.

## Session H (headless), 2026-11-22

Run at `708ca09f3a2d7a61c3b56e7d9bd3537ed9125c52` on macOS 26.7.1, arm64, with
no daemon selected. All eight commands passed:

| Row | Command | Result | Log |
| --- | --- | --- | --- |
| H1 | `just test` | default: 5471 passed, 0 failed, 31 ignored (73 suites); `--all-features`: 5522 passed, 0 failed, 47 ignored (75 suites) | `logs/H1-just-test.log` |
| H2 | `just test-protocol` | 640 passed, 0 failed, 20 ignored (16 suites) | `logs/H2-test-protocol.log` |
| H3 | `cargo test --locked -p sheprd-terminal` | 80 passed, 0 failed | `logs/H3-osc52-commands.log` |
| H4 | `... --bin spaceport core_terminals::workspace_document::edit::tests -- --nocapture` | 7 passed, 0 failed, 3 ignored (the live Core cases) | `logs/H4-H7-gpui-filters.log` |
| H5 | `... --bin spaceport control::targets::tests` | 1 passed, 0 failed | `logs/H4-H7-gpui-filters.log` |
| H6 | `... --bin spaceport endpoint::lifecycle_tests` | 172 passed, 0 failed | `logs/H4-H7-gpui-filters.log` |
| H7 | `... --bin spaceport daemon::tests` | 34 passed, 0 failed | `logs/H4-H7-gpui-filters.log` |
| H8 | `... --test cli`; `... --test removed_updater`; `just test-build` | 21 passed; 2 passed; release build and 21 passed | `logs/H8-*.log` |

Records: `A12-core.md`, `A28-herdr1.md`, `A35-herdr1.md`, `A37-core.md`,
`A38-herdr1.md`. `logs/A28-audit-deps.log` is the `just audit-deps`
(`cargo deny check`) run A28 also asks for; it passed
(`advisories ok, bans ok, licenses ok, sources ok`).

## Session P1 (private Herdr 1), 2026-11-22

Same revision and machine, with `HERDR_TEST_BINARY=/Users/clint/.local/bin/herdr`
(Herdr `0.9.5`, sha256 `fb77c2232a05a8035421382c894392f4174e4e38a18e48af3dd0290157c3a7e2`).

- `P1-a` `just test-live <herdr>`: 4 passed, 0 failed — `logs/P1a-live-client.log`.
  `logs/P1a-live-client-first-attempt.log` is kept because its one failure is a
  host prerequisite, not a product failure: without
  `HERDR_TEST_TMPDIR=/tmp` the sandbox's named-session socket nested past
  `sun_path`, and `herdr` exited with "local socket name length exceeds capacity
  of sun_path of sockaddr_un".
- `P1-b` was not run separately: the two tests it names
  (`named_session_create_and_delete_cli_contract`,
  `daemon_completion_status_live`) are part of the `P1-a` suite that passed, and
  `P1-b` exists to isolate a failure.
- `P1-c` `--features integration-test --test sparkle_lifecycle
  failed_fixture_cleanup_stops_shell_without_pid_signals`: 1 passed, 0 failed —
  `logs/P1c-sparkle-lifecycle-cleanup.log`, whose marker reads
  `LIFECYCLE cleanup PASS: shell_pid=80103; no sentinel, no PID signals; exact
  owned daemon child stopped and shell exited`. No row's Fixture column names
  `P1-c`, so it has no record of its own.

Records: `A03-herdr1.md`, `A06-herdr1.md`, `A18-herdr1.md`, `A23-herdr1.md`,
`A35-herdr1.md`.

## Session A52 (private Herdr 1, operating-agent journey), 2026-12-17

`docs/1168-a52-operating-agent-journey` at `16ba241c18`, same machine, private
named session under `/tmp/a52-h1`. One operator read only the client's help and
skill, then ran 19 commands against two same-labelled review panes and focused
the one that had asked a question. Record `A52-herdr1.md` carries the cost table
and the four findings; `logs/A52-core-probe.log` records what the same client
answers for herdr-core terminals, which is not a Core journey.
||||||| parent of ee597cd53 (docs(tng8): Record the niri desktop rerun and the A21 D-Bus leg)

## Session L (Linux desktop), 2026-12-17

Developer Fedora 44 desktop `tinyboi` (niri 26.04 Wayland), Spaceport
`87b81edab` plus `dc760223c`, Herdr 0.9.5. `native_application_menus` passed at
two widths once the fixture drew its own frames, the three
`native_input_shutdown_*` fixtures passed, and the A21 D-Bus delivery leg ran
against the real session bus (one Notify per event, host mute, silence after
exit). Log: [`logs/L4-niri-wayland-desktop-20261217.log`](logs/L4-niri-wayland-desktop-20261217.log).
Records updated: `A21-herdr1.md`, `A35-herdr1.md`. No leg moved to `passed`;
the Wayland `L1`/`L2` runs need `weston`, which the host did not install.

## Session L (Linux desktop), 2026-12-17

`b663b6f463` (origin/main tip) on `tinyboi`: Fedora 44 Workstation, kernel
7.3.7-200.fc44.x86_64, x86_64. Two Xvfb fixtures owned their own cookie-protected
display; four fixtures ran on the owner's niri 26.04 Wayland session. Herdr
`0.9.5` `herdr-linux-x86_64`, digest-verified by each fixture.

| Step | Command | Result | Log |
| --- | --- | --- | --- |
| L1 | `native_saved_state_recovery` | 1 passed, 26.04 s; `complete.txt` | `logs/L1-L2-fedora44-xvfb-20261217.log` |
| L2 | `native_local_shutdown_and_reconnect` | 1 passed, 47.69 s; `complete.txt`, 32,490 ms hold | same |
| L3 | `native_application_menus`, `native_input_shutdown_terminal`, `native_notifications`, `native_gui_live` | 4 passed — the menus fixture's first pass under niri | `logs/L3-desktop-niri-wayland-20261217.log` |
| L4 | `native_saved_state_recovery` through `SPACEPORT_TEST_GUI=/usr/bin/spaceport` | 1 passed, 21.54 s; the installed `spaceport-20261217.1-1` RPM's own binary | `logs/L4-package-saved-state-xvfb-20261217.log` |
| L5 | the full `live_gui` sweep on the Wayland desktop | 13 passed, 1 failed (`native_sidebar`, host-font class) | `logs/L5-sweep-desktop-niri-wayland-20261217.log` |
| L5b | `native_sidebar` alone with `--exact` | 1 failed, same `child glyphs clipped` message | `logs/L5b-native-sidebar-standalone-niri-20261217.log` |

Records: `A03-herdr1.md`, `A09-herdr1.md`, `A21-herdr1.md`, `A22-herdr1.md`,
`A24-herdr1.md`, `A53-herdr1.md` each carry the rerun and the halves still owed,
and the new `A51-herdr1.md` is the session's Linux acceptance matrix. Raw
receipts are under `_raw/session-l-20261217/`: text only — the PNG frames and
`rejected-tabs.bin` stayed in the host's local evidence tree.

## Session W (Windows, CI), 2026-12-17

No Windows machine was needed: the fixtures already run on the `windows-native`
CI job. Run [50109061521](https://github.com/2389-research/spaceport/actions/runs/50109061521),
a `push` to `main` at `0103c49283e893f3659b98da0587829f872d6ccb`, ran the job on
`blacksmith-4vcpu-windows-2025` and on GitHub's `windows-11-arm`; both jobs and
the sibling `windows` check job passed, with the release-mode performance budget
step skipped (`vars.WINDOWS_ENABLED` unset). The job installs Herdr `0.9.5`
(`herdr-windows-x86_64.zip`, sha256 `d2c6c9c9…`) through
`scripts/install-herdr-windows.py` and raises the desktop to 1920x1080.

Records: `A11-herdr1.md` and `A36-herdr1.md` are new files; `A21-herdr1.md`
and `A35-herdr1.md` gained a Windows section beside their existing one. Raw job
logs are `logs/W-windows-native-2025.log`, `logs/W-windows-native-11-arm.log`
and `logs/W-windows-check-2025-summary.log`, the last an excerpt of the
workspace test job. Every Windows record says the same thing about the capture:
it settles the fixtures, and settles nothing a person has to see — an IME
composition, a delivered toast, a four-path command table, a host renamed under
a dispatch — so no leg moves off `not_run`. The job uploads no artifacts, so
this session has no screenshots. The `SIDEBAR native paint FAIL` lines in the
log are the designed negative fixture
(`native_sidebar_probe_failure_exits_without_aborting`), which asserts that
message and exit code 1, as the [macOS record](../t13-macos-acceptance.md)
explains.

## Session P2 (private Core), 2026-12-17

At `d81d019884` on macOS 15.7.1, arm64, with
`HERDR_CORE_TEST_BINARY=/Users/clint/.local/bin/herdr-core` (`hc 0.1.19`, sha256
`98b0653b40f22028eea6020b6bf3e39ff77e6012286437ca9f8efd24b7ecd758`) and the
host adapter `target/release/sheprd-acp` selected through
`SHEPRD_ACP_TEST_BINARY`. Every fixture made its own `tempfile` sandbox under
`/tmp` with a private `HOME`, `XDG_*`, `TMPDIR`, `HC_SOCKET` and
`HC_LAUNCHD_DIRECT`; no fixture touched the user's daemon, config or home, and
each stopped only the core it started. `P2-a`–`P2-e` all passed:

| Step | Command | Result | Log |
| --- | --- | --- | --- |
| P2-a | `cargo test --locked -p spaceport-core-client live -- --ignored` (the `just test-core` command) | 18 passed, 0 failed | `logs/P2a-core-client-live.log` |
| P2-b | `... -p spaceport-core-client --features adapter-live-test --lib acp -- --ignored` | 2 passed, 0 failed | `logs/P2b-adapter-live.log` |
| P2-c | `... -p spaceport-gpui --bin spaceport core_terminals::workspace_document::edit::tests::live -- --ignored` | 4 passed, 0 failed | `logs/P2c-workspace-document-live.log` |
| P2-d | `... core_terminals::workspace_ui::tests::live -- --ignored` | 3 passed, 0 failed | `logs/P2d-workspace-ui-live.log` |
| P2-e | `... core_terminals::observation::tests::live -- --ignored` | 2 passed, 0 failed | `logs/P2e-observation-live.log` |

Supporting runs: `logs/P2-build-release.log` (`just build-release`, which builds
the adapter the P2-b fixtures name), `logs/A25-core-client-put.log`,
`logs/A39-bounded-inspection.log` and `logs/A39-core-pane-processes.log`.
`logs/P2b-adapter-live-first-attempt.log` is kept because its failure was the
operator's path, not the product: `$PWD/target/release/sheprd-acp` named the
worktree target instead of `CARGO_TARGET_DIR`, so no test body ran.

Records: `A06-core.md`, `A07-core.md`, `A08-core.md`, `A09-core.md`,
`A13-core.md`, `A16-core.md`, `A18-core.md`, `A23-core.md`, `A25-core.md`,
`A39-core.md`, `A53-core.md`, `A54-core.md`, and a new section in the existing
`A12-core.md`. Six Core legs move to `passed` — A07, A08, A13, A16, A23, A53 —
because every fixture their row names on this leg ran and every clause their
pass rule attributes to Core is asserted by a test that ran. Seven stay
`not_run` with the exact gap named: A06 (no fixture terminal, so no PID to
compare across archive/delete), A09 (no Core saved-state fixture), A12 (the
`PastCredit` refusal has no test), A18 (two of the three programs, no
reachability case), A25 (the `lab` machine is a same-host core, and the
screen during a transfer is unobserved), A39 (no `spaceport processes --json`
capture over a large session), A54 (show/hide and the missing-adapter message
are native steps).

## Running these sessions locally

Three host steps were needed, and a future session on a fresh machine will need
them again:

1. **Sparkle.** `sparkle-updater`'s build script refuses to compile without
   `SPARKLE_FRAMEWORK_PATH`. Use CI's own pinned step, which downloads Sparkle
   2.10.1 and validates its digest:
   `bash scripts/release/prepare-sparkle-sdk.sh /tmp/spaceport-sparkle-sdk`,
   then export `SPARKLE_FRAMEWORK_PATH=/tmp/spaceport-sparkle-sdk`.
2. **Runtime loading inside `just`.** CI exports `DYLD_FRAMEWORK_PATH` and runs
   `cargo test` itself; `just` strips `DYLD_*` from recipe environments, so a
   `just test` run links Sparkle but cannot load it, and the `spaceport` binary
   the CLI tests spawn aborts in dyld. Either run the recipe's `cargo` commands
   directly with the variable exported, or place the framework where the crate's
   `@executable_path/../Frameworks` rpath looks: symlink it into
   `target/Frameworks`, `target/debug/Frameworks` and
   `target/release/Frameworks`.
3. **Live fixtures.** `HERDR_TEST_TMPDIR=/tmp`, as CI sets, so the sandbox's
   nested socket paths stay under `sun_path`.

Disk is the other constraint: the macOS debug workspace build exceeds 4.8 GiB,
which exhausted a host with 5.2 GiB free (`No space left on device` while
compiling `sheprd-gpui`'s test binary). The session above ran with
`CARGO_PROFILE_DEV_DEBUG=0 CARGO_INCREMENTAL=0` — the same tests and features,
no DWARF and no incremental directory — which is a deviation from CI's profile
and every record says so.
