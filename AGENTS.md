# AGENTS.md

Spaceport is a native GPUI client of Herdr 1 and herdr-core (Herdr 2), not a
TUI wrapper. The daemons own terminal processes and session state; closing or
detaching the GUI must leave them and their terminals running.

Run `just crates` for the architecture map (each crate's manifest
`description`), `just` for every recipe, and read the crate's own `//!` docs
before changing it. The fork's scope and task graph live in
[`docs/spaceport/`](docs/spaceport/START_HERE.md); run its tools from there.

Rex remains an opt-in qualification project under D81. Read the
[Rex contract](docs/spaceport/docs/09-rex-contract.md) before client work.
Never start Rex during discovery or route Rex work through Herdr.
Only explicit disposable test fixtures may launch a test server.

## Working loop

- Keep an explicit next-work queue. Do not end a turn with only a status
  summary or while CI or review is pending.
- Work is more than implementation: claiming a ready task as a PR, triaging
  open PRs, maintaining the crew/kanban board and GitHub issues, moving
  finished items out of review, splitting icebox issues into backlog items,
  and promoting backlog items to ready are all valid next work.
- When a PR waits on CI, advance an independent implementation, review, or
  native-proof item. Do not poll; use the wait that matches the event and
  work another lane meanwhile.
- If no item is ready, run that grooming pass over open PRs, board tasks,
  unresolved reviews, missing native evidence, and stale board rows, then
  claim or start the best next item.
- End a turn only when the remaining work is genuinely blocked on an external
  event or complete. State the blocker and what was checked.

## Mobile terminal checks

- Run `python3 scripts/test_ios_failure_lines.py` for the simulator verdict in
  `.github/workflows/ios-pr-tests.yml` and failure locations in `scripts/ios-failure-lines.py`.
  Run VibesAgentStatusTests for the idle age bands in `mobile/apple/Sources/HomeAgent.swift`.
- For mobile toolbar keys and links, run `./mobile/android/gradlew -p mobile/android :app:testDebugUnitTest`.
  This covers `TerminalKeys.kt`, `TerminalLink.kt` and the loading, retry and memory rules in `TerminalImages.kt`. Run `:app:connectedDebugAndroidTest` with the disposable
  LiveTerminalTest fixture in `mobile/README.md` for `TerminalScreen.kt` and `TerminalSurface.kt`.
  The JVM suite also checks Briefing retries in `BriefingVisit.kt` and `BriefingRosterScreen.kt` through BriefingShortcutTest.
  On a device or emulator, run TerminalImageDrawingTest for decoding in `TerminalImages.kt` and layers in `TerminalSurface.kt`.
  With the disposable SSH fixture, run LiveTerminalImageTest for images in a pane, and again with `herdrImagePopup=true` in a popup.
  On a fresh emulator, run RetainedDraftSceneTest with `disposableDraftScene=true` to check Cancel in `DraftLossAsk.kt`.
  On iOS, run TerminalPreferencesTests and GhosttyPaneTests for `TerminalPreferences.swift` and `GhosttyPaneView.swift`.
  Run TerminalImagesTests for image decoding limits and placement in `TerminalImages.swift`.
  GhosttyPaneTests checks the cell size in each resize from `GhosttyPaneView.swift`.
  With the disposable SSH fixture, run TerminalImageWorkflowTests for images in `DirectPaneAttachment.swift`.
  In `mobile/rust`, run `cargo test --locked --lib direct_images` for `projection/images.rs` and `controller/images.rs`.
  Set `HERDR_TEST_BINARY` and `HERDR_TEST_TMPDIR=/tmp`, then add `-- --ignored` to scroll an image on a live daemon.
  Run `cargo test --locked --lib ssh::tests::pty` for pixel sizes in `ssh/pty.rs` and `ssh/pty/channel.rs`.
  Run SessionWorkflowTests.testToolbarKeyOffersDeleteOnlyWhenAnotherKeyRemains for swipe actions in `MobileSettings.swift`.
  Run TerminalInputTests for popup keyboard focus and teardown in `TerminalInput.swift`.
  Run PaneKeyboardHandoffTests for direct pane focus in `PaneKeyboardHandoff.swift`.
  GhosttyPaneTests and TerminalSnapshotTests check Open Link beside Copy in `TerminalLinkMenu.swift` and
  the live and popup menus in `GhosttyPaneView.swift`, `TerminalDisplay.swift`, `TerminalGestures.swift` and `SessionScreen.swift`.
  Use the disposable SSH settings in `mobile/README.md` for SessionWorkflowTests.testTerminalLinkRequiresConfirmationAndLeavesSelectionAlone.
  This checks confirmation after selection, taps on both rows of a soft wrap and a tap before a hard break.
