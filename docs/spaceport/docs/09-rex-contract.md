# Rex qualification under D81

[Scope and stages](https://github.com/2389-research/spaceport/issues/546) · [R0 findings](../evidence/rex-r0.md) · [Tasks](IMPLEMENTATION_TASKS.md#r0--verify-rex-control-identity-and-terminal-contracts)

Keep Rex off by default. The [Mac sidebar preview](../evidence/rex-r0.md#mac-sidebar-preview) supports private qualification.
No client currently qualifies for release. Preserve D58 and D71 for Herdr.
The standalone mobile clients keep their own build, trust and release requirements. D76 push stays separate.

## Client boundary

| Concern | Contract |
| --- | --- |
| Endpoint | Require an explicit Rex endpoint and authenticated account. Refuse unverified SSH hosts, socket activation and implicit startup. Never fall back. |
| Catalog | Map sessions to workspaces, windows to tabs and terminal blocks to panes. Preserve layer IDs and detached blocks. Show unsupported creators explicitly. |
| Target | Bind the backend, endpoint, verified account, host, server instance, native session and block IDs, and observation epoch. Never route by name or PID. |
| Surface | Qualify first paint, history, modes, deltas and recovery before choosing emulation or cells. Assign one owner for encoding and terminal replies. |
| Layout | Rex owns layout and focus. Retain native revisions. Local selection, geometry, favorites, snooze and review stay local. Show running unplaced work. |
| Commands | Start with passive roster inspection. Add equivalent typed desktop UI and CLI actions together. Require a capability, target and observable outcome. Never proxy arbitrary requests. |

Keep observation independent of the Core hub. Share pure types and reducers below GPUI and mobile I/O.
Use bounded workers with one request in flight, correlated replies and partial frame retention.
Return typed failures for missing methods, incompatible builds, denied access, lost connections and malformed replies.
Keep event handling off UI threads. Bound frames, handoff buffers and write batches.
On loss or overflow, invalidate the epoch and input immediately. Require explicit reconnection through the connection worker.
Reverify identity and capabilities before replacing the entire projection. Never replay input or retry uncertain mutations.

## Observation

The [native diagnostic](../evidence/rex-r0.md#native-control) uses one WebSocket over a verified fixture stream.
The probes also use a separate CLI connection, locally or via a [test SSH forward](../evidence/rex-r0.md#macos-to-linux-over-ssh).
Before collection, verify the [fixture identity and method list](../evidence/rex-r0.md#local-identity-and-discovery).
Bind each placed block to its window and layer. Keep detached blocks visible without either ID.
The Lua reader [confirms status twice](../evidence/rex-r0.md#changes-during-a-read) before publishing each sample.
Matching reads can miss intermediate reports. Keep them outside the application and notification paths.
On revision 31, Lua event handlers joined sessions during the fixture. See the [watch findings](../evidence/rex-r0.md#sampled-watch).

One [startup capture](../evidence/rex-r0.md#status-event-replay) lacked both initial status reports.
The controlled replay starts with an empty terminal on one disposable server.
It tests changes and explicit removals in capture order. It cannot detect dropped events or establish a snapshot boundary.

Use the installed server's revision 31 control contract from `/llms.txt`.
Subscribe with `session.attach_all` and scope `all` for block events.
Buffer early events. Apply the snapshot, then apply events above its response sequence in order.
Keep each session's view revision separate from the connection sequence. Refetch newer views and list detached blocks separately.
Use each terminal's own status response sequence. End the epoch on gaps, overflow or `event_dropped`.
Never merge two unrelated CLI streams by arrival time.

Keep the latest complete record per target and hierarchical ID. Apply explicit removals. Retain children under idle parents.
Rank blocked and error above working, unreviewed done, idle and unknown. Preserve the reason and distinguish errors from requests.
Missing reports remain unknown. Keep last observation time separate from process state and reachability.
Reopen reviewed or snoozed items on new working, blocked or error reports.
Deduplicate by target and observation. Rate-limit notifications and suppress historical notifications on reconnect.

## Interaction

Use the Herdr 1 workspace list, Agents, tab strip and terminal painter for Rex.
Each session occupies one workspace. Each window occupies a tab. Preserve block rectangles within their layers.
Keep local selection separate from server focus. Use session and block IDs when restoring a selection.
The explicit Mac `--spaces` preview samples only the selected tab through a second verified control channel.
An optional Herdr client socket opens both backends in one window. Start on Herdr and keep its connection alive.
Select by backend and native ID. Keep Herdr commands and input away from a visible Rex workspace.
If Rex goes stale, require an explicit choice before showing Herdr. Never switch because a session disappeared.
Check the view revision and grid size across the export. Discard late or incomplete samples.
Each sample starts with a blank emulator. Discard its replies and never combine it with streaming output.
This preview has no input, resize or ownership rights. The metadata-only `--app` launch never requests a screen.

On macOS or Linux, enable **Use Rex** and restart. Add a verified SSH host through **Add Device**.
Connecting reads the roster. Selecting a workspace, tab or pane attaches its selected terminal for shared input.
Verify the account and server instance again. Wait for a live frame before accepting keystrokes.
Group only adjacent plain text already in the queue. Keep special keys, control characters and pastes separate.
Check membership and the receipt for each write. Poll output between writes.
Process up to eight ready data frames in order before painting. Never wait to fill a batch.
Reuse live streams for the active pane and its visible siblings. Resume sampling if a stream stops.
Use a separate export for a passive CLI selection, even when the pane has a parked stream.
Keep the remote grid and server focus intact. Other Rex clients can stay attached and send input.
Stop input on selection change or loss. Keep up to four recent streams while the device remains live.
Release a stream with pending input on departure. Detach before closing a healthy connection.
Consume events in order on each channel. Only complete roster projections can replace an earlier pending display update.
If a passive export fails, clear its cells and keep healthy terminal streams available.
If the device drops, require **Reconnect**. Recheck the host and native IDs. Never switch to another terminal on failure.

Allow 4 MiB for text and 32 MiB for graphics records per snapshot.
Restore the visible alternate grid and direct RGBA pixels. Never follow a path or open shared memory.
Discard the canvas on grid change or exit. Never display a partial transfer.
Keep the saved device's CLI focus action passive. See [shared input evidence](../evidence/rex-r0.md#saved-device-keyboard-input).

The [native Mac test](../evidence/rex-r0.md#native-mac-terminal) uses Spaceport's existing backend worker and terminal painter.
It runs a local shell, verifies terminal dimensions and enters and leaves Vim. Keep exclusive attachment fixture-only.
The separate Mac preview uses the same attachment without the test driver. Require an explicit launch for each attachment.
Isolate the app's executable, home and control socket from the disposable shell.
The [interactive SSH launcher](../evidence/rex-r0.md#interactive-ssh-window) opens two disposable Linux shells.
Allow the sidebar and `rex focus` to select only live session and block pairs from that launch.
If a shell exits, refuse input to it. Never redirect input to the survivor.
Check both original processes again before reopening. Skip exited shells.

The [isolated stream test](../evidence/rex-r0.md#terminal-stream) restores one synthetic primary screen into the desktop emulator.
Rex answered both cursor queries. Keep the client silent. Never graft a separate text export onto live bytes.
Qualify all required screen states, query types, recovery and native rendering before enabling any client.

Observers never join, claim ownership, resize, answer queries, clear completion, send input or change focus.
Require an explicit interactive attachment before requesting a fresh ticket. Bind its destination to the authenticated server.
Discard each attempted ticket even on failure. Request size ownership explicitly. Ownership grants no input authority.
Reject input or drafts when selection, observed process, surface or connection changes. Reconfirm the exact destination.
Local checks offer no atomic server precondition. Require an indivisible paste and submit operation when sending both.
Detach on close, disable or quit. Confirm termination separately. Only Rex may resume work after a restart.
Treat metadata and terminal output as untrusted. Never execute a reported command or log tickets, transcripts or resume arguments.

## Capability and platform gates

Keep Rex disabled by default. The opt-in macOS and Linux builds support shared keyboard input on a saved device.
Reserve the separate `rex-terminal-preview` launcher and size ownership for disposable fixtures.
[Acceptance](../plan/acceptance.json) records independent results. Qualify macOS against remote Linux first.
Preserve the separate Herdr regression matrix. Do not infer a pass from another backend or device.

| Retained actions | Evidence needed before enabling |
| --- | --- |
| Discover, inspect, search and monitor | R1–R2. Prove passive initial state, freshness, event recovery, trust and no startup. |
| Attach, input, resize, focus, copy and history | R3. Prove terminal fidelity, exact targeting, concurrent clients and measured overload recovery. |
| Create, rename, split, move, close and terminate | R4. Verify partial outcomes and explicit confirmation. Separate view closure from destruction. |
| Mobile operations | R5. Prove Ghostty and Android rendering separately. Verify foreground recovery, saved hosts, drafts and rollback. |
| Attachments, uploads, downloads and loopback access | R6. Qualify each route separately. Test binary integrity, paths, overwrite policy, cancellation and staging lifetime. |
| Native chat, browser and plugin blocks | No qualified route. Keep chat tied to a verified host adapter. Exclude browser and plugin rendering. |
| Release | R7. Require rollback, budgets, native results and two weeks of opt-in dogfood evidence. Leave defaults unchanged. |
