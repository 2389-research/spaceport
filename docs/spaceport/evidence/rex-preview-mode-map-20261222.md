# Rex preview probe modes and the tests that carry them (card g1544, issue #1544)

This is the map [D85](../docs/DECISIONS.md) asks for before the
[#1544](https://github.com/2389-research/spaceport/issues/1544) retirement
(SIFT finding 33, REX-PREVIEW): *map each probe mode to its Add Device test
first, then retire*. This slice is the map only. No probe, test, script or
source file changed, and nothing was deleted.

- Base: `cf3f39b1f3`, branch `docs/1544-rex-preview-map`.
- Read statically. No Rex binary, Linux fixture or native window ran for this
  map, so every verdict below is a reading of the scripts and tests named in
  it, not a recorded probe run.
- Line numbers are those of this base commit. Where a line will drift, the
  quoted command or the test name is the stable anchor.

## How a verdict is decided

| Verdict | Meaning |
| --- | --- |
| COVERED | An automated test carries the same claim with its own assertion, and that test is the reason the check survives: an Add Device test in `crates/spaceport-gpui/tests/`, a `rex::` or `sidebar::layout_tests::` GPUI unit suite, or a client-crate test the probe itself runs. |
| PARTIAL | Some of the claim has an automated carrier and some does not. The unasserted part is named. |
| NO COVER | No automated assertion carries the claim. What the mode prints is either read by a person or never checked. |

A mode is COVERED when a test drives it, not when the mode alone claims
something. `--devices` is the launcher `native_rex_input` and `native_rex_hosts`
need; `--mixed` is the launcher `native_rex_workspaces` needs. Retiring either
mode breaks that test rather than removing a redundant check.

## The map

One row per mode, in script order. The Add Device entry point the native
fixtures share is `crates/spaceport-gpui/src/smoke_local_controls.rs:23-26`,
which hands over to `menu::devices::RexDevices::verify` when
`SPACEPORT_REX_TEST_HOST` is set; `tests/live_gui.rs:388 native_local_controls`
runs that fixture but does not set the Rex host (its
`local_controls_environment` at `tests/live_gui.rs:591-604` sets only the
local-controls variables), so it never takes the Add Device branch. The Add
Device carriers are `native_rex_device`, `native_rex_input`, `native_rex_hosts`
and `native_rex_graphics` in `crates/spaceport-gpui/tests/live_gui/rex_device.rs`.

### `docs/spaceport/tools/probe-rex-macos.sh`

| Mode | Defined at | Claim it checks | Carrier and the assertion that carries it | Verdict |
| --- | --- | --- | --- | --- |
| `--devices` | `:151-194`; focus `:158`, `native_rex_input` `:164-165`, `native_rex_hosts` `:175-176` with `:174`, login exit `:186-187`, external tab in the roster `:191` | A split on a local socket target accepts typing in both panes through the native window, and a second device's created workspace and tab are observed with its sandbox login exit visible to the app | `tests/live_gui/rex_device.rs:26 native_rex_input` → `rex/native/input.rs:383` (`read_only == false`, `state == live`), `:438` (the Bash result appears), `:284-286` (both split grids fit); `rex_device.rs:13 native_rex_hosts` → `rex/native/hosts.rs:180` ("external tab stole focus"), `:191-193` (the external shell accepts input). Both run the `add` and `reconnect` launches (`rex_device.rs:62`) | COVERED |
| `--startup` | `:467-527` (the two-argument run); barrier `:398-434`, `startup.sh` `:471-477`, startup status `:480-482`, settled read `:487-489`, refusals `:503`, `:508`, `:513`, events `:519-524` | Status reports sent while the program starts reach the observation, a roster read that keeps changing is refused rather than published, the watch ends stale, and no client joined | In-process only: `crates/spaceport-rex-client/src/control/tests/settle.rs:92` and `:106`, `control/tests/refresh.rs:501`. The startup race itself and the events assertions have no carrier | PARTIAL |
| `--terminal` | `:256-379`; client tests `:358`, `:360`, `:362`, `:373`, `:375`; roster check `:365` | An explicit attachment reads the snapshot then live output, restores history cells, cursor replies and modes, resumes once from the last consumed byte, a shared attachment loses its write when detached and respects another owner's size, and creating shells makes only what was asked | The five ignored tests it runs: `control/tests/terminal.rs:34 snapshot_then_output`, `control/screens/tests/live.rs:9 passive_export`, `control/attachment/tests/shared.rs:129 detaching_revokes_the_write_action` (competing owner claimed `:171-178`), `control/tests/session.rs:48`, `local/tests/mod.rs:61`; offline unit `attachment/tests/shared.rs:33` | COVERED |
| `--app` | `:305-354`; capture launch `:314-316`, preview launch `:317`, `rex list` state `:327-332`, working→done `:336`, `:338`, tab `:340-341`, split `:343-344`, workspace `:346-347`, quit `:348-352` | The real app on an isolated server shows passive status transitions, follows an external tab, split and workspace without losing its selected pane, captures at 390 and 1280, and quitting leaves no member attached | `crates/spaceport-gpui/src/rex/tests/spaces.rs:265 external_tabs_and_splits_follow_their_device_without_taking_focus` (assertions `:313-317`), `:36 roster_changes_never_select_a_different_workspace`, `:64 report_identifies_the_selected_pane_without_screen_contents`, `:242 split_frames_leave_a_gutter_and_align_with_the_terminal_grid` (`:253-259` covers 1280 and 390). The quit member check `:351-352` has no carrier; `rex/native.rs:216-245` asserts the saved device after a disconnect, not server membership | PARTIAL |
| `--mixed` | `:293-304`; guard `:11-14`, `HERDR_TEST_BINARY` | Herdr 1 beside Rex in one window: Rex keys stay out of Herdr, the Herdr shell keeps its identity across the visit, and both backends stay live | `tests/live_gui/rex_workspaces.rs:7 native_rex_workspaces` needs this mode's `SPACEPORT_TEST_REX_PIN` (`:296`): PASS line `:30-33`, Herdr daemon survives `:34-42` → `src/smoke_live/rex_workspaces.rs:114` ("both backends"), `:159-162` ("Rex keys reached Herdr"), `:176-182` (`MIXED_BACK` in the original shell); unit `sidebar/layout_tests/rex.rs` `mixed_rex` | COVERED |
| `--desktop` | `:195-255`; `--integration-test` `:206`, `SPACEPORT_REX_TERMINAL=desktop` `:236`, shots and receipt `:250-252` | A real window types into a disposable Rex shell, resizes both ways with the program's own `stty size` agreeing, paints Vim read-only, and keeps that child alive after the worker detaches | Only the in-app fixture this launch starts: `src/rex/desktop/capture.rs:214-287` (`:250-253` the grid followed the window, `:254-263` `stty size`, `:264-283` Vim) and `src/rex/desktop.rs:412-433` (`:425-431` the worker detached). No file under `crates/spaceport-gpui/tests/` sets `SPACEPORT_REX_TERMINAL=desktop`; `src/rex/desktop/tests.rs` covers only `allows`, receipt decode and `Fixture::select` | PARTIAL |
| `--interactive` | `:195-255`; bundle `:201-202`, relaunch loop `:233-249`, same PID `:245`, human answer `:248` | A person types into a disposable shell in the app, closing the window detaches, and answering `y` reopens the same shell with the same PID | Launch refusal `crates/spaceport-gpui/tests/cli/rex.rs:6` (`:38-42`); detach survival `src/rex/desktop.rs:425-431` through the `--desktop` fixture. The same-PID reopen is a human answer and has no carrier | PARTIAL |
| `--mutations` | `:113-129` | The isolated CLI describes each layout and window-create method's schema, so a later slice reads it instead of guessing ([rex-layout-requests](rex-layout-requests.md) `:119-136`) | None. Every `api describe` is allowed to fail (the `true` fallback after each redirect, `:120`, `:125`) and the mode ends "Review $root/mutations" (`:127`). `evidence/rex-revision-31.json` holds four schemas only (`data.connect`, `server.version`, `session.attach_all`, `program_status`), checked by `tools/test_spec.py:165` and `crates/spaceport-rex-client/src/tests/api.rs:8`; no mutation schema is among them. The `api list` half repeats `:108-109` | NO COVER |
| *(no flag)* | `:380-750` | Identity mutations are refused, Lua and native reads agree, the status sequence through keys, transfer, detach, move and float placements, an official CLI attachment alongside a read survives a watcher cancellation (`:666-699`), and a new instance at the same address is refused after a restart (`:733-749`) | Identity: `crates/spaceport-rex-client/src/device/tests/mod.rs:184 verify_identity_only` (ignored, env-driven) and `control/tests/session.rs:75`; capture replay: `crates/spaceport-rex-client/src/tests/{control,events,roster}.rs` with `tools/test_spec.py:165`; placements: `rex/tests/spaces.rs:456`, `:479`. The concurrent official CLI member and its cancellation have no carrier | PARTIAL |

### `docs/spaceport/tools/probe-rex-ssh.sh`

`--spaces` is `--app` with the screen stream on (`:18`, `:204`), and
`--interactive` and `--check-terminal` share the private Linux fixture start
(`:21-23`, `:138-158`). The three-argument read run is a mode of its own: it
returns after `check_disconnect`.

| Mode | Defined at | Claim it checks | Carrier and the assertion that carries it | Verdict |
| --- | --- | --- | --- | --- |
| `--exercise` | accepted `:6`; body `:350-439`; membership `:395-425`, catalog digest `:435-436` | One synthetic terminal's blocked→done is visible to the app's own client IDs and to an independent native read with membership and view unchanged, one keystroke advances it, destroying it leaves every other session and block ID as before, and a cut tunnel ends the watch as stale | Method level: `control/tests/terminal.rs`, `control/tests/session.rs`, `control/tests/settle.rs:118` (transport loss ends the epoch), `rex/tests/recovery.rs:7` (instance and placement). The app-membership, unchanged-view and catalog-digest assertions have no carrier | PARTIAL |
| `--trust` | `:56-65` host keys, `:92-105` activation listener, `:127-135` identity mutations, `:147-150` | OpenSSH refuses an unknown and then a changed host key against a private pin without rewriting it, Rex answers as the expected Linux login and refuses four mutated identities, and an abstract activation listener cannot pass for Rex | `crates/spaceport-rex-client/src/ssh/tests/mod.rs:44 bind_account_ids_and_socket_to_the_authenticated_login` and `:113 reject_a_restart_between_independently_verified_channels`. The OpenSSH refusals and the activation listener have no carrier | PARTIAL |
| `--app` | `:200-272`; app loop `:241-250`, `break` `:250`, printed inspection `:226` | The real app opens a device across an SSH-forwarded socket, stays open for inspection, and the forward ends with it | Transport: `tests/live_gui/rex_device.rs:7 native_rex_device` against an SSH target (`rex/native.rs:161-189`) and `crates/spaceport-rex-client/tests/ssh.rs:10 passive_ssh` (`:21`). What the operator is asked to look at has no assertion | PARTIAL |
| `--spaces` | `:18` (`mode=--app`), `:204` (`SPACEPORT_REX_SCREENS=1`) | Workspaces, tab changes and split geometry drawn from a second authenticated screen stream, never joining the session or taking size | `rex/tests/spaces.rs:242` (`:253-259` at 1280 and 390), `:162 windows_are_tabs_and_splits_stay_inside_their_window`, `:265`; passive read-only `rex/native.rs:203-215` (`read_only == true`). The four-layout SSH walkthrough itself is read by a person | PARTIAL |
| `--interactive` | `:138-143` private fixture, `:153-158` `rex-linux-terminal.sh`, `:205-224` (`:222` bundle), `:241-270` | Two disposable Linux Bash shells appear in the app, closing detaches leaving both alive, and answering `y` reattaches the same PIDs | `--check-terminal` is its automated sibling (below); the fixture asserts its own receipts at `rex-linux-terminal.sh:68` and `:78`. The reattach by hand has no carrier | PARTIAL |
| `--check-terminal` | `:218-220` flags and `SPACEPORT_REX_CHECK_PIDS`, `:252-255` PID equality | Clicking both sidebar rows focuses each shell, typing stays in its own terminal, and both Linux PIDs are alive with zero clients after detach | `src/rex/desktop/capture.rs:218-233` (the `SPACEPORT_REX_CHECK_PIDS` branch: `:221-226` remote shell and PID, `:227-232` resize and `stty size`) and `:168-212 check_switch` (both rows clicked, independent shell, restored shell). Launched only by this mode; no `tests/` file runs it | PARTIAL |
| *(no flag)* | `:345-348` → `check_disconnect` `:295-344`; identity `:281-287` | The forwarded socket answers as the same identity read SSH-side, the snapshot has the expected sessions and terminals, and cutting the tunnel ends both watches as stale while the same server still answers | `crates/spaceport-rex-client/tests/ssh.rs:10 passive_ssh` (`:21`); `control/tests/settle.rs:118`; app-level `rex/tests/recovery.rs:7` | PARTIAL |

### Helper scripts

| Script | Why it exists | Called from | Carrier and the assertion that carries it | Verdict |
| --- | --- | --- | --- | --- |
| `docs/spaceport/tools/rex-linux-terminal.sh` | Starts the disposable Linux Rex server and two Bash shells inside the SSH session, prints the launch receipts (login, UID, GID, pin, created sessions, both shell PIDs) and answers `inspect` with the surviving PIDs while zero clients are attached | `probe-rex-ssh.sh:156`, in `--interactive` | Its own receipts (`:66-70`) and inspect loop (`:71-79`) are the fixture; the surviving-PID claim is carried by `probe-rex-ssh.sh:252-253` and `src/rex/desktop/capture.rs:218-233` | PARTIAL |
| `docs/spaceport/tools/rex-mac-bundle.sh` | Copies the executable into a bundle with its own identity, `ai.2389.spaceport.rex-preview`, so an interactive preview cannot disturb the installed app | `probe-rex-macos.sh:202`, `probe-rex-ssh.sh:222` | None. Launch-mode binding is covered by `src/rex/desktop/tests.rs:52-66` and `tests/cli/rex.rs:6`; the separate bundle identity is asserted nowhere | NO COVER |

Two Add Device tests have no launcher mode at all and are unaffected by any
retirement here: `native_rex_device` and `native_rex_graphics` take their
target, session and graphics block from the environment as AGENTS.md
describes. `native_rex_input`, `native_rex_hosts` and `native_rex_workspaces`
are the three that a mode starts.

## The finding's two suspicions, checked

**(1) Exclusive `Terminal::attach` and exclusive size ownership — confirmed, and
narrower than the finding says.** `Terminal::attach`
(`crates/spaceport-rex-client/src/control/attachment.rs:398`, which sets
`Access::Exclusive`) has exactly one caller, `src/rex/desktop.rs:189`. Every
Add Device path attaches shared: `crates/spaceport-rex-client/src/device/attach.rs:20`
calls `attach_shared`. So no Add Device test exercises an exclusive attach —
`native_rex_device`, `native_rex_input`, `native_rex_hosts` and
`native_rex_graphics` all reach the terminal through `device/attach.rs`. The
only live carrier of the exclusive branch is the preview fixture that
`--desktop`, `--interactive` and `--check-terminal` start. The second half of
the suspicion is already covered, and not by an Add Device test:
`control/attachment/tests/shared.rs:129-178` attaches a second owner
(`owner.target.claim()`, `:172`) and asserts a shared resize neither applies nor
registers (`:177-178`), run by `--terminal`; `:33` is the offline unit for the same rule.

**(2) Both-backends evidence — the guess does not survive the code.**
`--mixed` is not a redundant probe: it is the launcher
`tests/live_gui/rex_workspaces.rs:7` requires, and it supplies
`SPACEPORT_TEST_REX_PIN` (`probe-rex-macos.sh:296`) plus the guarded
`HERDR_TEST_BINARY`. The test asserts the claim itself, not the mode:
`src/smoke_live/rex_workspaces.rs:114` waits for both backends, `:159-162`
proves Rex keys did not reach Herdr, `:176-182` proves the same Herdr shell
answered afterwards, and `tests/live_gui/rex_workspaces.rs:34-42` proves the
Herdr daemon outlived the GUI. Retiring `--mixed` would delete that test's only
launcher; retiring the mode and the test together would leave Herdr 1 beside Rex
in one window with no evidence at all.

## What cannot be retired on this evidence

No automated carrier at all:

- `probe-rex-macos.sh --mutations`. Nothing asserts the describes (each is
  `|| true`), and the captured evidence has no mutation schema. Its stated
  purpose — reading the layout schemas instead of guessing — stays unproven,
  and the open risks at [rex-layout-requests](rex-layout-requests.md) `:92-102`
  stay open.
- `rex-mac-bundle.sh`'s separate bundle identity. The launch-mode binding is
  tested; the identity that keeps the preview out of the installed app is not.
- The same-shell reopen in `probe-rex-macos.sh --interactive` (`:245`, `:248`).
  A person answers `y`; nothing automated reattaches a PID after a GUI quit on a
  Mac.

Asserted only by the probe, or only by the in-app fixture that the probe
launches — retiring the mode retires the check with it:

- Startup status reports and the events assertions of `--startup` (`:480-482`,
  `:519-524`). `settle.rs` and `refresh.rs` model an unsettled roster
  in-process; nothing starts a program whose first report races its creation.
- The passive-quit member check of `--app` (`:348-352`) and the 390/1280
  captures of a live Rex roster. `check_saved` (`rex/native.rs:216-245`) asserts
  the saved device and an empty input view after a disconnect, not
  `member_count`.
- Everything `--desktop` and `--check-terminal` assert, because their
  assertions live in `src/rex/desktop/capture.rs` and `src/rex/desktop.rs` and
  run only when those modes start the app with `--integration-test`. That
  includes the exclusive attach and exclusive size ownership of (1) above.
- The OpenSSH host-key refusals and activation-listener half of `--trust`
  (`:56-65`, `:92-105`). The identity-frame half is covered by
  `ssh/tests/mod.rs:44`.
- The app-membership, unchanged-view and catalog-digest half of `--exercise`
  (`:395-425`, `:435-436`).
- The concurrent official CLI attachment and watcher cancellation in the
  macOS default run (`:666-699`).

Read by a person, never asserted:

- `probe-rex-ssh.sh --app`, `--spaces` and `--interactive`: they print where to
  look (`:226`) and end the loop after the app exits (`:250`). The unit suites
  named in their rows cover geometry, tabs and read-only passive panes; the SSH
  layouts and the two-shell reattach are inspection.

## What a later slice can retire once the above is settled

Not this slice, and not before each item above either gains a carrier or is
accepted as dropped:

- `probe-rex-macos.sh`: `--mutations` `:113-129`, `--startup` `:467-527`, and
  the `--desktop`/`--interactive` block `:195-255`.
- `probe-rex-ssh.sh`: `--trust` `:56-65` and `:127-150`, `--exercise`
  `:350-439`, and the `--interactive`/`--check-terminal` block `:200-272`.
- `rex-mac-bundle.sh` (two callers) and `rex-linux-terminal.sh` (one caller),
  with those blocks.
- With them, the code they are the only live carrier of:
  `src/rex/desktop.rs` and `src/rex/desktop/`, the `rex-terminal-preview`
  feature (`crates/spaceport-gpui/Cargo.toml:128`), and the exclusive
  `Access::Exclusive` path in `crates/spaceport-rex-client/src/control/attachment.rs:398`.
  Each of those is a deletion decision of its own, not a probe retirement.

`--devices`, `--terminal`, `--mixed`, the macOS default run and the SSH
read run keep a carrier and should stay until their tests change. `--app` on
macOS keeps a carrier for everything except its quit member check.

## Limits

- Static reading at one commit. No mode was run, so no verdict here is a
  recorded result, and none upgrades a mode that has never passed into one that
  has. The Add Device tests are `#[ignore]` and were not run.
- A test that drives a mode proves the mode's harness works. The probe's own
  outer `jq` assertions (for example `:187`, `:191`, `:300-302`) check fixture
  plumbing a test relies on rather than a claim of its own — the post-test
  login exit, the roster shape after the run — so they sit outside what the
  COVERED rows carry. A test that dropped one of those facts would not fail.
- This map says which claim each mode carries today. It does not decide whether
  the exclusive attach, the interactive preview or the mutation schema capture
  are worth keeping: D85 sequences that decision after this map.