- On iOS, run SessionLayoutTests and TerminalPreferencesTests for key paging and toolbar widths in
  `SessionLayout.swift`, `SessionToolbar.swift` and `TerminalPreferences.swift`.
  These suites also cover split panes and large text in `TerminalHeader.swift`.
  Run DraftEditorTests for editor height, selection and marked text in `DraftComposer.swift`.
  With the disposable SSH fixture and the iPhone software keyboard, run SessionWorkflowTests.testLandscapeKeyboardKeepsTheDraftAndSendReachable.
  It checks the editor, recipient, Return toggle and Send after rotation and reopening Compose in landscape.
  Run AgentPickerTests for `AgentSelectorLabel.swift`, `AgentRail.swift` and `GoToPaneRow.swift`.
  AgentPickerTests also checks saved selections in `HomeAgent.swift` against the live session and boot.
  With the study build and disposable Duo fixture, run SessionWorkflowTests.testBrowserKeepsScoutSelectedAcrossScopes.
  It checks row width, selection and search across `GoToSheet.swift`, `HostList.swift` and `HomeSessionRows.swift`.
  Use SessionWorkflowTests.testFloatingToolbarKeepsArmedKeysWhenDocked for the modifier readout in `SessionToolbar.swift`.
  Use SessionWorkflowTests.testDuoShowsAgentTitleAndSessionCounts for the sidebar in `GoToSheet.swift`.
  With the disposable SSH fixture, run SessionWorkflowTests.testAgentOrderInLiveSessionAndSavedHome.
  This checks status headings in `GoToSheet.swift` and `HomeSessionRows.swift`.
  Run SessionWorkflowTests.testHomeSetupAndInlinePhoneKeySettings on a fresh simulator for `HostList.swift` and `WelcomeCover.swift`.
  Run `just test-ios-duo SIMULATOR_UDID` on an unfolded Duo with the disposable SSH fixture.
  It checks the bottom edge and keyboard transition in `SessionScreen.swift` through DuoWorkflowTests.
  For the terminal study, build the SpaceportMobile scheme with `SPACEPORT_TERMINAL_STUDY` in Swift active compilation conditions.
  On the same fixture, run `SessionWorkflowTests/testTerminalDockKeepsModifiersAcrossPages` with the software keyboard enabled.
  It checks pane navigation in `TerminalHeader.swift` and pinned modifiers in `SessionToolbar.swift` on a fresh install.
  On the folded Duo, run `SessionWorkflowTests/testFoldedDuoActionsStayBesideTheContent` with the same build and fixture.
  It checks the bottom inset in `SessionScreen.swift` and side actions in `TerminalHeader.swift`, `BrowserBreadcrumbs.swift`, `HostList.swift` and `GoToSheet.swift`.

## Agent status checks

- Run `cargo test --locked -p spaceport-gpui --features integration-test --bin spaceport -- sidebar::`.
  This covers the built-in title and directory in `sidebar/agents/terminal_row.rs`.
  It checks host colors, narrow labels, and idle alignment in `sidebar/render/{agent_rows,host_badge,idle_badge}.rs`.
  Run `cargo test --locked -p spaceport-sidebar --lib` for the shared layouts in `src/row.rs` and `src/row/configured.rs`.
  The native routing check below verifies the hostname, directory and age in `src/smoke_hosts.rs`.

- Run `cargo test --locked -p spaceport-terminal -p spaceport-backend -p spaceport-rex-client --lib`.
  This checks OSC 7501 parsing in `scan.rs` and `program.rs`, and the shared Rex record rules.
  Run `cargo test --locked -p spaceport-gpui --features integration-test --test cli osc7501` for CLI decoding and launcher exit.
  This covers cancellation after hangup in `osc7501/pty.rs` and blocked stderr in `osc7501/publisher.rs`.
  On macOS set `HERDR_TEST_BINARY` and `HERDR_TEST_TMPDIR=/tmp` as below.
  Run `cargo test --locked -p spaceport-gpui --features integration-test --test live_gui idle_history::osc7501::native_program_status -- --ignored --exact`.
  This checks `src/osc7501/`, the terminal reply, pane metadata, redaction, agent diagnostics and cleanup.

- Run `cargo test --locked -p spaceport-control-protocol` for agent diagnostics in `protocol/observe.rs`.
  Run `cargo test --locked -p spaceport-gpui --features integration-test --bin spaceport -- ::observe:: ::family_help::`.
  This covers `cli/control/observe.rs`, both `control/*/observe.rs` modules and the sidebar's section order.
  The native idle history check below also verifies `observe agents` across launches.
- `cargo test --locked -p spaceport-client --lib agent_idle` covers idle timing in `crates/spaceport-client/src/agent_idle.rs`.
  With an explicit Herdr test binary, `just test-live "$HERDR_TEST_BINARY"` includes `daemon_completion_status_live` in `crates/spaceport-client/tests/live.rs`.
  It checks reported state changes across a reconnect to the same daemon.
- Run `cargo test --locked -p spaceport-gpui --features integration-test --bin spaceport -- connection::tests::idle_history sidebar::layout_tests::idle_age`.
  This checks desktop restarts, identity, clock changes and saved observations across clients in `src/connection/idle.rs`.
  Include `agent_sections quiet_agents agent_idle window::tab_strip::tests::idle_age` as extra test filters.
  These cover `sidebar/agents/sections.rs`, tab labels and `control/server/app/agent_idle.rs`.
  Set `HERDR_TEST_BASELINE_CAPTURE` to a private absolute directory for `HERDR_TEST_TMPDIR=/tmp just test-sidebar-routing` on macOS.
  This captures both sidebar widths in `src/smoke_hosts/baseline.rs`.
  On macOS, set `HERDR_TEST_BINARY` to an explicit Herdr executable and `HERDR_TEST_TMPDIR=/tmp`.
  Run `cargo test --locked -p spaceport-gpui --features integration-test --test live_gui idle_history::native_idle_history -- --ignored --exact`.
  This checks the normal startup path and CLI across three launches in `tests/live_gui/idle_history.rs`.
- In `mobile/rust`, `cargo test --locked --lib tests::idle_evidence` covers `src/idle.rs` and `src/projection.rs`.
  It also checks redaction and limits in `src/projection/diagnostics.rs`.
  Set `HERDR_TEST_BINARY` and `HERDR_TEST_TMPDIR` as above.
  Run `cargo test --locked --lib tests::diagnostic_agents::compare_live_agent_reports -- --ignored --exact`.
  This checks the mobile controller and the shared codec in `spaceport-backend/src/program.rs` against a disposable Herdr daemon.
- On iOS, `AgentSectionsTests` covers saved and live ages in `HostProfiles.swift` and `SessionStatusSnapshot.swift`.
  Run `GoToTests` and `AgentPickerTests` for search and section placement.
  Run `HostTrustTests` for failed connection reports in `MobileConnection.swift`.
  Run `HostProfilesTests` for SSH address parsing in `HostProfiles.swift`.
  Android’s `AgentBoardTest` and `AgentListSearchTest` cover `AgentCatalog.kt`, `AgentBoard.kt` and `AgentPicker.kt`.

## Ambient style checks

- Run `cargo test --locked -p spaceport-sidebar --lib ambient::` for the styles in `crates/spaceport-sidebar/src/ambient/`.
  This covers the 3D camera, light and solids in `space.rs` and `space/solids.rs`, the shared agent marks in `bench/solid.rs`, and every style.
  Its `tests/reactive.rs` checks what styles do about machine load and changes of agent state.
  Its `momentum::` tests check throwing, catching and coming to rest in `momentum.rs`, `momentum/body.rs` and `momentum/air.rs`.
  Run `cargo test --locked -p spaceport-gpui --features integration-test --bin spaceport -- sidebar::tests::ambient`
  for the pointer in `crates/spaceport-gpui/src/sidebar/view/ambient.rs`.
  Run `cargo test --locked -p spaceport-gpui --features integration-test --bin spaceport -- sidebar::surroundings`
  for the load and history the app hands them in `crates/spaceport-gpui/src/sidebar/surroundings.rs`.
  Run the ignored `ambient_cost` test in release for the time a frame takes.
  To review the styles live beside the shipped ones, run `scripts/ambient-review/build.sh` and serve the folder it names.

## Tab card checks

- Run `cargo test --locked -p spaceport-gpui --bin spaceport -- tab_card` for `src/window/tab_card.rs` and `src/window/tab_card/`.
  This covers the rows, the resting pointer, the keyboard list and a peer that must hear nothing until a row is chosen.
  It also checks Compact scrolling and Rex window IDs shared by two sessions in `tab_card/rex.rs`.
  The `tab_cards_ignore_hidden_herdr_panes_after_a_move` test covers both windows in `src/rex/tests/tear_off.rs`.
  On macOS, the `native_local_controls` live test rests a pointer on two tabs in `src/smoke_local_controls/tab_card.rs`.
  Set `HERDR_TEST_LOCAL_CONTROLS_CAPTURE` to a private absolute directory to capture the open cards.

## Machine-checked rules

`just ci` runs these; CI runs them on code pull requests, though the checks job
is skipped or trimmed for most Markdown-only changes — a docs edit can still
fail one, as removing a recipe from `docs/just-operations.md` fails
`just check-just-operations`. Read the failure and fix the cause. Never bypass
a hook or widen an allowance to get past one.

- `just check-spec` covers the planning graph, acceptance legs and captured
  Rex schemas under `docs/spaceport/`. Run `cargo test --locked -p spaceport-rex-client`
  for method discovery, identity, block placement, control ordering and status replay in `crates/spaceport-rex-client/`.
  The same run checks snapshot framing, cell restoration and resize controls in `src/surface/`.
  Run `cargo test --locked -p spaceport-rex-runtime` for the connection generation, the bounded
  stamped roster handoff and the retry curve in `crates/spaceport-rex-runtime/src/`.
  Run `tools/probe-rex-macos.sh` from `docs/spaceport/` with an explicit Rex binary
  to verify passive observation, concurrent clients and refusal after an isolated server restart.
  Append `--startup` to test immediate reports and changes during Lua and native reads.
  Append `--terminal` to check emulator frames, cursor replies and explicit resume in `src/control/tests/terminal.rs`.
  Use `tools/probe-rex-ssh.sh` only with an authorized Linux fixture to check forwarded reads and tunnel loss.
  Its `--trust` mode checks changed keys, Linux login identity and an isolated activation listener.
  Its optional `--exercise` creates and destroys a synthetic session. See the Rex client README first.
- Run `cargo test --locked -p spaceport-settings -p spaceport-settings-window -p spaceport-i18n --lib`
  for the Rex switch, persisted preferences and translations.
  The Settings window tests also check wide controls and disabled rows in `spaceport-settings-window/src/ui/layout.rs`.
  Run `cargo test --locked -p spaceport-gpui --bin spaceport -- settings_window::tests::tab_layout`
  for segmented controls in `spaceport-settings-window/src/ui.rs` and the Tabs & panes page at minimum and normal widths.
  Run `cargo test --locked -p spaceport-gpui --bin spaceport -- menu::devices:: rex:: settings_window::controls::tests::rex_flag`
  on macOS and Linux for Add Device, the saved catalog, cancellation, window ownership and Settings.
  Run `cargo test --locked -p spaceport-gpui --bin spaceport -- settings_window::tests::shared_save_queue`.
  On Unix this checks local reloads across window changes in `settings_window/persistence.rs` and `settings_window/themes.rs`.
  It covers queued edits in `spaceport-settings/src/save_queue.rs` and shared theme drafts awaiting close.
  It checks the fallback reload target in `settings_window/persistence.rs`, captured from `settings_window/source.rs`, after a window closes.
  Run `cargo test --locked -p spaceport-gpui --bin spaceport -- settings_window::tests::theme_drafts`.
  This checks Themes commands during window creation in `settings_window.rs`.
  On macOS, run `cargo test --locked -p spaceport-gpui --features integration-test --test live_gui native_local_controls -- --ignored`
  for the real Settings window and restart boundary in `src/settings_window/native/core_opt_in.rs`.
  It also checks that Themes opens Settings in `src/smoke_local_controls.rs`.
  The same run clicks explicit links in `src/smoke_local_controls/links.rs` and checks which ask first.
  Set `HERDR_TEST_LOCAL_CONTROLS_CAPTURE` to a private absolute directory for that run to capture the close question
  from `src/smoke_local_controls/close_prompt.rs`.
  Run `cargo test --locked -p spaceport-gpui --bin spaceport -- links` for the comparison in `src/terminal/links/disguise.rs` and `disguise/reading.rs`.
  Run `cargo test --locked -p spaceport-gpui --bin spaceport -- close_modal:: tab_close_ask` for when closing asks in `src/close_modal/risk.rs`.
  Its `core_owner` tests check that a close reads the terminal it ends, by owning Core and address.
  Run `cargo test --locked -p spaceport-core-client --lib backend` for root and helper reports in `src/backend.rs`.
  This checks that an unfamiliar status still warns and a missing report falls back to the foreground job.
  Set `SPACEPORT_REX_TEST_HOST` only for the next two checks on a verified Linux fixture.
  Run `cargo test --locked -p spaceport-rex-client --test ssh -- --ignored`
  for the two SSH channels in `crates/spaceport-rex-client/src/ssh/`.
  Run `cargo test --locked -p spaceport-gpui --features integration-test --test live_gui rex_device::native_rex_device -- --ignored`
  for `src/menu/devices/add_device/rex/native.rs` and `tests/live_gui/rex_device.rs`.
  This requires a running Rex server with a terminal. It verifies Add Device, passive screens and reconnect across launches.
  Run `probe-rex-macos.sh /absolute/path/to/rex --devices` for the local socket, typing, splits and reconnect.
  Set `SPACEPORT_REX_TEST_HOST` and `SPACEPORT_REX_TEST_SESSION` for an approved disposable SSH session to test both targets.
  This checks `native/hosts.rs` and `rex/workspace.rs`. Only the private local fixture receives a workspace request.
  Set `HERDR_TEST_LOCAL_CONTROLS_CAPTURE` to a private absolute directory to capture the Devices picker at both widths.
  The `menu::devices::` suite checks keyboard actions in `src/menu/devices/catalog_keys.rs`.
  The `sidebar::layout_tests::rex::` suite checks keyboard access to an empty Rex host.
  The `menu::devices::` suite checks runtime headings, connection details and the pinned footer in `src/menu/devices/picker.rs`.
  Run `--terminal` for local peer checks in `spaceport-rex-client/src/local.rs`.
  With permission, set `SPACEPORT_REX_IDENTITY_TARGET` to `local://` or a full Rex Tailscale HTTPS URL.
  Run `cargo test --locked -p spaceport-rex-client --lib device::tests::verify_identity_only -- --ignored --exact`.
  This verifies both channels in `src/device/` without observing sessions.
  For keyboard checks, use a dedicated workspace with two disposable Bash panes. Set `HERDR_TEST_TMPDIR=/tmp` on macOS.
  Set `SPACEPORT_REX_TEST_HOST` and `SPACEPORT_REX_TEST_SESSION` to that verified host and session ID.
  Set `SPACEPORT_REX_TEST_BLOCK` and `SPACEPORT_REX_TEST_SECOND` to the left and right block IDs.
  Run `cargo test --locked -p spaceport-gpui --features integration-test --test live_gui rex_device::native_rex_input -- --ignored --exact`.
  This types into both shells through `src/rex/input.rs` and `src/menu/devices/add_device/rex/native/input.rs` across two launches.
  It cuts the passive screen and terminal streams separately on local and SSH fixtures.
  Dropping the device guard also checks joint loss of the observer and its screen connection.
  The `rex::tests::recovery` suite checks placement, cancellation, interrupted typing and backoff in `src/rex/recovery.rs`.
  For unowned test panes, set `HERDR_TEST_LOCAL_CONTROLS_CAPTURE` to a private absolute directory.
  This records opening and live screens and checks both streams fit at both sizes in `core_terminals/view.rs`.
  Check real history and scroll offsets with the attachment tests in `control/attachment/tests/shared.rs`.
  The GPUI suite checks split bounds in `rex/panes.rs` and history dragging in `core_terminals/view/pointer.rs`.
  Run `cargo test --locked -p spaceport-settings -p spaceport-backend --lib` for pane colors and backend contracts.
  The same GPUI suite covers `src/rex/worker/feed.rs` and the shared terminal mailbox in `core_terminals/worker.rs`.
  Run `cargo test --locked -p spaceport-rex-client --lib` for snapshot, graphics and control tests.
  This also checks setup cancellation in `device/opening.rs`, `device/attach.rs` and `local.rs`.
  Session tests cover lost receipts in `control/session.rs` and keepalives in `control/mod.rs`.
  Set `SPACEPORT_REX_TEST_BINARY` to an explicit Rex executable and run
  `cargo test --locked -p spaceport-rex-client --test rex_fixture -- --ignored` for `control/layout.rs`.
  This ends one disposable workspace on a private server and checks that a second keeps running.
  Run `cargo test --locked -p spaceport-rex-runtime --lib operation::` for retry eligibility and partial receipts in `src/operation.rs`.
  Run `cargo test --locked -p spaceport-rex-client --test rex_fixture` for cancellation during concurrent setup in `tests/rex_fixture.rs`.
  The ignored fixture also cuts a creation receipt and checks that repeating the key in `control/session.rs` creates nothing.
  Use `core_terminals::` in the GPUI suite for resize retries, pixel motion and ordered input.
  The socket tests in `control/attachment/tests/` exercise consecutive frames and clicks during output.
  The snapshot tests cover bounded history in `surface/snapshot.rs` and pending wrap in `spaceport-terminal/src/emulator.rs`.
  The primary screen tests cover the saved cursor and inactive alternate screen after Pi exits.
  They also check row continuations and resizing in `surface/grid.rs`.
  The attachment tests cover bounded output batches and exit ordering in `control/attachment.rs`.
  Run `probe-rex-macos.sh /absolute/path/to/rex --terminal` to check that detaching revokes writes and shared resizing respects another owner.
  This covers shared input in `control/attachment.rs` and session targeting in `control/projection.rs`.
  The lost reply and conflict tests cover request correlation in `control/mod.rs` and `control/inbox.rs`.
  Run `cargo test --locked -p spaceport-gpui --bin spaceport -- core_terminals:: rex::` for mailbox, painting and recovery.
  This covers text grouping and cancellation in `core_terminals/worker.rs` and passive pane selection in `rex/panes.rs`.
  For a verified split with a shell and Pixel, set `SPACEPORT_REX_TEST_HOST`, `SPACEPORT_REX_TEST_SESSION` and `SPACEPORT_REX_TEST_GRAPHICS`.
  Use the right block ID for graphics. Optionally set `SPACEPORT_REX_TEST_OTHER_SESSION` to check a second workspace.
  Run `cargo test --locked -p spaceport-gpui --features integration-test --test live_gui rex_device::native_rex_graphics -- --ignored --exact`.
  This checks `src/menu/devices/add_device/rex/native/graphics.rs`, the shared painter and the parked split without typing.
  Only for the two-color Pixel fixture, set `SPACEPORT_REX_TEST_LINKS=1` to follow both links.
  Use full-page links between solid backgrounds `#0066bb` and `#d75513` on the disposable right pane.
  This covers the pointer, pixel encoding and synchronized graphics through the native window.
  For two verified SSH targets on the same disposable session, set `SPACEPORT_REX_TEST_HOST_TWO` alongside the first target and session.
  Run `cargo test --locked -p spaceport-gpui --features integration-test --test live_gui rex_device::native_rex_hosts -- --ignored --exact`.
  This creates one shell on the second target. It covers `rex/connections.rs`, `rex/workspace.rs` and `native/hosts.rs`.
  The macOS terminal probe also checks `control/session.rs` on its own empty server.
- Run `cargo test --locked -p spaceport-control-protocol` for the Rex request and response.
  Run `cargo test --locked -p spaceport-gpui --bin spaceport -- rex:: sidebar::layout_tests:: control::client::tests:: control::server::tests::`
  for the observer, sidebar and control commands.
  The `rex::hosts::tests::` cases check compatible upgrades and identity changes in `src/rex/hosts.rs`.
  The `rex::doctor::tests::` cases check version redaction for live devices and probes in `src/rex/doctor.rs`.
  Run `cargo test --locked -p spaceport-gpui --test cli` for the executable.
  From `docs/spaceport`, run `bash tools/test-rex-app.sh` to check the launcher's stream handoff.
  Build the GPUI debug binary with `--features integration-test` before running `probe-rex-macos.sh` with `--app`.
  That mode checks native captures, passive status, external workspaces, tabs, splits, selection and quit with an isolated real server.
  The `rex::tests::spaces` tests also check event routing across background devices in `src/rex/spaces.rs`.
  Use `--desktop` instead for the isolated Mac shell, Vim, keyboard, resize and detach check.
  It covers `src/rex/desktop/`, `src/rex/desktop.rs`, the shared terminal view and the Rex attachment.
  Build with `--features rex-terminal-preview` for `--interactive` on a Mac.
  Use `probe-rex-ssh.sh /absolute/path/to/spaceport verified-host /run/user/UID/rex/server.sock --spaces` for passive screens.
  Verify Workspaces, tab changes and split geometry in `rex/spaces.rs`, `rex/panes.rs` and `window/tab_strip/strip.rs`.
  The GPUI `rex::tests::spaces` cases cover selection and late frames. The client projection tests cover layout.
  The `sidebar::layout_tests::rex::mixed_rex` tests cover shared rows, tabs, command routing and Herdr group isolation.
  Set `HERDR_TEST_BINARY` and run `probe-rex-macos.sh /absolute/path/to/rex --mixed` to check both live servers.
  This covers `src/smoke_live/rex_workspaces.rs`, `tests/live_gui/rex_workspaces.rs` and Herdr keyboard isolation.
  The SSH launcher's `--spaces` accepts a final explicit Herdr client socket. Use only a private sandbox for tests.
  The Mac `--terminal` probe checks the passive screen reader in `control/screens.rs` before testing input.
  Check keyboard input, sidebar resize, close and reopen with the same shell PID in the running app.
  Use `probe-rex-ssh.sh /absolute/path/to/spaceport verified-host --interactive` on an approved Linux fixture.
  Check both shell PIDs, `rex focus` and detach across launches. This covers `rex-linux-terminal.sh` and `rex-mac-bundle.sh`.
  For the automated SSH check, build with `--features integration-test` and use `--check-terminal` instead of `--interactive`.
  This clicks both rows in `src/sidebar/render/rex.rs` and checks input isolation in `src/rex/desktop.rs`.
  The server tests cover `src/control/server/rex.rs`. The command wire tests cover the client and CLI parser.
  Run the CLI tests with and without that feature to check launch refusal in `src/app.rs`.
  Run `cargo test --locked -p spaceport-gpui --bin spaceport -- core_terminals::tests::worker`
  for cancellation while a write is in flight.
- In a named worktree, run `cargo test --locked -p spaceport-gpui --bin spaceport -- about::tests::`
  with `HERDR_BUILD_PR_NUMBER=1730` and again with `HERDR_BUILD_PR_NUMBER=`.
  This checks release bounds and worktree rows in `src/about/session.rs`, `nfo.rs` and `document.rs`.
- Formatting, clippy with `-D warnings` (no `unwrap`/`expect` in production,
  no `Command::new`, function complexity and length ceilings), no `unsafe`.
- `just check-file-size`: no source file past 1,000 lines. Split by
  responsibility in the same change.
- `just check-sorted`: `keep-sorted` regions. Never mark a list whose order is
  shown to users or is a wire contract.
- `just check-conventions`: crate descriptions, workspace dependency versions,
  GPUI only in the UI crates, error exports, no inline test bodies, no string
  errors, no sleeping tests.
- The `commit-msg` hook (`just hooks`): conventional subjects that become the
  release changelog verbatim, and no AI attribution lines. The hook is not part
  of `just ci`; run `just hooks` once per clone and `just check-commits` to
  check a branch by hand.

A needed `#[allow]` is scoped to one item, dated, and says why.

## Never

- Modify or patch Herdr. It belongs to another team; sibling checkouts are
  read-only references.
- Bundle, install, stop, migrate, or upgrade a Herdr runtime. Explicit sockets
  are attach-only (decision D58).
- Reorder vendored bincode fields or enum variants in `spaceport-protocol`.
  Their order is the wire format.
- Point a test at a user's daemon, config, or home. Live tests take an explicit
  `HERDR_TEST_BINARY` and the shared sandbox in `crates/test-support`; kill and
  wait only for the exact children a test started.
- Commit secrets, private terminal output, or machine-local configuration.
- Put the mobile clients' builds (`mobile/`) into the desktop release pipeline.

## Design judgment

- Keep changes small and aimed at the root cause. Preserve other agents' edits.
- Dependencies point from UI to client to protocol. Define a shared type once,
  in the lowest crate that needs it; never mirror an enum or convert through
  strings.
- Give a new feature's failures a `thiserror` enum named `Error` in the
  module's `error.rs`, and wrap it once in the crate's root `Error`
  (`Feature(#[from] feature::Error)`). Match variants, never error text.
  Keep sources with `#[from]`/`#[source]`; don't flatten them with `to_string()`.
- Use enums for closed alternatives. Parse strings at the boundary.
- Keep APIs narrow: private by default, `pub(crate)` only where needed.
- Never assert hard-coded totals of lists that grow; compare against the
  source list. Declare each item of a growing list once.
- Shared state structs keep their fields sorted. Run initializers with effects
  in a `let` before the struct literal.

## Threads, protocol, and the UI

- The UI thread never blocks: no socket or disk I/O, process waits, or sleeps
  in app, window, or entity contexts. Use the existing workers or the
  background executor. Render from prepared state only.
- Preserve the single in-flight request, bounded queues, FIFO order, bounded
  write batches, and request correlation. No Tokio (cargo-deny bans it), except
  in `spaceport-constellation`, where the constellation's iroh presence
  transport (D84/D86) runs on it; the ban's `wrappers` list in `deny.toml` is
  global by crate name, so add a name there only with a reviewed direct tokio
  parent.
- Partial frames must survive read timeouts. Never mix snapshot metadata and
  surface cells across boot IDs or projection revisions.
- Cancellation never flushes queued work, replays commands, or joins a worker
  on the UI thread. Don't add automatic reconnect or replay in passing.
- Crossbeam receiver clones compete for events; they are not broadcast.
- Terminal content and daemon messages are untrusted. Never execute escapes,
  follow graphics file paths, or run displayed commands. The one exception:
  OSC 52 clipboard text, bounded and UTF-8 only.
- Activity dots come from the daemon's snapshot, never a client-local ledger.
- Time animations through `motion` (`motion::now()`, `motion::duration`), so
  QA > Slow Animations reaches them. Animate both ways when motion helps.
- A bare `#[test]` under `use gpui::*` resolves to GPUI's macro, which can
  overflow the compiler on Linux. Spell `#[::std::prelude::v1::test]` there.

## Tests

- Add a regression test for changed behavior. Put a feature's tests in a new
  topic file under the module's `tests/` directory, starting `use super::*;`.
- Never wait on the wall clock. Complete on a signal (a join, a channel
  receive, an executor the test advances), with a timeout only to fail a
  stuck run.
- Test malformed inputs and limits, not only valid fixtures.
- A `cfg` gate is only proven on the platform it names; rely on that
  platform's CI job.
- Locally, run the quick checks for what you touched; leave `just ci`, other
  platforms, and release builds to CI. Report what ran and what was deferred.
  Never claim a check passed that did not run.

## Command line

When a feature adds something an agent could ask the running app for, add a
`spaceport` command in the same change; follow "Adding a command" in
`docs/cli.md`. Never duplicate the `herdr` CLI or skip a confirmation dialog.

## Mockups and artifacts

- On the work artifact host, use the Spaceport team collection and the
  `spaceport-crew` board. Dana Hexter uses `dana-hexter.<short-hostname>`.
  The project nickname for Doctor Biz is Space Cadet.
- Before building a visible UI change, publish an interactive mockup as an artifact.
  Copy fixes and small spacing or color adjustments can skip the mockup.
  New or moved controls, new states, and changes to layout or navigation need one.
- Capture the current screen from the running Spaceport client using disposable hosts,
  sessions, and sample terminal output where they appear. Show it beside the proposed design.
- Cover the clients and layouts the change affects. For example, show a mobile terminal
  toolbar on both phone and iPad when its controls wrap differently.
  Let reviewers try the relevant interactions, such as keyboard navigation on desktop or swiping on mobile.
- Include states that change the experience, such as a disconnected session or a long pane title.
- Link the mockup in the PR before merge and in the GitHub issue when one exists.
  For every visible change, include before-and-after captures from the native client as the
  [PR template](.github/pull_request_template.md) requires, even for edits that skip the mockup.
- Ask another person or agent to review the mockup. Approval is optional.
  If someone approves it, name them in the PR.
- If the implementation differs, add an addendum explaining what shipped and why.
  Keep addenda newest first above the original mockup and preserve the reviewed design.
- Share reader-facing documentation, visual changes, reviews, and reports through artifact links.
  Keep repository documentation and skill files canonical in Git.

## Git

- Commit, push, or open a PR only when asked. Never amend, force-push, or
  discard others' work without explicit permission.
- Put task worktrees under the main checkout's `.worktrees/<task>`.
- A user-visible change ships as `feat` or `fix`; `chore`, `ci`, `test` and
  friends never reach the release page. Put the why in the commit body. A
  breaking change is the exception: `type!:` or a `BREAKING CHANGE:` footer
  publishes under Changed, whatever the commit's type.
- CodeRabbit reviews only on request. For security, saved data, protocol or concurrency changes,
  comment `@coderabbitai review` on the PR. Read its reply: a rate-limited request is not a review.
- Follow `.github/pull_request_template.md` for PRs: exact checks run,
  screenshots of visible changes, unticked manual QA. No AI attribution.
